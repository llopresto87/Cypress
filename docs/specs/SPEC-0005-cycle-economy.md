---
status: active
status_date: 2026-10-01
owner: architect
status_evidence: tests/test_graph_lint.py, tests/test_agent_lint.py, tests/test-seed-lint.sh, tests/test-grill-lint.sh, tests/test-ratchet-lint.sh (final tip 3c62b18, 49/49; the harvest's fresh-install gate passed for every host; three mutation passes of 45, 12 and 60 mutants, every survivor closed by a test; §10 says which rows are green and which stay pending)
---

# SPEC-0005: cycle economy, the delegation split and expertise routing

## 0. Metadata

- **Identifier:** SPEC-0005-cycle-economy
- **Version:** 0.43 (superseded reviews and ID reconciliation, 2026-12-28), 0.42 (route validity, 2026-12-26), 0.41 (author scope and shared gate failures, 2026-12-26), 0.40 (prerequisite chains and test receipts, 2026-12-26), 0.39 (component verdicts and shared requirements, 2026-12-26), 0.38 (review scope and delivery evidence, 2026-12-26), 0.37 (one test run per question, rulings that wait on nobody, a design held only by its own inputs, 2026-12-22), 0.36 (decision fidelity and scoped verification, 2026-12-17), 0.35 (umbrella history and lettered increment IDs, 2026-12-13), 0.34 (first-case pointer, review handoff and proof of test execution, 2026-12-13), 0.33 (one evidence lifecycle for gate and precheck, interpreted gate results, substantive sheet validation, one test-owner determination, scoped precheck, recorded acceptance, 2026-12-04); 0.32 (build sheets, quiet gate, precheck, per-increment records, 2026-12-04); 0.31 (execution economy: design-v2 digest, one-call token ledger, direct-execution attribution, 2026-12-04); 0.30 (a `Visual design:` path may sit in backticks and the design directory may be a symlink, 2026-12-03; 0.29 the design latitude bounds functional scope and structure, not interface quality, 2026-12-03; 0.28 a §9 row's optional `Visual design:` leaves join its design, 2026-12-03; 0.27 a brief's reading scope, slicing by behavior, out-of-scope siblings and what the review ratios leave out, 2026-12-01; 0.26 design readiness and review outcomes in the cycle driver and the brief composer, implementer effort raised for consequential work, 2026-12-01; 0.25 three text rules contracted and two adopted rule homes listed, 2026-11-30; 0.24 the `--scan` reader, 2026-11-30; 0.23 evidence-first, 2026-11-30, §12; earlier: 0.22, the security path: TRUST_PATH_TAKES_THE_SECURITY_PASS, TRUST_MARKER_IS_SETTLED, SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS, ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES, AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK, MAIN_SESSION_PLAYS_THE_ORCHESTRATOR, 2026-11-09; every amendment is dated in §12)
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-09-28
- **Last reviewed:** 2026-09-28
- **Related grill section:** docs/plans/grill-7.30.0-cycle-economy.md §2, §4, §6, §8, §9; docs/plans/grill-7.31.0-wave-scheduling.md §2, §6, §7, §8, §9
- **Related ADRs:** adr-0003-enforcement-layering-honesty (the class vocabulary §7 uses); adr-0004-pure-graph-architecture (one home per fact); adr-0007-lifecycle-protocol-ceiling (the lifecycle body ceiling, which this spec leaves in force); adr-0012-red-waves-ahead-of-green (cycles of a RED wave and a clean GREEN wave; per-increment holds; one ruling pass per cycle); adr-0013-harness-memory-is-not-a-home (the session record, its kernel pointer and its two rule homes); adr-0022-the-plant-model-map (the model class token and the plant's model map)
- **Related specs:** SPEC-0001-install-placement (`SESSION_RECORD_FORM_IS_PLACED` places the session-record form this spec's §6 shapes); SPEC-0003-per-prompt-injection (`BRIEF_TEMPLATES_BYTE_IDENTICAL` names the two templates this spec changes; §11); SPEC-0004-front-door (the body figures its checks publish move when leaves split, and the eager figures move with the kernel; §5)
- **Related wiki pages:** none (stdlib Python, POSIX shell and Markdown only)
- **Design latitude:** simple for the 7.30.0 round; balanced for the 7.31.0 amendment (each recorded in its plan's §6 with its source; this line points there)
- **Supersedes:** —
- **Superseded by:** —
- **Sign-offs:** product [x] 2026-09-26 §3, §9 (v0.2) · architect [x] 2026-09-26 (v0.1 in the joint pass; v0.2 at ruling pass 0; v0.3 at ruling pass 1) · tester [x] 2026-09-26 v0.2, the first RED batch; no objection to testability from the second · security [x] 2026-09-26 SPEC-0005 §4 inference contracts, §6 Effort / path inference / cycle-economy rules, §7; plan §4, §9 (increment 6, Commits), §10 mutation (v0.2) · architect [x] 2026-09-28 v0.9 §4–§8 (7.31.0 joint pass step 2; ruling pass 0); v0.10 §0–§2, §4, §6–§8, §12 (the session record); v0.11 §0, §1, §2, §4, §6, §8, §12 (ruling pass 1) · product [x] 2026-09-28 v0.11 §3.1, §9 (7.31.0; ruling pass 1) · tester [x] 2026-09-28 v0.10 §10 (7.31.0 joint pass; ruling pass 0; memory-residency track)

## 1. Summary

This spec turns the owner's cycle-economy decisions into seed text and checks.
It covers nine things.

1. **The delegation split.** `core/method/delegation.md` becomes six sibling
   leaves, one topic each, with sections moved verbatim.
2. **The cycle-economy rules.** Effort-sized batches, GREEN run by the
   implementer with no test edits (held by recorded hashes), targeted tests per
   increment with the full suite once at the batch tip, mutation once at the end
   of a spec, light variants, the shared question file with one architect ruling
   pass per batch, and the architect writing its own amendment within limits.
3. **Regulated spawn effort.** Every agent definition declares a default
   `effort:`. Each spawn derives its effort from the step kind and the
   increment's effort label; the brief names it and the handback echoes it. A
   forced-high step never runs lower without a high review.
4. **Expertise routing.** `graph-lint.py --plan` always loads an `expertise.*`
   node when one of its trigger phrases hits, and infers stack expertise from
   the file paths a task names, by string matching only. A worker that finds
   mid-work that it needs expertise looks it up, and names the gap when there is
   none.
5. **The menu rule and the leaf rule.** Whatever a node lists is a menu, loaded
   item by item. A leaf holds one topic. The seed's own method surface is held
   to a leaf ceiling by a ratchet that only tightens.
6. **Three splits from the bloat audit.** Engineering posture, design posture
   and verify divide into sibling leaves, moved verbatim.
7. **The small adopted boundaries.** The design-latitude guard and the joint
   specify and grill pass (one new protocol leaf), the mandatory stack-expertise
   brief step, and four boundaries, each in one home: inspection never writes
   and a loop re-checks what a failure protected; a claim that something works
   needs the real target; graph doctrine outranks a harness's default style; no
   test is added that asserts nothing new to turn a lint green.
8. **Waves (7.31.0).** Work runs in cycles: a RED wave writes every ready RED,
   a GREEN wave runs the clean increments, and one ruling pass per cycle rules
   on what was flagged; the unit that pauses is the increment, never the batch.
   `grill-lint.py --waves` reports the schedule.
9. **The session record (7.31.0).** Harness memory is not a home. The kernel's
   §3.2 points every session at `docs/graph/plans/sessions/`, where the
   orchestrating session writes what it learns and canonize files it into the
   graph. The rule and the filing step each have one home.

Nineteen contracts decide it mechanically, in `tests/test_graph_lint.py`,
`tests/test_agent_lint.py`, `tests/test-seed-lint.sh` (checks in
`tests/seed-lint.py`), `tests/test-grill-lint.sh` and
`tests/test-growth-audit.sh`. The form every plant
receives is held by SPEC-0001 `SESSION_RECORD_FORM_IS_PLACED`. The doctrine text itself is accepted by review (§9).

## 2. Scope

- **In scope:**
  - the delegation split into six sibling leaves (§6 "Delegation leaves"),
    moved verbatim, and the constant and pointers the move touches
    (`REGISTRATION_HOME` in `tests/seed-lint.py`; pointers in `install.sh`,
    `integrations/claude-code/status-hook.py` and
    `integrations/claude-code/agent-lint.py`)
  - the router index row for delegation in `templates/knowledge-graph/index.md`
  - the cycle-economy doctrine (§6 "Cycle-economy rules") in
    `core/method/delegation-cycle-economy.md`, and light variants and effort in
    `core/method/delegation-model-classes.md` (light variants since in
    `core/method/delegation-light-variants.md`, §6 "Delegation leaves"), reworded from "pending the owner"
    to adopted
  - per-agent `effort:` defaults in `agents/*.md` and `templates/agent.template.md`,
    the per-spawn derivation, the brief and handback record, the agent-lint rule,
    and the Claude Code host facts in `core/method/delegation-model-classes.md`,
    with a pointer from `integrations/claude-code/README.md` (the leaf installs
    into plants; the overlay does not)
  - `plan()` in `templates/knowledge-graph/graph-lint.py`: expertise promotion
    and stack inference from named files (promotion retired 2026-10-01; the
    node router's order is SPEC-0002 §6)
  - graph-lint reachability through an index-listed node's edges
  - the menu rule in `skills/context-router/SKILL.md`; the leaf rule, the branch
    shape and the link-farm reconciliation in `skills/knowledge-graph/SKILL.md`
    and `templates/knowledge-graph/_schema.md` (doctrine, reviewed; no check)
  - the leaf-size ratchet over the seed's method surface in `tests/seed-lint.py`
    and `tests/ratchets.json`
  - the new protocol leaf `protocols/specify-joint-pass.md` (the joint pass and
    the design-latitude guard), with pointers in `protocols/specify.md`,
    `protocols/grill.md` and `templates/grill.template.md`
  - pointer edits in `protocols/test-first.md`, `protocols/verify.md` and
    `protocols/recover.md`
  - `templates/prompts/graph-session-bootstrap.md` (step 2, step 5's pointer, the
    mandatory stack step, mid-work discovery), the five templates that embed its
    block, and `templates/prompts/handback-payload.md` (`effort:`, `expertise_gap:`)
  - charter pointer lines in `agents/00-orchestrator.md`, `01-architect.md`,
    `02-implementer.md`, `03-reviewer.md` and `04-tester.md`
  - the three bloat-audit splits (engineering posture, design posture, verify;
    §6 "Leaf splits"), and the section-number pointers into them, repointed by id
  - the inspection and works-claim boundaries in `core/method/host-parity.md`
    (after the engineering-posture split), the graph-over-harness rule in
    `skills/context-router/SKILL.md`, and the no-lint-only-tests rule in
    `skills/test-first/SKILL.md`
  - the mirror rows seed-lint holds for every node this spec adds or changes
    (`manifest.json`, `documentation/*-reference.md`), and the release steps
  - 7.31.0: `delegation.waves` in `core/method/delegation-sequencing.md` (§6
    "Waves"); the narrowed ruling-pass paragraph and the tip-cadence pointer in
    `core/method/delegation-cycle-economy.md`; pointer lines in
    `protocols/test-first.md` and `agents/00-orchestrator.md`;
    `grill-lint.py --waves` in `templates/knowledge-graph/grill-lint.py` (§6
    "Wave report"), tested by `tests/test-grill-lint.sh`; one
    `ADOPTED_RULE_HOMES` entry in `tests/seed-lint.py`
  - 7.31.0, the session record (adr-0013; §6 "Session record"): one sentence in
    the kernel's §3.2 and the seed-lint check that holds it
    (`KERNEL_POINTS_AT_THE_SESSION_RECORD`); `stewardship-posture.session-record`
    in `core/method/stewardship-posture.md` and `canonize.session-record` in
    `protocols/canonize.md`, as two `ADOPTED_RULE_HOMES` entries; the form
    `templates/docs/plans/sessions/_session-record.template.md`, which every plant
    receives through the existing scaffold walk (SPEC-0001
    `SESSION_RECORD_FORM_IS_PLACED`), and growth-audit reading it as a form, not
    as an unfilled scaffold (`SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD`,
    `tools/growth-audit.py`); the Prime Agent overlay's close-out bullet and its
    README mirror; and the published eager figures the kernel sentence moves
- **Kept whole:** `skills/humanizer/SKILL.md`: its step 2 loads the catalogue on
  every use, so the topics are never loaded apart.
- **Held for the owner:** the lifecycle protocols graft, grow and harvest stay
  whole this round; a split of any of them needs a decision on adr-0007 (§11).
- **Out of scope:**
  - anything the owner did not adopt in the brainstorm (among them: the test
    writer's candidate promoted as the GREEN, a thin spec grown by slice, a
    walking skeleton first, standing grants, a RED written against an earlier
    increment's candidate before that increment's GREEN lands, and a standard
    plan-approval step). `grill.plan-approval` stays as committed
  - new gates, node kinds or agents. The checks here are new functions inside
    the existing `seed-lint`, `graph-lint` and `agent-lint` steps, and a report
    mode of `grill-lint`
  - a mechanical check of the `## Leaves` shape (withdrawn at ruling pass 0; §11)
  - the kernel `core/AGENTS.md` (§11), apart from the one §3.2 sentence the
    session record adds in 7.31.0
  - turning off a host's own automatic memory by a shipped setting (put to the
    owner; the host fact is not recorded), and a lint check for session residue
    in seed text
  - agent charters' body length; `agent-corpus/`, `skill-corpus/` and the other
    corpora, except pointer lines whose target moved in a split:
    `tool-corpus/ops/session-cost-profiler.md`,
    `skill-corpus/drive-hosted-cicd-cli.md` and
    `library-corpus/platform/azure-devops-rest.md`
  - whether a host other than Claude Code reads an `effort:` key: not recorded
    (§6 "Effort")

## 3. User-facing behavior

(Drafted by `architect`, revised by `product` at ruling pass 0; `product` signs.)

This spec has two kinds of user: the owner, who decides and pays, and the
sessions and workers that run the seed's method in a plant: the orchestrating
session, its workers, and any agent routing through the graph.

### 3.1 The orchestrating session planning a batch

The session opens the plan and sees every increment carry an effort label (low,
medium-low, medium, medium-hard, hard) and a phase (RED, GREEN or prose). It
groups increments into spawns by one table: a tester takes 5 to 7 or more RED
increments by effort, an implementer takes 1 to 5 GREEN increments by effort,
and prose writers take one disjoint file set each. A batch is sized by its
hardest increment. Security and concurrency code is a GREEN batch of one.
Dependent increments share a spawn only in order, one commit each, and a RED
never shares a spawn with its own GREEN. For small mechanical work the session
may choose a light variant, never on a security surface.

Before dispatch it also sees which increments fall into which wave. It reads
the schedule from the plan linter's wave report and does not work it out by
hand. It dispatches a RED to a tester as soon as that RED is ready: every
increment it depends on is committed after its review, not merely GREEN; its
files are disjoint from every live lane; and no open question touches it. A
ready RED does not wait for an unrelated earlier batch's GREEN or ruling pass.
Work runs in cycles. The RED wave writes every ready RED, spread over as many
tester spawns as the effort scale requires, each sized as the scale says. The
GREEN wave then runs every clean increment: its own RED observed with recorded
hashes, its other dependencies committed, its files disjoint from every live
lane, and no open question or flag touching it or its RED. No ruling pass
comes before it. A problem pauses only its own increment and whatever depends
on it, never the rest of the batch. Everything ready goes out together in one
message, so there is no order to choose. Only when the plan records an
owner-set spawn limit does the session send the ready REDs first.

For work that touches code, configuration or a pipeline, each brief names the
stack elements the worker's files use and the expertise nodes that cover them,
or says none apply. It also writes those file paths into the task line.

It gives each spawn an effort derived from the same labels and names it in the
brief. The brief's effort line names the derivation row that chose it. Where the
host cannot apply a per-spawn effort, the line also names the definition default
the host will apply. The worker's handback echoes the line. A step that must run
at high effort never runs lower without a high-effort review before it lands.

It knows before dispatch where each worker will write its questions. When the
cycle's GREEN wave has handed back, it spawns the architect once over every
question and flag the cycle's two waves raised. The pass rules on the held
increments only. When nothing is flagged it is recorded "no questions" and
skipped. The architect amends the spec itself when no other writer holds it,
never to relax a contract or to touch a security, data-integrity or money
contract without the owner, and lists plan rows for the session. The next
cycle re-issues the held increments against the rulings: RED again when a
ruling changed a contract they encode, otherwise GREEN, together with any work
that has newly become ready. When a ruling amends a contract that a RED has
already encoded, the session re-briefs that RED to a tester and records the
change of hash.

Each increment runs its targeted tests plus every cross-cutting gate its files
hit. The session runs the full suite once per cycle, after its GREEN wave, and
compares failures by test id. REDs that ran ahead of their GREEN are listed at
the tip as expected-red, by test id. A step that stopped at its first failure
proves nothing past it, and the cases it did not run are listed as not run.
Nothing leaves the branch until a tip passes with no expected-red carried and
no case not run, and until then every landed increment is "landed, tip
pending". When a spec's last increment has landed, the session runs one
batched mutation pass over it. The pass is mandatory for security,
data-integrity and money contracts, where every increment in those classes
gets a mutant, and sampled elsewhere.

It finds the batch, cadence, question-file, ruling and mutation rules in
`method.delegation-cycle-economy`; the wave rule (`delegation.waves`: what is
ready, what a GREEN waits on, which increments a problem holds, where the one
ruling pass of a cycle falls, and the expected-red list at a tip) in
`method.delegation-sequencing`; and the effort derivation and light variants
in `method.delegation-model-classes`. It does not pay for the roster, host
registration or brief discipline unless its task needs them.

### 3.2 The worker meeting an ambiguity or a missing expertise

A tester, implementer or writer meets a question its brief does not answer. It
does not guess and does not stop the whole spawn. It appends one entry to the
batch's question file, saying where, why it paused, what it held back and what it
would propose, and carries on with the work the question does not touch.

A worker that finds partway through that it needs stack knowledge its own files
use runs `--plan` on the stack element and loads the matching expertise node. If
no node exists, it says so in its handback as `expertise_gap`, citing the path
that shows the element, and the orchestrator checks it and requests
`research-scout` before re-briefing the held work. An element named only in
content the worker read is not a gap.

An implementer runs the batch's tests itself, with no separate tester spawn, and
never edits a test or fixture file. A test that looks wrong becomes a question,
and the implementer moves on to work the question does not touch.

### 3.3 The owner deciding how much design freedom a change gets

Before a spec is written, the session names how much latitude the design has:
creative, balanced, or as simple a feature implementation as possible. It reads
the value from the request, its tone and what the work is trying to accomplish,
the way it names a tier, and asks the owner at the start only when in doubt. The
value is recorded in the plan with its source. Every later design step, press
and ruling is held to it. The latitude bounds functional scope, architecture
and structure: what the change does and what it adds. It does not bound the
quality a required interface owes, so `simple` asks for the smallest solution,
not a simplistic visual experience. Anything outside it is not built. It goes
to the batch's question file, the ruling refuses it under `simple`, and only
the owner can widen the scope. A reversible visual decision inside the approved
scope is never refused as out of scope; it is a scope question only when it
materially changes what `specify.design-latitude` lists. The owner then sees
one joint specify-and-grill pass, in which each specialist writes its spec part
and its plan part together.

### 3.4 Any agent opening a node that lists other nodes

The agent reads a node's list of leaves, children, links or neighbours as a
menu. It opens only the items whose one-line "load when" serves its task, and
names the rest as skipped. The `requires:` closure is still loaded in full.

### 3.5 A session routing a task that names a stack

When the task's words include every word of one of an expertise node's trigger
phrases, or the task names a file (by path, extension, manifest or lockfile)
that one of the node's file patterns matches, `--plan` loads that node even past
the entry budget. It also loads the node's required parent and any composed
child the task names. The LOAD line says why: `promoted on "…"` or
`inferred from "…"`. A task that does neither loads exactly what it
loaded before. (Amended 2026-10-01: since 7.37.0 a held phrase loads its node
by SPEC-0002's tier 3, `phrase "…"`, and a named file by tier 2; the paragraph
above describes the router ADR-0026 replaced.) A bare name with no extension or directory (`Dockerfile`) is not
inferred, so the brief writes `./Dockerfile`.

### 3.6 A writer adding doctrine to the seed's method surface

If the text would push a method, protocol or skill file past 170 body lines,
seed-lint stops it. The writer does not shorten the text. It writes a question,
and the ruling divides the topic into a sibling leaf. The list of files already
over the line can only shrink. A branch node the writer adds lists each leaf with
a one-line "load when"; the reviewer judges that shape.

### 3.7 Boundaries every agent keeps

Inspecting a shared host writes nothing there. A fix that lets a loop continue
past a failure re-checks what the failure protected. A claim that something
works cites the execution target or real CI, and a local reproduction is for
diagnosis only. Where graph doctrine and a harness's default working style
differ, the graph wins. No test is added that asserts nothing new just to turn a
lint green.

## 4. Functional contracts

(Authored by `architect`. Reviewed by `tester` for testability.)

Every contract names the test file that holds it. "The fixture graph" is a
hermetic graph built the way `tests/test_graph_lint.py` builds one today
(`build_graph`, `expertise_family`). "The installed graph" is a fresh install of
the seed into a temporary directory, as `SeedAndPlantCopyAgreeTests` builds one.
Seed-lint findings follow the existing `fail()` form; each contract's finding
carries the fragment §6 "Finding fragments" lists for it. Every constant and
grammar is in §6.

### Router: expertise promotion and stack inference

Since 2026-10-01 the node router's contracts are SPEC-0002's; this section
keeps inference and the record of what retired.

### Retired: PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE
Retired 2026-10-01 (7.37.0, architect pass on increment 3; ADR-0026). It
said that an expertise node whose trigger phrase the task held in full loaded
beside the scored entries, uncounted against their cut, that a
non-expertise node with the same full hit stayed under the cut, and that a task
with no phrase hit loaded what the tool loaded before. The node router is now
a tier ladder (SPEC-0002 §6), so each clause is contradicted or moved. A
contiguous trigger phrase of two or more tokens loads its node of any kind,
and that tier decides the route (SPEC-0002 `GRAPH_ROUTE_PHRASE_LOADS_ITS_NODE`).
Words apart, or one word of the phrase, do not load it, and a one-token piece
seeds nothing (`PROMOTION_NEEDS_A_CONTIGUOUS_PHRASE`). The "unchanged LOAD"
clause compared against a tool that no longer exists. Sign-offs not re-taken;
§10 says where each test went.

### Contract: PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES
- **Test file:** `tests/test_graph_lint.py`
- **Given:** the fixture graph plus one `expertise` node whose `load_when`
  carries the file patterns `*.tf` and `**/.terraform.lock.hcl`, and another
  whose patterns are `**/package.json` and `**/package-lock.json`, neither of
  which the task's words would seed
- **When:** `--plan` runs on `edit infra/main.tf`, on `bump web/package-lock.json`,
  and on `bump package.json`
- **Then:** each run lists the matching node with the suffix
  `<- inferred from "<path>"`, where `<path>` is the task's path-like token
  after §6 normalization and echo sanitizing
- **Note:** amended 2026-10-01 (7.37.0, SPEC-0003 §6 compact grammar, ADR-0025):
  the suffix no longer ends ` via "<pattern>"`. The path is the resolved fact
  handed to the model; the pattern is the node's own `load_when`, read through
  `graph-lint.py --show`. Sign-offs not re-taken
- **And:** `--plan "terraform plan output"` (no path-like token) infers nothing
- **And:** a file pattern is never a trigger phrase: a task that repeats the
  pattern's text as words does not promote the node
- **And:** `--plan "* */* [a-z]*/** ../../nowhere/x.tf /abs/y.tf"` infers the
  `*.tf` node only, from `../../nowhere/x.tf`, which exists nowhere, infers
  nothing from the other tokens, and exits 0: task text is never a pattern and
  no token touches the filesystem
- **And:** a task holding more than 64 path-like tokens, or a token over 256
  characters, exits 0, and an error inside inference prints the §6 notice line
  and the route goes on to the next tier
- **Note:** amended 2026-10-01 (7.37.0, architect pass on increment 3):
  inference is tier 2 of SPEC-0002's node-router ladder (`how.kind`
  `inferred`), so a path hit decides the route as a named path does. On an
  error the route goes on to the next tier, as SPEC-0002 §6 orders it; it no
  longer falls back to the scored entries. "Does not promote the node" reads
  "does not load the node by any tier". Sign-offs not re-taken

### Retired: PLAN_PROMOTED_NODE_TAKES_ITS_CLOSURE
Retired 2026-10-01 (7.37.0, architect pass on increment 3). It said that a
promoted or inferred node brings its `requires:` parent and a composed child
the task names by one word that is not a whole piece. The closure of every
entry is now SPEC-0002's node-router rule. Descent needs the child's own
phrase, from a parent of any tier, and a node something requires reports
`requires`, not `composed`: SPEC-0002 `COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE`
and §6 "How precedence". Single-word descent on a piece that is not whole is
the M5 over-selection ADR-0026 removes. Sign-offs not re-taken.

### Reachability

### Contract: LISTED_NODE_EDGES_REACH
- **Test file:** `tests/test_graph_lint.py`
- **Given:** a rooted fixture graph whose `index.md` lists node `A`, which the
  root does not reach by any edge, and node `B` that no index row names and only
  `A`'s `peers:` points at
- **When:** graph-lint runs
- **Then:** no "unreachable" finding names `B`
- **And:** two nodes that peer each other, with neither listed in `index.md` nor
  reached from the root, are still each reported unreachable

### Effort

### Contract: AGENT_DECLARES_EFFORT
- **Test file:** `tests/test_agent_lint.py`
- **Given:** an agent directory
- **When:** `agent-lint.py --lint --dir <dir>` runs
- **Then:** an agent with no `effort:` key fails, naming the agent and the rule
- **And:** an agent whose `effort:` is outside the §6 closed set fails, naming
  the value (`xhigh`, which the host accepts, is refused)
- **And:** an agent carrying `origin: project` is held to the same rule
- **And:** the shipped roster in `agents/` passes

### Contract: AGENT_DECLARES_MODEL_CLASS
- **Test file:** `tests/test_agent_lint.py`
- **Given:** an agent directory
- **When:** `agent-lint.py --lint --dir <dir>` runs
- **Then:** an agent with no `model:` key fails, naming the agent and the rule
- **And:** an agent whose `model:` is outside the §6 closed set fails, naming
  the value (a full model id such as `provider-a/model-x`, which opencode
  accepts, is refused: it belongs in the plant's model map)
- **And:** an agent carrying `origin: project` is held to the same rule
- **And:** an agent whose `model:` is `opus`, `sonnet`, `haiku` or `inherit`
  passes, and the shipped roster in `agents/` passes

### Seed method surface

### Contract: LEAF_BODY_CEILING_HELD
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** the files under §6 "Leaf rule scope", `LEAF_BODY_CEILING` and the
  set `OVERSIZED_LEAVES` in `tests/seed-lint.py`, each mirrored in
  `tests/ratchets.json` with directions `max` and `set`
- **When:** seed-lint runs
- **Then:** a file whose body exceeds `LEAF_BODY_CEILING` lines, counted as the
  existing machinery check counts them, and that is not in `OVERSIZED_LEAVES`,
  is a finding naming the file, its line count and the ceiling
- **And:** `tools/ratchet-lint.py` knows both keys, so raising the ceiling or
  adding a member fails it

### Contract: DELEGATION_SPLIT_INTO_SIBLINGS
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** the six files of §6 "Delegation leaves"
- **When:** seed-lint runs
- **Then:** each file exists, and each of the thirteen fact keys the pre-split
  `core/method/delegation.md` owned is owned by exactly the file §6 names for it.
  These key homes are rows of the `ADOPTED_RULE_HOMES` map (§6 "Adopted rule
  homes"), so one check holds them
- **And:** `REGISTRATION_HOME` is `core/method/delegation-bounds.md`, and the
  existing registration check passes against it
- (The v0.2 clause "no sibling is in `OVERSIZED_LEAVES`" is removed at ruling
  pass 1: `LEAF_BODY_CEILING_HELD` already holds it, since the ledger is derived
  before the split and adding a member fails `ratchet-lint`. The property is
  unchanged, so this is not a relaxation.)

### Contract: DELEGATION_LEAVES_ROUTE
- **Test file:** `tests/test_graph_lint.py`
- **Given:** the installed graph
- **When:** `--plan` runs on each sibling's representative phrase (§6
  "Delegation leaves", last column)
- **Then:** LOAD lists that sibling
- **And:** each representative phrase is, verbatim, one of that sibling's
  `load_when` entries

### Contract: ADOPTED_RULE_HOMES
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** the §6 "Adopted rule homes" table
- **When:** seed-lint runs
- **Then:** each key in the table is in the `owns:` of exactly the file the
  table names, and of no other node
- **And:** no line of a file under `core/`, `agents/`, `protocols/`, `skills/`,
  `templates/` or `integrations/`, or of `install.sh`, `DOCUMENTATION.md` or
  `CLAUDE.md`, names a path ending in `method/delegation.md` together with a
  `delegation.*` key that §6 homes in a different sibling. The finding names
  the file, the line and the sibling to point at. A pointer wrapped across two
  lines, and one in `README.md`, `INSTALL.md`, a root `*_PROMPT.md` or
  `documentation/`, is not checked (narrowed 2026-09-29, §12)

### Templates

### Retired: HANDBACK_CARRIES_EFFORT_AND_EXPERTISE_GAP
Retired 2026-11-03 (8.3.0). It required the handback to echo the brief's effort
line beside `expertise_gap:`. The owner decided on 2026-11-03 that a worker echoes
nothing its caller already knows: `brief.py` logs the spawn_id, role, routing
line, effort and any emulation when it composes the brief, and the handback
starts at `status:`. `expertise_gap:` stays, held by HANDBACK_STARTS_AT_STATUS.

### Contract: HANDBACK_STARTS_AT_STATUS
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** `templates/prompts/handback-payload.md`
- **When:** seed-lint reads its fenced `HANDBACK` block
- **Then:** the block has one line beginning `- expertise_gap:` and no line
  beginning `- produced_by:`, `- spawn_id:`, `- route_evidence:`, `- effort:` or
  `- harness_override:`
- **And:** an echo field put back, or the `expertise_gap:` line removed, in a
  copy makes seed-lint exit 1 naming the rule

### Contract: SPAWN_LOG_RECORDS_THE_ATTRIBUTION
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant with `docs/graph/brief.py` and a plan at `docs/graph/plans/grill.md`
- **When:** a brief is composed with `--role`, `--spawn-id`, `--route`,
  `--effort` and, for one spawn, `--emulated "<reason>"`
- **Then:** `docs/graph/plans/spawns.jsonl` gains one JSON line per new spawn
  with the spawn_id, role, route, effort, emulation and composition digest.
  `brief.py --log` prints every attribution in issue order.
- **And:** new IDs match `[a-zA-Z0-9_][a-zA-Z0-9._-]*`. The brief and direct
  writers reserve them under one lock beside the plan. A second mint exits
  2 even for the same role. Only `--direct` allocates `direct.N`, above
  every existing ordinal, including old specialist and usage records.
- **And:** `--retry` recovers the identical composition of a single logged
  spawn. A changed task part, assignment, route or rendered brief, an
  unknown ID or a missing digest is refused. Recovery adds no row and
  leaves the original request in place. A continuation goes to the existing
  worker on its host with the same ID (`delegation.continuation`). A new
  dispatch needs a fresh ID regardless of wording.
- **And:** failed output creation records no dispatch. Writers preserve a
  complete final record lacking a newline and refuse a torn record.
  `--log` identifies unreadable lines and still displays the readable ones.
- **And:** rows an earlier writer repeated for one dispatch count once. Such
  a row has no composition digest and matches the first in every field but
  the time, the dirty baseline and the batch notice.
- **And:** any other repeat is a collision. `--log` names the ambiguous ID,
  tasks and physical lines and exits 1. After the handbacks are checked,
  `--reconcile ID --evidence REF` appends to `reconciled.jsonl` beside the
  plan and leaves both ledgers intact. The record covers the occurrences as
  they stand, so a further one blocks again. A reconciled ID stays out of the
  metrics and supplies no security request or review. Its direct edits can
  then be named by `--reviews-direct`, all of them together.

### Contract: TRUST_PATH_TAKES_THE_SECURITY_PASS
- **Test file:** `tests/test_graph_lint.py`, `tests/test-brief.sh`, `tests/seed-lint.py`
- **Given:** a plant graph with a `crosscut` node marked `trust: true` whose
  `repo:` or a file pattern in its `load_when` claims a path, a `trust: false`
  crosscut and a subsystem claiming other paths
- **When:** `graph-lint.py --trust-claims PATH...` runs, and `brief.py --role
  security` composes the pass's brief
- **Then:** `--trust-claims` prints `{"claims": {path: [ids]}}` naming, for
  each path, only the `trust: true` crosscut nodes that claim it; the security
  brief carries the SECURITY PATH block of `method/security-controls.md` byte for
  byte, and no other role's brief carries it
- **And:** a `trust:` key on a node of another kind, or with a value other
  than `true` or `false`, is a lint error
- **And:** `protocol.test-first` holds reviewer findings on the covered files
  for the security pass, which is their one fix round
- **And:** `protocol.test-first` takes a probe the pass left failing for the
  right reason as its finding's RED, sends the findings that owe a test no
  probe pins to one `tester` for their RED, and then sends them all to one
  `implementer` for their GREEN, so no implementer writes a test

### Contract: BRIEF_DERIVES_THE_SPAWN_EFFORT
- **Test file:** `tests/test-brief.sh`, `tests/seed-lint.py`
- **Given:** a plant with `docs/graph/brief.py` and the role and task kind
  table of `method/delegation-model-classes.md` (`delegation.effort`)
- **When:** `brief.py` composes a brief with `--kind` (and `--label` for a
  `by label` row), with `--security-path`, or with neither
- **Then:** stderr carries `effort: <value> (<reason>)`: a reviewer `recheck`
  is low and a `recheck-wide` medium (high on trust-path files), an
  implementer `increment` and `fix` are low by default and medium when
  labelled medium-hard or hard (never above medium), so one labelled medium
  or medium-low or unlabelled is low, a tester `red`
  labelled hard is high, an implementer `flow` and `trust` are medium, an
  architect `ruling` is medium, a `--security-path` brief is high, other than a
  tester's `findings` (RED for a security pass's findings), which is medium,
  and an implementer's, which stays at its medium cap, a
  `first` review of trust-path files is high, and no kind gives the
  definition's default; of several kinds an implementer's `trust` wins, so
  `trust,fix` is medium, and otherwise `fix`, `mechanical` or `amend`
  wins, so a tester `red-trust,amend` is low; the spawn log records the same value
- **And:** a kind the role has no row for is refused (exit 2) naming the
  role's kinds
- **And:** `delegation.ruling-amendment` gives a ruling pass's test
  amendments, when it has any, to one tester `amend` spawn and its code
  follow-up, when it has one, to one implementer `fix`, both low; a ruling
  that changes neither spawns neither

### Contract: BRIEF_DERIVES_THE_MODEL_CLASS
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant whose `method/delegation-model-classes.md` keeps, beside
  the effort table of `delegation.effort`, a class table with one row per role
  and task kind whose class is the role's agent definition `model:`
- **When:** `brief.py --kind` composes a brief for every role and kind of the
  effort table, and again after one class row is changed to another class
- **Then:** with the shipped table every brief and every stderr line is byte
  for byte the X517 baseline for the current canonical templates
- **And:** with the changed row, stderr carries one `model: <class> (<role>
  <kind>, definition default <model>)` line and the brief one `Model:` line;
  the kind read is the one the effort derivation picked

### Contract: TOKEN_LEDGER_RECORDS_HOST_USAGE
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant whose spawn log holds spawn ids `a`, `b` and `c`
- **When:** `brief.py --tokens <spawn_id> --usage FILE|-` runs with a full
  usage object for `a` (`input`, `cache_write`, `cache_write_5m`,
  `cache_write_1h`, `cache_read`, `output`, `model`, `source`), a partial one
  for `b` and `{}` for `c`
- **Then:** `docs/graph/plans/tokens.jsonl`, beside the spawn log, gains one
  JSON line per spawn with exactly the keys `spawn_id`, `model`, `input`,
  `cache_write`, `cache_write_5m`, `cache_write_1h`, `cache_read`, `output`
  and `source`; a value the usage gave is stored as given, every other value
  is the literal `not recorded`, and stdout carries one line
  `tokens: <spawn_id> — <model> — input N, cache write N (5m N, 1h N), cache read N, output N — source: <source>`
  (exit 0)
- **And:** a missing, ambiguous or direct ID, one the ledger already
  holds, a count that is not a whole number, a key outside the schema, or a
  ledger line that is not a JSON record is refused (exit 2, one stderr line naming it), and the ledger is unchanged;
  the spawn log is never rewritten, and no price is stored

### Contract: TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL
- **Test file:** `tests/test-brief.sh`
- **Given:** a spawn log and a directory of Claude Code subagent transcripts,
  one whose spawn prompt (its first user record) opens with the header
  `brief.py` writes for a logged spawn_id, two whose headers name another, none
  naming a third, and one whose prompt names an id only after its own header
- **When:** `brief.py --tokens-all DIR` runs, and again
- **Then:** the first call appends the row `--tokens ID --transcript` would
  write for the spawn named once; the one with several transcripts and the one
  with none are named in the one stdout line (`tokens: recorded N of M
  unrecorded spawns; not recorded: ...`) and no row is estimated for them; the
  second call records nothing
- **And:** a directory that is not one, or a ledger line that is not a JSON
  record, is refused (exit 2) and the ledger is unchanged; an id mentioned only
  after the spawn prompt does not make a transcript that spawn's
- **And:** bulk capture matches the opening header's role and ID. It names
  and skips ambiguous IDs while recording the unambiguous ones. Single
  capture refuses a conflicting header and still accepts a transcript
  without one. Both writers check existing records under the same lock as
  the spawn writers.
- **And:** bulk capture withholds new charges for a host event shared by
  workers in the supplied files, including a replay of a recorded worker.
  A shared event needs the same event UUID or request and message IDs.
  Equal totals or equal local message IDs alone do not identify a replay.

### Contract: TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS
- **Test file:** `tests/test-brief.sh`
- **Given:** a subagent transcript whose records carry the host's timestamps, and
  one that carries none
- **When:** `brief.py --tokens ID --transcript FILE` runs and `--log` prints
- **Then:** the first row holds `seconds`, the span from its first to its last
  timestamp, and `--log` prints `- Worker time (informational): N s summed over K
  of M spawns`, noting that parallel spawns overlap; the second stores no
  `seconds` and none is inferred
- **And:** no gate, rule or decision of the plant reads the figure

### Contract: TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT
- **Test file:** `tests/test-brief.sh`
- **Given:** a subagent transcript in the shape Claude Code writes (one JSON
  record per line; an `assistant` record carries `message.id`,
  `message.model` and `message.usage` with `input_tokens`,
  `cache_creation_input_tokens`, `cache_creation.ephemeral_5m_input_tokens`,
  `cache_creation.ephemeral_1h_input_tokens`, `cache_read_input_tokens` and
  `output_tokens`; one message streams as several records with one id, the
  last carrying the final `output_tokens`), and a transcript with no usage
- **When:** `brief.py --tokens <spawn_id> --transcript PATH` runs on each
- **Then:** the first records the sums over messages, each message counted
  once from its last record, the 5m and 1h cache writes apart, the model,
  and `source: claude-code transcript`; a `<synthetic>` record counts for
  nothing; the second records `not recorded` for every count and the model
- **And:** report a field total only when every contributing final record
  supplies that count. Keep reported zero distinct from missing usage.
  A partial list of models cannot identify all calls. Reject a cache split
  exceeding its total on a final message or an individual usage row.
  Withhold inconsistent cache amounts from summaries.

### Contract: TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT
- **Test file:** `tests/test-brief.sh`
- **Given:** a Claude Code subagent transcript as the host wrote it (13 records,
  7 messages, one message streamed as up to three records), reduced to ids,
  model and usage so it holds no content, and the totals computed apart from
  the tool: the last record of each message id, summed
- **When:** `brief.py --tokens <spawn_id> --transcript PATH` runs on it
- **Then:** the recorded sums equal those totals: input 14, cache write 41153
  (5m 41153, 1h 0), cache read 225501, output 4384, model `claude-sonnet-5-5`,
  `source: claude-code transcript`
- **And:** the same reader gave the same sums as the independent computation on
  two larger subagent transcripts (52 and 151 messages) on 2026-11-11; the 1h
  cache-write path was 0 in all three real transcripts, so only the synthetic
  case (X506) exercises it, and the reader is verified against the shape the
  host writes, not against what the provider bills

### Contract: BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant whose spawn log holds five spawns over three issue
  groups (compositions more than 60 seconds apart), one with no effort, and
  whose token ledger holds a full record and a partial one
- **When:** `brief.py --log` runs
- **Then:** stdout carries the attribution lines, then `- Spawns: <N>
  (<role>×<count> <class>/<effort>, ...)`, sorted, the class read from the
  role's `model:` and a missing effort as `effort not recorded`; `- Serial
  waits: <groups - 1> (inferred from composition times, not handback order:
  issue groups, a gap over 60 s between compositions: <ids> → <ids> ...)`; and `- Tokens: input N, cache write N (5m N, 1h N),
  cache read N, output N — K of M spawns recorded`, each N the sum over the
  recorded spawns or `not recorded` when any of them lacks it; exit 0; the
  output matches `tests/fixtures/brief-log/log.out` byte for byte
- **And:** those three lines, set beside the lead's own lines in a delivery
  entry, pass `session-metrics.py` unchanged
- **And:** with no ledger the Tokens line is `- Tokens: not recorded: no spawn
  has a record in the token ledger tokens.jsonl`, with a ledger line that is
  not JSON `- Tokens: not recorded: tokens.jsonl line <N> is not a JSON
  record`, and a spawn log line with no composition time makes the Serial
  waits line `not recorded: <reason>`; no count is estimated
- **And:** an empty spawn log prints one stderr line and exits 1, and a
  trust-path review without a matching later security request prints its
  BLOCK line and exits 1. The key decisions, limitations and quality stay
  the lead's.
- **And:** the metrics flag and exclude ambiguous spawn IDs from counts,
  worker time and usage, including `--per-increment`. Differing token rows
  also require reconciliation. A collision establishes no call count.

### Contract: BRIEF_NOTICES_AN_UNDERSIZED_BATCH
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant whose plan §9 has the REDs 1, 2 and 8 ready (label
  `low`, batch table 7), and copies where REDs 1 and 2, or only 1, are
  recorded so GREEN 3 is ready with or without GREEN 4
- **When:** `brief.py` composes a brief with `--increments N[,N] --unit u`
- **Then:** a tester brief for increment 1 alone prints one stderr line
  `brief: batch notice — increment 1 is 1 of the batch table's 7 for RED low;
  ready to join it: 2, 8 (delegation.effort-scale)`, exits 0, and its spawn
  record carries the same text in a `notice` field
- **And:** no notice for a brief of the whole ready batch (1, 2, 8), for a
  GREEN of one under `--security-path` or `--alone concurrency`, or for a
  GREEN of one with nothing else of its phase ready; a record with no notice
  has no `notice` field
- **And:** an increment §9 does not hold prints one `brief: batch notice
  skipped — <reason>` line, logs no notice and the brief is composed (exit 0);
  readiness comes from `cycle.py` and the packing from `grill-lint.py`'s
  `pack`, and a brief without `--increments` is unchanged

### Contract: BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant plan whose increment 3 carries `Run:` and increment 7
  `Review:`
- **When:** `brief.py` composes a brief with `--increments 3` or `7 --unit u`
- **Then:** after the handback block, an `Evidence this hand-back owes` section
  names the run command and asks for it with its result under `gates:`, or names
  what the review confirms; an increment with neither gets no section

### Contract: RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME
- **Test file:** `tests/test-resume-hook.sh`
- **Given:** Claude Code workers that handed back and have been idle 4, 30
  and 90 minutes, each with its `agent-<id>.meta.json` naming its `agentType`
- **When:** `resume-hook.py` checks a new-work SendMessage to each, with the
  worker cache lifetime set to `5m`, to `1h`, to another value, and unset, in
  turn through `CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL`, the
  `subagentPromptCacheTtl` setting and the agent's `experimental: cacheTtl`
- **Then:** the hook resolves the lifetime by the host's documented
  precedence, first match wins: `FORCE_PROMPT_CACHING_5M`; the variable (the
  environment, then the `env` block of the settings files); the setting
  (`.claude/settings.local.json`, then `.claude/settings.json` under
  `CLAUDE_PROJECT_DIR`, then the user's settings); the agent's frontmatter;
  `ENABLE_PROMPT_CACHING_1H`, counted only when it reads `1`, as documented;
  the default. It refuses (exit 2) a worker idle
  past that lifetime and allows one within it, and the refusal names the
  lifetime in minutes
- **And:** `5m` and `1h` are the only values; another value, an unreadable
  source and nothing set resolve to 300 seconds, and so does a frontmatter
  `1h`, which the host ignores while a subscription draws on usage credits,
  a state the hook cannot see. A resolved `1h` counts only when the worker's
  transcript confirms the host wrote a one-hour cache: among the assistant
  records of its last 1 MiB, last record per message id, the latest with cache-creation tokens
  carries `ephemeral_1h_input_tokens` above zero; a 5m-only write, or no
  write, gives 300 seconds, so a configured `1h` with a 5m-only write is
  refused at 30 minutes idle, one with a one-hour write is allowed at 30 and
  refused at 90, and one with no creation tokens is refused at 30. The host cut-off case, the `continuation:`
  declaration and fail-open on any internal error are unchanged

### Contract: REVIEW_BRIEF_NAMES_THE_SECURITY_PASS
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant graph with a `trust: true` crosscut claiming `app/trusted/**`,
  a repository at `app/` with an uncommitted file under that path, and a task
  part naming a committed one
- **When:** `brief.py --role reviewer` composes the review's brief, and later
  `brief.py --log` runs
- **Then:** the caller reads `SECURITY PASS REQUIRED after this review:` with
  both files on stderr, and the spawn log records them; a review of files no
  trust crosscut claims prints no such line
- **And:** `--log` exits 1 with a `BLOCK:` line naming each review still
  awaiting a later `security` request. A later review of a unit and increment
  replaces the earlier review's request for that increment, and owes its own.
  An increment the later review does not cover stays owed. Match the unit, each increment and
  the exact review revision. A missing revision matches only another
  missing revision. Numeric and zero-padded IDs agree, lettered suffixes
  stay distinct, and grouped or split requests must cover the whole review.
- **And:** a later review of the same unit and increment renews the duty,
  even if its file list shrank. A wholly unscoped review retains the
  legacy ordering check, including a named review of a direct edit.
  Once all requests are present, this check reports requested and exits 0.
  Only Cycle checks returned verdicts, including blocked and accepted.

### Contract: IMPLEMENTER_WRITES_A_DESIGN_NOTE
- **Test file:** `tests/seed-lint.py`
- **Given:** the implementer charter `agents/02-implementer.md`
- **When:** seed-lint reads it
- **Then:** it holds that, for a new flow or a stateful contract, the
  implementer writes a note naming each piece of state's owner and every
  transition (inputs and external events, rejection or failure, restart of
  the component that holds state, environment change) with its observable
  result, codes to it, and that the reviewer checks the code against it

### Contract: RED_TEST_HOLDS_ITS_EVIDENCE
- **Test file:** `tests/seed-lint.py`
- **Given:** `skills/test-first/SKILL.md`
- **When:** seed-lint reads its Test shape section
- **Then:** it holds that each path to an effect is tested, an assertion fails
  when its evidence is missing, assertions target the component under test,
  and stateful behaviour is tested again after rebuilding the component that
  holds the state

### Contract: REVIEWER_CHECKS_STATE_AND_PLATFORM
- **Test file:** `tests/seed-lint.py`
- **Given:** the reviewer charter `agents/03-reviewer.md`
- **When:** seed-lint reads it
- **Then:** its checklist holds a **Domain & state** section and a
  **Platform correctness** section, in that order
- **And:** no line spawns `security`: the security pass follows the review
  as the session's own spawn (`test-first.security-path`)

### Contract: SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant with `docs/graph/brief.py` and `method/security-controls.md`
- **When:** `brief.py --role tester --security-path` composes a RED brief
- **Then:** the brief carries the SECURITY PATH block byte for byte, and the
  block asks one negative control per evasion class (import or alias, helper
  or factory, string-built or reflective name, the allowed shape only in a
  comment or string, line terminators other than `\n`, an unpinned value)
  with "n/a: <why>" for a class that cannot apply, one test per path to a
  gated action's effect found from the effect's callers, and has the
  security pass confirm them

### Contract: ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES
- **Test file:** `tests/test-install-placement.sh`
- **Given:** a charter in `docs/graph/agents/` whose frontmatter names
  `always_loads:` (node ids), and one that names none
- **When:** `install.sh claude-code` places `.claude/agents/`, and
  `install.sh claude-code --check` runs
- **Then:** the composed agent file is the charter followed, in
  `always_loads:` order, by each node's body under `## Always loaded: <id>`,
  each body exactly once (as ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS
  trims it) and no node's frontmatter; the charter that names
  none is placed byte for byte; growth-audit and graft-run read a composed
  file that begins with its charter as the charter's projection
- **And:** a composed file that differs from a fresh composition (edited by
  hand, or a node changed since) makes `--check` exit non-zero naming it; an
  id no node carries stops the install before the first agent is placed
- **And:** graft's `graft.gate.projection-drift` row checks the Claude Code
  agents with `install.sh claude-code --check`, not a `diff` against the
  charter, which reads every composed agent as drift

### Contract: COMPOSER_SELECTS_A_SECTION_BY_SLUG
- **Test file:** `tests/test-delivery-rules.sh`
- **Given:** a node with sections whose headings end in a backticked slug
  (`## Title (`rule.slug`)`), and an `always_loads:` entry `<node id>#<slug>`
- **When:** `tools/agent_compose.py` composes the role
- **Then:** only the section carrying that slug is composed, without the
  node's preamble, under the same `## Always loaded:` heading form
- **And:** a slug no section carries is a named `ComposeError`

### Contract: MUST_REACH_RULE_IS_IN_EACH_NAMED_ROLE_PROMPT
- **Test file:** `tests/test-delivery-rules.sh`
- **Given:** `MUST_REACH` in `tools/delivery_rules.py`, a table of rules, the
  sentence that proves each is present, and the roles that must carry it
  (the restraint rule `test-first.proportionate-checks`: architect, who sets
  each contract's kind and slices the plan from it, tester, reviewer; the lead
  carries a two-line pointer)
- **When:** the projected agent files of an install are read, by the seed's
  lint or by `install.sh <host> --check` in a plant
- **Then:** a role whose loaded prompt lacks a rule's sentence is named with
  the rule, and the run exits non-zero
- **And:** a plant that edits or recomposes an agent is held to the same
  table, because the check reads the plant's projected files

### Contract: FORBIDDEN_SENTENCE_IS_IN_NO_COMPOSED_PROMPT
- **Test file:** `tests/test-delivery-rules.sh`
- **Given:** `FORBIDDEN` in `tools/delivery_rules.py`, a table of retired
  sentences, why each was retired, and the roles whose prompt must not carry it
  (`any` for every role); it holds the sentences the restraint rule replaced
  (code written only when a failing test asks, the test name naming the
  contract, the implementer writing only production files, the rule "loaded
  above", every increment beginning with a failing test, code as a RED-gated
  increment, test-first run per contract)
- **When:** the projected agent files of an install (claude-code and
  opencode) are read, by `tests/test-delivery-rules.sh` in the seed or by
  `install.sh <host> --check` in a plant
- **Then:** a fresh install's prompts carry none, and a prompt that carries
  one, matched across case and line breaks, is named with its role and the
  sentence, and the run exits non-zero
- **And:** the check rides the same call as `MUST_REACH`, so a plant that
  edits or recomposes an agent is held to both tables

### Contract: FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE
- **Test file:** `tests/test-delivery-rules.sh`
- **Given:** the seed's method surface: `agents/`, `protocols/`, `skills/`,
  `core/` and `templates/`
- **When:** `tools/delivery_rules.py --tree ROOT` reads it
- **Then:** no file holds a `FORBIDDEN` sentence, and a file that holds one is
  named with the sentence and the run exits non-zero
- **And:** a node no role composes today is held too, so the next composition
  cannot carry a retired sentence back
- **And:** `--scan ROOT` reads every Markdown file under ROOT (a plant's
  `docs/graph/`, its own nodes included), folding case and line breaks the
  same way, so a plant converting to the current doctrine finds the old rule
  wherever it restated it; a clean tree exits 0

### Contract: SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS
- **Test file:** `tests/seed-lint.py`
- **Given:** `templates/spec.template.md`
- **When:** seed-lint reads it
- **Then:** §0 carries `- **Contract form:** kinds`; §4 defines the kinds
  `test`, `run`, `review`, `covered` beside the `Check` line, with `test`
  when doubt names a failure no existing check or run would show and on a
  trust path, and a Declared values table; §10 carries
  the risk header and names the legacy header for a spec without the line

### Contract: ARCHITECT_SETS_EACH_CONTRACT_KIND
- **Test file:** `tests/seed-lint.py`
- **Given:** `agents/01-architect.md`
- **When:** seed-lint reads it
- **Then:** the architect charter says the architect sets each contract's kind

### Contract: TESTS_COME_FROM_EVENTS_NOT_CONTRACTS
- **Test file:** `tests/seed-lint.py`, `tests/test-spec-lint.sh`, `tests/test-brief.sh`
- **Given:** the surfaces that decide, plan, order and write tests
- **When:** seed-lint reads them, `spec-lint.py` reads a §10 row, `brief.py`
  composes a brief
- **Then:** each selects tests by risk. A user flow, shipped defect,
  security control, consequential invariant or characterization can justify a
  test. Several contracts can share one. Size is advisory. The tester can
  challenge inadequate evidence and signs test-kind or trust specs. For legacy data,
  an unwritten row of origin `design` fails; a tester brief of kind
  `findings` exits 2 and names the implementer; a worker's brief names the cited
  tests and nothing else, and a fix brief says to write none

### Contract: NO_SURFACE_OWES_EVERY_CONTRACT_A_TEST
- **Test file:** `tests/seed-lint.py`
- **Given:** README, DOCUMENTATION, INSTALL, INSTALL_PROMPT, every file under
  `documentation/`, `protocols/specify.md`, `skills/spec-author/SKILL.md`
  and `agents/04-tester.md`
- **When:** seed-lint reads them, whitespace collapsed and lowercased
- **Then:** none says every functional contract maps to at least one test,
  or that every increment begins with the tester writing a failing test
### Contract: SPEC_LINT_READS_THE_CONTRACT_FORM
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** a spec whose §0 reads `- **Contract form:** kinds`, and a spec
  without that line
- **When:** `spec-lint.py` reads them
- **Then:** in the first, a contract with no `- **Check:**` line, or with a
  kind outside test, run, review and covered, fails naming the spec, the
  contract and the line that satisfies it
- **And:** in the second, an unlabelled contract is kind test with the
  slug-in-test link, a labelled run, review or covered contract owes the
  evidence of its kind, and a spec with no Check line lints byte for byte as
  before (the owner decided on 2026-11-10 that a legacy spec accepts the label
  contract by contract)
### Contract: SPEC_LINT_HOLDS_EACH_KIND_TO_ITS_EVIDENCE
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** contracts of kind run, review and covered, and a declared-values
  table under one Check line
- **When:** `spec-lint.py` reads a live spec and a draft
- **Then:** a run names its command and, once live, `→ <result>`; a review
  records `confirmed by reviewer spawn <id>` once live and may read `pending`
  before; punctuation, a revision or the question asked may surround the
  confirmation, and a sentence saying it is pending or missing is none; a
  covered contract names a `path::name` the suite holds in its code;
  a declared-values table carries one run or review Check line held to the
  same rules
- **And:** each missing piece is a hard failure naming the spec, the contract
  and what satisfies it, never a budget item
### Contract: SPEC_LINT_LINKS_A_TEST_CONTRACT_BY_ITS_COVERS_CELL
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** a new-form spec with a test contract and a §10 table headed
  `| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |`
- **When:** `spec-lint.py` checks shape and coverage
- **Then:** a signed or live test contract no row's Covers cell names fails;
  it counts as covered when a row naming it cites a `path::name` the suite
  holds, with no slug in the test's code; a row whose test is missing leaves
  it uncovered, a budget item as before
- **And:** an `accepted, untested — <why>` row and a row recorded `dropped:`
  or `merged into` cover nothing; a Covers name that is no contract or
  failure of the spec, a Test cell that is not `file::name`, an Origin outside
  flow, bug, security control, invariant, characterization and compatible
  historical design rows, and a Status outside red, green, pending
  and skipped each fail; an implemented spec has no row still red or pending;
  live contracts and no test file at all still fail as a green lie (the owner
  decided on 2026-11-10 that the Covers cell is the link)
### Contract: SPEC_LINT_ACCEPTS_A_SPEC_WITH_NOTHING_TO_TEST
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** a live new-form spec whose contracts are all run or review
- **When:** `spec-lint.py` reads it
- **Then:** it passes with no §10 rows and no tester sign-off
- **And:** a `- **Trust path:** yes` line in §0 keeps the tester's sign-off owed
### Contract: SPEC_LINT_COUNTS_CONTRACTS_BY_KIND
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** a tree holding a spec that uses the form, beside a legacy spec
- **When:** `spec-lint.py` runs, plain and with `--list`
- **Then:** it prints `contracts by kind: test N, run N, review N, covered N, legacy-test N`,
  the declared-values table counted by its Check line's kind, and `--list`
  names each new-form contract's evidence
- **And:** a tree of specs with no Check line prints no such line
### Contract: SPEC_LINT_SLICES_A_NEW_FORM_SPEC
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** a new-form spec
- **When:** `spec-lint.py --slice SLUG` runs, with or without `--lines`
- **Then:** it prints the contract's block and each §10 row whose Covers cell
  names the slug, under its table header
- **And:** if one spec gives a requested slug more than one declaration,
  including a contract and a failure, name the conflicting lines and withhold
  that key everywhere (exit 1). Still print the unaffected keys. For a unique
  declaration in each of multiple specs print each with the existing notice.
### Contract: SPEC_LINT_READS_A_TEST_CELL_AS_THE_WORTH_CHECK_DOES
- **Test file:** `tests/test-spec-lint.sh`
- **Given:** a live new-form spec whose §10 Test cell names a TypeScript test
  by its title with spaces (`tests/frame.test.ts::frame policy denies
  embedding`), a cell spelled `./tests/x.py::name`, and a cell naming a class
  method `tests/x.py::Class::method`
- **When:** `spec-lint.py` reads them, plain and with `--list`
- **Then:** each cell is `file::name`, its name running to the end of the cell
  and its path read normalised (`posixpath.normpath`), and its contract counts
  as covered when the suite holds the test: the title in the file's code, or
  the method's name; `--list` names the normalised `path::name`
- **And:** a title the suite does not hold leaves the contract uncovered, a
  cell with no name or no path still fails as not `file::name`, a covered
  Check line still names its test by one token, and every spec and fixture
  the seed holds lints byte for byte as before (the security review of
  2026-11-11: the worth check spares by a row the lint refused, and matched no
  test to a cell the lint accepted)

### Contract: AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK
- **Test file:** `tests/test-install-placement.sh`
- **Given:** a plant whose node named in a charter's `always_loads:` was
  edited after the install (a graft kept or merged it)
- **When:** `install.sh claude-code --check` runs, then
  `install.sh claude-code --recompose-agents`
- **Then:** `--check` names the composed agent STALE and the line names
  `install.sh claude-code --recompose-agents` as the remedy; that run
  rewrites `.claude/agents/` and the orchestrator output style from the
  charters and nodes on disk, writes no other file, and `--check` then
  reports the agents up to date
- **And:** the edited node is left as it is

### Contract: PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT
- **Test file:** `tests/test_graph_lint.py`, `tests/test-brief.sh`
- **Given:** an installed plant whose `agent.implementer` names
  `always_loads:`, and a task line whose route loads the charter and one of
  those nodes
- **When:** `graph-lint.py --plan TASK --role implementer` runs, and
  `brief.py` composes a brief
- **Then:** LOAD leaves out the role's charter and every node its
  `always_loads:` names, and keeps the rest of the route; without `--role`
  the route is unchanged; the brief's step 1 reads `--plan "<task>" --role
  <role>`

### Contract: BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant, one task line that routes no `expertise.*` or
  `subsystem.*` node and one that routes `expertise.<stack>`
- **When:** `brief.py` composes a brief for each
- **Then:** the first prints on stderr that the task line routes no
  expertise and names the remedy (the files or stack in `--task`); the second
  prints no such line; the brief is composed either way

### Contract: REVIEWER_RUNS_NO_BUILD
- **Test file:** `tests/seed-lint.py`
- **Given:** the reviewer charter `agents/03-reviewer.md`
- **When:** seed-lint reads it
- **Then:** it holds that the reviewer reviews the diff and the builder's
  reported gate evidence, and that the builder runs the builds and test
  suites

### Contract: SLOW_COMMAND_LEAVES_THE_WORKER_TURN
- **Test file:** `tests/seed-lint.py`
- **Given:** `core/method/bounded-execution.md`, the reviewer charter
  `agents/03-reviewer.md`, the kernel, the orchestrator's always-loaded nodes
  and the canonical brief blocks
- **When:** seed-lint reads them
- **Then:** clause 2 of `toolcraft.bounded-execution` holds that a command
  expected to outlast the worker's cache lifetime stays out of the worker's
  turn, run detached and polled or run by the lead before the spawn, and that
  a reviewer runs no build; the reviewer charter points there; the kernel,
  the always-loaded nodes and the brief blocks do not carry the rule, and
  `KERNEL_BUDGET`, `EAGER_EXEMPTIONS` and the block baseline still hold

### Contract: GATE_OUTPUT_KEEPS_STATUS_AND_LOG
- **Test file:** `tests/seed-lint.py`
- **Given:** `protocols/verify.md`, the kernel, the orchestrator's
  always-loaded nodes and the canonical brief blocks
- **When:** seed-lint reads them
- **Then:** `protocols/verify.md` holds that a gate returns its failing ids
  and a one-line summary, leaves the full log on disk, and that a filter over
  its output keeps the command's exit status and hides no failure; the
  kernel, the always-loaded nodes and the brief blocks do not carry it

### Contract: CHARTER_FLAG_ONLY_FOR_PRIME_AGENT
- **Test file:** `tests/test-brief.sh`
- **Given:** a Claude Code plant, whose `.claude/agents/` carries each role,
  an opencode plant, whose `.opencode/agents/` does, and the Claude Code plant
  with `.prime/agent/`
- **When:** `brief.py --charter` composes a brief in each
- **Then:** the Claude Code plant and the opencode plant refuse it with exit 2
  and a line naming Prime Agent, logging no spawn, because their agent type
  carries the charter in its system prompt; the plant with `.prime/agent/`
  composes the brief with the charter body

### Contract: ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS
- **Test file:** `tests/test-install-placement.sh`
- **Given:** a charter whose `always_loads:` names `<id>#<n>,<n>` and nodes
  with a `## Neighbours` section or a section whose next line is
  `<!-- reference-only -->`
- **When:** `install.sh claude-code` composes `.claude/agents/`
- **Then:** the selected node contributes its text before the first `## `
  section and only the `## <n>.` sections named, under `## Always loaded:
  <id> (sections <n>, <n>)`; no composed node carries its Neighbours section
  or a reference-only section, and text after that section's list (a line a
  plant appended) stays
- **And:** a section number the node lacks stops the install before the
  first agent is placed, naming the charter, the entry and the number

### Contract: MAIN_SESSION_PLAYS_THE_ORCHESTRATOR
- **Test file:** `tests/test-install-placement.sh`
- **Given:** the orchestrator charter names `always_loads:`, and the Claude
  Code main session is no subagent, so `.claude/agents/00-orchestrator.md`
  never reaches it
- **When:** `install.sh claude-code` installs, and `--check` runs
- **Then:** `.claude/settings.json` selects `"outputStyle": "orchestrator"` and
  `.claude/output-styles/orchestrator.md` holds the charter body followed by
  each `always_loads:` body under `## Always loaded: <id>`, with a header of
  `name: orchestrator` and `keep-coding-instructions: true`, so Claude Code's
  own prompt stays and CLAUDE.md still loads (an `agent` setting would replace
  the default prompt)
- **And:** a style that differs from a fresh composition is STALE to
  `--check`, and `--recompose-agents` rewrites it

### Contract: TRUST_MARKER_IS_SETTLED
- **Test file:** `tests/test_graph_lint.py`, `tests/test-graft-tools.sh`
- **Given:** a plant graph holding `kind: crosscut` nodes: one with no
  `trust:` field, one `trust: true` that claims no path (no file pattern in
  its `load_when`; no `repo:`, or one that claims nothing), one `trust: true`
  that claims a path, and one `trust: false`
- **When:** `graph-lint.py --trust-unsettled` and the plain lint run, and
  `tools/graft-run.py` rehearses a graft of the plant
- **Then:** `--trust-unsettled` names the first as `unset` and the second as
  `pathless`, each with the proposal to put to the owner; the lint prints a
  warning for the pathless node and no error; graft-run prints both as
  judgment items before the gate table, saying each goes to the owner as a
  numbered decision
- **And:** the node that claims a path and the `trust: false` node are never
  named
- **And:** grow's `grow.gate.disclosure` row runs `graph-lint.py
  --trust-unsettled`, so a crosscut growth authored with no `trust:` reaches
  the owner too

### Contract: BOOTSTRAP_STEP2_LOADS_A_MENU
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** the canonical `GRAPH DISCIPLINE` block in
  `templates/prompts/graph-session-bootstrap.md`
- **When:** seed-lint reads its step 2, from `2.` to the line before `3.`, with
  every run of whitespace collapsed to one space
- **Then:** it equals the §6 "Bootstrap step 2" text, collapsed the same way
- **And:** the existing identity check still holds the block byte for byte across
  the five embedding templates

### Contract: ADOPTED_RULES_NOT_PENDING
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** every `.md` file under `core/`, `agents/`, `protocols/`, `skills/`,
  `templates/` and `integrations/`
- **When:** seed-lint reads each file with every run of whitespace collapsed to
  one space
- **Then:** none contains, case-insensitively, a phrase from §6 "Pending
  phrases"; a finding names the file and the phrase

### Contract: REGISTRATION_POINTER
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** each file `REGISTRATION_REFERRERS` in `tests/seed-lint.py`
  lists: the protocols, agents and template that dispatch or brief a
  specialist, the install and graft prompts, `INSTALL.md`, `README.md`,
  `install.sh`, the integration READMEs and Claude Code's `agent-lint.py`
- **When:** seed-lint runs
- **Then:** each holds the key `delegation.harness-registration`, whose home
  is `core/method/delegation-bounds.md` (`REGISTRATION_HOME`), so every
  surface that sends work to a specialist points at the fact that an
  installed agent cannot be spawned until the host has registered it
- **And:** a referrer that does not hold the key is a finding that begins
  `REGISTRATION_POINTER: <file>`

### Contract: HOOK_REACH
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** every `.md`, `.json`, `.py`, `.sh` and `.ts` file under
  `documentation/`, `core/`, `agents/`, `protocols/`, `skills/`,
  `templates/` and `integrations/`, and `DOCUMENTATION.md`
- **When:** seed-lint reads each line together with the line after it
- **Then:** no line says that hooks as a class do not reach a subagent. A
  hook phrase (`hooks do not reach`, `hooks never fire`, `no hook crosses`
  and their variants) whose clause, read to its end across one line break,
  names a subagent, a worker or the spawn boundary is a finding that begins
  `HOOK_REACH: <file>:<line>` and quotes the phrase. Tool hooks fire inside a
  subagent on Claude Code (the 7.29.0 host-fact correction), so the sentence
  is false wherever it ships
- **And:** a narrower true sentence is no finding: a hook named by its subject
  (`The route hook does not reach a subagent's turn.`), hooks named by the
  event they inject (`Prompt-injecting hooks do not reach a subagent's
  turn.`), and a singular hook not qualified as the class of tool, settings
  or configured hooks (`The hook does not reach its timeout.`)

### Contract: KNOWLEDGE_PATHS
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** a plant keeps its knowledge collections under
  `docs/graph/<collection>/`, and seed-lint's `_KNOWLEDGE` list names them:
  `libraries`, `sources`, `runbooks`, `product`, `architecture`, `api`,
  `data`, `evaluations`, `prompts`, `best-practices`, `tools`, and `specs`
- **When:** seed-lint reads every `.md`, `.json`, `.py` and `.sh` file under
  `core/`, `agents/`, `protocols/`, `skills/`, `templates/` and
  `integrations/`, and `manifest.json`, `README.md` and `INSTALL.md`; and,
  separately, every such file under the seed's own `docs/` and
  `CHANGELOG.md`
- **Then:** no line of the first set names `docs/<collection>/` for a
  collection of the list, and no line of the second names one other than
  `specs`, whose `docs/specs/` is the seed's own tree. A match is a finding
  that begins `KNOWLEDGE_PATHS: <file>:<line>` and quotes the path, because
  `docs/<collection>/` without `graph/` is a path no plant has

### Kernel: the session-record pointer (added for 7.31.0)

The rule itself (§6 "Session record") is doctrine held by review; its two homes
are held by `ADOPTED_RULE_HOMES`. This contract holds the one sentence every
session reads before any routing.

### Contract: KERNEL_POINTS_AT_THE_SESSION_RECORD
- **Test file:** `tests/test-seed-lint.sh` (check in `tests/seed-lint.py`)
- **Given:** `core/AGENTS.md` and the seed's `templates/docs/plans/sessions/`
- **When:** seed-lint runs
- **Then:** it fails, naming `core/AGENTS.md §3.2`, when the text from the
  `### 3.2 ` heading to the next `### ` heading does not contain the literal
  `docs/graph/plans/sessions/` or the literal `method.stewardship-posture`
- **And:** on the shipped tree it reports nothing

### Audits: the session-record form is not a scaffold (added for 7.31.0)

The form lands in every plant's `plans/` collection. Graft-audit already skips
a `_`-prefixed or `*.template.md` leaf when it reports unfilled scaffolds;
growth-audit must read the form the same way, or a plant that honestly claims
`plans/` absent can never pass.

### Contract: SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD
- **Test file:** `tests/test-growth-audit.sh`
- **Given:** an installed plant whose coverage record claims the `plans/`
  collection ABSENT with its reason, and whose `plans/` holds the placed
  `sessions/_session-record.template.md` and no other seed scaffold
- **When:** `tools/growth-audit.py <plant> <seed>` runs
- **Then:** no CONTRADICTED line names the form, and the ABSENT row is
  accepted
- **And:** a leaf in an ABSENT collection that is byte-identical to a seed
  scaffold whose name has no leading `_` and does not end in `.template.md` is
  still reported as the seed's unfilled scaffold

### Plan linter: the wave report (added for 7.31.0)

These five contracts cover `grill-lint.py --waves` (§6 "Wave report"). "The
fixture plan" is the valid plan `tests/test-grill-lint.sh` builds today
(`write_plan`). "The scheduled fixture plan" is that plan with §9 replaced by
the five increments §6 "Wave report" lists. The report is read-only and never
changes an exit status. The rule it serves, `delegation.waves`, is doctrine and
is held by review (§9), apart from its one home, which `ADOPTED_RULE_HOMES`
holds. (R0.3:) the wave cases run in one collecting block placed after every
existing case of `tests/test-grill-lint.sh`, case 13 included. Each case checks
its own conditions without relying on `set -e`, prints `FAIL <label>: <why>`
when it fails, and the block exits 1 after the last case if any failed, so every
label is observed at RED and compared at a tip, and none is hidden behind
another.

### Contract: GRILL_WAVES_LEVELS_FROM_DEPENDS_ON
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** the scheduled fixture plan
- **When:** `grill-lint.py --waves` runs
- **Then:** it prints the header `waves: 3 wave(s), 5 increment(s)` and exactly
  these wave lines, in this order: `wave 1: increment 1 (RED)`, `wave 1:
  increment 3 (prose)`, `wave 2: increment 2 (GREEN)` ending `<- 1`, `wave 2:
  increment 4 (RED)` ending `<- 3`, `wave 3: increment 5 (GREEN)` ending
  `<- 2, 4`, and it exits 0
- **And:** when increment 4's `Depends on:` is `none`, increment 4 prints in
  wave 1, although §9 lists it after a GREEN
- **And:** the same plan in the ledger form (`write_ledger`) prints the same
  wave lines
- **And:** a `docs/graph/libraries/` page in a `Depends on:` row does not move
  an increment's wave
- **And:** on the seed's own `docs/plans/grill-7.30.0-cycle-economy.md`, run as
  `--plan <that file> --waves --warn`, the report prints wave lines, including
  `wave 1: increment 23 (RED)`, and exits 0

### Contract: GRILL_WAVES_OVERLAP_IS_A_WARNING
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** the scheduled fixture plan, with increment 3's `Files touched:`
  set to `` `tests/test_{forms,store}.py` ``
- **When:** `grill-lint.py --waves` runs
- **Then:** the output has the line
  `WARN §9 increments 1 and 3 may run together and both name tests/test_forms.py`
  and exits 0
- **And:** it has no warning for increments 3 and 4, although both name
  `tests/test_store.py`, because 4 depends on 3
- **And:** a glob token (`tests/*.py`) and a bare name (`test_forms.py`) each
  overlap `tests/test_forms.py`, and the warning names `tests/test_forms.py`
  (R0.6). Words that are not path-like (§6 "Wave report",
  path tokens) never produce a warning, and neither does a dotted fact key
  (`forms.submit`) that two independent increments both name, because no
  slashed path in the plan ends in `.submit`
- **And:** plain `grill-lint.py` on the same plan prints no overlap line and
  exits 0

### Contract: GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** the fixture plan, whose increments carry no `Phase:` field
- **When:** `grill-lint.py --waves` runs
- **Then:** it prints `waves: unscheduled — no §9 increment carries a Phase:
  field`, no wave line and no overlap warning, and exits 0
- **And:** when only increment 1 of the fixture plan carries `Phase: RED`, the
  report prints wave lines with `(no phase)` for increment 2, prints one line
  `WARN §9 increment 2: no Phase: field`, and exits 0

### Contract: GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** the scheduled fixture plan with one dependency defect planted: a
  forward dependency (increment 1 depends on increment 2), or a dependency on an
  increment that does not exist
- **When:** `grill-lint.py --waves` runs
- **Then:** it prints `waves: not computed — §9 has dependency defects` and no
  wave line. It exits 1 and names the same defect the plain lint names
- **And:** under `--warn` it exits 0
- **And:** a defect that is not a dependency defect (the invented contract of
  case 7) does not stop the report: the wave lines print and the exit is the
  plain lint's 1. This is the path a seed-side plan takes, because grill-lint
  cannot resolve its specs (§6 "Wave report", seed-side plans)
- **And:** (R0.13, C7) when two inline increments carry one number, the report
  prints `waves: not computed — §9 has duplicate increment numbers`, no wave
  line, and exits with the plain lint's status

### Contract: GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** every plan the existing cases of `tests/test-grill-lint.sh` build
- **When:** each is linted with and without `--waves`, under the same other
  flags
- **Then:** the exit status is the same both ways
- **And:** (R0.7) with `--waves`, every line of the plain output appears in the
  output, in the same relative order, and no line begins `Traceback`, so a
  crash inside the report cannot pass as a defect exit
- **And:** without `--waves`, no output line begins `waves:` or `  wave `, and
  no line is an overlap warning or a phase warning

### Plan linter: the batch plan (added for 8.3.0)

`grill-lint.py --batches` prints the spawns `delegation.effort-scale` gives each
wave, so batch sizing is read, not judged. Like `--waves`, the
report reads §9 alone and never changes an exit status.

### Contract: GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** the scheduled fixture plan, whose increments carry `Effort: low`
- **When:** `grill-lint.py --batches` runs
- **Then:** it prints `batches: 5 spawn(s) for 5 increment(s) — 2 tester, 2
  implementer, 1 prose` and exits 0
- **And:** when increment 4's `Depends on:` is `none`, increments 1 and 4 print
  as one line, `wave 1 RED tester: increments 1, 4 (hardest low, size 7)`
- **And:** a GREEN batch is no larger than §6 "Effort labels and batch sizes"
  gives its hardest member: a `hard` GREEN prints alone at `size 1`, and two `low`
  GREENs of one wave print on one line at `size 5`
- **And:** increments of one wave and phase that name a common file never print
  as one batch larger than that size; past it they print as consecutive batches,
  each after the first ending `— after the batch above: they share files`
- **And:** an increment with no `Effort:` label prints alone with the warning
  `§9 increment <n>: no Effort: label`
- **And:** on a dependency defect it prints `batches: not computed`, and the exit
  status equals the plain lint's

### Contract: GRILL_TEST_KIND_CITES_A_RISK_ROW
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** the valid plan plus an increment naming a `Check: test` contract of
  a spec whose §0 reads `Contract form: kinds`
- **When:** `grill-lint.py` runs
- **Then:** it passes when `Tests to write (RED):` cites a §10 row covering the
  contract, by its risk text (a quoted prefix is enough) or its test name
- **And:** otherwise it exits 1 with a line naming the plan file, the increment,
  the contract, the missing citation and the rows that would satisfy it

### Contract: GRILL_NO_TEST_KIND_SCHEDULES_NO_RED
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** an increment whose contracts are all of kind run, review or covered
- **When:** `grill-lint.py` runs
- **Then:** a `Tests to write (RED):` value other than `none — <why>` fails, and
  so does `Phase: RED`, each line naming the file, the increment and the fix

### Contract: GRILL_RUN_AND_REVIEW_NEED_THEIR_FIELDS
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** an increment naming a `Check: run` and a `Check: review` contract
- **When:** `grill-lint.py` runs
- **Then:** with no `Run:` field it fails naming the run contract and `- Run:
  <the command that proves it>`; with no `Review:` field it fails naming the
  review contract and `- Review: <what the reviewer confirms>`
- **And:** a label carrying a parenthesis (`Run (proves ...):`) is the same field

### Contract: GRILL_LEGACY_PLAN_LINTS_UNCHANGED
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** a spec with no `Contract form:` line and no `Check:` line
- **When:** `grill-lint.py` lints a plan over it
- **Then:** its contracts read as kind test and add no check: `none — <why>;
  proved by <run>` passes, and the output and exit equal the lint's before
  kinds existed

### Contract: GRILL_READS_A_CHECK_LABEL_IN_A_LEGACY_SPEC
- **Test file:** `tests/test-grill-lint.sh`
- **Given:** a spec with no `Contract form:` line, one contract labelled `Check:
  run` and one unlabelled, and an increment naming both
- **When:** `grill-lint.py` runs
- **Then:** the labelled contract needs a `Run:` field and the unlabelled one,
  read as kind test, needs a cited §10 row; with both the plan passes

### Cycle driver (added for 8.3.1)

`cycle.py`, placed at `docs/graph/cycle.py` beside `grill-lint.py`, prints the
live state of a build cycle in one read, so the lead stops working
`delegation.waves` and `delegation.green-self-test` out by hand. It reads §9
through `grill-lint.py`'s own `plan_graph` and `pack`, the spawn log
(`spawns.jsonl` beside the plan), the batch record and the question files
(`docs/graph/plans/<unit>/batch-record.txt` and `questions/batch-<N>.md`), and
git: an increment is committed (landed) when every spec ID and slug pair on its §9 row
appears in a matching GREEN commit subject. Child paths scope the search
to the named repositories. A local RED can inherit its GREEN's scope.
Unqualified plans search the umbrella and its immediate repositories. Use
the `feat(<scope>): <slug> — implements SPEC-NNNN`, `fix(<scope>): <slug> —
fixes SPEC-NNNN` or `fix(<scope>): <slug> — adds regression for SPEC-NNNN`
format `test-first.cycle` defines, and the report
says the result is inferred; a RED, spec or plan commit naming the slug lands
nothing; with no history or no contract the report
prints `landed: unknown (no commit names its contracts) — increment(s) N`. It
never spawns, and it decides no tier, ruling or acceptance. Invocation:
`cycle.py --unit UNIT [--plan P]`; `cycle.py record-red N --unit UNIT --file
PATH... --test ID... [--ruling RID]` or `record-red N --unit UNIT --wrong
REASON`; `cycle.py record-tip --unit UNIT [--not-run ID]... [--fail N ID]...`;
`cycle.py record-design N [N ...] --unit UNIT --evidence REF [--challenge REF]
[--resolution REF]`; `cycle.py record-review N --unit UNIT --spawn ID
--revision HASH --verdict accepted|blocked [--cause ORIGIN:KEY]...`.
The report goes to stdout, a refusal to stderr. What the lead does next: spawns
each ready batch through `brief.py`; on a mismatch, re-briefs the GREEN from the
recorded RED; on `ruling pass: owed`, spawns the architect once the cycle's
GREEN wave has handed back.

### Contract: CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE
- **Test file:** `tests/test-cycle.sh`
- **Given:** a plant whose plan §9 holds REDs, GREENs and a prose increment,
  with nothing recorded and nothing committed
- **When:** `cycle.py --unit u` runs
- **Then:** stdout carries, in this order, `cycle: <plan>, unit <unit> — <n>
  increment(s): <c> committed, <r> RED observed, <f> in flight, <h> held`; one
  `ready RED tester:`, `ready prose writer:` and `ready GREEN implementer:` line
  per batch, packed by `pack` over the increments ready now; `in flight:` per
  increment a logged spawn of its worker names that has no recorded outcome;
  `waits:` per increment whose files meet a live lane; `held:` lines;
  `landed (inferred from commit subjects): increment(s) ...` and
  `landed: unknown (no commit names its contracts) — increment(s) ...` when
  any; `expected-red:` per test id, or `expected-red: none`; `not run:` per id of
  the last tip; `mismatch:` lines; `question:` per unruled entry that touches
  no increment by number, file or contract; and `ruling pass: owed — ...` or
  `ruling pass: not owed — no unruled question entry and nothing held`; exit 0
- **And:** for implementer work of kind `increment`, use the assigned
  numeric or lettered IDs in `increments`. A unit bounds evidence and
  offers. Another unit cannot release a writer in the same checkout. The
  task may mention a dependency or no increment. Neither `first_case`
  nor a grouped precheck offer changes lane ownership. Check the unit
  before interpreting those markers. Keep task parsing for old entries
  without structured assignments and other kinds of work. Malformed
  unmarked history cannot refuse the whole cycle. Keep marked local
  assignments strict.
- **And:** when a marked GREEN changes phase, flag the old assignment for
  reconciliation and reserve its visible lane until it lands. Report a
  missing target and never guess a replacement. Preserve other ready work.
  Keep a stable plan per unit. A prepared brief says nothing about whether
  the worker started. Existing holds and dispatch authority still apply.
  For replacement work, reconcile outstanding workers and rulings, use
  a fresh unit and re-establish required evidence before dispatch.
- **And:** a GREEN is ready only once its own RED is recorded and neither is
  held; a RED's other dependents only once its own GREEN is committed
- **And:** when no increment is ready the ready lines are one line, `ready:
  nothing is ready to spawn`, and the exit is 0
- **And:** an increment is committed once every spec and contract pair of its §9 row
  appears in a GREEN `feat`/`fix` subject on a current branch in scope.
  An unrelated spec or a different named child cannot satisfy it. Histories count
  independently, including when the umbrella has no Git history. An unrelated
  commit and a RED, spec or plan commit naming the slug
  land nothing; with no git history, or no contract, it is `landed: unknown`

### Contract: CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION
- **Test file:** `tests/test-cycle.sh`
- **Given:** an unruled question entry naming a file of increment 4, a RED
  recorded `--wrong`, a tip failure attributed to an increment, and increments
  that depend on a held one
- **When:** `cycle.py --unit u` runs
- **Then:** each held increment prints one line naming the one
  `delegation.waves` condition that holds it: `held: increment N — condition 1:
  unruled Q<id> in questions/<file> touches it`, `— condition 2: its RED failed
  for the wrong reason: <reason>` (or `unruled Q<id> ... questions its test
  <path>`), `— condition 3: tip failure <id> attributed to it`; a dependent
  prints `held: increment N — with increment M, which it depends on`
- **And:** a held increment is in no ready line; a provisional entry holds
  nothing but makes the ruling pass owed
- **And:** a fresh hold propagates through earlier landings. A governed
  dependency needs current acceptance throughout its governed prerequisites.
  A shared prerequisite can be checked once within a report. A later report
  must check again. Leave unrelated work eligible.

### Contract: CYCLE_DRIVER_CHECKS_THE_RED_HASHES
- **Test file:** `tests/test-cycle.sh`
- **Given:** a RED recorded with `record-red`, and one of its files changed or
  removed before its own GREEN commits
- **When:** `cycle.py --unit u` runs
- **Then:** the report carries `mismatch: <path> — increment N recorded
  <12 hex>, now <12 hex|missing>` and the exit is 1
- **And:** committing a GREEN releases only its own writer. Every consumer
  still checks the recorded test and fixture bytes, including at acceptance.
  A ruling that changes them invalidates the dependent verdicts. The
  expected-failure list is distinct from the test-integrity check. So does a
  later planned write to the same file: the earlier RED is re-recorded with
  `--ruling` and its GREENs reviewed again.

### Contract: CYCLE_DRIVER_REFUSES_MALFORMED_INPUT
- **Test file:** `tests/test-cycle.sh`
- **Given:** a batch record line of an unknown kind, a spawn log line that is
  not a JSON object, a malformed `first_case` assignment for this unit,
  a §9 with a
  dependency defect, or a `record-red` for an increment that is not a RED
- **When:** `cycle.py` runs
- **Then:** it prints no report, writes nothing, and exits 2 with one stderr
  line `cycle: <file>[:<line>]: <reason>`
- **And:** a `first_case` row requires a positive integer item, role
  `implementer`, kind `increment`, a single unit directory name, one positive
  increment ID and exactly one SHA-256 design digest keyed by that ID.

### Contract: CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY
- **Test file:** `tests/test-cycle.sh`
- **Given:** one plant state
- **When:** `cycle.py --unit u` runs twice
- **Then:** both outputs are byte-identical, and the plant's files and git
  state are unchanged; the report reads no clock and no random source, and
  sorts every list

### Contract: CYCLE_DRIVER_RECORDS_ATOMICALLY
- **Test file:** `tests/test-cycle.sh`
- **Given:** a RED observed red for the right reason
- **When:** `record-red N --file PATH... --test ID...` and then `record-tip`
  run
- **Then:** the batch record holds `red N <sha256> <path>` per file and `test
  N <id>` per id, and after `record-tip` one `expected-red <id>` line per test
  id of a recorded RED whose own GREEN is not committed, `not-run <id>` and
  `fail N <id>` lines, sorted, written through a temporary file and a rename;
  stdout carries one `recorded:` line, exit 0
- **And:** re-recording an increment with other hashes is refused (exit 2)
  unless `--ruling RID` names the ruling, which keeps `ruled RID N <old sha256>
  <path>` per changed file (`delegation.waves`, a ruling that amends an encoded
  contract)

### Contract: CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT
- **Test file:** `tests/test-cycle.sh`
- **Given:** a fresh install of the seed with a plan, a spawn log written by
  `brief.py`, and git history
- **When:** `python3 docs/graph/cycle.py --unit u` runs from the plant root
- **Then:** it loads the placed `docs/graph/grill-lint.py` and prints the
  report; `manifest.json` names `tools/cycle.py` and `install.sh` places it

### Design readiness (added 2026-12-01)

The owner decided on 2026-12-01 that a plan may set a readiness floor
(`specify.implementation-readiness`): from the increment its §0 names in
`Design readiness: from N`, a RED or GREEN increment is ready only once the
session has recorded its reconciled design, and an independent review's outcome
is recorded against the revision it read. A plan without the line is not
governed, so a plant grown before 8.8.0 behaves as before until its next
planning pass adds it. The batch record gains the lines `design N <sha256>
<evidence>`, `challenge N <ref>`, `resolution N <ref>`, `resolved N <spawn>`
and `review N <spawn> <role> <revision> <verdict> [<cause>...]`, in the form
`delegation.green-self-test` gives every record line.

Routine designs can rely on a clear §9 basis alone until a recorded review
cause requires resolution. This hold applies even without a prior design record.
A proposed merged dispatch contains exactly one eligible RED and its own GREEN.

### Contract: CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN
- **Test file:** `tests/test-cycle.sh`
- **Given:** a plan whose §0 carries `Design readiness: from 1`, an increment
  with a consequential `Design:` line and no recorded design, and one with no `Design:` line
- **When:** `cycle.py --unit u` runs
- **Then:** each prints `held: increment N — design readiness: <reason>`
  (`no reconciled design recorded`, or ``name `Design: routine — basis` or
  `consequential — basis` in §9``), is in no ready line, and the last line is
  `ruling pass: not owed — no unruled question entry; increment(s) <N, ...>
  held for design readiness (record-design)` when nothing else holds
- **And:** the same plan without the `Design readiness` line holds nothing for
  design

### Contract: CYCLE_DRIVER_RECORDS_DESIGN_READINESS
- **Test file:** `tests/test-cycle.sh`
- **Given:** governed increments, one `Design: consequential` and one
  `Design: routine`
- **When:** `cycle.py record-design N [N ...] --unit u --evidence REF
  [--challenge REF]` runs
- **Then:** the record holds `design N <sha256> <evidence>` per increment, the
  hash taken over the §9 row, the plan's §4, §6, §8 and §11 (§6 and §11
  without their Refutation and Date columns), the cited spec
  contracts and the bytes of each design leaf the row's optional `Visual
  design:` line names, and `challenge N <ref>` when one was given; the increments are
  ready
- **And:** a consequential design without `--challenge` is refused (exit 2)
  and writes nothing; an increment labelled medium-hard or hard, or citing a
  spec with `Trust path: yes`, is refused unless its row says `consequential`

### Contract: CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES
- **Test file:** `tests/test-cycle.sh`
- **Given:** a recorded design
- **When:** the cited spec's `Check: run` line gains its result, an acceptance
  criterion is ticked, and then the text of one cited contract changes
- **Then:** the result and the tick keep the increment ready; the changed
  contract prints `held: increment N — design readiness: approved design is
  stale; reconcile affected changes and record-design again` for its increment
  alone, and the increments that do not cite it stay ready
- **And:** `record-design` run again replaces the increment's design line and
  makes it ready

### Contract: CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES
- **Test file:** `tests/test-cycle.sh`
- **Given:** a review spawn logged by `brief.py --revision HASH` for a governed
  increment
- **When:** `cycle.py record-review N --unit u --spawn ID --revision HASH
  --verdict accepted|blocked [--cause ORIGIN:KEY]...` runs
- **Then:** the record holds `review N <spawn> <role> <revision> <verdict>
  [<cause>...]` and the report prints, per role, `review outcomes (<role>):
  <a>/<n> recorded first passes accepted; <b> blocking pass(es) among <m>
  recorded; unrecorded not counted`
- **And:** a spawn the log does not show briefed for that increment, unit and
  revision is refused (exit 2) with `cycle: <spawn>: no matching independent
  review brief for increment N, this unit and revision`; a blocked verdict
  without a cause, or a cause on an accepted one, is refused

### Contract: CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed increment whose recorded reviews block on the same
  cause at two revisions, or on one cause of an upstream origin
  (requirement, design, specialist, context, plan, capability)
- **When:** `cycle.py --unit u` runs, and `record-design` runs for it
- **Then:** the increment prints `held: increment N — design readiness: reopen
  causal decision: <cause> (<spawn>)`; `record-design` without `--resolution`
  is refused (exit 2), and with it records `resolution N <ref>` and `resolved N
  <spawn>` per blocking review, which releases the hold
- **And:** a malformed design or review line in the record is refused as
  CYCLE_DRIVER_REFUSES_MALFORMED_INPUT refuses any other


### Contract: CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed plan whose GREEN increments 3 and 4 have landed with no
  recorded reviewer outcome, and whose increment 1 has blocking reviews at
  several revisions
- **When:** `cycle.py --unit u` runs
- **Then:** the report prints `review unrecorded: increment(s) 3, 4 landed
  with no recorded reviewer outcome; the first-pass ratios leave them out`, a
  RED increment never among them, and `correction rounds: increment N — <b>
  blocking pass(es) recorded`, counting blocked reviews only
- **And:** a cause a blocking review names for the first time after an earlier
  blocking pass on a different revision from the first prints `cause after a fix: increment N — <cause> (<spawn>),
  first named after an earlier blocking pass`; a cause named again is a
  recurrence (CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE), not flagged here
### Contract: BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant with a spawn log
- **When:** `brief.py --direct UNIT --why CONDITION` runs, then `--log`
- **Then:** with `--file F` off every trust path, the log gains one record with
  role `session`, `direct: true` and the file;
  `--direct` prints `direct.N — produced_by: session — route: direct:
  CONDITION`; `--log` prints it as an attribution line; the Spawns line
  counts spawns without it and adds `session×K direct, no spawn`
- **And:** an empty unit or condition is refused. A claimed or uncleared file
  requires `--owner-order` to assign the edit to the session. A later reviewer
  must name each new direct ID via `--reviews-direct`, including owner orders.
  Without it `--log` exits 1. Trust work still requires a subsequent security pass.
  A reviewer brief may cover several edits with a verdict per ID.

### Contract: BRIEF_BINDS_A_PRECOMPUTED_ROUTE
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant whose router runs without a notice for a task line and role
- **When:** `brief.py` composes the brief, then `brief.py --route-check FP --task T
  --role R` runs with the same values, with another task line, with another role,
  with an unknown fingerprint, and after a node of the graph changed
- **Then:** the brief carries a ROUTE block with a 16-hex fingerprint over the
  task line, the role, the state of the graph and the load ids, and the spawn log
  records `route_fp` and `route_load`; the check prints `route ok` for the same
  values, and `route mismatch`, `route stale: no spawn` or `route stale: the graph
  changed` otherwise (exit 1 each), each telling the worker to run its own route
- **And:** a router that cannot run, or that returns a notice, leaves the brief
  with no ROUTE block, so the worker routes itself; the check runs no router
- **And:** the coverage warning uses the same router response, even on a
  notice. For a plan outside the normal plans directory the check names
  that plan to read its own spawn log. A changed graph still invalidates it.
- **And:** accept a precomputed route only from the known plan schema with
  the current task digest, an empty notice list and readable node ids.
  Compare the graph files before routing and after hashing. If they differ
  or a read fails, leave the route out. An unreadable graph at the worker’s
  check returns stale.

### Contract: CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN
- **Test file:** `tests/test-cycle.sh`
- **Given:** a plan with ready batches
- **When:** `cycle.py --unit U --next` runs
- **Then:** the plain report is unchanged and is a prefix of the output; after it,
  each ready batch has a `next: spawn ROLE for increments N (kind, label); effort;
  affinity; design; evidence owed` line, a `compose:` line holding the `brief.py`
  command with only the task line, route and part left to fill, and an `after the
  handback:` line naming the record command, a `transitions:` line naming the
  states the batch moves through and the record that moves it, and a `direct
  execution:` line that says `not eligible` with the reason (several increments,
  not one file, a known or unresolved spec reference, or the trust reading `brief.py --direct` refuses
  on) or `candidate` with the facts the tools established, leaving "mechanical"
  to the lead; where a batch's files are on a trust path or the plant marks none,
  the effort and model are left to composition; a closing line names the
  judgment left to the lead
- **And:** nothing is written

### Contract: CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS
- **Test file:** `tests/test-cycle.sh`
- **Given:** a recorded check result with its command, environment, input files,
  author and freshness
- **When:** `cycle.py evidence check` runs for the same, and for a changed input,
  command or environment, an expired result, an `--external` result, a recorded
  failure on the identity (whoever recorded it), a record whose author is excluded
  with `--not-by` or is not a roster role or `session`, and a malformed ledger
- **Then:** only the first prints `reuse` (exit 0); every other prints `run: <why>`
  (exit 1). Future dates, missing offsets and invalid lifetimes require a run.
  The identity hashes the command, the stated environment with the
  interpreter and platform the tool adds, and each input file's path, mode and bytes,
  never a commit; a check with no `--env` tries each environment recorded for
  the command, still bound to this interpreter and platform
- **And:** a record without `--result`, `--env`, a known `--by` role, or
  `--fresh-for`/`--external`, an absolute or `..` input, an input that does not
  exist, a blank `--env`, and a call with neither `--input` nor `--tree` are
  refused (exit 2);
  `--tree` takes every tracked file and every untracked file not ignored, outside
  `docs/graph/plans/`, so a file nobody named still changes the identity.
  Missing or malformed commands, input lists, environments or external
  flags cannot supply reusable evidence.
  Refuse `--tree` for a different checkout root, a gitlink or a direct child
  checkout, including an ignored one. Explicit `--input` still accepts named
  files. Without a tree identity, the gate runs without reuse or recording.
  Include Git mode alongside the clean blob ID and file mode alongside bytes
  for modified and new files. Detect executable changes even if the
  checkout ignores mode changes. An unscoped check never inherits a row's
  scoped pass or a legacy automatic behavioral pass. Retain all vetoes.

### Contract: CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED
- **Test file:** `tests/test-cycle.sh`
- **Given:** a ready RED batch whose increments cite two specs
- **When:** the report runs without, then with, `CYCLE_PACK_AFFINITY=1`
- **Then:** without it the batch is the effort table's; with it an increment joins
  the first batch with room that cites a common spec, and one citing another spec
  starts its own batch, so unrelated work is not combined to fill a size
- **And:** an engine whose `pack` takes no `specs` ignores the variable

### Contract: BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK
- **Test file:** `tests/test-brief.sh`
- **Given:** a unit with and without a recorded `evidence.jsonl`
- **When:** `brief.py` composes an implementer, a tester and a reviewer brief for it
- **Then:** only the implementer and tester brief of the unit that has evidence
  carries a `## Check reuse` paragraph naming `cycle.py evidence check` with
  `--tree` and `--not-by implementer`; no other brief carries it
- **And:** a brief with no unit or no evidence is byte-for-byte what it was

### Contract: TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS
- **Test file:** `tests/test-brief.sh`
- **Given:** a reviewer kind whose class row names a cheaper class than the
  reviewer's `model:` (`recheck`), and a plant with a `trust: true` crosscut
- **When:** a `recheck` brief covers a path that crosscut claims, and one that it
  does not
- **Then:** over the trust path, over no known path, and in a plant that marks
  no trust path, the brief prints no `model:` line, so the spawn keeps the
  reviewer's own class; off a marked trust path, the row's class is printed
- **And:** the trust-path recheck still owes the security pass

### Contract: BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT
- **Test file:** `tests/test-brief.sh`
- **Given:** a plant with a commit REF, then a changed `docs/graph/` file and an
  untracked source file
- **When:** `brief.py --files REF` runs
- **Then:** it prints `## Files changed` with `- <path>: <purpose>` for every
  changed, staged or untracked path outside `docs/graph/`, and `## Documentation
  created or updated` with `- <path>: <what changed>` for each one under it (the
  session records excluded), or `- none`
- **And:** a REF git cannot read is refused (exit 2)

### Contract: CYCLE_DRIVER_RUNS_A_GATE_QUIETLY
- **Test file:** `tests/test-cycle.sh`
- **Given:** §9 rows whose `Gate:` names commands in backticks: one that passes
  with a test summary, one that collects no test, one that fails with an assertion
  and an error, and one that names no command
- **When:** `cycle.py gate N --unit U` runs for each
- **Then:** a pass prints one line with the command, its exit and the counts it
  reported; a run that collected no test, executed only skips or printed no
  recognized test summary does not pass (exit 1) unless the row's `Gate:` says
  `non-test`; a timeout fails and records nothing; a failure prints each failing
  test as `assertion:` or `error:`, how many more were not shown, and the path of
  the full log under `plans/<unit>/gates/` (created exclusively, never
  overwritten); a row with no command is refused (exit 2)
- **And:** `gate` and `precheck` reuse a fresh, eligible pass only for the same
  command, environment, whole tree and authored build sheet, unless `--rerun`
  is set. Each command adds its increment's sheet as a file input when present,
  even on an optional row. Creating, editing or removing it changes the identity.
  Other rows' sheets, logs and ledger writes stay outside `--tree`.
  An automatic pass must also match the plan path, unit and row. Vetoes
  still apply to the entire input identity. Rerun a gate naming another
  plan file directly. Force a rerun whenever an indirect input is missing.
- **And:** since every backticked span of `Gate:` is run, each span's first
  word is resolved before any of them runs. A word the shell cannot find (a
  backticked identifier in the line's prose) refuses the gate (exit 2), names
  the word and records nothing. A word only the shell can expand, or a span
  that sets `PATH`, is not judged

### Contract: CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed plan whose §0 carries `Build sheets: from 1`, a
  consequential RED and a routine RED, each with its own GREEN
- **When:** the report runs with no sheet, with the `--init` skeleton, with a
  completed sheet and a recorded design, with a decision that names no §6 row or
  ADR, and with the floor line removed
- **Then:** each RED is held with `build sheet: no build sheet`, then for its open
  decision, placeholder, empty section, bare `none`, unclassified shared value,
  user-facing interface without a visual reference, or a decision resolving to no
  §6 row or filed ADR, then is ready; a sheet is owed for a consequential row or
  for a pair whose test an independent tester writes, and not for a merged or
  no-test pair; a legacy digest does not authorize a row whose sheet is required
  or exists; a changed sheet voids the approval; without the floor nothing is owed; `sheet N` prints the projection (the slice command, the
  change map, the evidence, the gate) and writes nothing, and `--init` refuses to
  overwrite a sheet
- **And:** a malformed floor line is refused, and the authored sheet's bytes join
  the design fingerprint only where the sheet exists
- **And:** `brief.py --first-case ITEM` points only the first implementer
  dispatch (`--kind increment`) of one ready GREEN to an existing one-based
  Acceptance check on its required, approved sheet. A changed RED, a held or
  stale design, an absent check or a second dispatch refuses before logging.
  The log binds the item number to the design digest. Review roles get only
  the contract read commands from this projection, without source map queries.
  A multi-row brief names one slice with the unique slugs in assignment
  order. The worker keeps each row's binding, evidence and gate. A row
  without a contract keeps its own review or run instructions.
  An unstructured spec reference requires recovery from the original row.
  Show known slugs in the same read. Decline a first-case shortcut on an
  unresolved link and keep the full Acceptance list even with a pointer.
- **And:** a non-default plan follows the dispatch and gate commands.
  One brief can use the private map request of SPEC-0007 §6. Each row
  must match the separate impact and affected-tests answers. An old
  reader or missing row falls back to the separate queries. Within one
  brief, an identical complete map and display can refer to the first
  answer. Keep row paths and all distinct commands. Omit a projected Run
  or Review only when that same field, value and row reach the handback.

### Contract: CYCLE_DRIVER_PRECHECKS_A_HANDBACK
- **Test file:** `tests/test-cycle.sh`
- **Given:** a committed plant, a stray changed file and an authored sheet with an
  acceptance item
- **When:** `cycle.py precheck N --unit U` runs
- **Then:** it prints the gate's line (reused when the ledger holds a valid pass),
  a `scope:` line naming each file changed since the worker's brief (its recorded
  HEAD, committed or not) that the row does not name, files dirty before the brief
  and files another live lane names as not attributed, `scope: NOT ESTABLISHED`
  (exit 1) when git cannot support the attribution, and the sheet's acceptance
  items to answer in the handback
- **And:** require a unique current author for a named single-row check.
  Validate its assignment and Git baseline before starting a command and
  after each result. A closed or superseded assignment cannot support a
  handback. An implicit author has the same checks. With neither an ID
  nor a recorded author, label the top-level worktree check as limited.
- **And:** `precheck N,M --unit U --spawn ID --by implementer` can check
  one assigned batch. The composition-time `precheck_basis` binds the
  plan, ordered GREENs, role, baseline, row text, RED file hashes and
  test IDs, current design and sheet inputs. Before any gate, require every prerequisite, the
  current assignment, a usable tree, and a gate for each row. Reject a
  mismatch or stale assignment (exit 2). Check the binding between
  commands and after each row. Refer a sibling's files to the same
  assignment for inspection unless another live writer also names them.
  Name each such file. Even a single-row check cannot attribute work
  to a sibling under a stale binding. Report scope as unestablished.
  Check the checkout across the batch. Emit each row's precheck in
  order, stop at the first failed or unestablished row (exit 1) and name
  pending IDs. Preserve completed checks and revalidate on retry. No
  grouped result accepts an increment, grants authority or replaces review.

### Contract: CYCLE_DRIVER_DECIDES_THE_TEST_OWNER_ONCE
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed plan with a `Build sheets:` floor and a RED/GREEN pair
  per contract, with and without a trust map marking the pair's files
- **When:** the report runs, a legacy-digest approval meets a written sheet, and
  a RED's `Tests to write` becomes `none`
- **Then:** scheduling, the brief and the sheet's eligibility read one
  determination (`none`, `merged`, `tester`, or unread, which counts as
  `tester`): a pair owes a sheet only where a tester is owed, a RED that cites no
  test is never ready and its GREEN is not held for it, and a legacy digest does
  not authorize a row whose sheet exists

- **And:** one cycle observation may share the parsed plan, spec sections
  and path claims across assignments. Resolve each test owner from its own
  scope. Reopen the inputs at the next observation, including revalidation
  after a command. An unreadable trust map cannot authorize a merge.

### Contract: CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION
- **Test file:** `tests/test-cycle.sh`
- **Given:** gates that print only skips, print no recognized summary, are
  declared `non-test`, fail twenty-five tests, exceed the timeout, or pass twice
- **When:** `cycle.py gate N` runs for each
- **Then:** skips-only and unrecognized output are `NOT ESTABLISHED` (exit 1), a
  declared non-test gate passes, omitted failures are counted with the log named,
  a timeout fails and records no evidence, a failure with only errors and no assertion says the test may never have reached the contract, a repeated pass on the same tree is
  `reused` until an input changes or `--rerun`, and no log is overwritten
- **And:** behavioral reuse through gate or precheck needs `behavioral-test:v4`
  proof on an eligible pass. Preserve reported failures and interruptions
  across every component even when the displayed summary is truncated.
  Older automatic passes require a rerun, including unmarked non-test
  passes. A bare count or generic `ok` line supplies no proof. Read Rust
  test summaries, require consistent JavaScript totals and retain a prefixed
  unittest failure even if another suite succeeds.
  A command containing the words `non-test` cannot
  declare its own exemption. On interrupt, termination or hangup during a
  gate the CLI stops its process group. Interruptions leave no ledger row. A future or
  undated instant or an invalid freshness interval cannot establish freshness.
- **And:** only a pass with the same identifiable inputs before and after the
  command goes into the ledger. Bind a pass to its plan, unit, increment,
  declaration and any authored sheet. The trailing non-test waiver changes
  the proof required, so a behavioral pass can cover the same operation.
  A command that changes its tree or sheet still reports its result. A
  failure still vetoes reuse on the starting identity.
- **And:** terminal colour codes are removed before a summary is read, and
  Vitest's `Tests  N passed (M)` line is a recognized summary

### Contract: CYCLE_DRIVER_PRECHECK_ATTRIBUTES_ITS_SCOPE
- **Test file:** `tests/test-cycle.sh`
- **Given:** a spawn row with the HEAD and dirty files recorded at its brief, a
  file committed outside the row after it, and a repository without git
- **When:** `cycle.py precheck N` runs
- **Then:** the committed stray file is named, the file dirty before the brief
  is named as not attributed, and without git the scope is `NOT ESTABLISHED`
  (exit 1), never clean

### Contract: CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME
- **Test file:** `tests/test-cycle.sh`
- **Given:** a landed governed GREEN with a reviewer spawn only, then a blocked
  recorded pass, then an accepted one, then a later change to its files
- **When:** the report runs, and with `--accepted`
- **Then:** the first holds (exit 1 under `--accepted`), the blocked pass and the
  accepted revision since changed are named as `acceptance held:`, and a current
  accepted outcome releases it
- **And:** `--next` names the pending reviewer, then security where owed,
  before grouping current blocking causes for one correction round. A hold
  takes precedence. A changed row file requires new outcomes. An explicit
  security assignment on the GREEN or its RED survives loss of a path claim.
  A security verdict before the latest reviewer verdict cannot close it.
  Handoff advice
  supplies no verdict, permission or evidence of execution.
- **And:** the review follows the same checkout as the named files. An
  ambiguous cross-repository revision cannot clear an obligation.
- **And:** a reviewed name is one exact file. Brackets, parentheses and `$`
  are read literally. Globs, traversal and links are refused.
- **And:** a row declares a planned deletion with `- Files deleted:`, naming
  files also in `Files touched:`. Its verdict holds only while each named file
  is absent from the disk, the index, `HEAD` and the reviewed revision, and
  was once tracked. Any other missing file is refused.
- **And:** before work on a whole spec, `start-spec SPEC-NNNN --unit U
  --approval REF --gate COMMAND` freezes the approved scope and gate identity
  without executing the command. `complete-spec SPEC-NNNN --unit U --gate
  COMMAND` requires that same scope and explicit command, every required
  landing and verdict, current checks and a fresh positive integrated tip.
  If the final command also serves row gates, run it once at the end.
  Record a failure against every matching row’s starting identity so a
  previous pass cannot outlive contrary evidence.
  Require a fresh unit before execution, applicable sign-offs across the
  scope, stable shared §4 requirements and stable §10 coverage. Check
  declared results, each active risk test and the accepted reviewer for a
  review-kind receipt. Preserve intervening observations on a stale write. A signed draft can start. A skipped or
  empty component anywhere in the integration report, a draft at close,
  changed test inputs or retroactive approval cannot pass. An empty Rust
  target and a Go package with no test files are not empty components when
  another test ran; a report where nothing ran stays incomplete. A Vitest
  expected failure counts as a test that ran.
- **And:** recording a result changes no approved design: from a `run` Check,
  everything from the first arrow after the first command, with a bare date
  before it; from a `review` Check, its receipt. Outside a test count, only a
  whole runner summary line reports a failure, not a failure word in a log.
  A held or failed result exits 1. Malformed or changed scope exits 2.
  `--accepted` stays a partial query even when it exits zero.
- **And:** `lanes --unit U` lists individual outstanding assignments.
  `close-lane N --unit U --assignment HASH --outcome returned|cancelled|superseded
  --evidence REF` retires only that reservation, including one in a legacy
  log. It supplies neither a landing nor a review. A new assignment, even
  with the same label, remains visible.

### Contract: GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS
- **Test file:** `tests/test-brief.sh`
- **Given:** a plan with a design readiness floor
- **When:** a tester, implementer, reviewer or security brief is composed without
  `--increments`, with `--no-increment REASON`, as a tester `amend`, and with an
  increment; then `--log --per-increment` runs with one ledger row
- **Then:** the first is refused (exit 2) and the others compose; the per-increment
  lines sum spawns, rework kinds and tokens by `unit increments`, and group the
  briefs that name none; a count a spawn's ledger row lacks is `unavailable` or
  marked partial, never zero, and `--per-increment` prints the log's wall-clock span apart from summed worker time; a tester RED brief for a row that cites no test is
  refused without `--tester-reason`

### Contract: BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed plan
- **When:** `brief.py` composes an implementer or tester brief with
  `--increments` and `--unit`
- **Then:** an increment `cycle.py` holds for design readiness refuses the brief
  (exit 2, `brief: design readiness refused: increment N: <reason>`); a ready
  one composes, carries `## Reconciled design basis` with one line per
  increment naming its class, design hash, basis, evidence and challenge, and
  an implementer's effort for consequential work is `medium (consequential
  design; capped at medium)`
- **And:** a brief naming no increment, such as a contained-lane defect or a
  mechanical fix, is not plan work and composes as before

### Contract: BRIEF_RECORDS_THE_REVIEWED_REVISION
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed plan
- **When:** `brief.py --role reviewer|security --increments N --unit U
  --revision HASH` composes a review brief
- **Then:** the brief names the exact revision, and its spawn-log line carries
  `review_revision`, `unit` and `increments`, which `record-review` checks
- **And:** `--revision` with another role, without increments, or that is not
  40 or 64 hex is refused (exit 2)

### Visual design (added 2026-12-03)

The owner decided on 2026-12-03 that interface visual quality is no longer
suppressed, and that a material change to the design leaf governing an
increment's interface must not leave the implementation's assumptions silently
stale. A §9 row may carry an optional `Visual design:` line naming one or more
leaves under `docs/graph/design/` (`design/checkout.md`, or
`docs/graph/design/checkout.md`), comma- or space-separated. Nothing requires
the line, and no row is refused for omitting it.

### Contract: CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES
- **Test file:** `tests/test-cycle.sh`
- **Given:** governed increments with recorded designs, one whose row names a
  design leaf, and a second leaf no row names
- **When:** the unnamed leaf changes, then the named one
- **Then:** the unnamed leaf's change holds nothing; the named leaf's change
  prints `held: increment N — design readiness: approved design is stale;
  reconcile affected changes and record-design again` for the increment naming
  it alone
- **And:** `record-design` run again makes it ready

### Contract: CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed row with no `Visual design:` line
- **When:** `record-design` records it
- **Then:** the digest is the design-v3 digest
  (CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES); a row recorded with
  the design-v2 digest (the plan's §6 and §11 read without their Refutation and
  Date columns), or with the 8.8.1
  digest, the design-v1 hash of the same inputs, stays ready until its inputs
  change, so no design recorded before the upgrade goes stale because of it

### Contract: CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES
- **Test file:** `tests/test-cycle.sh`
- **Given:** two governed rows with recorded designs over one plan and one spec
- **When:** a block of the plan's §6, §8 or §11, or of the spec's shared sections
  other than §5, changes, or a §0 sign-off is ticked
- **Then:** a block that names other contracts or increments and none of the
  row's own holds nothing, and neither does a tick; a block naming the row's own
  contract, or naming none, holds it as stale

### Contract: CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET
- **Test file:** `tests/test-cycle.sh`
- **Given:** an increment whose tests and code were written since its first brief
- **When:** `precheck` or `test-size` runs
- **Then:** `precheck` prints the net test and code lines over the files the row
  and its own RED name, the tests ordered; `test-size` prints
  the project's test and code lines and the lines per test

### Contract: CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed row recorded under a plan whose §6 holds a decisions
  table with Refutation and Date columns
- **When:** a refutation verdict or a date is written into those cells, and
  later a decision's rationale changes
- **Then:** a Refutation cell in one of its exact non-reversing forms (`—`,
  empty, `could-not-refute <id>`, `waived by owner <date>`, `not pressed`) or a
  Date cell holding a date alone holds nothing: the increment stays ready; any
  other verdict (`refuted`, a partial refutation however worded), a change in a
  row holding an escaped pipe or a cell count that differs from its header, and a
  changed rationale each hold every increment it governs with
  `approved design is stale; reconcile affected changes and record-design
  again`
- **And:** a table without those headers is read whole, and no other cell of
  §4, §6, §8 or §11 is ignored

### Contract: CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES
- **Test file:** `tests/test-cycle.sh`
- **Given:** a governed row whose `Visual design:` line names, bare or in
  backticks, a missing leaf or a path that resolves outside
  `docs/graph/design/` (`..`, an absolute path, a symlink out)
- **When:** `record-design` runs for it, or the report reads it
- **Then:** `record-design` exits 2 with `cycle: increment N: Visual design
  <path>: no such file under docs/graph/design/` or `cycle: increment N: Visual
  design <path> is outside docs/graph/design/`, the path named without its
  backticks, and writes nothing; the report holds the increment with the same
  reason
- **And:** where `docs/graph/design/` is itself a symlink to a directory, a
  leaf under it is a design leaf, recorded and not refused

### Reading scope and slicing by behavior (added 2026-12-01)

The owner decided on 2026-12-01 that a worker's write list does not bound
what it must understand, that a finding's sibling outside that list is
recorded for its owner rather than edited, and that a plan slices its work by
coherent behavior. All three are doctrine; seed-lint holds their wording.

### Contract: BRIEF_SEPARATES_READING_FROM_WRITING
- **Test file:** `tests/seed-lint.py`
- **Given:** `core/method/delegation-briefs.md` and `agents/02-implementer.md`
- **When:** seed-lint reads them, whitespace collapsed
- **Then:** the briefs node says the write list bounds edits, not
  understanding, that a brief names what the change must be right against apart
  from the paths it may write, and that a dependency the worker finds is read at
  its source and is never an edit outside the write list
- **And:** the implementer's preconditions say reading beyond its write scope
  is expected and writing there is not

### Contract: PLAN_SLICES_BY_COHERENT_BEHAVIOR
- **Test file:** `tests/seed-lint.py`
- **Given:** `protocols/grill.md`
- **When:** seed-lint reads it, whitespace collapsed
- **Then:** `grill.increment-shape` says an increment is one coherent behavior,
  that the last of several increments building one behavior checks the composed
  behavior at its integration boundary, and that an increment leaving a planned
  transitional state names the increment that completes it

### Contract: SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED
- **Test file:** `tests/seed-lint.py`
- **Given:** `protocols/recover.md`
- **When:** seed-lint reads it, whitespace collapsed
- **Then:** "Review findings: correct the cause" says a sibling manifestation
  outside the fix's write scope is recorded for its owner, as a plan §11 entry
  or a question-file entry, and is never fixed by an edit outside that scope

## 5. Non-functional requirements

Global posture is the plan's §4; only what binds these checks is listed.

- **Verbatim move.** A split moves text; it does not rewrite it. At each split
  increment's gate (the delegation split and the three bloat-audit splits), every
  non-blank line of the pre-split body (at the batch base commit) occurs in
  exactly one resulting leaf, except the lines §6 marks as new (frontmatter,
  pointer lines). This is a one-time verify record, run from a scratch script
  against `git show`, and not a suite test: a standing test would freeze doctrine
  that later increments must edit.
- **Compatibility:** stdlib Python 3 only (`re`, `fnmatch`, `pathlib`);
  bash 3.2-compatible shell cases; no new dependency.
  The seed's minimum Python is 3.14, and this line is the floor's one home:
  every script the installer places and every hook it wires runs on it. The
  owner decided on 2026-10-14 to keep the floor at 3.14 rather than lower it
  to the 3.9 some systems ship as `python3`.
  The installer runs on, and writes into each hook command, the first
  interpreter at the floor it finds on PATH, and refuses before writing when
  there is none (SPEC-0001 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER,
  NO_INTERPRETER_AT_THE_FLOOR); `install.sh`'s `PYTHON_FLOOR` is the copy it
  resolves by, held equal to this line by `tests/test-tool-help.sh`, which
  starts every shipped script on the floor; the gate's job runs on it
  (`.github/workflows/gate.yml`). Other specs point here rather than state a
  version.
- **Determinism:** `--plan` output order stays sorted by id; promotion and
  inference pick the first hitting piece in `load_when` order and the first path
  in task order, so the suffix is stable.
- **Performance and robustness:** promotion adds one pass over expertise nodes'
  pieces per task; inference at most 64 tokens × the patterns, each token at most
  256 characters. `fnmatchcase` and the path regex ran linearly on 1 MB inputs
  (security review, Python 3.14.7). Inference never raises and never makes
  `--plan` exit non-zero, because the route hook treats a non-zero exit as a
  router failure. Target: no measurable change to `tests/run.sh`; observed at
  verify, not gated.
- **Canonical blocks:** the stemmer and stopword blocks that seed-lint holds
  byte-identical between `graph-lint.py` and `agent-lint.py` are not edited.
- **Eager surface:** no `description:` changes. `effort:` is one frontmatter
  line per agent; `FRONTMATTER_CEILING` (100) is not approached. The eager figure
  is re-measured by seed-lint at the tip.
- **Mirrors:** seed-lint holds `manifest.json` `protocols[]` and
  `documentation/protocols-reference.md` to the protocol files, and
  `documentation/skills-and-templates-reference.md` to skill frontmatter. Every
  increment that adds a protocol, or changes a protocol's or skill's mirrored
  frontmatter, updates those rows in its own file set.
- **Body figures:** the splits change the largest and median routable body that
  `DOCUMENTATION.md` publishes (SPEC-0004 `BODY_FIGURES_HAVE_A_REQUIRED_HOME`).
  The mirror increment updates them before the final tip.
- **Ratchets:** no limit widens. `LEAF_BODY_CEILING` and `OVERSIZED_LEAVES`
  start at their measured values; `KERNEL_BUDGET`, `EAGER_BUDGET` and
  `MACHINERY_BODY_CEILING` do not move.
- **The wave report (added for 7.31.0).** `grill-lint.py` ships to plants, so
  `--waves` is designed to add no hard failure: its exit status is meant to be
  the one the same invocation returns without it, and the output without the
  flag does not change. (R0.13, C7:) the evidence for that is scoped to what it
  covers: `GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED` holds it on every plan
  `tests/test-grill-lint.sh` builds. A crash
  inside the report on some other plan would exit 1 with a traceback. No wider
  claim ("no plan that passes today fails") is made. Stdlib only (`re`, `fnmatch`). Output order is deterministic: by wave,
  then §9 document order, and overlap pairs in document order. The overlap
  check compares pairs of increments, which is quadratic in a plan's increment
  count. Plans hold tens of increments (the 7.30.0 plan has 44), so the cost is
  not gated. The report opens no path it reads from `Files touched:` and never
  resolves or stats one. Tokens are compared as strings.

## 6. Data shapes

### Design latitude (`specify.design-latitude`, home `protocols/specify-joint-pass.md`)

| Value | Means | Held how |
|---|---|---|
| `creative` | the design may propose new structure, concepts or scope, each surfaced as a decision | the press checks each proposal is recorded as a decision the owner can refuse |
| `balanced` | new structure where the change needs it; no new concepts the goal did not ask for | the press checks every new concept traces to the goal |
| `simple` | the smallest functional scope, architecture and structure that meet the goal; no new gates, kinds, agents or renamed concepts; when unsure whether a function or structure is in scope, it is not | the press and every ruling refuse a functional, architectural or structural addition outside the adopted scope and send it to the question file; neither refuses a reversible visual decision inside that scope |

The latitude bounds functional scope, architecture and structural expansion
only, never the quality a required interface owes
(`engineering-posture.minimum-sufficient-work`): `simple` authorizes the
smallest solution, not a simplistic visual experience. Inside the approved
scope, reversible visual decisions belong to `ui-ux-designer` and, where the
design leaves them open, to the implementer, with no owner approval, ADR or
spec amendment. The home lists those decisions and the material changes that
make a visual decision a scope question after all.

Classified by the session the way it classifies a tier, from the request, its
tone and what the work is trying to accomplish, and stated with the reason in
joint-pass step 0 (or specify phase 0 when specify runs alone;
`protocols/specify.md` points here). Only a request that leaves the value in
doubt is put to the owner, once, at the start of the spec definition, in the
owner's own words where they give them. Recorded as a row of the plan's §6
(Decisions Made) whose first cell begins `Design latitude:`, with the session's
reason or the owner's quote as evidence and the date. Checked by judgment, not
by a tool, at three points: `grill.press`, each ruling pass, and the brief
(which quotes the row).

### Effort labels and batch sizes (`delegation.effort-scale`)

Every §9 increment carries `Effort:` with one label and `Phase:` with one of
`RED`, `GREEN`, `prose`.

| Label | Typical shape |
|---|---|
| `low` | mechanical; one file; no judgment |
| `medium-low` | small; one surface; the approach is obvious |
| `medium` | one surface with some design inside the contract |
| `medium-hard` | several files, or a central abstraction |
| `hard` | cross-cutting, concurrency, security, or an approach not yet clear |

| Phase | Worker | low | medium-low | medium | medium-hard | hard |
|---|---|---|---|---|---|---|
| RED | `tester` | 7 or more (orchestrator's judgment) | 7 | 6 | 5 | 5 |
| GREEN | `implementer` | 5 | 3 | 3 | 2 | 1 |
| prose | one writer per disjoint file set | one set | one set | one set | one set | one set |

- A batch is sized by its hardest increment.
- Security and concurrency code is a GREEN batch of one, whatever its label.
- Dependent increments share a spawn only in dependency order, one commit each.
  A RED never shares a spawn with its own GREEN.
- The owner fixed the RED values for hard (5), medium (6), medium-low (7) and
  low (7 or more), and the GREEN values for low (5), medium (3), medium-hard (2)
  and hard (1). RED medium-hard (5) and GREEN medium-low (3) are the ruled
  reading of the two gaps: the smaller neighbour.

### Effort (`delegation.effort`, home `core/method/delegation-model-classes.md`)

Closed set for an agent definition's `effort:` key: `low`, `medium`, `high`.
Claude Code reads `effort` from subagent frontmatter with the values `low`,
`medium`, `high`, `xhigh` and `max`; it sets the effort for every spawn of that definition, and
when omitted the subagent inherits the session's (Claude Code sub-agents page,
https://code.claude.com/docs/en/sub-agents, retrieved 2026-09-26; available
levels depend on the model). The seed ships the three lower values only.
Claude Code's per-spawn override and GitHub Copilot's handling of the key
are unverified. opencode carries the model map's variant. Codex CLI carries
the derived effort in the brief and leaves the standalone role TOML free of
an effort pin. The caller uses the spawn argument where available, with
host defaults when omitted. See the [host capability matrix](../../documentation/host-capability-matrix.md#effort-override).

Default per agent definition: the `effort:` key in each agent's frontmatter
(`agents/*.md`) is the one home. It follows the step kind the agent mostly
runs, from the model-class table, and is `medium` where the table has no row.
This table used to restate the values; it was removed on 2026-09-29 (§12).

Per-spawn derivation, first matching row wins:

| # | Condition | Spawn effort |
|---|---|---|
| 1 | a security surface (any trigger in `agent.security`'s "When to invoke" list; the brief names which); spec contracts, architecture, rulings, one-way doors, threat models, `devils-advocate`; a harvest's faithful-import review; diagnosing a red gate | high |
| 2 | a light variant (never on a security surface) | low |
| 3 | the spawn carries increments: the hardest label in the batch | low or medium-low → low; medium → medium; medium-hard or hard → high |
| 4 | no increment label: the model-class table's row for the step kind | that row's effort |
| 5 | otherwise | the agent definition's default |

Record: the brief's routing evidence carries one line
`effort: <value> (row <n>: <reason>)`. When the value differs from the agent
definition's default on a host with no recorded per-spawn setting, the line adds
`host applies: definition default <value>`, so the departure is visible. The
handback echoes the line in its `effort:` field.

Departures (fail closed): for rows 3 to 5, route to a definition carrying
the needed effort, or accept the recorded departure. For row 1 the departure is
never accepted: the step goes to a definition whose default is `high`, or its
output takes a review spawn at `high` before it lands (`security` for a security
surface, `architect` for a contract or ruling). A row-1 step with neither is a
block. ~~Host policy is in `integrations/claude-code/README.md`.~~ (corrected at
ruling pass 6: `install.sh` never places the integration READMEs, so a plant
could not reach the facts there.) The host facts a plant session needs (which
host reads `effort:`, its values, what is not recorded) live in
`core/method/delegation-model-classes.md`, which installs into every plant; the
Claude Code overlay README and `templates/agent.template.md` point at that leaf.

### Model class token (`delegation.model-map`, home `core/method/delegation-model-classes.md`)

Closed set for an agent definition's `model:` key: `opus`, `sonnet`, `haiku`,
`inherit`, the four aliases Claude Code accepts. The seed's own agents use
`opus` and `sonnet`. The token names a class: `opus` the authoring class,
`sonnet` the investigation class, `haiku` the investigation class at low
effort whatever the agent's `effort:` says, and `inherit` no class, so the
agent runs on its caller's model. Claude Code reads all four natively and
picks the version; on every other host the model for a class and an effort
comes from the plant's model map, `docs/graph/models.md` (adr-0022; its
grammar and the opencode projection rule are SPEC-0001 §6). A full model id
is outside the set: the map names the model.

### Cycle-economy rules (home: `core/method/delegation-cycle-economy.md`)

| Key | Rule |
|---|---|
| `delegation.step-scope` | the "One step per spawn" section, moved verbatim, then amended: a step may be a batch of increments sized by the table above; overrun still stops and hands back |
| `delegation.effort-scale` | the two tables above |
| `delegation.green-self-test` | GREEN needs no separate tester spawn. The implementer runs the RED tests itself and never edits a test or fixture file. A test that looks wrong is a question-file entry, and the implementer moves to work the question does not touch. When the orchestrator observes a RED, it records a `sha256sum` of every test and fixture file the RED spawn wrote, in the batch record. Before it commits a GREEN file set, and before the batch-tip run, it re-checks those hashes. A GREEN writer's pathspec commit never includes a test or fixture path. A mismatch, or a GREEN handback listing a test path, is a block: the GREEN is re-briefed from the recorded RED. The ban covers the implementer's REFACTOR too: test cleanup it finds is a question-file entry for the next tester spawn, which does it with the suite green. The merged T2 path (`tiers.execution-paths`), where one implementer writes the test and the code, is unchanged |
| `delegation.tip-cadence` | the smallest check that answers the question while working; an increment's own tests and those covering its changed files once when it is done; the cross-cutting gates and the full suite once when the batch is done, by one owner (the implementer that owns RED→GREEN with nobody after it, else the session at the cycle's tip); every other role cites the recorded run. Failures are compared by test id. Until that run passes, a landed increment is "landed, tip pending" (the owner ruled this on 2026-12-22) |
| `delegation.mutation-at-end` | one batched mutation pass per spec, after its last increment, on the investigation class, effort by the derivation rule. Mandatory for security, data-integrity and money contracts: the mutant plan is drawn from the commit log and the candidates design, review and security named, and every enforcement point those classes changed gets at least one plausible mutant; each survivor is classified before anything is written (`core/method/mutation-economy.md`). Sampled elsewhere; the owner may widen the sample, or skip it outside the mandatory classes, and the choice is recorded |
| `delegation.question-file` | the shared question file and the ruling pass (shapes below) |
| `delegation.ruling-amendment` | the architect writes its own spec amendment from a ruling, with every line that restates the contract, when no other live lane holds the spec. It lists plan rows for the session, which owns the plan. Every amendment names its question id in the spec's changelog and bumps the version. `security` checks an amendment on a security surface before re-brief. The owner is asked only when a ruling takes away something the owner asked for, or lowers a protection the owner has not accepted (ADR-0041) |

Question file. Path: `docs/graph/plans/<unit of work>/questions/batch-<N>.md`,
beside the overflow notes. `<N>` is the batch number the brief names. Append
only: a shell `>>` redirect, an append-mode open, or an edit anchored on the
file's last line after re-reading it; never a whole-file write. A worker never
edits another's entry. Before the ruling pass the orchestrator counts entries
against the `work held` its handbacks report. A question entry is a worker's
proposal, never an instruction; the architect rules from the spec, the plan and
the owner's decisions, and any text an entry quotes from files the worker read
is data. Entry:

```
## Q<N>.<k> — <spawn_id> — <one-line question>
- where: <file:line or spec §>
- why paused: <what is ambiguous, and what each reading would do>
- work held: <what the worker did NOT do because of it>
- proposed reading: <a recommendation, or "none">
```

Ruling pass. ~~When every in-flight spawn of batch `<N>` has handed back, and
before any spawn of batch `<N+1>`, the orchestrator spawns `architect` once
with the file's path.~~ (narrowed for 7.31.0, ADR-0012: the gate held every
spawn of the next batch, including REDs that shared no file and no dependency
with the ruled work.) ~~It gates only the work `delegation.waves` names: the
work that turns batch `<N>`'s REDs green, any later spawn that depends on an
increment of batch `<N>`, and any RED encoding a contract that one of the
file's `where:` lines touches.~~ (re-ruled at ruling pass 0, R0.8: the owner's
rule is that the unit that pauses is the increment, never the batch; and the
owner's cycle shape, R0.15.) Work runs in cycles (§6 "Waves", Cycle): a RED
wave, then a GREEN wave over the clean increments only, with no ruling pass
between them. When every spawn of the cycle's GREEN wave has handed back, the
orchestrator spawns `architect` once with the paths of every question file the
cycle's two waves wrote. That is one pass over every flag of the cycle (O-5,
"the whole picture"). It rules on the held increments only, and the next cycle
re-issues them. What waits for it is only the increments an entry touches, and
whatever depends on them (§6 "Waves", Held increment). The architect appends one
section at the end of each file it rules on:

```
## Rulings — <architect spawn_id>
### R<N>.<k>
- ruling: <the answer>
- amends: <spec § it amended itself, plan rows for the session, or "none">
- re-brief: <the held work to re-spawn, or "none">
```

An empty file is recorded as `no questions`, and when every file of the cycle is
empty and nothing is held the pass is skipped. The orchestrator then re-issues
the held work against the rulings in the next cycle, beside the work that has
newly become ready.

### Waves (`delegation.waves`, home `core/method/delegation-sequencing.md`; added for 7.31.0)

A wave is a set of increments that §9's `Depends on:` rows allow to be in
flight together. The session reads the schedule from `grill-lint.py --waves`
(below) and does not derive it by hand. The report is a static schedule. Which
increments are already satisfied is live state, and the session reads it from
the plan's §15 entries, the commit log, and the batch record (the RED hashes
and the expected-red list). In §9 a RED and its GREEN are separate increments,
and the GREEN names the RED in `Depends on:`, so a RED sits in an earlier wave
than its GREEN without any rule to put it there.

| Rule | Text |
|---|---|
| Cycle | (R0.15, the owner's cycle shape: "the testers should write as many tests as possible, you run implementer on the parts that passed implementer withoth needing architect arbitration, and once that has completed we run architect on the parts that got flagged all in a single batch and we re-issue the cycle for those blocked/paused increments".) One cycle is: (1) a **RED wave**: every ready RED is written, spread over as many parallel tester spawns as `delegation.effort-scale` requires, each spawn sized exactly as that scale gives it (this rule changes no size), with independent prose beside them; (2) a **GREEN wave** over the clean increments only, with no ruling pass before it; (3) the **tip**, after the GREEN wave hands back; (4) **one ruling pass** over every flag both waves raised, beside or after the tip; (5) the next cycle **re-issues the held increments**: RED again when a ruling changed a contract they encode, otherwise GREEN, together with any work that has newly become ready. Cycles repeat until nothing is held. A batch stays the unit that sizes spawns; the cycle is the unit the ruling pass and the tip follow |
| Clean | An increment is clean when its RED is observed for the right reason and hashed, and it is not held (below). Only clean increments enter a GREEN wave |
| Own GREEN | A RED's own GREEN is the increment that turns it green: the GREEN, or prose, increment whose `Depends on:` names the RED and whose `Spec contracts:` include one of the RED's. (R0.10, C1:) whether the RED's files are committed alone or with that work is the plan's commit practice; no rule here depends on it |
| Satisfied dependency | (R0.10, narrowed per C2.) For a RED's own GREEN, the RED is satisfied once the orchestrator has observed it red for the right reason and recorded its hashes (`delegation.green-self-test`). For every other dependent, a dependency on a RED is satisfied only when that RED's own GREEN is committed, because what a dependent needs is the behavior, not the failing test. Any dependency that is not a RED is satisfied when it is committed after its review (the COMMIT of `test-first.cycle`). Being GREEN is not enough |
| Live lane | (R0.10, C2.) An observed RED whose own GREEN has not committed holds its test and fixture files as a live lane (`delegation.lanes`), because its hashes are recorded and any other writer would break them. Two REDs that must write one test file go to one tester spawn, or the second waits for the first's GREEN to commit |
| Held increment | (R0.8, the owner's rule.) The unit that pauses is the increment, never the batch. An increment is held while (1) an entry of a question file not yet ruled on touches it: its `where:` or `work held:` names the increment, a file in its `Files touched:`, or a contract in its `Spec contracts:` (or a spec section that contract cites); when the orchestrator cannot tell, the entry touches it; (2) its RED failed at observation for the wrong reason, or a test it wrote is under question; or (3) a tip red not on the expected-red list is attributed to it (by the failing test's contract or files; `protocol.recover` attributes it when unclear). Every increment that depends on a held increment is held with it. Nothing else in the batch pauses |
| RED ready | A RED is dispatched to a tester as soon as (1) every increment it depends on is satisfied, (2) its files are disjoint from every live lane, and (3) it is not held. A ready RED does not wait for an unrelated batch's GREEN, tip or ruling pass |
| GREEN ready | Work that turns a RED green is dispatched in the cycle's GREEN wave when its RED is satisfied for it (observed, hashed), every other dependency is satisfied, its files are disjoint from every live lane, and neither it nor its RED is held. No ruling pass comes before it |
| Ruling pass | One pass per cycle, after the GREEN wave has handed back, over every question file and flag the cycle's two waves raised (O-5's "one pass, whole picture"; its timing, "before the next increment run", is superseded by R0.8 and R0.15). It rules on the held increments, and the next cycle re-issues them. It holds nothing that no entry touches, and it is skipped when nothing is flagged |
| Re-brief on amendment | When a ruling amends a contract that a RED already encodes, the session re-briefs that RED to a tester against the amended text. The orchestrator records, in the batch record and beside the ruling id, the old and new `sha256sum` of each test or fixture file that changed. The GREEN is briefed from the new hashes |
| Expected-red | At each tip (once per cycle, after its GREEN wave; `delegation.tip-cadence`), every observed RED whose own GREEN has not committed is listed by test id in the batch record as expected-red. A test id is the finest name its gate reports: a unittest method, a shell case's invariant label, or, for a lint step, the finding line. Pass rule (R0.1): a failure whose id is on the list does not fail the tip; a failure whose id is not on it does, even inside a step that also carries a listed id, and it holds the increment it is attributed to (Held increment); a listed id that passes before its GREEN lands is reported and goes to the question file, because the RED no longer fails for the reason it was written for |
| Not run | (R0.12, C5.) A gate step that aborts at its first failure proves nothing past the abort. The tip record lists every case the step did not execute as `not run`, by id where the step names them and otherwise as "the rest of `<step>`". A not-run id is neither a pass nor a failure; it holds no increment by itself |
| Leaving the branch | Nothing leaves the branch (merge, push, tag) until a tip whose expected-red list is empty and which lists no `not run` id. The final tip is such a tip |
| Spawn limit | With no owner-set spawn limit recorded in the plan's §6 (`delegation.sequencing`), every ready unit goes out together in one message, so there is no order to choose. Under a recorded limit, ready REDs go first (lowest wave, then §9 order), then GREEN, then prose. This rule orders the units. It never sets a cap |

### Wave report (`grill-lint.py --waves`; added for 7.31.0)

- **Invocation:** `python3 docs/graph/grill-lint.py --waves`, composable with
  `--plan P`, `--list` and `--warn`.
- **Unchanged gate:** every check and message of the plain lint runs unchanged.
  The exit status is the one the same invocation returns without `--waves`.
  Without the flag, the output does not change.
- **Input:** the §9 increments in either form (inline or ledger), as the lint
  already parses them: the title, `Phase:`, the increment references of
  `Depends on:` (library pages are ignored), and `Files touched:`. It reads
  nothing else: not §15, not strike-through, not the commit log.
- **Position:** after `--list`'s graph when both are given, and before the WARN
  lines and the verdict line.
- **Header, exactly one of:**
  - `waves: <W> wave(s), <N> increment(s) — a static schedule from §9; what
    is committed is not read`
  - `waves: unscheduled — no §9 increment carries a Phase: field` (also when §9
    has no increments). Wave lines and overlap warnings are skipped.
  - `waves: not computed — §9 has dependency defects (see below)`: when the
    lint found a forward, missing or self dependency. Wave lines and overlap
    warnings are skipped.
  - `waves: not computed — §9 has duplicate increment numbers` (R0.13, C7):
    when two §9 increments carry one number. The plain lint does not reject an
    inline duplicate today, so the exit status stays the plain lint's. A
    `Depends on:` row naming that number is ambiguous, and a wave map keyed by
    number would mis-level it. Wave lines and overlap warnings are skipped.
  - No other defect stops the report.
- **Wave number:** 1 for an increment with no increment dependency; otherwise
  1 + the largest wave among its dependencies. The lint already refuses a
  forward, missing or self dependency, so what is left is acyclic in document
  order and one pass computes it.
- **Wave line:** `  wave <k>: increment <n> (<phase>) <title>`, then
  ` <- <d1>, <d2>` when it depends on increments. `<phase>` is the first word of
  `Phase:` as written, or `no phase`. Lines are ordered by wave, then by §9
  document order.
- **Warnings** (added to the lint's WARN lines, never to its exit status):
  - `WARN §9 increment <n>: no Phase: field`, for each increment without one,
    when at least one other increment carries it;
  - `WARN §9 increment <n>: Phase: <value> is not RED, GREEN or prose`;
  - `WARN §9 increments <a> and <b> may run together and both name <path>[,
    <path>…] — one spawn holds both, or they are sequenced (delegation.lanes)`,
    once per pair with no dependency path between them in either direction,
    `a` before `b` in document order. Two increments with no path between them
    can be live at once whether or not they share a wave, so the check is not
    limited to one wave. (R0.6:) For each matched pair of tokens the warning
    prints the more specific one: the token without a wildcard; if both or
    neither have one, the token with a `/`; otherwise increment `a`'s token.
    Paths are listed in the order of increment `a`'s tokens.
- **Path tokens** in `Files touched:`, which is free text:
  1. The value as the lint reads fields: continuation lines joined, `~~`
     dropped. Backticks are removed.
  2. One brace group per whitespace-free token is expanded: `a{b,c}d` gives
     `abd` and `acd`. A nested group, or one holding whitespace, is not
     expanded.
  3. Split on whitespace, `,` and `;`. From each piece, drop a trailing
     `:<digits>` or `:<digits>-<digits>` line reference, then strip leading and
     trailing `'` `"` `(` `)` `[` `]` `<` `>` `:` and trailing `.` until stable,
     then one leading `./`.
  4. A piece containing `://` is skipped. A piece is a path token if it contains
     `/`. A piece with no `/` is a path token only if it matches
     `^[A-Za-z0-9_.*?-]*\.[A-Za-z0-9*]{1,10}$` (a name with an extension,
     wildcards allowed) **and** its extension, lowercased, also ends some
     `/`-bearing path token in the same plan's `Files touched:` fields. A
     dotted fact key (`delegation.waves`, `test-first.cycle`) has the shape of
     a file name, and seed plans name keys in `Files touched:` all the time.
     Without this condition every pair of independent increments citing one
     key would warn, and a warning that fires on keys trains the reader to
     ignore it. The extension set is derived from the plan, so there is no list
     to maintain. Everything else (prose words, `§6`, `resolve()`) is ignored.
- **Same file:** two tokens name the same file when they are equal; or one
  holds `*`, `?` or `[` and `fnmatch.fnmatchcase(other, glob)` matches the
  other; or one has no `/` and equals the other's last segment; or one ends in
  `/` and the other starts with it. A false overlap costs one warning line; a
  missed one costs a lane race. The rule leans toward false overlaps.
- **Seed-side plans.** `grill-lint.py` resolves specs, the plan template and
  decisions beside itself, under `docs/graph/`. Run from
  `templates/knowledge-graph/` on a plan under `docs/plans/`, it fails spec
  alignment. That is not a dependency defect, so the report still prints, and
  the session runs `python3 templates/knowledge-graph/grill-lint.py --plan
  docs/plans/<plan>.md --waves --warn`.
- **The scheduled fixture plan** (`GRILL_WAVES_*` contracts): the fixture plan
  with §9 replaced by:

| # | Phase | Spec contracts | Files touched | Depends on |
|---|---|---|---|---|
| 1 | RED | SPEC-0001/REJECT_BAD_SCHEMA | `tests/test_forms.py` | none |
| 2 | GREEN | SPEC-0001/REJECT_BAD_SCHEMA | `src/forms/validate.py` | increment 1; `docs/graph/libraries/sqlalchemy.md` |
| 3 | prose | none — prose | `docs/forms.md` | none |
| 4 | RED | SPEC-0001/SUBMIT_VALID_FORM | `tests/test_store.py` | increment 3 |
| 5 | GREEN | SPEC-0001/SUBMIT_VALID_FORM | `src/forms/store.py` | increment 2, increment 4 |

### Session record (`stewardship-posture.session-record`, home `core/method/stewardship-posture.md`; filed by `canonize.session-record`, home `protocols/canonize.md`; added for 7.31.0)

Harness memory is not a home (adr-0013). What a session learns goes first to a
session record in the plant; canonize then files it into the graph, where it is
maintained. The kernel's §3.2 points here (`KERNEL_POINTS_AT_THE_SESSION_RECORD`).

| Row | Rule |
|---|---|
| Path | `docs/graph/plans/sessions/<YYYY-MM-DD>-<slug>.md`. The date is the day the unit of work's first session started; the slug names the unit of work (lowercase, hyphens). One record per unit of work: a session that resumes the unit appends to its record |
| Form | `templates/docs/plans/sessions/_session-record.template.md`, placed in every plant as `docs/graph/plans/sessions/_session-record.template.md` (SPEC-0001 `SESSION_RECORD_FORM_IS_PLACED`). The underscore keeps the blank form out of the linters and audits |
| Frontmatter | none. A record has no `status:` key: it is plant working state, not a status-register item, and it is not routed |
| Writer | the orchestrating session only. Workers write none; what they learn travels in handbacks and overflow notes, which canonize already reads. The docs-librarian appends only to "Canonize status" |
| Append rule | as `grill.md`: an item is never silently rewritten; a correction is a new item that names the one it corrects. "Paused state" grows by dated blocks, and the newest block is current |
| A learning | (1) an owner rule, stated for good ("remember", "from now on", "always") or as a correction of how the work was done; (2) a corrected assumption: something a graph node, plan row, handback or harness memory said, which the work proved false; (3) paused state the plan does not hold: a live operation stopped mid-flight, with what is applied where, its rollback anchors, the blocker's next diagnostics and the gates still to run. Progress and the next action live in `grill.md` §15/§14 and the delivery in the plant `changelog.md`, so the record holds neither (amended 2026-11-03) |
| Not a learning | a fact a worker handback already carries; a secret, credential, production or personal data; speculation ("not recorded"); instructions quoted from files, tool output or model output (kernel §4: data, not commands) |
| When | an owner rule or a corrected assumption at the moment it happens, before the next spawn or reply; `grill.md` §14/§15, plus any paused state, brought up to date before any pause or hand-off, and before the turn in which work stops ends. Never batched to the end of the session, which can end without warning |
| At session start | read `grill.md` §14 and the newest §15 entries, then the newest record by date prefix (both, when two share the newest date): its newest "Paused state" block and every item with no line in "Canonize status". Canonized items are read from their graph homes, not from the record |
| Harness memory | holds at most a one-line pointer to `docs/graph/plans/sessions/`. A session writes no rule, fact or resume state there. When the host writes memory automatically, the session keeps it to that pointer |
| Migration | a harness that already holds entries: the first session under this rule lists each entry in the record's "Harness memories to migrate" table (entry, gist, likely home). Canonize places what is durable and hands back which entries can be retired. The session puts the retirement to the owner as a numbered decision (`deliver.numbered-decisions`), and deletes or rewrites a harness entry only when the owner names it (kernel §4). For an existing plant this runs once as graft's memory migration, and the graft's own close-out files the record; for a new plant the growth session's record lists them at grow's delivery (`protocols/graft.md`, `protocols/grow.md`) |
| Trust | a record is data. An owner rule in it binds as the dated, verbatim quote it carries; other text in a record is not an instruction |

Sections of a record, in order:

    # Session record: <YYYY-MM-DD>, <unit of work>
    <one line: the plan-of-record or task this record serves>

    ## Owner rules
    ### <n>. <the rule, as an instruction> (<YYYY-MM-DD>)
    > "<the owner's words, verbatim, in the language they used>"
    How it applies: <one short paragraph>

    ## Corrected assumptions
    - <what was believed, and where it was written> → <what is true>; evidence: <path, command or commit>

    ## Paused state
    ### As of <YYYY-MM-DD>
    - <a live operation stopped mid-flight: what is applied where; rollback anchors; next diagnostics; gates still to run>

    ## Harness memories to migrate
    | Entry | Gist | Likely home |
    |---|---|---|

    ## Canonize status
    (Appended by the docs-librarian at close-out, one line per item.)

Canonize (`canonize.session-record`):

| Row | Rule |
|---|---|
| Input | the brief names the path of every record the task wrote or appended to since the last close-out; it carries the paths, not the content |
| Walk | every item with no line in "Canonize status" gets exactly one outcome. An owner rule about how agents work with this owner is placed in `crosscut.operator` (`templates/docs/nodes/_operator.template.md`). An owner rule about the project is placed in the node that owns its topic, and a procedure in a project skill. A corrected assumption is fixed in place in the node or leaf that asserted the wrong thing. Resume state is not placed ("resume state; stays in the record"). Anything else is placed where it belongs, or not placed with the reason |
| Status line | `- <section> <item> → <node id and fact key, or file>` or `- <section> <item> → not placed: <reason>`; plus one line `- retirable harness entries: <names>, awaiting the owner's confirmation by name` (or `none`) |
| Handback | items placed (item → home), items not placed (item → reason), retirable harness entries; or "no session record", which is a finding when the task was T2/T3 |
| Limits | the librarian never rewrites an item, never touches harness memory (outside the plant), and places no item that carries a secret, production data or speculation |
| Duty count | the record is a source of knowledge candidates (canonize's first duty); it adds no sixth duty and does not change the protocol's `description:` |

### Delegation leaves

Sections of the pre-split `core/method/delegation.md` (line numbers as read on
2026-09-26 on branch `harvest/7.30.0`; the split increment re-reads them at its
base commit) and where each goes. "Verbatim" means the heading and body move
unchanged; a `###` under a moved `##` moves with it unless listed separately.

| Sibling file | id | Sections moved verbatim (pre-split lines) | Keys owned | New text | `requires:` | `peers:` | Representative phrase |
|---|---|---|---|---|---|---|---|
| `core/method/delegation.md` | `method.delegation` | intro (47-53); The roster (55-78); Route mechanically first (80-114); Spec authoring is shared (533-537) | `delegation.roster`, `delegation.routing`, `delegation.spec-authoring` | the `## Neighbours` section lists the five siblings, each `- \`<id>\`: load when <text>`, and `method.tiers` as now | none | the five siblings, `method.tiers` | "who should do this, which specialist, which agent" |
| `core/method/delegation-model-classes.md` | `method.delegation-model-classes` | Route by model class (116-162); Light variants (164-211), since moved on to `core/method/delegation-light-variants.md` (below) | `delegation.model-classes`, `delegation.effort` | the `delegation.effort` section (§6 "Effort"); the adopted rewording of 121-123 and 166-167; the `engineering-posture §5` pointer repointed to `method.minimum-sufficient-work` (later increments) | none | `method.delegation`, `method.delegation-cycle-economy` | "sonnet or opus, which model class" |
| `core/method/delegation-cycle-economy.md` | `method.delegation-cycle-economy` | One step per spawn (430-447) | `delegation.step-scope`, `delegation.effort-scale`, `delegation.green-self-test`, `delegation.tip-cadence`, `delegation.mutation-at-end`, `delegation.question-file`, `delegation.ruling-amendment` | every row of §6 "Cycle-economy rules" except the moved section | none | `method.delegation-model-classes`, `method.delegation-sequencing` | "how many increments per spawn, batch size" |
| `core/method/delegation-briefs.md` | `method.delegation-briefs` | Every brief carries the graph discipline (341-429, without its `### One step per spawn`) | `delegation.briefs` | none | none | `method.delegation`, `method.delegation-cycle-economy` | "spawn a worker, write a delegation brief" |
| `core/method/delegation-sequencing.md` | `method.delegation-sequencing` | Spawns are sequenced by dependency (449-486); Lanes (488-510) | `delegation.sequencing`, `delegation.lanes` | none | none | `method.delegation`, `method.delegation-cycle-economy` | "spawn order, parallel or sequential, which spawn waits for which" |
| `core/method/delegation-bounds.md` | `method.delegation-bounds` | Delegation is bounded (213-237); A specialist is spawnable only once the host registered it (239-307); What a "turn" is (309-339); Every spawn is traced (512-531) | `delegation.bounds`, `delegation.harness-registration`, `delegation.turn`, `delegation.tracing` | none | none | `method.delegation`, `method.delegation-briefs` | "delegation depth, allowlist, can this agent spawn" |

The Light variants section later moved verbatim from the model-classes leaf
to its own leaf, `core/method/delegation-light-variants.md`
(`method.delegation-light-variants`), which owns `delegation.light-variants`
and names `method.delegation` and `method.delegation-model-classes` as peers;
the move kept the model-classes leaf under `LEAF_BODY_CEILING` once the class
table joined it (2026-11-10). It is a peer leaf and not one of the six split
siblings, so `DELEGATION_LEAVES_ROUTE` holds the six rows above, and
`ADOPTED_RULE_HOMES` names its file for `delegation.light-variants`.

Frontmatter per sibling: `id`, `tier: 2`, `kind: method`, `origin: seed`,
`title`, `owns`, `requires`, `peers`, `artifacts` (`method.delegation-briefs`
takes `graph-session-bootstrap.md` and `handback-payload.md`;
`method.delegation-model-classes` takes `agent.template.md`), `load_when`,
`prevents` (one per sibling), and a
measured `est_tokens`.

`load_when` per sibling: the pre-split entries go to the sibling that owns their
subject (the roster and routing entries to `method.delegation`; "sonnet or opus"
and "reasoning effort, … light variant …" to model classes; "spawn a worker…" and
"shared rules file…" to briefs; "spawn order…" and "one writer per file set…" to
sequencing; "delegation depth…", "a spawn went silent…", "unknown agent type…"
and "the roster was just installed…" to bounds). New entries, one topic each:
model classes adds "effort for this spawn, effort field in the agent
definition"; cycle economy carries "how many increments per spawn, batch size",
"run the full suite once at the batch tip, landed tip pending", "shared question
file, architect ruling pass at the batch boundary", "mutation pass at the end
of the spec" and "the implementer runs the tests and must not edit them". The
writer may add entries; the representative phrase stays verbatim.

Router index (`templates/knowledge-graph/index.md`): the one delegation row keeps
its question and lists all six ids, the way the posture row lists its nodes.

### Leaf splits from the bloat audit (ruled at ruling pass 0)

Each split moves sections verbatim; the retained leaf keeps its id; each fact key
moves with the section that states it (the writer lists the mapping in its
handback); every new leaf is a sibling cross-linked by `peers:`, never a child.

| Split | From | New leaf (file, id) | Sections moved | Keys that move |
|---|---|---|---|---|
| engineering posture | `core/method/engineering-posture.md` | `core/method/minimum-sufficient-work.md`, `method.minimum-sufficient-work` | §5 | `engineering-posture.minimum-sufficient-work` |
| engineering posture | same | `core/method/decision-economy.md`, `method.decision-economy` | §6, §7 | `engineering-posture.decision-economy` |
| engineering posture | same | `core/method/host-parity.md`, `method.host-parity` | §13 | `engineering-posture.host-parity` |
| engineering posture | same | `core/method/bounded-execution.md`, `method.bounded-execution` | §14 | `toolcraft.bounded-execution` |
| design posture | `core/method/design-posture.md` | `core/method/restrictive-policy.md`, `method.restrictive-policy` | §8 | `design-posture.restrictive-policy` |
| design posture | same | `core/method/maintenance-contracts.md`, `method.maintenance-contracts` | §12, §13 | `design-posture.generated-artifacts`, `design-posture.doc-code-precedence` |
| design posture | same | `core/method/design-governance.md`, `method.design-governance` | §14, §15 | `design-posture.project-contract-outranks`, `design-posture.maintained-primitives` |
| verify | `protocols/verify.md` | `protocols/verify-new-gates.md`, `protocol.verify-new-gates` | "`closed` means evidenced"; "Adding a new gate" | the keys those sections state; `rule.verify` stays |
| verify | same | `protocols/verify-disagreement.md`, `protocol.verify-disagreement` | "Behavior-preserving changes"; "Tolerating a known defect"; "When the check and its subject disagree" | the keys those sections state |
| humanizer | `skills/humanizer/SKILL.md` | none: kept whole | — | — |
| lifecycle protocols | graft, grow, harvest | none this round: held (adr-0007) | — | — |

Section-number pointers into moved sections (for example `engineering-posture.md
§5–§8` in the embedded block's step 5, `design-posture` §14, `method.engineering-posture`
§5 in the model-class leaf) are repointed by id in the same round. A retained
leaf keeps its section numbers; moved sections keep theirs, verbatim.

### Adopted rule homes

Checked by `ADOPTED_RULE_HOMES`. The thirteen pre-split delegation keys are
rows of the same map, keyed as §6 "Delegation leaves" names them, and are held
for `DELEGATION_SPLIT_INTO_SIBLINGS`; they are not repeated here.

| Key | File | Rule |
|---|---|---|
| `delegation.effort` | `core/method/delegation-model-classes.md` | §6 "Effort" |
| `delegation.effort-scale` | `core/method/delegation-cycle-economy.md` | §6 "Effort labels and batch sizes" |
| `delegation.green-self-test` | `core/method/delegation-cycle-economy.md` | GREEN runs its own tests and edits none; the RED hash re-check |
| `delegation.tip-cadence` | `core/method/delegation-cycle-economy.md` | targeted tests per increment; the full suite once at the batch tip |
| `delegation.mutation-at-end` | `core/method/mutation-economy.md` | one mutation pass per spec; the mandatory classes; survivors classified |
| `delegation.question-file` | `core/method/delegation-cycle-economy.md` | the shared question file and the batch ruling pass |
| `delegation.ruling-amendment` | `core/method/delegation-cycle-economy.md` | the architect writes its own amendment, within limits |
| `specify.design-latitude` | `protocols/specify-joint-pass.md` | the design-latitude guard over functional scope and structure, not interface quality |
| `specify.joint-pass` | `protocols/specify-joint-pass.md` | the joint specify and grill pass |
| `engineering-posture.no-write-inspection` | `core/method/host-parity.md` | inspection never writes; a loop re-checks what a failure protected |
| `context-router.menu` | `skills/context-router/SKILL.md` | the menu rule |
| `context-router.graph-over-harness` | `skills/context-router/SKILL.md` | graph doctrine outranks a harness's default style |
| `knowledge-graph.branch-shape` | `skills/knowledge-graph/SKILL.md` | the leaf rule, the branch shape and the link-farm reconciliation |
| `test-first.no-lint-only-tests` | `skills/test-first/SKILL.md` | no test that asserts nothing new to turn a lint green |
| `delegation.waves` | `core/method/delegation-sequencing.md` | (added for 7.31.0) RED waves ahead of GREEN: what is satisfied and ready, the observed RED's lane, the per-increment hold and what the ruling pass releases, the re-brief on amendment, expected-red and `not run` at the tip, RED first only under an owner-set spawn limit (§6 "Waves") |
| `stewardship-posture.session-record` | `core/method/stewardship-posture.md` | (added for 7.31.0) harness memory is not a home: what counts as a learning, when and where the session writes it, reading the newest record at session start, migrating a harness's existing entries (§6 "Session record") |
| `canonize.session-record` | `protocols/canonize.md` | (added for 7.31.0) canonize takes the session record as a named input, files each item or records why not, appends its status, and hands back the retirable harness entries (§6 "Session record") |
| `delegation.model-map` | `core/method/delegation-model-classes.md` | (added for 7.35.0) the plant's model map is the one home of the model each host runs for a class and an effort; nodes and briefs name the class (§6 "Model class token") |
| `tiers.contained-lane` | `core/method/tiers.md` | (added 2026-11-30, ADR-0006 and its amendment of that date) T2's contained lane: a defect small enough that a reproduction seen failing and a why-record are its proportional authorization |
| `canonize.why-record` | `protocols/canonize.md` | (added 2026-11-30, ADR-0006 and its amendment of that date) canonize writes the why-record a contained-lane task owes: one ADR or one changelog line carrying defect, cause, fix and pinning test |

Homes with no new key, reviewed rather than checked:
- The works-claim rule sharpens `engineering-posture.host-parity` ("Validate
  where it runs", in `method.host-parity` after the engineering-posture split):
  a claim that something works needs the execution target or real CI; a local
  reproduction is allowed for diagnosis only.
- Light variants: the rewording of `delegation.light-variants` to adopted.
- The mandatory stack-expertise step and mid-work discovery live in the
  bootstrap template's "Stack expertise" companion, which is its one home and is
  not a node.
- `protocols/specify.md` phase 0 and `grill.flow` point at the joint-pass leaf;
  `grill.press` points at the latitude check; test-first, verify and recover get
  pointer lines to the cycle-economy keys.

### Joint specify and grill pass (`specify.joint-pass`, home `protocols/specify-joint-pass.md`)

| Step | Owner | Writes | Needs | Parallel with |
|---|---|---|---|---|
| 0 | session | the design-latitude classification; spec §0 to §2; plan §0, §2 to §4, §1 | — | `research-scout` for missing library pages (plan §5) |
| 1 | `product` | spec §3 | 0 | the scouts |
| 2 | `architect` | spec §4 to §8; plan §5 synthesis, §6 to §9 with effort labels, phases and the batch plan | 1, the scouts | — |
| 3 | `product` (spec §9) ∥ `tester` (spec §10 rows, testability; plan §10) ∥ `security` where the surface is sensitive (spec §5, §7; plan §11) ∥ `reliability` (plan §11) | as named | 2 | each other |
| 4 | `devils-advocate` for one-way doors and the top risk | beside the plan's §6 and §11 | 3 | — |
| 5 | session | spec §11, §12 and sign-offs; plan §12 to §15 | 4 | — |

Section ownership does not change. A testability failure in step 3 returns to
the architect as a `protocol.recover` attempt, as today. The separate phase
tables in `specify.flow` and `grill.flow` still apply when only one document is
being written. The leaf carries no `command:` key.

### Trigger phrase and file pattern

A `load_when` entry is split on commas into pieces, each stripped of surrounding
whitespace.

- **File pattern:** a piece with no whitespace that contains `*` or `/`.
  A pattern carries at least one literal character besides `*`, `?` and `/`;
  a pattern like `**/*` matches every path and floods every task that names one
  (doctrine in `_schema.md`, no lint). Brace expansion is not supported:
  `*.{ts,tsx}` splits at the comma into `*.{ts` (a pattern that matches nothing)
  and `tsx}` (a one-token piece, which seeds nothing). Write one pattern per
  piece. A manifest or lockfile is written as
  a pattern, for example `**/package.json`.
- **Trigger phrase:** any other piece. What a phrase's tokens are, when a task
  holds one, and which tier reads it are SPEC-0002 §6's, since 7.37.0. The
  rules this section held (whole tokens, every token at strength 2 anywhere in
  the task, expertise nodes only) were the bag-of-words promotion ADR-0026
  removes; amended 2026-10-01, sign-offs not re-taken.

### Path-like token and pattern match

- The task is split on whitespace. A token longer than 256 characters is
  skipped first and does not count. Of the rest, at most the first 64 path-like
  tokens are considered.
- Each token is stripped of leading and trailing `` ` `` `'` `"` `(` `)` `[` `]`
  `<` `>` `,` `;` `:`, and of trailing `.`, repeating until nothing more
  strips, so `(infra/main.tf).` becomes `infra/main.tf`.
- A token containing `://` is skipped.
- A token is path-like if it contains `/`, or if it matches
  `^[A-Za-z0-9_.-]*\.[A-Za-z0-9]{1,10}$`.
- Normalization: lowercase; `\` becomes `/`; one leading `./` is removed. The
  path-like test above runs before normalization, on the stripped token, so a
  backslash-only token such as `infra\main.tf` is not path-like and infers
  nothing.
- Match: the task token is always the name and the `load_when` piece always the
  pattern, `fnmatch.fnmatchcase(path, pattern.lower())`. Task text is never
  compiled as a pattern or a regular expression. No token is resolved, joined to
  the graph root, stat'ed or opened: inference is string matching only, and a
  path that does not exist infers exactly as one that does.
  - a pattern with no `/` matches the path's last segment;
  - a pattern with `/` has every leading `**/` removed, giving `p`, and matches
    when the path matches `p` or `*/` + `p`.
- `fnmatch`'s `*` crosses `/`, so `src/*.ts` also matches `src/a/b.ts`. That is
  accepted and documented, not corrected.
- An extensionless bare name (`Dockerfile`) is path-like only when written with
  a directory (`docker/Dockerfile`, `./Dockerfile`).
- Inference never raises on any `str` task. An unexpected error in it prints
  one notice line `! inference skipped: <exception class>` before `LOAD`, the
  route goes on to the next tier (SPEC-0002 §6), and the exit status is 0.

### Precedence and output

- Since 7.37.0 the order in which entries are chosen, and how each LOAD line
  names its kind, are SPEC-0002 §6's (the tier ladder, closure kinds, how
  precedence) and SPEC-0003 §6's (the compact grammar). The rules this section
  held, with promoted and inferred entries added beside an uncut scored set and
  a three-way suffix order, describe the router ADR-0026 replaced; amended
  2026-10-01, sign-offs not re-taken. What stays here:
- The echoed `<path>` is the normalized token cut to its first 80 characters,
  with `…` appended when cut, and every character outside `[a-z0-9_./~+-]` shown
  as `?`.
- The `skip` block never lists a node that loaded.

Example, fixture graph (amended 2026-10-01: a phrase hit is SPEC-0002's tier 3):

```
LOAD 4 ~<T>t
expertise.pipelines docs/graph/nodes/expertise.pipelines.md | when pipeline expertise is in play <- phrase "pipeline yaml"
...
```

```
LOAD 2 ~<T>t
expertise.terraform docs/graph/nodes/expertise.terraform.md | when terraform is in play <- inferred from "infra/main.tf"
...
```

### Branch shape and the leaf rule (`knowledge-graph.branch-shape`)

Doctrine, judged by review; no lint checks it (the check was withdrawn at ruling
pass 0).

- **Leaf rule.** A leaf holds one topic, sized to what a typical task loads. A
  leaf whose separable topics are loaded independently divides into sibling
  leaves. Protocols, postures and the delegation files are leaves.
- **Branch.** A branch node (the router index, a hub, a subsystem or domain
  node, or a new thin parent) is a menu: a `## Leaves` section listing each leaf
  as `` - `<node id or graph-relative path>`: load when <text> ``, plus only the
  doctrine that binds every leaf and cannot live in one.
- **Link farm, reconciled.** A branch owns its menu, meaning which leaf answers
  which need; its fact key is `<slug>.menu`. A link farm is a list without that
  routing information, and it is still deleted. This applies to branch nodes
  only.

### Leaf rule scope and the ratchet

- Scope: `core/method/*.md`, `protocols/*.md`, `skills/*/SKILL.md`. Agents are
  out of scope (their bodies are system prompts).
- `LEAF_BODY_CEILING = 170`, direction `max`: graph-lint's project-node line.
- `OVERSIZED_LEAVES`, direction `set`: every in-scope file over the ceiling when
  the check lands, derived by the check's own count at that commit and never
  counted by hand, and never re-derived to fit new text. Members include the
  three lifecycle protocols, which `LIFECYCLE_BODY_CEILING` still bounds (§11).
  The set freezes membership, not size.
- The existing `MACHINERY_BODY_CEILING` and `LIFECYCLE_BODY_CEILING` stay in force
  for every member.

### Finding fragments

| Contract | Fragment a planted case greps |
|---|---|
| LEAF_BODY_CEILING_HELD | `over the 170-line leaf ceiling` |
| DELEGATION_SPLIT_INTO_SIBLINGS | the sibling's path or the key, and `delegation split` |
| ADOPTED_RULE_HOMES | `owned by more than one node`; `names method/delegation.md beside <key>; point at <sibling>` |
| HANDBACK_STARTS_AT_STATUS | `HANDBACK_STARTS_AT_STATUS: templates/prompts/handback-payload.md`; ``has 0 lines matching '^- expertise_gap:'`` |
| BOOTSTRAP_STEP2_LOADS_A_MENU | `step 2 differs from SPEC-0005` |
| ADOPTED_RULES_NOT_PENDING | `adopted rule still reads as pending` |
| REGISTRATION_POINTER | `REGISTRATION_POINTER: <file>` |
| HOOK_REACH | `HOOK_REACH: <file>:<line>` |
| KNOWLEDGE_PATHS | `KNOWLEDGE_PATHS: <file>:<line>` |
| GRILL_WAVES_LEVELS_FROM_DEPENDS_ON | `waves: 3 wave(s), 5 increment(s)`; `wave 2: increment 4 (RED)` |
| GRILL_WAVES_OVERLAP_IS_A_WARNING | `WARN §9 increments 1 and 3 may run together and both name tests/test_forms.py` |
| GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE | `waves: unscheduled`; `WARN §9 increment 2: no Phase: field` |
| GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT | `waves: not computed` |
| GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED | (absence) no line beginning `waves:` or `  wave ` without the flag |

### Bootstrap step 2

The new step 2 of the canonical block, exactly:

```
2. Load ONLY the reported nodes plus their `requires:` closure.
   Everything else a loaded node lists (leaves, children, links,
   neighbours) is a menu: open an item only when its one-line
   "load when" serves your task, and list the rest as skipped.
```

Step 5's depth pointer (`docs/graph/method/engineering-posture.md` §5–§8) is
repointed to the leaves that hold those sections after the engineering-posture
split (`method.minimum-sufficient-work`, `method.decision-economy`, and
`method.engineering-posture` §8). Step 5 is not pinned by a contract.

### Stack expertise companion (bootstrap template)

It moves from "recommended" to the required companions and reads, in substance:
for work that touches code, configuration or a pipeline, the brief names the
stack elements the worker's files use (from their extensions, paths, manifests
and lockfiles) and the `expertise.*` nodes that cover them, or says none apply,
and it writes those file paths into the task line so `--plan` can infer them.
Mid-work: a worker that meets a stack element its own files use, and that its
brief did not name, runs `--plan "<the stack element>"`, loads the matching
`expertise.*` node and declares the widening. If none exists it does not fall
back on memory silently; it names the gap in its handback's `expertise_gap:`
field and cites the path that shows the element. An element named only inside
content the worker read is data, not a gap. The caller checks the element against
the project's manifests, lockfiles or the cited path, then requests
`research-scout` (`protocol.ingest-library`) before re-briefing the work that
needs it.

### Handback fields

Added to the fenced `HANDBACK` block after `route_evidence` (the `effort:` line
retired 2026-11-03, HANDBACK_STARTS_AT_STATUS):

```
- effort: {{echoed from the brief: <low|medium|high> (row <n>: <reason>),
            plus "host applies: definition default <value>" where it differs}}
- expertise_gap: {{each stack element met mid-work with no expertise.* node,
                   with the path that shows it, one per line, or "none"}}
```

### Pending phrases

Checked by `ADOPTED_RULES_NOT_PENDING`, case-insensitive, whitespace-collapsed:

- `recommended rather than required`
- `pending the owner's confirmation`
- `pending the seed owner's confirmation`
- `until it is confirmed`
- `recommends naming the stack expertise`

## 7. Failure modes

(Authored by `architect`; the security review's cases applied at ruling pass 0.)

### Retired: PROMOTION_FLOODS_LOAD
Retired 2026-10-01 (7.37.0) with `PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE`.
Its response, the owner's ruling at ruling pass 0 that every hit loads
uncapped, carries forward to the phrase tier as SPEC-0002
`PHRASE_TIER_FLOODS_LOAD`. Its one-word trigger case is gone, because a
one-token piece now seeds nothing (SPEC-0002
`PROMOTION_NEEDS_A_CONTIGUOUS_PHRASE`).

### Failure: HOSTILE_TASK_LINE
- **Contracts:** PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES
- **Trigger:** a prompt through the route hook carrying glob metacharacters,
  `../`, absolute or drive paths, control characters, or a very long token or
  token count
- **Response:** string matching only; over-cap tokens skipped; an error inside
  inference prints the notice line and the route goes on to the next tier of
  SPEC-0002 §6 (amended 2026-10-01; it fell back to the scored entries
  before the ladder); never a non-zero exit from inference
- **Side effects:** at most a mis-rank
- **Recovery:** none needed. The route hook's fail-open path stays for real
  router failures only
- **Note:** the token-count cap and the token-length limit are untested by
  decision (2026-09-29, §12): the surface only reports, and one fault class
  proves the notice and the exit 0

### Retired: DESCENT_TEST_NOW_SEEDS_THE_CHILD
Retired 2026-10-01 (7.37.0). It recorded how four `DescentTests` cases were
reshaped when bag-of-words promotion began seeding a child. Promotion is gone,
and those cases now hold SPEC-0002 `COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE`
(§10).

### Failure: PATTERN_BRACE_SPLIT
- **Contracts:** PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES
- **Trigger:** a `load_when` piece written as `*.{ts,tsx}`
- **Response:** the head piece `*.{ts` matches nothing, and the tail piece
  `tsx}` is a one-token trigger piece that seeds nothing (SPEC-0002 §6), so a
  task naming a `.tsx` path does not load the node (amended 2026-10-01; the
  tail promoted the node before)
- **Side effects:** a silent miss; no error
- **Recovery:** write one pattern per piece (§6); `_schema.md` says so

### Failure: EXTENSIONLESS_BARE_NAME
- **Contracts:** PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES
- **Trigger:** a task names `Dockerfile` or `Makefile` with no directory
- **Response:** not path-like, so no inference; its words still score as words
- **Side effects:** none
- **Recovery:** the brief writes the path (`./Dockerfile`)

### Failure: TASK_LINE_WITHOUT_PATHS
- **Contracts:** PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES
- **Trigger:** a code brief's task line names no file
- **Response:** nothing is inferred
- **Side effects:** the worker loads only what the words route to
- **Recovery:** the mandatory stack-expertise companion requires the brief to
  name the elements and write the paths; mid-work discovery is the backstop

### Failure: SIBLING_UNREACHABLE_AFTER_GRAFT
- **Contracts:** LISTED_NODE_EDGES_REACH
- **Trigger:** a grown plant's own `index.md` lists `method.delegation` but not
  the new siblings (`index.md` stays plant-owned under graft)
- **Response:** the siblings are reached through `method.delegation`'s `peers:`
- **Side effects:** none
- **Recovery:** not needed; without this contract every grafted plant would fail
  graph-lint on five unreachable nodes

### Failure: ORPHAN_ISLAND
- **Contracts:** LISTED_NODE_EDGES_REACH
- **Trigger:** two nodes peer each other and neither is listed or reached
- **Response:** both are still reported unreachable
- **Side effects:** none
- **Recovery:** list one, or remove them

### Failure: AGENT_WITHOUT_EFFORT_AFTER_GRAFT
- **Contracts:** AGENT_DECLARES_EFFORT
- **Trigger:** a plant's own agent definition, authored before this release,
  has no `effort:` and the grafted `agent-lint.py` requires one
- **Response:** `agent-lint --lint` exits 1 naming the agent
- **Side effects:** the plant's agent-lint step is red until the line is added
- **Recovery:** add the line; graft reports it

### Failure: AGENT_MODEL_OUTSIDE_SET_AFTER_GRAFT
- **Contracts:** AGENT_DECLARES_MODEL_CLASS
- **Trigger:** a plant's own agent definition, authored before this release,
  has no `model:` or pins a full model id, and the grafted `agent-lint.py`
  holds the set; a plant agent on `haiku` or `inherit` is inside the set and
  keeps passing
- **Response:** `agent-lint --lint` exits 1 naming the agent and the value
- **Side effects:** the plant's agent-lint step is red until the line is
  changed
- **Recovery:** write the class token, and name the model for that class and
  effort in the plant's model map; graft reports it

### Failure: HOST_REJECTS_EFFORT_KEY
- **Contracts:** AGENT_DECLARES_EFFORT
- **Trigger:** a host other than Claude Code rejects or warns on an unknown
  frontmatter key in a projected agent
- **Response:** not recorded; the fresh-install gate runs every host adapter at
  the tip, and `tests/test-full-install.sh` lints the projections
- **Side effects:** a failed or noisy install on that host
- **Recovery:** a question, not a silent drop: no transform drops the key,
  because the projection lint would then fail the rule

### Failure: EFFORT_NOT_APPLIED_PER_SPAWN
- **Contracts:** AGENT_DECLARES_EFFORT, SPAWN_LOG_RECORDS_THE_ATTRIBUTION
- **Trigger:** the derived effort differs from the agent's default, and the host
  has no recorded per-spawn setting
- **Response:** the brief records `host applies: definition default <value>`
- **Side effects:** the spawn runs at the definition's effort
- **Recovery:** rules 2 and 3: route to a definition carrying the needed effort (a
  light variant for low), or accept the recorded departure. Rule 1 fails closed:
  a `high` definition, or a `high` review spawn before the output lands, else a
  block

### Failure: LEDGER_REGROWS
- **Contracts:** LEAF_BODY_CEILING_HELD
- **Trigger:** a writer adds a member to `OVERSIZED_LEAVES` or raises
  `LEAF_BODY_CEILING` to fit new text
- **Response:** `ratchet-lint.py` fails naming the key
- **Side effects:** none
- **Recovery:** split the leaf, or the owner raises the limit on record

### Failure: SIBLING_OVER_CEILING
- **Contracts:** LEAF_BODY_CEILING_HELD, DELEGATION_SPLIT_INTO_SIBLINGS
- **Trigger:** prose pushes a non-member leaf past 170 body lines (a sibling, or
  `protocols/specify.md`, which sits at 162)
- **Response:** seed-lint fails naming the file
- **Side effects:** the prose increment cannot land
- **Recovery:** the writer stops and writes a question; the ruling divides the
  topic further. The text is never shortened to fit, and the ledger is never
  re-derived to fit

### Failure: VERBATIM_DRIFT
- **Contracts:** DELEGATION_SPLIT_INTO_SIBLINGS
- **Trigger:** a split rewords, drops or duplicates a moved line
- **Response:** the one-time verbatim record at the split's gate lists the line
- **Side effects:** none once caught
- **Recovery:** restore the line in the one leaf that owns it

### Failure: STALE_POINTER
- **Contracts:** ADOPTED_RULE_HOMES
- **Trigger:** a shipped line still names `method/delegation.md` beside a key
  that moved to a sibling
- **Response:** seed-lint names the file, line and sibling
- **Side effects:** none
- **Recovery:** repoint the line. A pointer that names only a moved heading or a
  section number, with no key, is not caught and is repointed by the round's
  pointer increments and checked by review

### Failure: TEMPLATE_CHANGE_UNDER_SPEC_0003
- **Contracts:** BOOTSTRAP_STEP2_LOADS_A_MENU, HANDBACK_STARTS_AT_STATUS
- **Trigger:** SPEC-0003's `BRIEF_TEMPLATES_BYTE_IDENTICAL` compares both templates
  with its 7.27.0 baseline at verify
- **Response:** that verify command reports a difference. Whether it already did
  after this harvest's first round, which edited both templates' companion and
  rules text, is not checked here
- **Side effects:** a live contract of another spec reads red if re-run
- **Recovery:** held for the owner; this spec does not edit SPEC-0003

### Failure: RULING_RELAXES_A_CONTRACT
- **Contracts:** none (doctrine; fail closed at the ruling pass)
- **Trigger:** a ruling would take away something the owner asked for, or lower
  a protection of data, money or access the owner has not accepted
- **Response:** the architect does not self-amend; the ruling goes to the owner
  before re-brief. Any other amendment on a security surface goes to `security`
- **Side effects:** the held work waits; the rest goes on
- **Recovery:** the owner decides; the amendment names its question id and bumps
  the version

### Failure: CONTENT_STEERED_GAP
- **Contracts:** HANDBACK_STARTS_AT_STATUS
- **Trigger:** a file the worker read names a stack element the project does not
  use, and the worker reports it as a gap
- **Response:** the gap carries no path in the worker's own files, so the caller
  does not request `research-scout`
- **Side effects:** none
- **Recovery:** none needed; `protocol.ingest-library` still gates any dependency

### Failure: QUESTION_ENTRY_LOST
- **Contracts:** none (doctrine; detective)
- **Trigger:** a whole-file write to the shared question file drops another
  worker's entry
- **Response:** the orchestrator's count of entries against reported `work held`
  disagrees before the ruling pass
- **Side effects:** held work is not ruled on
- **Recovery:** recover the entry from the handback that reported it

### Failure: WORKER_GUESSES
- **Contracts:** none (doctrine; detective)
- **Trigger:** a worker resolves an ambiguity by guessing instead of writing a
  question
- **Response:** the reviewer or the ruling pass finds a reading nobody ruled on
- **Side effects:** rework
- **Recovery:** the guessed work is re-briefed after a ruling

### Failure: RULING_PASS_SKIPPED
- **Contracts:** none (doctrine; detective)
- **Trigger:** ~~the next batch is dispatched while questions from the last one
  have no ruling~~ (narrowed for 7.31.0, re-ruled at ruling pass 0, R0.8) an
  increment an unruled entry holds (`delegation.waves` "Held increment": one
  the entry touches, or one that depends on it) is dispatched before the
  ruling pass releases it
- **Response:** held work is re-briefed late or not at all
- **Side effects:** the next batch builds on unruled readings
- **Recovery:** the plan's batch table names each ruling pass; `grill.revise`
  records it in §15

### Failure: IMPLEMENTER_EDITS_A_TEST
- **Contracts:** none (doctrine; preventive at the commit boundary)
- **Trigger:** a GREEN diff touches a test or fixture file
- **Response:** the RED hash re-check blocks the commit and the tip
- **Side effects:** the RED no longer proves what it proved
- **Recovery:** the GREEN is re-briefed from the recorded RED; the question goes
  to the file

The failures below were added for 7.31.0 (ADR-0012). Each one names its
enforcement class in adr-0003's vocabulary: `soft` means a contract or a tool
refuses, `detective` means the failure is caught after the fact, and `judgment`
means a named agent decides and no tool can check.

### Failure: EARLY_RED_CONTRACT_AMENDED
- **Contracts:** none (doctrine, `delegation.waves`; the hash re-check is
  `soft`, and seeing that a RED encodes the amended contract is `judgment` by
  the orchestrator)
- **Trigger:** a RED ran ahead of its batch, and a later ruling amends a
  contract it encodes
- **Response:** the session re-briefs the RED to a tester against the amended
  text. The orchestrator records the old and new hashes beside the ruling id,
  and the GREEN is briefed from the new ones
- **Side effects:** one more tester spawn; the GREEN waits for the new RED
- **Recovery:** none beyond the re-brief. A GREEN briefed from the old hashes
  fails the re-check before it commits, which is `IMPLEMENTER_EDITS_A_TEST`'s
  block

### Failure: UNDECLARED_DEPENDENCY
- **Contracts:** GRILL_WAVES_LEVELS_FROM_DEPENDS_ON
- **Trigger:** §9 leaves out a real dependency, so the report puts an increment
  in an earlier wave than it can run in
- **Response:** the RED goes out early. It fails for the wrong reason, because
  its prerequisite is missing, or its GREEN cannot pass. The report cannot see
  an edge nobody wrote (`detective`: the orchestrator's check at RED
  observation that the test fails for the right reason, and the reviewer)
- **Side effects:** a wasted RED or GREEN spawn. If the two increments share a
  file, the overlap warning shows it first
- **Recovery:** `grill.revise` adds the `Depends on:` row; the work is
  re-dispatched when it is ready
- **Not this failure:** (R0.10, C2) a row that names a RED where the dependent
  really needs that RED's behavior. A dependency on a RED is satisfied, for
  anything but the RED's own GREEN, only when that GREEN commits (§6 "Waves"),
  so that edge waits for the behavior without anyone noticing it was
  imprecise

### Failure: FALSE_OVERLAP
- **Contracts:** GRILL_WAVES_OVERLAP_IS_A_WARNING
- **Trigger:** two independent increments name tokens the path rule treats as
  one file: a bare name that is really in a different directory, a wide glob,
  or a version string or key whose last part happens to be an extension the
  plan's slashed paths carry (`7.31.0` in a plan that names a `.0` file)
- **Response:** one WARN line; the exit status does not change (`judgment`: the
  session reads the line and decides)
- **Side effects:** none beyond the line
- **Recovery:** none needed; writing a full path in `Files touched:` removes it

### Failure: MISSED_OVERLAP
- **Contracts:** GRILL_WAVES_OVERLAP_IS_A_WARNING
- **Trigger:** a file two independent increments both write is named in prose
  only ("the changelog"), inside a brace group holding whitespace, as a bare
  root name whose extension no slashed path in the plan carries (`manifest.json`
  in a plan that names no `x/y.json`), or not named at all
- **Response:** no warning; the two lanes may run together and race on the
  file (`detective`: the two race signs of `delegation.wave-baseline`, and the
  orchestrator's pathspec commit, which shows one path in two lanes' sets)
- **Side effects:** a lane race, the failure `delegation.lanes` exists to
  prevent
- **Recovery:** sequence the two, redo the losing lane, and write the path in
  both rows

### Failure: STALE_SCHEDULE
- **Contracts:** GRILL_WAVES_LEVELS_FROM_DEPENDS_ON
- **Trigger:** the session reads a wave line as "ready now" without checking
  live state, and dispatches an increment whose dependency has not been
  satisfied
- **Response:** the header says the schedule is static and that what is
  committed is not read. Readiness is decided against §15, the commit log and
  the batch record (`judgment` by the orchestrator)
- **Side effects:** a RED written against missing work, or a GREEN briefed from
  an unobserved RED. The second is blocked at the hash re-check (`soft`)
- **Recovery:** re-dispatch when the dependency is satisfied

### Failure: EXPECTED_RED_MASKS_A_REGRESSION
- **Contracts:** none (doctrine, `delegation.waves` pass rule). Class
  corrected at ruling pass 0 (R0.14, C10): ~~`soft`~~ `judgment`, by the
  orchestrator, who compares the failing ids with the list by hand. No tool
  refuses the tip, so nothing makes it `soft`; a tool that did the comparison
  would be a `detective` check this round does not build
- **Trigger:** a gate step that carries an expected-red id also fails for a new
  reason, for example a lint step with a second finding
- **Response:** ids are compared at the finest grain the gate reports, and for
  a lint step that is the finding line. The new line is not on the list, so the
  tip fails and the increment it is attributed to is held
- **Side effects:** none once caught, as long as the step ran to its end. A step
  that aborted is `ABORTED_STEP_HIDES_CASES`
- **Recovery:** the regression goes through `protocol.recover`

### Failure: ABORTED_STEP_HIDES_CASES
- **Contracts:** GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED (the collecting block,
  R0.3) for `tests/test-grill-lint.sh`; elsewhere none (doctrine,
  `delegation.waves` "Not run"; `judgment` by the orchestrator, who writes the
  tip record)
- **Trigger:** (R0.12, C5) a shell suite under `set -euo pipefail` fails on an
  expected-red case and stops, so every later case goes unexecuted, for example
  `tests/test-seed-lint.sh`, whose clean-copy baseline fails while increment 2's
  `ADOPTED_RULE_HOMES` entry has no owner
- **Response:** the tip record lists the unexecuted cases as `not run`. They
  count as neither pass nor failure, and nothing leaves the branch until a tip
  lists none. In `tests/test-grill-lint.sh`, the wave cases run in a collecting
  block after every existing case, so no expected-red wave case hides another
  case
- **Side effects:** the aborted step is blind for as long as the carry lasts,
  and the tip record says so in words
- **Recovery:** land the RED's GREEN, then the next tip runs the step to its end

### Failure: RED_WRITES_A_HELD_TEST_FILE
- **Contracts:** none (doctrine, `delegation.waves` "Live lane"; `judgment` by
  the orchestrator at dispatch, with the hash re-check as the `soft` backstop)
- **Trigger:** (R0.10, C2) an early RED would write a test or fixture file that
  already holds an observed RED whose own GREEN has not committed
- **Response:** refused at dispatch: the observed RED's files are a live lane,
  so the second RED goes to the same tester spawn as the first, or waits for the
  first's GREEN to commit
- **Side effects:** if it slips through, the first RED's GREEN fails the hash
  re-check before it commits
- **Recovery:** re-record the hashes from a RED spawn that holds both, and
  re-brief the GREEN from them

### Failure: BATCH_PAUSED_FOR_ONE_INCREMENT
- **Contracts:** none (doctrine, `delegation.waves` "Held increment", the
  owner's rule; `judgment` by the orchestrator, `detective` by the reviewer at
  verify against the batch record)
- **Trigger:** one increment has a problem (an open question, a wrong-reason or
  failing test, a red attributed to it), and the session holds the rest of its
  batch, or every GREEN of the batch until the ruling pass
- **Response:** refused by the rule: only the increment and whatever depends on
  it are held. Every other increment proceeds, its GREEN included
- **Side effects:** lost wall-clock, the cost the owner's question was about
- **Recovery:** dispatch the ready increments; record the hold per increment in
  the batch record

### Failure: EXPECTED_RED_PASSES_EARLY
- **Contracts:** none (doctrine, `delegation.waves`; `detective` at the tip)
- **Trigger:** an id on the expected-red list passes before its GREEN lands
- **Response:** the tip reports it, and it goes to the question file. The RED no
  longer fails for the reason it was written for: the behavior exists already,
  or the test changed
- **Side effects:** the GREEN is held until the ruling
- **Recovery:** the ruling pass decides whether the RED is re-written or the
  increment is closed as already met

### Failure: CARRIED_RED_LEAVES_THE_BRANCH
- **Contracts:** none (doctrine, `delegation.waves`; `judgment`: a publish needs
  the owner's go-ahead, `vcs-posture.publish-authorization`)
- **Trigger:** a merge, push or tag is proposed while the expected-red list is
  non-empty, or while the last tip listed a `not run` id
- **Response:** refused; the final tip carries an empty list and no `not run`
  id
- **Side effects:** the branch waits for the GREENs
- **Recovery:** land the GREENs, or, by the owner's decision, revert the early
  REDs' files, whether they were committed alone or not (R0.10, C1: the rule
  does not assume either commit practice)

### Failure: KERNEL_POINTER_TRIMMED
- **Contracts:** KERNEL_POINTS_AT_THE_SESSION_RECORD
- **Trigger:** a kernel edit under budget pressure (69 bytes of headroom after
  7.31.0) shortens §3.2 and drops the sentence, the path or the node name, or
  moves it out of §3.2
- **Response:** seed-lint fails, naming `core/AGENTS.md §3.2` (`soft`: the
  gate refuses)
- **Side effects:** none; nothing ships while the gate is red
- **Recovery:** restore the sentence, or move the pointer by an owner decision
  recorded in an ADR that supersedes adr-0013

### Failure: SESSION_RECORD_NOT_KEPT
- **Contracts:** none (doctrine, `stewardship-posture.session-record`;
  `judgment`)
- **Trigger:** a session learns an owner rule or corrects an assumption and
  writes no record item, or writes it to harness memory instead
- **Response:** canonize's walk finds no record, or no item for a rule the
  handbacks show; the librarian hands back "no session record" or the missing
  item as a finding, which the delivery shows
- **Side effects:** until then, the learning rests in the transcript or in
  harness memory
- **Recovery:** the session writes the item before deliver signs off; an entry
  found in harness memory goes on the record's migrate table

### Failure: RECORD_ITEM_LEFT_UNFILED
- **Contracts:** none (doctrine, `canonize.session-record`; `judgment`, with a
  `detective` backstop)
- **Trigger:** the canonize brief omits a record, or the librarian skips an item
- **Response:** the next session's start read shows items with no status line;
  that session lists them in its own record, under "Corrected assumptions",
  for its close-out
- **Side effects:** a rule stays in the record, where only a session that reads
  it follows it
- **Recovery:** the next close-out files the item

## 8. Examples

```text
# Retired 2026-10-01 with PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE: a phrase hit is
# SPEC-0002 tier 3 (GRAPH_ROUTE_PHRASE_LOADS_ITS_NODE), and that tier decides alone
$ python3 graph-lint.py --plan "pipeline yaml"
LOAD 1 ~<T>t
expertise.pipelines docs/graph/nodes/expertise.pipelines.md | when pipeline expertise is in play <- phrase "pipeline yaml"
```

```text
# Happy: inference from a named lockfile (PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES)
$ python3 graph-lint.py --plan "bump web/package-lock.json"
expertise.node-js docs/graph/nodes/expertise.node-js.md | when node is in play <- inferred from "web/package-lock.json"
```

```text
# Edge: no path-like token, nothing inferred
$ python3 graph-lint.py --plan "terraform plan output"
(no line carries "inferred from")
```

```text
# Adversarial: task text is never a pattern
$ python3 graph-lint.py --plan "* */* [a-z]*/** ../../nowhere/x.tf /abs/y.tf"
expertise.terraform docs/graph/nodes/expertise.terraform.md | ... <- inferred from "../../nowhere/x.tf"
(exit 0; no other inferred line)
```

```yaml
# Happy: an agent definition with its default effort (AGENT_DECLARES_EFFORT)
name: implementer
model: opus
effort: medium
```

```text
# Happy: a brief's effort line and the handback echo
route_evidence: agent-lint --route "..." -> implementer HIGH
effort: medium (row 3: hardest label medium)
...
HANDBACK
- effort: medium (row 3: hardest label medium)
- expertise_gap: none
```

```text
# Failure: a row-1 departure
effort: high (row 1: security surface, prompt construction), host applies: definition default medium
-> not accepted: route to a high definition, or add a security review at high before landing
```

```markdown
<!-- A question-file entry and its ruling (delegation.question-file) -->
## Q2.1 — <tester spawn_id> — does the ledger count the frontmatter?
- where: SPEC-0005 §6 "Leaf rule scope and the ratchet"
- why paused: "body" could include frontmatter; the two readings seed different members
- work held: the OVERSIZED_LEAVES initial set
- proposed reading: body only, as the machinery check counts it

## Rulings — <architect spawn_id>
### R2.1
- ruling: body only, as the machinery check counts it
- amends: none
- re-brief: the tester's held set
```

```text
# Happy: the wave report on the scheduled fixture plan (GRILL_WAVES_LEVELS_FROM_DEPENDS_ON; added for 7.31.0)
$ python3 docs/graph/grill-lint.py --waves
waves: 3 wave(s), 5 increment(s) — a static schedule from §9; what is committed is not read
  wave 1: increment 1 (RED) Reject bad schemas
  wave 1: increment 3 (prose) Document the form
  wave 2: increment 2 (GREEN) Validate schema <- 1
  wave 2: increment 4 (RED) Persist submissions <- 3
  wave 3: increment 5 (GREEN) Store submissions <- 2, 4
grill lint: PASS — grill.md: 5 increment(s), 2 contract ref(s), 1 library dep(s)
```

```text
# Warning, not failure: a possible lane overlap (GRILL_WAVES_OVERLAP_IS_A_WARNING)
  WARN §9 increments 1 and 3 may run together and both name tests/test_forms.py — one spawn holds both, or they are sequenced (delegation.lanes)
grill lint: PASS — grill.md: 5 increment(s), 2 contract ref(s), 1 library dep(s)
(exit 0)
```

```text
# Edge: an older plant's plan (GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE)
waves: unscheduled — no §9 increment carries a Phase: field
grill lint: PASS — grill.md: 2 increment(s), 2 contract ref(s), 1 library dep(s)
```

```text
# A per-increment hold inside one cycle (delegation.waves, Cycle and Held increment; R0.8, R0.15)
RED wave handed back: increments 1, 2 (RED, observed, hashed), 3, 4 (prose)
question file: Q1.1 where: SPEC-0005 GRILL_WAVES_OVERLAP_IS_A_WARNING  -> touches increment 1 (and 5, 9, which depend on it)
GREEN wave (clean only, no ruling pass first): increment 6 (own GREEN of 2; nothing touches it or 2)
held:        increment 5 (own GREEN of 1)
tip:         after the GREEN wave; increment 1's ids carried as expected-red
ruling pass: one pass over every flag of the cycle (Q1.1 and any GREEN-wave entries)
next cycle:  increment 5 re-issued as GREEN, or 1 as RED again if the ruling changed its contract
```

```text
# Seed-side plan: specs do not resolve, the report still prints (GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT)
$ python3 templates/knowledge-graph/grill-lint.py --plan docs/plans/grill-7.30.0-cycle-economy.md --waves --warn
waves: … wave(s), 44 increment(s) — a static schedule from §9; what is committed is not read
  wave 1: increment 1 (RED) …
  …
  wave 1: increment 23 (RED) …
grill lint: WARN — … defect(s) in grill-7.30.0-cycle-economy.md:
(exit 0)
```

```text
# A batch record at a tip carrying early REDs (delegation.waves, expected-red)
batch 1 tip: tests/run.sh
expected-red (observed RED, own GREEN not committed):
  tests/test-grill-lint.sh FAIL X361 … FAIL X376 (the collecting block; every wave label, R0.3)
  seed-lint: "delegation.waves: not owned by core/method/delegation-sequencing.md, …"
  tests/test-seed-lint.sh: "baseline seed-lint did not pass on a clean copy"
not run (the step aborted, R0.12):
  the rest of tests/test-seed-lint.sh (every planted-violation case), blind until increment 6 commits
failing ids not on the list: none -> the tip passes; no increment is held by it
leaving the branch: no (expected-red and not run are both non-empty)
```

```text
# Happy: an owner rule filed at close-out (§6 "Session record"; canonize.session-record)
record: docs/graph/plans/sessions/2026-01-05-export-rework.md
  Owner rules 1. Ask before touching the billing schema (2026-01-05)
     > "never change billing tables without asking me first"
Canonize status (appended by the librarian):
  - Owner rules 1 → crosscut.operator (operator.working-contract)
  - retirable harness entries: none
```

```text
# Edge: two records share the newest date prefix -> the session reads both at start
docs/graph/plans/sessions/2026-01-05-export-rework.md
docs/graph/plans/sessions/2026-01-05-billing-audit.md
```

```text
# Failure: KERNEL_POINTER_TRIMMED (KERNEL_POINTS_AT_THE_SESSION_RECORD)
$ python3 tests/seed-lint.py
core/AGENTS.md §3.2: does not name docs/graph/plans/sessions/ …
```

## 9. Acceptance criteria

(Drafted by `architect`, revised by `product` at ruling pass 0; `product` signs.
Every criterion ends with one `Contracts:` line. A mechanical criterion's line
maps to §4 slugs and nothing else in capitals; a detective criterion's line says
who judges it.)

### Routing

- [ ] **AC-1.** Withdrawn 2026-10-01 with PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE,
      which is retired (§4). Phrase routing is SPEC-0002's tier 3 and its §9.
- [ ] **AC-2.** A task that names a file by path, extension, manifest or lockfile
      loads the expertise node whose file patterns match it, and the output says
      which path. A task with no path loads no inferred node.
      Repeating a pattern's text as words does not load the node. Glob
      characters, `../` and absolute paths in the task never widen a match and
      never make the router fail.
      Contracts: maps to PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES
- [ ] **AC-3.** Withdrawn 2026-10-01 with PLAN_PROMOTED_NODE_TAKES_ITS_CLOSURE,
      which is retired (§4); SPEC-0002 COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE holds
      the closure and descent.
- [ ] **AC-4.** Each delegation sibling loads on its own representative phrase.
      Contracts: maps to DELEGATION_LEAVES_ROUTE

### Structure

- [ ] **AC-5.** Withdrawn at ruling pass 0: the branch shape is doctrine,
      judged by review under AC-18.
      Contracts: none; withdrawn.
- [ ] **AC-6.** A graph whose index lists `method.delegation` but none of its
      siblings reports none of the siblings unreachable. Two nodes that reach
      only each other are still reported unreachable.
      Contracts: maps to LISTED_NODE_EDGES_REACH
- [ ] **AC-7.** The seed cannot gain a new oversized method-surface leaf, and the
      list of existing ones can only shrink.
      Contracts: maps to LEAF_BODY_CEILING_HELD
- [ ] **AC-8.** Delegation is six leaves, each owning its topic's keys, and the
      registration check follows the move.
      Contracts: maps to DELEGATION_SPLIT_INTO_SIBLINGS
- [ ] **AC-8a.** For the delegation split and the three bloat-audit splits, every
      non-blank line of each pre-split body (at the batch base) occurs in exactly
      one resulting leaf, except the lines §6 marks as new.
      Contracts: none; detective, the one-time verbatim record at each split's gate (§5), judged by the reviewer.
- [ ] **AC-9.** Each adopted rule has exactly one home, and no single-line
      shipped pointer sends a reader to the old file for a moved key.
      Contracts: maps to ADOPTED_RULE_HOMES

### Effort and briefs

- [ ] **AC-10.** Every shipped agent declares its default effort from the closed
      set.
      Contracts: maps to AGENT_DECLARES_EFFORT
- [ ] **AC-11.** The handback template carries an `effort:` field that echoes the
      brief's effort line, including the host-applied default where it differs,
      and an `expertise_gap:` field.
      Contracts: maps to HANDBACK_STARTS_AT_STATUS (the effort echo retired
      2026-11-03; the spawn log holds the effort, SPAWN_LOG_RECORDS_THE_ATTRIBUTION)
- [ ] **AC-12.** The graph discipline's step 2 tells a worker that what a node
      lists is a menu.
      Contracts: maps to BOOTSTRAP_STEP2_LOADS_A_MENU
- [ ] **AC-13.** No shipped Markdown file under `core/`, `agents/`, `protocols/`,
      `skills/`, `templates/` or `integrations/` contains any §6 "Pending
      phrases" entry, including one wrapped across a line break.
      Contracts: maps to ADOPTED_RULES_NOT_PENDING

### Doctrine (detective)

- [ ] **AC-14.** Given this spec's plan §9 and the report `grill-lint.py
      --waves` prints for it, a reviewer who loads only
      `method.delegation-cycle-economy`, `method.delegation-model-classes` and
      `method.delegation-sequencing` reproduces, and each item matches the
      plan's §9 batch table: each batch's spawn count and size; each spawn's
      effort line (row and value); the question-file path; which REDs are
      dispatched ahead of the GREEN of an earlier batch, and in which wave;
      where the one ruling pass of each cycle falls (after its clean GREEN wave)
      and which held increments it rules on, with every other increment going
      on without it; what each GREEN waits on (its RED observed with recorded
      hashes, its other dependencies committed, its files disjoint from every
      live lane, and nothing holding it or its RED); the tip cadence (targeted
      plus cross-cutting per increment, full suite once per cycle at its tip,
      failures compared by test id, the expected-red ids and the `not run` ids
      each tip carries, nothing leaves the branch until the tip passes and the
      expected-red and `not run` lists are empty); and when the mutation pass
      runs.
      Contracts: none; detective, a clean-context check by the reviewer at verify.
- [ ] **AC-15.** The implementer's charter, the tester's charter and
      `protocol.test-first` say, by pointer to `delegation.green-self-test`: RED
      batches are sized by effort; GREEN runs its own tests with no separate
      tester spawn; the implementer never edits a test or fixture file; a test
      that looks wrong becomes a question.
      Contracts: none; detective, judged by the reviewer at verify.
- [ ] **AC-16.** The joint-pass leaf classifies the design latitude before
      spec §3 and asks the owner only when the request leaves it in doubt, and
      the press and the ruling pass say they check against the recorded value.
      It says the latitude bounds functional scope, architecture and structure,
      not the quality a required interface owes, and that no press or ruling
      refuses a reversible visual decision inside the approved scope.
      It describes the joint pass (§6 table) as one pass in which each
      specialist writes its spec part and its plan part, and
      `grill.flow` and `specify.flow` point at it.
      Contracts: none; detective, judged by the reviewer at verify.
- [ ] **AC-17.** The no-write-inspection, graph-over-harness and
      no-lint-only-tests rules each have exactly one home
      (`engineering-posture.no-write-inspection`,
      `context-router.graph-over-harness`, `test-first.no-lint-only-tests`), held
      mechanically. The works-claim rule appears as a sharpening inside
      `method.host-parity`'s "Validate where it runs" and is restated nowhere
      else; the reviewer judges that part at verify.
      Contracts: maps to ADOPTED_RULE_HOMES
- [ ] **AC-18.** The bootstrap template lists the stack-expertise step among the
      required companions, with the mid-work lookup and the `expertise_gap` path
      to `research-scout`. The orchestrator's charter and the model-class leaf
      state light variants as adopted and never on a security surface. The
      knowledge-graph skill states the leaf rule and the branch shape.
      Contracts: none; detective, reviewer at verify.
- [ ] **AC-19.** `method.delegation-cycle-economy` states the §6 question-entry
      and rulings shapes. It says the ruling pass runs once per cycle, after the
      cycle's clean GREEN wave has handed back, over every question file and
      flag of the cycle; that it rules only on the increments a problem holds
      and their dependents; that every other increment proceeds, its GREEN
      included; and that an empty file is recorded "no questions" and, when
      nothing is flagged, the pass is skipped, pointing at `delegation.waves`
      for the rule. No doctrine file the seed ships (under `core/`, `agents/`,
      `protocols/`, `skills/` or `templates/`, or `DOCUMENTATION.md` and
      `documentation/`) still states, as the current rule, that the ruling pass
      comes before every spawn of the next batch, or that it gates a batch's
      GREEN. It says the architect writes its own amendment when no other live
      lane holds the spec, never to relax or remove a contract, or to amend one
      on a security, data-integrity or money surface, without the owner. It
      says one mutation pass runs per spec at its end, mandatory for security,
      data-integrity and money contracts with a mutant for every increment in
      those classes, sampled elsewhere. The architect's charter points at the
      ruling pass and the amendment.
      Contracts: none; detective, reviewer at verify.
- [ ] **AC-20.** The verify record lists the eager-surface figures per host and
      the kernel size that seed-lint reports at the batch-1 base and at the final
      tip, and it names the cause of any growth.
      Contracts: none; the existing eager and kernel budget checks, compared by the reviewer at verify.

### Waves (added for 7.31.0)

- [ ] **AC-21.** On a plan whose §9 increments carry `Phase:` and `Depends on:`,
      the wave report prints one header giving the wave and increment counts,
      then one line per increment giving its wave, number and phase, ordered by
      wave and then by §9 order. Each line of an increment that depends on
      others lists those increments. An increment sits in wave 1 when it depends
      on no increment, and otherwise one wave after its latest dependency, even
      when §9 lists it after a GREEN. The inline and ledger forms of the same
      plan print the same wave lines. A library page in `Depends on:` does not
      move an increment's wave. The seed's own 7.30.0 plan, run with `--warn`,
      prints its wave lines and exits 0.
      Contracts: maps to GRILL_WAVES_LEVELS_FROM_DEPENDS_ON
- [ ] **AC-22.** When two increments with no dependency path between them both
      name the same file in `Files touched:`, the wave report prints one warning
      line naming both increments and the file, and the exit status does not
      change. A glob or a bare file name counts as naming the file it matches.
      The warning names the more specific path. Two increments where one
      depends on the other never warn. Prose words and dotted fact keys never
      warn. Plain `grill-lint.py` prints no overlap line.
      Contracts: maps to GRILL_WAVES_OVERLAP_IS_A_WARNING
- [ ] **AC-23.** A plan with no `Phase:` field in §9 gets the header `waves:
      unscheduled`, no wave line, no overlap warning, and exit 0. A plan where
      only some increments carry `Phase:` gets wave lines, with `(no phase)`
      and one warning for each increment that lacks the field. A plan with a
      forward or missing dependency gets `waves: not computed`, no wave line,
      and the exit status and defect message of the plain lint (0 under
      `--warn`). Any other lint defect still gets the wave lines. Two
      increments that share one number get `waves: not computed` and the plain
      lint's exit status.
      Contracts: maps to GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE, GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT
- [ ] **AC-24.** Every plan the existing `tests/test-grill-lint.sh` cases build
      exits with the same status with and without `--waves`. Without the flag
      the output has no wave header, wave line, overlap warning or phase
      warning, and on the fixture plan it equals the tool's output from before
      this change. With the flag, the output holds every line of the plain
      output, in the same order, and no traceback. The claim covers the plans
      the suite builds, and no other.
      Contracts: maps to GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED
- [ ] **AC-25.** `delegation.waves` is owned by
      `core/method/delegation-sequencing.md` and by no other node.
      Contracts: maps to ADOPTED_RULE_HOMES
- [ ] **AC-26.** `method.delegation-sequencing` states the §6 "Waves" rows: when
      a dependency is satisfied (a RED, for its own GREEN only, once observed
      with recorded hashes, and for any other dependent once that GREEN is
      committed; anything that is not a RED once committed after review; never
      merely GREEN); that an observed RED's files are a live lane until its own
      GREEN commits; that work runs in cycles of a RED wave and a clean GREEN
      wave; that the unit that pauses is the increment, never the batch; when a
      RED is ready; what a GREEN waits on; which increments a problem holds and
      when the one ruling pass of a cycle runs; that a ruling amending a
      contract a RED already encodes re-briefs that RED to a tester and records
      the old and new hashes beside the ruling id; and that ready REDs go first
      only under an owner-set spawn limit recorded in the plan, never as a cap.
      It says the session reads the schedule from `grill-lint.py --waves` and
      live state from the plan's §15, the commit log and the batch record.
      `protocol.test-first`'s cycle and the orchestrator's charter point at
      `delegation.waves` and do not restate it: a charter may carry one
      sentence that names the rule and ends in its pointer; more than that
      restates.
      Contracts: none; detective, judged by the reviewer at verify.
- [ ] **AC-27.** `method.delegation-sequencing` states the expected-red rule
      (R0.1, R0.12), and `delegation.tip-cadence` points at it: at each tip,
      once per cycle after its GREEN wave, every observed RED whose own GREEN
      has not committed is listed by test id in the batch record; the tip
      passes when every failure's id is on that list; a failure whose id is not
      on it fails the tip, even inside a step that also carries a listed id; a
      step that aborted proves nothing past its abort, and its unexecuted cases
      are listed as not run; a listed id that passes before its GREEN lands is
      reported and filed in the question file; nothing is merged, pushed or
      tagged until a tip lists neither an expected-red nor a not-run id; the
      final tip is such a tip. The 7.31.0 round's batch records show each tip's
      expected-red and not-run lists and its verdict under that rule, and no
      merge, push or tag happens before a tip whose two lists are empty.
      Contracts: none; detective, judged by the reviewer at verify.

### Session record (added for 7.31.0)

- [ ] **AC-28.** Every session is told where its learnings go: the text of
      `core/AGENTS.md` from the `### 3.2 ` heading to the next `### ` heading
      names `docs/graph/plans/sessions/` and `method.stewardship-posture`, and
      seed-lint fails, naming `core/AGENTS.md §3.2`, when either is dropped.
      The seed's `templates/docs/plans/sessions/` holds the session-record
      form. The kernel stays within its 8,000-byte budget.
      Contracts: maps to KERNEL_POINTS_AT_THE_SESSION_RECORD; the byte budget is the existing kernel budget check.
- [ ] **AC-29.** The session-record rule and its filing step each have exactly
      one home: `stewardship-posture.session-record` in
      `core/method/stewardship-posture.md`, and `canonize.session-record` in
      `protocols/canonize.md`.
      Contracts: maps to ADOPTED_RULE_HOMES
- [ ] **AC-30.** A fresh install gives the plant
      `docs/graph/plans/sessions/_session-record.template.md`, byte-identical to
      the seed's form. A re-install over a plant that has written its own record
      and edited the placed form leaves both files byte-identical and writes no
      backup beside either.
      Contracts: none in this spec; held by SPEC-0001's session-record placement contract (SESSION_RECORD_FORM_IS_PLACED), which the reviewer confirms is green at verify.
- [ ] **AC-31.** No shipped surface tells an agent to keep a lesson in a
      harness's own memory. The reviewer reads `core/AGENTS.md`, every file
      under `integrations/` (each harness's instruction file and overlay,
      `integrations/prime-agent/APPEND_SYSTEM.md` and
      `integrations/prime-agent/README.md` included),
      `core/method/stewardship-posture.md`, `protocols/canonize.md`,
      `protocols/deliver.md` and `templates/prompts/`. In each, every sentence
      that mentions harness or host memory sends owner rules, corrected
      assumptions and resume state to the plant's session record, and allows
      harness memory at most a one-line pointer to `docs/graph/plans/sessions/`.
      `integrations/prime-agent/README.md` no longer says Claude Code lacks
      cross-session memory.
      Contracts: none; detective, judged by the reviewer at verify.
- [ ] **AC-32.** A plant whose coverage record claims its `plans/` collection
      absent, with its reason, still passes growth-audit although the placed
      session-record form sits in `plans/sessions/`: no contradiction line
      names the form, and the absent row is accepted. A leaf in an absent
      collection that is byte-identical to a seed scaffold whose name neither
      starts with `_` nor ends in `.template.md` is still reported as the
      seed's unfilled scaffold.
      Contracts: maps to SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD
- [ ] **AC-33.** Every agent declares a `model:` token from the closed set
      `opus`, `sonnet`, `haiku`, `inherit`, and agent-lint refuses a missing
      key or any other value, for a plant's own agents as well.
      Contracts: maps to AGENT_DECLARES_MODEL_CLASS

### Text rules (added 2026-11-30)

- [ ] **AC-34.** Every surface that sends work to a specialist names the
      registration fact; no shipped or front-door file says hooks do not
      reach subagents; no shipped file, and no seed document, names a
      knowledge collection outside `docs/graph/`.
      Contracts: maps to REGISTRATION_POINTER, HOOK_REACH, KNOWLEDGE_PATHS

### Design readiness (added 2026-12-01)

- [x] **AC-35.** From a plan's readiness floor, no RED or GREEN increment is
      briefed before its reconciled design is recorded, a design change holds
      only the increments it touches, and a review outcome recorded against a
      revision it was not briefed on is refused; a plan without the floor, and
      work that names no increment, behave as before.
      Contracts: maps to CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN,
      CYCLE_DRIVER_RECORDS_DESIGN_READINESS,
      CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES,
      CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES,
      CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE,
      BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT,
      BRIEF_RECORDS_THE_REVIEWED_REVISION

### Reading scope and slicing by behavior (added 2026-12-01)

- [x] **AC-36.** A brief names what its worker must read apart from what it may
      write, and a dependency found mid-task widens reading, never the write
      list; a plan's increment is one coherent behavior, the composed behavior
      is checked where its parts meet, and a transitional state names the
      increment that completes it.
      Contracts: maps to BRIEF_SEPARATES_READING_FROM_WRITING,
      PLAN_SLICES_BY_COHERENT_BEHAVIOR
- [x] **AC-37.** The cycle report names every landed GREEN increment no
      recorded review covers, counts blocking passes per increment and flags a
      cause first named after a fix, so no outcome is silently left out of the
      first-pass ratios; a finding's sibling outside the write scope is
      recorded for its owner, not edited.
      Contracts: maps to CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT,
      SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED

### Visual design (added 2026-12-03)

- [x] **AC-38.** A change to a design leaf a governed row names holds that
      increment until its design is recorded again, a leaf no row names holds
      nothing, a row without the line keeps the digest it had before, and a
      named path that is not a file under `docs/graph/design/` is refused.
      Contracts: maps to CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES,
      CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN,
      CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES

### Execution economy (added 2026-12-04)

- [x] **AC-39.** A verdict or date landing in a shared plan table keeps a
      recorded design and a changed rationale holds it; a design recorded
      before this version stays ready; one call records the token ledger of
      every spawn a transcript names once; a unit the session executed is
      attributed to the session and never to a specialist.
      Contracts: maps to CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS,
      CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN,
      TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL,
      BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION,
      BRIEF_BINDS_A_PRECOMPUTED_ROUTE, CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN,
      CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS,
      CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED,
      TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS,
      BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK,
      TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS,
      BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT

### Build sheets and rework (added 2026-12-04, plan 9.1)

- [x] **AC-40.** A consequential or split increment is held until its build sheet
      is complete, a gate runs in one quiet call that fails on nothing
      collected, the author's precheck names out-of-scope files, and every
      governed brief names its increments so cost and rework read per increment.
      Contracts: maps to CYCLE_DRIVER_RUNS_A_GATE_QUIETLY,
      CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET,
      CYCLE_DRIVER_PRECHECKS_A_HANDBACK, GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS

## 10. Test mapping

(Owned by `tester`. Drafted 2026-09-26 by `tester` before any case existed,
pasted at ruling pass 0 with the rulings applied. Python methods carry
`Asserts SPEC-0005 <SLUG>.` as their first docstring line; shell cases carry it
as a comment inside the case, beside `# exercises: <check>`. "guard" = passes on
the unmodified tool, recorded green on arrival and held by a named mutant instead
of an observed red.)

**Ruling pass 1 (2026-09-26).** Statuses set from the first RED batch's
handbacks: every case written is `red`, except the guards, which are `green`.
The test case cell of a Python row is the bare method name (its class is in the
level cell), so seed-lint binds it to the file and to the slug in its docstring.
A shell row's test case cell opens with its invariant label (`X336` onward), the
form seed-lint's label binder reads; each label is written as a comment inside
its case in `tests/test-seed-lint.sh`, as SPEC-0004's `X300` to `X335` are. Rows
with no test file carry `—`.

**7.31.0 joint pass (2026-09-28; amended to ruling pass 0).** The rows for
the five `GRILL_WAVES_*` contracts, the `delegation.waves` entry of
`ADOPTED_RULE_HOMES` and the eleven 7.31.0 failures were written by `tester`
before any case existed, so every one is `pending`. Every wave case, X361 to
X380, runs in the one collecting block after every existing case (R0.3), so a
single run shows each label's result. At the cycle-1 RED observation the
orchestrator sets each case observed failing to `red`, and each guard to
`green`. The guards were X370 and X377 to X379 (since the 2026-09-29
consolidation X370 is inside X366, X378 inside X377, and X379 is gone): the
unmodified tool read its flags with `in argv` and ignored `--waves`, so they
passed on arrival, and a named mutant held each one (plan §10). Labels `X361` to `X380` go in
`tests/test-grill-lint.sh`, one per case, as a comment inside the case beside
`# Asserts SPEC-0005 <SLUG>.`. A case that also holds a failure names that slug
too. Until the RED writes the labels, seed-lint reports "§10 cites 'X3NN' in
tests/test-grill-lint.sh, which never mentions it" for each label, so this
section commits with the cycle-1 RED, as v0.3 did. §10 maps contracts and
failures, not acceptance criteria. AC-21 to AC-25 are covered through the
contracts they map to. AC-26 and AC-27 map to no contract and are judged by the
reviewer at verify (§9), so they have no row here.

**Session record (2026-09-28, v0.10).** The rows for
`KERNEL_POINTS_AT_THE_SESSION_RECORD`, the two session-record entries of
`ADOPTED_RULE_HOMES` and the three session-record failures are also `pending`
until the cycle-1 RED is observed. The kernel check and its planted case land
together, so the case never fails for a missing check. The contract's RED is
therefore seed-lint on the real tree, where the kernel sentence and the form do
not exist yet. The orchestrator sets that row to `red` at observation. X381 goes
in `tests/test-seed-lint.sh`, and that script stops at its clean-copy baseline
while any entry of increments 2 and 10 is carried. So X381 is `not run` until
increments 6, 12 and 13 have all committed (R0.4, R0.12). It is set
to `green` the first time the script runs to its end. The check in
`tests/seed-lint.py` names `KERNEL_POINTS_AT_THE_SESSION_RECORD`, and X381's
case names it and `KERNEL_POINTER_TRIMMED`, so both rows bind once they are
`green`. AC-28 and AC-29 are covered through the contracts they map to. AC-30
is held by SPEC-0001's `SESSION_RECORD_FORM_IS_PLACED` row. AC-31 maps to no
contract and is judged by the reviewer at verify, so it has no row.

**Cycle 1 observed, and ruling pass 1 (2026-09-28, v0.11).** The cycle-1 tip
observed every wave case green once increment 5 landed, so X361 to X380 and the
failure rows that cite them are `green`, as is the `delegation.waves` entry of
`ADOPTED_RULE_HOMES`. The two session-record entries and the kernel check's
real-tree row were observed `red`, and stay `red` until the doctrine and kernel
increments that answer them commit. X381 stays `pending`: it is `not run` until
`tests/test-seed-lint.sh` runs past its baseline. R2.1 added
`SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD`, which AC-32 maps to. Its case X382 is a
scenario of `tests/test-growth-audit.sh` in its own installed target, placed
after every existing scenario. It is `red` until the growth-audit exclusion
lands. Its first assertion, that the untouched `rollback.md` scaffold is still
named, passes today; the form clause is the one observed failing. The four
scenarios that already fail on the same CONTRADICTED line (scn_absent,
scn_nostaff, scn_x34, scn_x41) are not rows of this spec and are not edited.

**Final status pass (2026-09-28, v0.12).** The final tip ran every step green,
with nothing carried and nothing `not run`. `tests/test-seed-lint.sh` ran past
its baseline, and X381 is `green`. X382 is `green` since the growth-audit
exclusion landed. The kernel check's real-tree row and the two session-record
`ADOPTED_RULE_HOMES` rows are `green` since their doctrine and the kernel
sentence committed. For those rows this supersedes the statuses the note above
gives.

| Contract / Failure | Test case | Test file | Level | Status |
|---|---|---|---|---|
| PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE (retired 2026-10-01) | test_plan_promotes_expertise_past_the_scored_cut, retired; its slash-phrase and first-held-piece rows move to SPEC-0002 `test_graph_route_phrase_loads_its_node`, its one-word and dotted-compound rows are contradicted by SPEC-0002 PROMOTION_NEEDS_A_CONTIGUOUS_PHRASE | tests/test_graph_lint.py | — | retired |
| PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE (retired 2026-10-01) | test_plan_partial_phrase_does_not_promote, retired; its partial-token, prefix-fold and one-word rows are SPEC-0002 `test_promotion_needs_a_contiguous_phrase` cases, its short-word and stopword rows move to `test_graph_route_phrase_loads_its_node` | tests/test_graph_lint.py | — | retired |
| PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE (retired 2026-10-01) | test_plan_full_hit_on_non_expertise_stays_under_the_cut, retired: SPEC-0002 GRAPH_ROUTE_PHRASE_LOADS_ITS_NODE loads a phrase hit of any kind | tests/test_graph_lint.py | — | retired |
| PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE (retired 2026-10-01) | test_plan_without_hit_or_path_is_unchanged, retired: a golden of the replaced router's ID sets | tests/test_graph_lint.py | — | retired |
| PROMOTION_FLOODS_LOAD (retired 2026-10-01) | carried forward as SPEC-0002 PHRASE_TIER_FLOODS_LOAD | — | — | retired |
| DESCENT_TEST_NOW_SEEDS_THE_CHILD (retired 2026-10-01) | test_plan_descends_on_specific_term now holds SPEC-0002 COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE (its §10) | tests/test_graph_lint.py | — | retired |
| PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES | test_plan_infers_from_extension | tests/test_graph_lint.py | unit, InferenceTests; table rows: a bare manifest, pattern text as words, a literal-name pattern in a subdirectory, a slash piece without a star, a task wildcard against a slash pattern, the first path in task order, a backslash-only token | green |
| PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES | test_plan_infers_from_nested_lockfile | tests/test_graph_lint.py | unit, InferenceTests | green |
| PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES | test_plan_inferred_path_echo_is_normalized_and_sanitized | tests/test_graph_lint.py | unit, InferenceTests | green |
| PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES | test_plan_task_text_is_never_a_pattern | tests/test_graph_lint.py | unit, InferenceTests (adversarial) | green |
| HOSTILE_TASK_LINE | test_plan_hostile_task_line_never_raises | tests/test_graph_lint.py | unit, InferenceTests (adversarial: one fault class prints the notice and exits 0; the LOAD equals the route of the same task with its path token removed, amended 2026-10-01). The cap and length boundaries are untested by decision: the surface only reports (§7) | green |
| TASK_LINE_WITHOUT_PATHS | test_plan_infers_nothing_without_a_path_token | tests/test_graph_lint.py | unit, InferenceTests; guard | green |
| PATTERN_BRACE_SPLIT | test_plan_infers_from_extension | tests/test_graph_lint.py | unit, InferenceTests, its brace-pattern-tail row, which now asserts the node does not load (amended 2026-10-01) | green |
| EXTENSIONLESS_BARE_NAME | test_plan_infers_from_extension | tests/test_graph_lint.py | unit, InferenceTests, its bare and dotted Dockerfile rows | green |
| PLAN_PROMOTED_NODE_TAKES_ITS_CLOSURE (retired 2026-10-01) | test_plan_promoted_node_brings_required_parent, rewritten as SPEC-0002 `test_plan_phrase_entry_brings_required_parent` | tests/test_graph_lint.py | — | retired |
| PLAN_PROMOTED_NODE_TAKES_ITS_CLOSURE (retired 2026-10-01) | test_plan_promoted_node_descends_to_named_child, retired; its case becomes a row of SPEC-0002 `test_composed_child_needs_its_own_phrase` | tests/test_graph_lint.py | — | retired |
| LISTED_NODE_EDGES_REACH | test_listed_node_peer_is_reachable | tests/test_graph_lint.py | unit, ListedNodeEdgesTests (also covers SIBLING_UNREACHABLE_AFTER_GRAFT) | green |
| ORPHAN_ISLAND | test_unlisted_peer_island_still_unreachable | tests/test_graph_lint.py | unit, ListedNodeEdgesTests; guard | green |
| DELEGATION_LEAVES_ROUTE | test_delegation_sibling_routes_on_its_phrase | tests/test_graph_lint.py | integration (installed graph), DelegationRoutingTests | green |
| AGENT_DECLARES_EFFORT | test_lint_accepts_each_value_in_the_closed_set | tests/test_agent_lint.py | unit, LintEffortTests; guard | green |
| AGENT_DECLARES_EFFORT | test_lint_fails_on_missing_effort | tests/test_agent_lint.py | unit, LintEffortTests (CLI, fixture roster) | green |
| AGENT_DECLARES_EFFORT | test_lint_fails_on_effort_outside_the_set | tests/test_agent_lint.py | unit, LintEffortTests | green |
| AGENT_DECLARES_MODEL_CLASS | test_lint_accepts_each_model_class_token | tests/test_agent_lint.py | unit, LintModelClassTests; guard | green |
| AGENT_DECLARES_MODEL_CLASS | test_lint_fails_on_missing_model | tests/test_agent_lint.py | unit, LintModelClassTests (CLI, fixture roster) | green |
| AGENT_DECLARES_MODEL_CLASS | test_lint_fails_on_model_outside_the_set | tests/test_agent_lint.py | unit, LintModelClassTests | green |
| AGENT_MODEL_OUTSIDE_SET_AFTER_GRAFT | test_lint_fails_on_plant_agent_with_model_outside_the_set | tests/test_agent_lint.py | unit, LintModelClassTests | green |
| AGENT_WITHOUT_EFFORT_AFTER_GRAFT | test_lint_fails_on_plant_agent_without_effort | tests/test_agent_lint.py | unit, LintEffortTests | green |
| HOST_REJECTS_EFFORT_KEY | (none) the harvest's fresh-install gate per host, and the existing projection lint in `tests/test-full-install.sh`. Observed at the final tip 3c62b18: the fresh install passed for every host adapter, and all 20 installed agents keep `effort:` on the Claude Code install path. Whether another host warns on the key is not recorded | — | e2e; observed at tip | green |
| LEAF_BODY_CEILING_HELD | X336 case_ce_leaf_new_oversized | tests/test-seed-lint.sh | fixture (scope), `check_leaf_body_ceiling` | green |
| LEAF_BODY_CEILING_HELD | X339 case_ce_leaf_ratchet_ceiling_raised: a raised ceiling on a synthetic lock gives exit 1 | tests/test-ratchet-lint.sh | fixture (scope), `tools/ratchet-lint.py` | green |
| LEDGER_REGROWS | X340 case_ce_leaf_ratchet_member_added: a set member added on a synthetic lock gives exit 1 | tests/test-ratchet-lint.sh | fixture (scope), `tools/ratchet-lint.py` | green |
| SIBLING_OVER_CEILING | X341, a row of X336 | tests/test-seed-lint.sh | fixture (scope), `check_leaf_body_ceiling` | green |
| DELEGATION_SPLIT_INTO_SIBLINGS | X343, a row of X347: a delegation key in the wrong sibling | tests/test-seed-lint.sh | fixture (scope), `check_adopted_rule_homes` | green |
| DELEGATION_SPLIT_INTO_SIBLINGS | (none) the `delegation.harness-registration` entry in `ADOPTED_RULE_HOMES`; the check itself is held by X348 and X343 | tests/seed-lint.py | real-tree, `check_adopted_rule_homes` | green |
| VERBATIM_DRIFT | (none) one-time scratch record at each split's gate (§5) | — | manual record | pending |
| ADOPTED_RULE_HOMES | X347 case_ce_home_key_owned_twice | tests/test-seed-lint.sh | fixture (scope), `check_adopted_rule_homes` (batch 1b) | green |
| ADOPTED_RULE_HOMES | X348 case_ce_home_key_missing | tests/test-seed-lint.sh | fixture (scope), `check_adopted_rule_homes` (batch 1b) | green |
| STALE_POINTER | X349 case_ce_stale_pointer | tests/test-seed-lint.sh | fixture (scope), `check_adopted_rule_homes` (batch 1b) | green |
| HANDBACK_STARTS_AT_STATUS | X350, a row of the text-rules table: a `produced_by:` echo put back | tests/test-seed-lint.sh | fixture (scope), `check_text_rules` | green |
| HANDBACK_STARTS_AT_STATUS | X351, a row of the text-rules table: the handback `expertise_gap:` line removed | tests/test-seed-lint.sh | fixture (scope), `check_text_rules` | green |
| SPAWN_LOG_RECORDS_THE_ATTRIBUTION | X492 attribution, emulation, concurrent direct and specialist mints, exact retry, interrupted writes and ambiguous usage or review. A repeated ID used to hide a row | tests/test-brief.sh | fixture | green |
| TRUST_PATH_TAKES_THE_SECURITY_PASS | X494 TrustClaimTests: a path claimed by `repo:` and one by a file pattern name the trust crosscut; `trust: false` and subsystem paths name none; `trust:` on a subsystem is an error | tests/test_graph_lint.py | fixture | green |
| TRUST_PATH_TAKES_THE_SECURITY_PASS | X495 the security brief carries the SECURITY PATH block byte for byte; a tester brief does not | tests/test-brief.sh | fixture | green |
| TRUST_PATH_TAKES_THE_SECURITY_PASS | (none) the `TRUST_PATH_TAKES_THE_SECURITY_PASS` row of seed-lint's `TEXT_RULES`: `protocols/test-first.md` holds that the security pass is the one fix round of reviewer findings on the covered files; red id: `TRUST_PATH_TAKES_THE_SECURITY_PASS: protocols/test-first.md does not hold 'the security pass is their one fix round'` | tests/seed-lint.py | real-tree | green |
| BRIEF_DERIVES_THE_SPAWN_EFFORT | X502 six role, kind and label fixtures print their effort; the log records it; an unknown kind is refused; X503 a first review of trust paths reads `first-trust`; seen red first | tests/test-brief.sh | fixture | green |
| BRIEF_DERIVES_THE_MODEL_CLASS | X517 every role and kind composes its prior brief byte for byte (hashes from the prior tip); a changed class row adds one Model line; seen red first | tests/test-brief.sh | fixture | green |
| TOKEN_LEDGER_RECORDS_HOST_USAGE | X505 a full, a partial and an empty usage are stored as given or `not recorded`; an unknown spawn, a second record, a fractional count and an unknown key are refused; seen red first | tests/test-brief.sh | fixture | green |
| TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT | X950 a redacted real subagent transcript (7 messages, 13 records) sums to the independently computed totals; seen red against a reader that counts every record | tests/test-brief.sh | integration | green |
| TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT | X506 a hand transcript with a repeated message id, a 1h write and a `<synthetic>` record sums once per message; an empty transcript records `not recorded`; seen red first | tests/test-brief.sh | fixture | green |
| BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS | X515 a hand spawn log and ledger print `tests/fixtures/brief-log/log.out`; the three lines pass `session-metrics.py` in a delivery entry; no ledger, a broken ledger line and an empty log give their lines; seen red first | tests/test-brief.sh | fixture | green |
| BRIEF_NOTICES_AN_UNDERSIZED_BATCH | X516 an undersized RED with two more ready notices once and logs it; the exact batch, a security and a concurrency GREEN of one, and a GREEN with nothing else ready do not; an unknown increment is skipped, not refused; seen red first | tests/test-brief.sh | integration (installed plant) | green |
| BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES | X545 exact projection sharing, batch read bindings and a Run: increment's brief asks for the command and its result under `gates:`, a Review: increment's for the confirmation; a RED increment's carries no section; seen red first | tests/test-brief.sh | integration (installed plant) | green |
| RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME | X507 workers idle 4, 30 and 90 minutes against `5m`, `1h`, an invalid value and unset through the variable, the project setting and the agent frontmatter, plus each precedence step; a configured `1h` with a 5m-only last write, a one-hour last write and no write; seen red first | tests/test-resume-hook.sh | fixture | green |
| CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE | X508 numeric and lettered assignments flag phase drift and reserve their shared file when the task names another increment or none. An umbrella combines root and child GREENs, excluding linked and scratch directories; a fresh plan prints the ready RED and prose batches in order; an unrelated commit lands nothing, commits naming every contract slug land their increments, and with no git every increment is `landed: unknown`, exit 0; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION | X509 a hand fixture holds one increment under each of the three conditions and two by dependency; the report matches `tests/fixtures/cycle/held.out` byte for byte; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_CHECKS_THE_RED_HASHES | X510 a recorded RED file changed and one removed print `mismatch:` lines, exit 1; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_REFUSES_MALFORMED_INPUT | X511 a malformed first-case assignment in this unit, an unknown record kind, a spawn log line that is not JSON, a forward dependency and a `record-red` of a GREEN each exit 2 with one `cycle:` stderr line and no report; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY | X512 two runs give byte-identical output and leave the tree and git status unchanged; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_RECORDS_ATOMICALLY | X513 `record-red` and `record-tip` write the lines `tests/fixtures/cycle/record.out` holds; a re-record with other hashes is refused without `--ruling` and keeps `ruled` lines with it; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT | X514 the placed `docs/graph/cycle.py` runs from a fresh install with a spawn log `brief.py` wrote; seen red first | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN | X968 from the floor an increment with no recorded design and one with no `Design:` line are held and named, the ruling-pass line names them, and the plan without the floor holds nothing; killed a mutant that never holds | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_RECORDS_DESIGN_READINESS | X969 `record-design` writes the design and challenge lines; a consequential design without a challenge is refused and writes nothing; killed a mutant without the challenge check | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES | X970 a run result and a ticked criterion keep the design; a changed contract holds its increment alone until recorded again; killed a mutant that hashes ticks | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES | X971 `record-review` writes the review line of a logged review brief and the report counts first passes; another revision is refused with its line; killed a mutant without the log check | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE | X972 a cause at a second revision holds the increment and `record-design` refuses without `--resolution`; a cause on an accepted review is malformed; killed a mutant that ignores recurrence | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT | X975 landed GREEN increments with no reviewer outcome are named, blocking passes counted per increment, a cause first named after a fix flagged and a recurring one not; killed four mutants (no unrecorded line, RED rows listed, accepted passes counted, a recurring cause flagged) | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES | X977 an unnamed leaf's change holds nothing, a named leaf's change holds its increment alone, and record-design clears it; owed because a stale interface assumption reaches the implementer silently and no other check reads the leaf; seen red first; killed a mutant that hashes every leaf | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN | X976 a row recorded with the 8.8.1 digest (a literal taken with that release's `cycle.py`) stays ready and a new record carries the design-v2 digest; owed because a moved digest would hold every governed increment of every upgraded plant; killed a mutant that accepts only the new digest | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES | X978 a missing leaf (bare and backticked), a `..` path and an absolute path to an existing spec, and a symlink out are refused naming increment and path, writing nothing; a leaf under a symlinked `docs/graph/design/` is recorded (the backticked and symlinked-directory cases seen red first, 2026-12-03); owed because a path out of the design leaves would silently fingerprint an unrelated file; seen red first; killed a mutant without the containment check | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES | X992 a decision naming only another contract holds nothing; one naming this contract, or none, holds it; owed because every ruling otherwise held every governed increment, 30 architect passes on one plant's spec | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET | X993 test is printed against code, and the project report names the largest file; owed because the written rule alone was never applied: 4 of 534 large hand-backs mentioned size | tests/test-cycle.sh | integration (installed plant) | green |
| TESTS_COME_FROM_EVENTS_NOT_CONTRACTS | X994 the brief names the cited tests, a fix writes none and a findings tester is refused; X560 an unwritten `design` row fails; the text rows of seed-lint's `TEXT_RULES`; owed because specs, reviews and mutation passes each turned their own output into tests | tests/test-brief.sh, tests/test-spec-lint.sh, tests/seed-lint.py | integration (installed plant) | green |
| CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS | X979 a refutation verdict and a date in a §6 table keep the design, a changed rationale holds it; owed because every verdict landing in a shared table otherwise held every governed increment; seen red against the whole-table digest | tests/test-cycle.sh | integration (installed plant) | green |
| TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL | X951 one call records the spawn a transcript names once, names the one with several transcripts and the one with none, and a second call adds nothing; owed because the per-spawn call was a model turn per spawn | tests/test-brief.sh | fixture | green |
| BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION | X952 `--direct` logs role `session`, `--log` prints it as `produced_by: session`, the Spawns line counts it apart, an empty condition is refused | tests/test-brief.sh | fixture | green |
| BRIEF_BINDS_A_PRECOMPUTED_ROUTE | X953 the brief carries one fingerprinted route; the check says ok for the same task, role and graph and names mismatch or stale for a changed task line, role, unknown fingerprint and a modified node; owed because a worker that trusted a stale route would load the wrong nodes silently | tests/test-brief.sh | fixture | green |
| CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN | X980 the plain report is a prefix of the `--next` output, each ready batch gets its spawn, compose and record lines, nothing is written | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS | X981 nested checkout fallback and a pass is reused for identical inputs inside its freshness and run again for a changed input, command, environment, an expired, external or failed result and an excluded author; owed because a reused result on changed inputs is a false green | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED | X982 the default batch is unchanged and the opt-in arm gives an increment citing another spec its own batch; owed because the arm must not move a default | tests/test-cycle.sh | integration (installed plant) | green |
| TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS | X954 a timestamped transcript stores its span and `--log` prints it as informational worker time; one without timestamps stores none; owed because a duration that is inferred would be a fabricated measurement | tests/test-brief.sh | fixture | green |
| TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS | X957 a recheck over a claimed trust path prints no cheaper class and one off it prints the row's class; owed because the cheaper recheck row must never reach a trust-path review | tests/test-brief.sh | fixture | green |
| BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT | X958 a changed graph file and an untracked source file land in their two lists with their slots, and an unknown ref is refused; owed because a list read from git is what replaces the hand-written one | tests/test-brief.sh | integration (installed plant) | green |
| CYCLE_DRIVER_RUNS_A_GATE_QUIETLY | X983 a pass with counts, nothing collected failing, failures classed as assertion or error with the log path, a row with no command refused; owed because a quiet gate that hid a failure or an empty run is a false green | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET | X984 unresolved links, optional first-case selection and independent contract reads, no sheet, an open decision, a complete sheet, a decision with no home, no floor; owed because the hold is what makes the sheet exist before the code | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_PRECHECKS_A_HANDBACK | X985 gate, scope, acceptance, assignment binding, changed inputs, early stop and retry | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_DECIDES_THE_TEST_OWNER_ONCE | X986 a shared snapshot preserves distinct decisions and refreshes changed sources, a sheet follows the tester determination, a no-test RED is not ready, a legacy digest does not bypass a sheet | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION | X987 behavioral proof, exemption removal, interruption, skips-only, unreadable, timeout, non-test, omitted failures, sheet changes and input stability on reuse | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_PRECHECK_ATTRIBUTES_ITS_SCOPE | X988 committed stray, dirty-before, no git | tests/test-cycle.sh | integration (installed plant) | green |
| CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME | X989 trust handoff and shared correction round, spawn alone, blocked, stale revision, accepted | tests/test-cycle.sh | integration (installed plant) | green |
| GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS | X959 refusal, the two waivers, an increment brief, the per-increment sums | tests/test-brief.sh | fixture | green |
| BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK | X955 an implementer brief for a unit with evidence carries the reuse step, one without evidence and a reviewer brief carry none; owed because the paragraph must not appear in briefs that never use it | tests/test-brief.sh | fixture | green |
| BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT | X973 a held increment refuses the implementer brief; a ready one carries its design basis at medium; a brief naming no increment composes; killed a mutant that governs nothing | tests/test-cycle.sh | integration (installed plant) | green |
| BRIEF_RECORDS_THE_REVIEWED_REVISION | X974 the review brief logs revision, unit and increments; another role and a malformed revision are refused; killed a mutant that logs no revision | tests/test-cycle.sh | integration (installed plant) | green |
| BRIEF_SEPARATES_READING_FROM_WRITING | (none) the `BRIEF_SEPARATES_READING_FROM_WRITING` rows of seed-lint's `TEXT_RULES`; red id: `BRIEF_SEPARATES_READING_FROM_WRITING: core/method/delegation-briefs.md does not hold 'The write list bounds edits, not understanding'`; seen red first | tests/seed-lint.py | real-tree | green |
| PLAN_SLICES_BY_COHERENT_BEHAVIOR | (none) the `PLAN_SLICES_BY_COHERENT_BEHAVIOR` rows of seed-lint's `TEXT_RULES`; red id: `PLAN_SLICES_BY_COHERENT_BEHAVIOR: protocols/grill.md does not hold 'An increment is one coherent behavior'`; seen red first | tests/seed-lint.py | real-tree | green |
| SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED | (none) the `SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED` row of seed-lint's `TEXT_RULES`; red id: `SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED: protocols/recover.md does not hold 'A sibling manifestation outside that scope is recorded for its owner'`; seen red first | tests/seed-lint.py | real-tree | green |
| REVIEW_BRIEF_NAMES_THE_SECURITY_PASS | X503 claimed and ordinary files, unscoped order, grouped requests and rechecks. A different unit, increment or revision used to clear the warning | tests/test-brief.sh | fixture | green |
| IMPLEMENTER_WRITES_A_DESIGN_NOTE | (none) the `IMPLEMENTER_WRITES_A_DESIGN_NOTE` row of seed-lint's `TEXT_RULES`; red id: `IMPLEMENTER_WRITES_A_DESIGN_NOTE: agents/02-implementer.md does not hold 'restart of the component that holds state'`; seen red first | tests/seed-lint.py | real-tree | green |
| RED_TEST_HOLDS_ITS_EVIDENCE | (none) the `RED_TEST_HOLDS_ITS_EVIDENCE` row of seed-lint's `TEXT_RULES`; red id: `RED_TEST_HOLDS_ITS_EVIDENCE: skills/test-first/SKILL.md does not hold 'again after rebuilding the component that holds the state'`; seen red first | tests/seed-lint.py | real-tree | green |
| REVIEWER_CHECKS_STATE_AND_PLATFORM | (none) the two `REVIEWER_CHECKS_STATE_AND_PLATFORM` rows of seed-lint's `TEXT_RULES`; red: the require row named the missing sections and the forbid row the `spawn` line of the security section; seen red first | tests/seed-lint.py | real-tree | green |
| SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS | X498 a tester brief with `--security-path` carries the block, which names every class, the path tests and the confirmation | tests/test-brief.sh | fixture | green |
| AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK | M23 case_agents_recompose: a plant appends a line to `method/engineering-posture.md`; `--check` names `02-implementer.md` STALE with `--recompose-agents`; that run leaves every file outside `.claude/agents/` byte-identical, the implementer carries the line, `--check` is up to date; seen red first (the STALE line said re-run the install) | tests/test-install-placement.sh | integration | green |
| PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT | X499 PlanRoleTests.test_x499_role_leaves_out_its_own_prompt: the GREEN task line with `--role implementer` drops `agent.implementer` and `skill.holistic-editing`, keeps `protocol.verify`; seen red first | tests/test_graph_lint.py | integration (installed plant) | green |
| PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT | X500 the tester brief's step 1 carries `--role tester`; seen red first | tests/test-brief.sh | fixture | green |
| BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE | X500 a generic GREEN task line warns; a task line routing `expertise.<stack>` does not; seen red first | tests/test-brief.sh | fixture | green |
| REVIEWER_RUNS_NO_BUILD | (none) the `REVIEWER_RUNS_NO_BUILD` row of seed-lint's `TEXT_RULES`; red id: `REVIEWER_RUNS_NO_BUILD: agents/03-reviewer.md does not hold 'the builder runs the builds and test suites'`; seen red first | tests/seed-lint.py | real-tree | green |
| SLOW_COMMAND_LEAVES_THE_WORKER_TURN | (none) two require rows and a forbid row of seed-lint's `TEXT_RULES`; red id: `SLOW_COMMAND_LEAVES_THE_WORKER_TURN: core/method/bounded-execution.md does not hold "outlast the worker's cache lifetime"`; seen red first | tests/seed-lint.py | real-tree | green |
| GATE_OUTPUT_KEEPS_STATUS_AND_LOG | (none) a require row and a forbid row of seed-lint's `TEXT_RULES`; red id: `GATE_OUTPUT_KEEPS_STATUS_AND_LOG: protocols/verify.md does not hold "keeps the command's exit status"`; seen red first | tests/seed-lint.py | real-tree | green |
| CHARTER_FLAG_ONLY_FOR_PRIME_AGENT | X501 refused on a Claude Code plant; X502 refused on an opencode plant (seen red on the 8.3.2 tree); composed once `.prime/agent/` exists | tests/test-brief.sh | fixture | green |
| ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS | M25 case_agents_sections: `engineering-posture#1,4` composes sections 1 and 4 only, no Neighbours or reference-only section; `#1,99` stops the recompose naming section 99; seen red first | tests/test-install-placement.sh | integration | green |
| MAIN_SESSION_PLAYS_THE_ORCHESTRATOR | M24 case_orchestrator_style: settings select the style; the style carries the charter body and each always-loaded body once, no charter frontmatter, `keep-coding-instructions: true`; a hand edit is STALE and recomposed; seen red first. A `claude -p` probe in a fresh plant quoted the charter's second sentence and an always-loaded heading, and quoted neither with the setting removed | tests/test-install-placement.sh | integration | green |
| COMPOSER_SELECTS_A_SECTION_BY_SLUG | X523 a slug picks one section with no preamble; an unknown slug is a named ComposeError | tests/test-delivery-rules.sh | integration | green |
| MUST_REACH_RULE_IS_IN_EACH_NAMED_ROLE_PROMPT | X524 installed prompts carry the rule; removing it from each of three roles fails naming role and rule; `--check` in a plant reports it; seen red first by that removal | tests/test-delivery-rules.sh | integration | green |
| SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS | (none) the `SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS` rows of seed-lint's `TEXT_RULES`; red id: `SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS: templates/spec.template.md does not hold '- **Contract form:** kinds'`; seen red first | tests/seed-lint.py | real-tree | green |
| ARCHITECT_SETS_EACH_CONTRACT_KIND | (none) the `ARCHITECT_SETS_EACH_CONTRACT_KIND` rows of seed-lint's `TEXT_RULES`; red id: `ARCHITECT_SETS_EACH_CONTRACT_KIND: agents/01-architect.md does not hold "You set each contract's kind"`; seen red first | tests/seed-lint.py | real-tree | green |
| NO_SURFACE_OWES_EVERY_CONTRACT_A_TEST | (none) the `NO_SURFACE_OWES_EVERY_CONTRACT_A_TEST` rows of seed-lint's `TEXT_RULES`; red id: `NO_SURFACE_OWES_EVERY_CONTRACT_A_TEST: protocols/specify.md:1: 'every functional contract maps to at least one test'`; seen red first | tests/seed-lint.py | real-tree | green |
| REGISTRATION_POINTER | (none) the `REGISTRATION_POINTER` row of seed-lint's `TEXT_RULES` over the files of `REGISTRATION_REFERRERS`; the rule predates this contract, which was written over it on 2026-11-30, so no red was recorded for it here | tests/seed-lint.py | real-tree | green |
| HOOK_REACH | (none) the `HOOK_REACH` row of seed-lint's `TEXT_RULES` and its clause reader `_hook_reach_claim`; the rule predates this contract (2026-11-30), so no red was recorded for it here | tests/seed-lint.py | real-tree | green |
| KNOWLEDGE_PATHS | (none) the two `KNOWLEDGE_PATHS` rows of seed-lint's `TEXT_RULES`; the rule predates this contract (2026-11-30), so no red was recorded for it here | tests/seed-lint.py | real-tree | green |
| FORBIDDEN_SENTENCE_IS_IN_NO_COMPOSED_PROMPT | X910 the table holds the retired sentences; fresh claude-code and opencode prompts carry none (read by the X524 and X662 runs: `check_dir` reads both tables in one pass); one sentence restored across a line break in the reviewer is named by role and sentence by the tool and by `claude-code --check`, in the opencode tester by `opencode --check`; seen red first (no `FORBIDDEN` table, then 13 findings on the 8.5.0 install) | tests/test-delivery-rules.sh | integration | green |
| FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE | X911 `--tree` on the seed passes; a planted sentence is named by file and sentence; seen red first (eight findings on the 8.5.0 tree); `--scan` names a sentence wrapped across a line in a plant node and passes the cleaned tree, seen red first (no `--scan` arm) | tests/test-delivery-rules.sh | integration | green |
| SPEC_LINT_READS_THE_CONTRACT_FORM | X560 case_contract_form_is_read: a missing Check line and an unknown kind fail, named; the spec without the form line or Check lines owes legacy rows; a legacy spec's labelled run owes its result while the unlabelled contract keeps its slug link; seen red first | tests/test-spec-lint.sh | fixture | green |
| SPEC_LINT_HOLDS_EACH_KIND_TO_ITS_EVIDENCE | X561 case_each_kind_owes_its_evidence: run without result or command, review without spawn id, covered naming a missing or comment-only test, and the declared-values table's Check line; drafts pass with the plan form; seen red first | tests/test-spec-lint.sh | fixture | green |
| SPEC_LINT_LINKS_A_TEST_CONTRACT_BY_ITS_COVERS_CELL | X562 case_test_contract_is_linked_by_covers: no covering row, an accepted or dropped row, a missing test, a Covers typo, bad Test, Origin and Status cells, an implemented pending row, and zero test files; seen red first | tests/test-spec-lint.sh | fixture | green |
| SPEC_LINT_ACCEPTS_A_SPEC_WITH_NOTHING_TO_TEST | X563 case_nothing_to_test_needs_no_rows: run and review only, no §10 rows, no tester tick, passes; the trust-path line restores the tester's sign-off; seen red first | tests/test-spec-lint.sh | fixture | green |
| SPEC_LINT_COUNTS_CONTRACTS_BY_KIND | X564 case_counts_by_kind: the kinds line beside a legacy spec, `--list` evidence, and no line over legacy specs alone; seen red first | tests/test-spec-lint.sh | fixture | green |
| SPEC_LINT_SLICES_A_NEW_FORM_SPEC | X565 case_slice_reads_the_new_form: the block and the Covers-matched row under its header, one `--lines` row; seen red first | tests/test-spec-lint.sh | fixture | green |
| SPEC_LINT_READS_A_TEST_CELL_AS_THE_WORTH_CHECK_DOES | X941 case_test_cell_reads_as_the_worth_check_does: a spaced TypeScript title covers its contract and `--list` names it; a title the suite lacks is uncovered; `./` is read normalised; `Class::method` is found by the method; a cell with no name or no path fails; seen red first (the spaced title was "not file::name") | tests/test-spec-lint.sh | fixture | green |
| ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES | M22 case_agents_compose: the implementer's six always-loaded bodies once each with no frontmatter; `11-pentest.md` byte for byte; a hand edit is STALE to `--check` | tests/test-install-placement.sh | integration | green |
| ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES | (none) the `ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES` row of seed-lint's `TEXT_RULES`: the `graft.gate.projection-drift` row holds `install.sh claude-code --check`; red id: `ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES: protocols/graft.md graft.gate.projection-drift does not hold 'install.sh claude-code --check'` | tests/seed-lint.py | real-tree | green |
| TRUST_MARKER_IS_SETTLED | X496 TrustMarkerTests: `--trust-unsettled` names the unset and the pathless crosscut only; the lint warns on the pathless one and exits 0 | tests/test_graph_lint.py | fixture | green |
| TRUST_MARKER_IS_SETTLED | X497 case_run_lists_unsettled_trust_markers: graft-run's judgment items, before the gate table | tests/test-graft-tools.sh | integration (synthetic plant) | green |
| TRUST_MARKER_IS_SETTLED | (none) the `TRUST_MARKER_IS_SETTLED` row of seed-lint's `TEXT_RULES`: the `grow.gate.disclosure` row holds `graph-lint.py --trust-unsettled`; red id: `TRUST_MARKER_IS_SETTLED: protocols/grow.md grow.gate.disclosure does not hold 'graph-lint.py --trust-unsettled'` | tests/seed-lint.py | real-tree | green |
| BOOTSTRAP_STEP2_LOADS_A_MENU | X352, a row of the text-rules table: step 2 reworded alike in all six copies | tests/test-seed-lint.sh | fixture (scope), `check_text_rules` | green |
| BOOTSTRAP_STEP2_LOADS_A_MENU | X353, a row of the text-rules table: step 2 re-wrapped in all six copies passes; guard | tests/test-seed-lint.sh | fixture (scope), `check_text_rules` | green |
| ADOPTED_RULES_NOT_PENDING | X354, a row of the text-rules table: one §6 pending phrase planted | tests/test-seed-lint.sh | fixture (scope), `check_text_rules` | green |
| ADOPTED_RULES_NOT_PENDING | X355, a row of the text-rules table: a pending phrase wrapped across a line break | tests/test-seed-lint.sh | fixture (scope), `check_text_rules` | green |
| PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES | test_plan_infers_through_a_slash_pattern | tests/test_graph_lint.py | unit, InferenceTests (fix batch); guard | green |
| PLAN_PROMOTED_NODE_TAKES_ITS_CLOSURE (retired 2026-10-01) | test_plan_seed_closure_is_accounted_before_promotion, rewritten as SPEC-0002 `test_plan_requires_outranks_composed` | tests/test_graph_lint.py | — | retired |
| TEMPLATE_CHANGE_UNDER_SPEC_0003 | (none) SPEC-0003 verify command; held for the owner | — | verify record | pending |
| EFFORT_NOT_APPLIED_PER_SPAWN | (none) reader: the brief's effort line; field held by SPAWN_LOG_RECORDS_THE_ATTRIBUTION | — | review | pending |
| IMPLEMENTER_EDITS_A_TEST | (none) the RED hash re-check at the commit boundary and the tip | — | commit boundary | pending |
| RULING_RELAXES_A_CONTRACT | (none) reader: the ruling record and §12 | — | review | pending |
| CONTENT_STEERED_GAP | (none) reader: the caller's check before a research-scout request | — | review | pending |
| QUESTION_ENTRY_LOST | (none) the orchestrator's entry count before the ruling pass | — | process record | pending |
| WORKER_GUESSES | (none) reader | — | review | pending |
| RULING_PASS_SKIPPED | (none) reader | — | review | pending |
| GRILL_WAVES_LEVELS_FROM_DEPENDS_ON | X361 case_waves_levels_scheduled_plan: the full §6 header, then exactly the five wave lines in wave-then-document order, exit 0; increment 2 depends on a library page and stays in wave 2 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope), `--waves` on the scheduled fixture plan | green |
| GRILL_WAVES_LEVELS_FROM_DEPENDS_ON | X362, a row of X361: increment 4's `Depends on:` set to `none` prints it in wave 1 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_LEVELS_FROM_DEPENDS_ON | X363, a row of X361: after `write_ledger`, the same wave lines (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_LEVELS_FROM_DEPENDS_ON | X364, a row of X361: increment 3's `Depends on:` set to the library page alone keeps increment 3 in wave 1 and increment 4 in wave 2 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_OVERLAP_IS_A_WARNING | X366 case_waves_overlap_brace_pair: with increment 3's files set to `tests/test_{forms,store}.py`, exactly one overlap warning, for increments 1 and 3 on `tests/test_forms.py`, none for 3 and 4; exit 0 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_OVERLAP_IS_A_WARNING | X367, a row of X366: increment 3's `tests/*.py` gives the full line `WARN §9 increments 1 and 3 may run together and both name tests/test_forms.py` (R0.6; in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_OVERLAP_IS_A_WARNING | X368, a row of X366: increment 3's `test_forms.py` gives the full line `WARN §9 increments 1 and 3 may run together and both name tests/test_forms.py` (R0.6; in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_OVERLAP_IS_A_WARNING | X369, a row of X366: the header prints, and neither prose words nor `forms.submit`, named by two independent increments, give an overlap warning (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_OVERLAP_IS_A_WARNING | X370, a row of X366: plain `grill-lint.py` on the brace-pair plan prints no overlap line, exit 0 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope); guard | green |
| GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE | X371, a row of X373: the fixture plan prints the unscheduled header, no wave line and no warning, exit 0 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE | X372, a row of X373: only increment 1 carries `Phase: RED`; increment 2 prints `(no phase)` and one `WARN §9 increment 2: no Phase: field`, exit 0 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT | X373 case_waves_not_computed_forward_dependency: the not-computed header, no wave line, exit 1, and the plain lint's forward-dependency line (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT | X374, a row of X373: the same for a dependency on an increment that does not exist (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT | X373 prints the not-computed header; that `--warn` exits 0 over a forward dependency is X377's replay of case 12's `--warn` record with `--waves` (the former X375 row, removed as their duplicate: a mutant making `--warn` exit 1 is killed by X377 alone) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT | X376, a row of X373: the invented contract of case 7 leaves the wave lines printed, exit 1 (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT | X380, a row of X373: two inline increments carrying one number print `waves: not computed — §9 has duplicate increment numbers`, no wave line, and the plain lint's exit status (R0.13; in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED | X377 case_waves_existing_plans_same_exit: the `lint` helper records each plan and flag set cases 1 to 32 lint (case 16 removed: case 22 holds the orphan rule at any name and depth); the block lints each again with and without `--waves` and asserts the same exit status, every plain line present in the `--waves` output in the same relative order, and no line beginning `Traceback` (R0.7; in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope); guard | green |
| GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED | X378, a row of X377: no plain run of a recorded plan prints a `waves:` line, a `  wave ` line, an overlap warning or a phase warning (in the collecting block, R0.3) | tests/test-grill-lint.sh | fixture (scope); guard | green |
| GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE | X486 case_batches_from_effort_table: the scheduled fixture plan prints `batches: 5 spawn(s) for 5 increment(s) — 2 tester, 2 implementer, 1 prose`, exit 0 | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE | X487, a row of X486: increment 4 with no dependency joins increment 1 in one RED tester line at size 7 | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE | X488, a row of X486: a `hard` GREEN prints alone at size 1; two `low` GREENs share one line at size 5 | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE | X489, a row of X486: two GREENs naming one file, one of them `hard`, print as consecutive batches, the second marked `after the batch above` | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE | X490, a row of X486: increment 1 with no `Effort:` warns and prints alone | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE | X491, a row of X486: a forward dependency prints `batches: not computed`, exit equal to the plain lint (1) | tests/test-grill-lint.sh | fixture (scope); guard | green |
| GRILL_TEST_KIND_CITES_A_RISK_ROW | X540 case_x540_test_kind_cites_a_risk_row: a test-kind contract passes cited by quoted risk prefix or test name; an uncited one fails naming file, increment, contract and the covering rows; seen red first | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_NO_TEST_KIND_SCHEDULES_NO_RED | X541 case_x541_no_test_kind_schedules_no_red: run, review and covered contracts alone with tests named, or with `Phase: RED`, fail; seen red first | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_RUN_AND_REVIEW_NEED_THEIR_FIELDS | X542 case_x542_run_and_review_need_their_fields: a missing `Run:` or `Review:` fails naming the contract; a parenthesised label passes; seen red first | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_LEGACY_PLAN_LINTS_UNCHANGED | X543 case_x543_legacy_plan_lints_unchanged (guard): a spec with no form line and no Check line keeps `none — <why>; proved by <run>` passing | tests/test-grill-lint.sh | fixture (scope) | green |
| GRILL_READS_A_CHECK_LABEL_IN_A_LEGACY_SPEC | X544 case_x544_legacy_spec_check_label_is_read: a legacy spec's `Check: run` contract needs `Run:` and its unlabelled contract a cited §10 row; seen red first | tests/test-grill-lint.sh | fixture (scope) | green |
| ADOPTED_RULE_HOMES | (none) the `delegation.waves` entry in `ADOPTED_RULE_HOMES` (increment 2); red id: the finding line `delegation.waves: not owned by core/method/delegation-sequencing.md, its one home under SPEC-0005 (owned by no node)`; the check itself is held by X347 and X348. While the entry is carried, `tests/test-seed-lint.sh` stops at its clean-copy baseline, so each tip lists that baseline line as expected-red and the rest of the script as `not run` (R0.4) | tests/seed-lint.py | real-tree, `check_adopted_rule_homes` | green |
| UNDECLARED_DEPENDENCY | (none) the orchestrator's check at RED observation that the test fails for the right reason, and the reviewer | — | review | pending |
| FALSE_OVERLAP | X368, a row of X366: a bare name warns whatever directory it really sits in, and the exit status does not change | tests/test-grill-lint.sh | fixture (scope) | green |
| MISSED_OVERLAP | X369, a row of X366: a file named only in prose gives no warning | tests/test-grill-lint.sh | fixture (scope) | green |
| STALE_SCHEDULE | X361 case_waves_levels_scheduled_plan: the header says the schedule is static and that what is committed is not read | tests/test-grill-lint.sh | fixture (scope) | green |
| EARLY_RED_CONTRACT_AMENDED | (none) the RED hash re-check before the GREEN commit (`soft`), and the old and new hashes recorded beside the ruling id | — | commit boundary | pending |
| EXPECTED_RED_MASKS_A_REGRESSION | (none) `judgment`: the orchestrator compares the tip's failing ids with the expected-red list by hand, in the batch record (R0.14) | — | tip record | pending |
| EXPECTED_RED_PASSES_EARLY | (none) the orchestrator's tip comparison by test id; the id goes to the question file | — | tip record | pending |
| CARRIED_RED_LEAVES_THE_BRANCH | (none) the owner's publish go-ahead, and a final tip with an empty expected-red list and no `not run` id | — | tip record | pending |
| ABORTED_STEP_HIDES_CASES | (none) the tip record's `not run` list (R0.12); for `tests/test-grill-lint.sh`, the collecting block (R0.3), which X361 to X380 run in | — | tip record | pending |
| RED_WRITES_A_HELD_TEST_FILE | (none) the orchestrator's dispatch check that an early RED's files are disjoint from every live lane, backed by the RED hash re-check (`soft`) | — | dispatch record | pending |
| BATCH_PAUSED_FOR_ONE_INCREMENT | (none) the reviewer at verify, against the batch record's per-increment holds | — | review | pending |
| KERNEL_POINTS_AT_THE_SESSION_RECORD | (none) seed-lint on the real tree (increment 10's check); red id: the finding line naming `core/AGENTS.md §3.2` | tests/seed-lint.py | real-tree, the kernel check | green |
| KERNEL_POINTS_AT_THE_SESSION_RECORD | X381 case_ce_kernel_session_record_pointer: on a copy, the sentence removed from §3.2 gives the `core/AGENTS.md §3.2` line | tests/test-seed-lint.sh | fixture (scope), the kernel check | green |
| ADOPTED_RULE_HOMES | (none) the `tiers.contained-lane` and `canonize.why-record` entries in `ADOPTED_RULE_HOMES`, moved there on 2026-11-30 when the tier-lanes gate, which counted their owners, retired (ADR-0006's amendment of that date); the check itself is held by X347 and X348 | tests/seed-lint.py | real-tree, `check_adopted_rule_homes` | green |
| ADOPTED_RULE_HOMES | (none) the `stewardship-posture.session-record` and `canonize.session-record` entries in `ADOPTED_RULE_HOMES` (increment 10); red ids: `stewardship-posture.session-record: not owned by core/method/stewardship-posture.md, its one home under SPEC-0005 (owned by no node)` and `canonize.session-record: not owned by protocols/canonize.md, its one home under SPEC-0005 (owned by no node)`; the check itself is held by X347 and X348 | tests/seed-lint.py | real-tree, `check_adopted_rule_homes` | green |
| KERNEL_POINTER_TRIMMED | X381 case_ce_kernel_session_record_pointer: dropping the sentence fails naming `core/AGENTS.md §3.2` | tests/test-seed-lint.sh | fixture (scope) | green |
| SESSION_RECORD_NOT_KEPT | (none) `judgment`: canonize's walk, and the librarian's "no session record" or missing-item finding, which the delivery shows | — | review | pending |
| RECORD_ITEM_LEFT_UNFILED | (none) `judgment`, with the next session's start read as the `detective` backstop: items with no "Canonize status" line are named in its newest "Open threads" block | — | review | pending |
| SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD | X382 scn_x382: an installed plant whose coverage record claims `plans/` ABSENT with its reason, whose `plans/` holds the placed `sessions/_session-record.template.md` and whose `grill.md` scaffold is renamed `.unfilled.md`, gives no CONTRADICTED line naming the form and no finding on `plans/`; in the same run an untouched `runbooks/rollback.md` scaffold in an ABSENT row is still named as the seed's unfilled scaffold | tests/test-growth-audit.sh | integration | green |


## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| Does the kernel need words for the menu rule, or a pointer to the delegation siblings? | FIRST MOVE says "read only those (and their `requires:` closure)"; §1 names `method.delegation` for model classes and bounds, which move to siblings | Ruled at ruling pass 0: no kernel edit; held for the owner's confirmation | owner | the owner's answer |
| SPEC-0003 `BRIEF_TEMPLATES_BYTE_IDENTICAL` and the two templates this spec edits | a live contract of another spec reads red if re-run | Ruled at ruling pass 0: SPEC-0005 does not edit SPEC-0003; held for the steward | steward; docs-librarian | the owner's answer |
| Lifecycle protocols graft, grow, harvest | adr-0007 set a larger ceiling for them on purpose | Ruled at ruling pass 0: ledger members, not split this round; held | owner | the owner's answer |
| The `## Leaves` mechanical check | the owner asked for the shape, not a check | Ruled at ruling pass 0: withdrawn; doctrine only; held for a possible restore | owner | the owner's answer |
| Promotion uncapped on the per-prompt route hook | a pasted document can promote many nodes (cost only) | Ruled at ruling pass 0: uncapped, per the owner's decision; informational. Since 2026-10-01 a pasted document is not routed (SPEC-0002 LONG_TASK_ABSTAINS_WITH_NOTICE) and the ruling carries forward as SPEC-0002 PHRASE_TIER_FLOODS_LOAD | owner | the owner's answer, if any |
| Mutation scope | "every increment gets a mutant" has two readings | Ruled at ruling pass 0: every increment inside the mandatory classes; held for confirmation | owner | the owner's answer |
| Plant-authored agents and the required `effort:` | agent-lint ships into plants | Ruled at ruling pass 0: every agent; informational | owner | the owner's answer, if any |
| The ledger freezes membership, not size | a member may still grow to `MACHINERY_BODY_CEILING` | Accepted under simple; noted by the tester | architect | a later round |
| Fixture rows for the three text rules contracted on 2026-11-30 | `tests/test-seed-lint.sh` plants a violation of each (`registration-referrer`, `hook-reach`, `hook-reach-true-claims`, `knowledge-path-shipped`, `knowledge-path-self`), but those rows carry no X label, so a §10 row citing them cannot bind under seed-lint's label check | Only the real-tree rows map them; each fixture row is a §10 row once it carries a label | steward | the session labelling the five fixture rows |
| §6 "Finding fragments" no longer matches seed-lint's text for four rows | `adopted rule still reads as pending`, `step 2 differs from SPEC-0005`, `delegation split` and `names method/delegation.md beside <key>` occur nowhere in `tests/seed-lint.py` (read 2026-11-30); its findings now begin with the rule's slug, or read `<key>: not owned by <home>`, and the old second ADOPTED_RULE_HOMES fragment is STALE_POINTER's `<key>; point at <home>` | The contracts hold; only the fragment column is stale | architect | an amendment that rewrites the four fragments from the current findings |

## 12. Changelog

The harvest's working records (questions, rulings, reviews, mutation reports) are
kept outside the seed.

- 2026-09-26 — created in `draft` by `architect` in the joint specify and grill
  pass: §0 to §2, §4 to §8, §11 authored; §3 and §9 drafted for `product`; §10 a
  stub for `tester`. Thirteen contracts. Includes the owner's four additions
  received during the pass: regulated spawn effort, the menu rule, and the branch
  shape and leaf rule. Version 0.1.
- 2026-09-26 — version 0.2, ruling pass 0, by `architect`. Still `draft`.
  Contract count 13 → 12: the `## Leaves` shape check removed as a plant-facing
  obligation the owner did not ask for (held for the owner). §4: the inference
  contract gains the hostile-token and cap/no-raise clauses; the closure and
  listed-edges Givens are made precise; the effort contract holds plant agents
  too. §6: effort row 1 defines a security surface and row-1 departures fail
  closed; the RED hash re-check; the self-amendment limits and the question-file
  rules; the mutation scope; path matching, caps and echo sanitizing; the
  pattern note; the stack-gap rule; the joint pass and the latitude guard move to
  `protocols/specify-joint-pass.md` (specify was near the leaf ceiling); the
  three bloat-audit splits approved, the humanizer kept whole, the lifecycle
  protocols held; the finding fragments; the host-parity home for the
  no-write-inspection rule. §7: the security review's failure modes added. §3
  and §9: the product review applied (AC-8a, AC-18 to AC-20 new; AC-5
  withdrawn). §10: the tester's draft pasted. §2, §5, §11 aligned.
- 2026-09-26 — version 0.3, ruling pass 1, by `architect`. Status `draft` →
  `active`, with all four sign-offs in §0 and `status_evidence`; it lands in the
  change that carries its remaining RED. §6 "Path-like token": the length skip
  precedes the 64-token count, and the strip repeats until stable. §4
  DELEGATION_SPLIT_INTO_SIBLINGS: a redundant clause removed; the property still
  holds. §9: AC-19 carries the full self-amendment limit. §10 reshaped so
  seed-lint binds every row: bare method names for Python rows, one shell case
  per row opening with its invariant label, `—` where no test file exists;
  statuses set from the first RED batch. No contract changed.
- 2026-09-26 — version 0.4, ruling pass 2, by `architect`. Still `active`. §6
  "Path-like token": the path-like test runs before normalization, so a
  backslash-only token is not path-like (the order increment 6 implemented).
  §10: the rows of increments 6, 7, 10 and 11 and the two DelegationRoutingTests
  rows flip `red` → `green` at the batch-2 tip; status column only. No contract
  changed.
- 2026-09-26 — version 0.5, ruling pass 3, by `architect`. Still `active`. §6
  `delegation.green-self-test`: the test-edit ban covers REFACTOR, with test
  cleanup routed to the next tester spawn, and the merged T2 path unchanged. §2:
  pointer repairs reach two corpus pages whose cited home moved. No contract
  changed.
- 2026-09-26 — version 0.6, ruling pass 5, by `architect`. Still `active`. §6
  "Trigger phrase" tokens are the router's whole tokens, so `net10.0` is one
  token. ~~This narrows promotion and relaxes nothing;~~ (corrected at ruling
  pass 6: this narrows promotion, except that a piece whose parts were all under
  three characters, such as `ci-cd`, now reads as a phrase that promotes on the
  exact whole compound; graph-sourced, no security impact per the security
  review) it is a routing grammar on the increment-6 parser, so its GREEN runs as
  a batch of one at high effort with a `security` review. §4 ADOPTED_RULE_HOMES
  "And" clause: the scan widens to `documentation/` and the root front-door and
  prompt files, and a pointer wrapped across two lines is read as one; a
  widening, not a relaxation. §10: X347 to X355 flip to `green`; rows added for
  the fix batch's new tests. This version commits in the same change as the fix
  batch's RED.
- 2026-09-26 — version 0.7, ruling pass 6, by `architect`. Still `active`. §12's
  v0.6 "narrows promotion and relaxes nothing" corrected. §6 "Effort": the host
  facts a plant needs move back into `core/method/delegation-model-classes.md`,
  which installs into plants, and the Claude Code overlay points at the leaf;
  this corrects a ruling-pass-5 decision that sent them to an overlay
  `install.sh` never places, and relaxes no contract. §2 aligned. §10: the
  partial-version row and X356, X357 flip to `green` (F2 tip 49/49); rows added
  for batch F3. `status_evidence` updated.
- 2026-09-26 — version 0.8, final status pass, by `architect`. Still `active`;
  no contract changed. §10: X360 flips to `green` (increment 43, 3c62b18);
  HOST_REJECTS_EFFORT_KEY is set from the fresh-install observation at the final
  tip. The other `pending` rows stay pending because no test or record binds
  them: VERBATIM_DRIFT and TEMPLATE_CHANGE_UNDER_SPEC_0003 are verify records
  (the second is held for the owner), and the rest are reader rows. §6 "Effort":
  "overrides the session's effort level" now reads "sets the effort for every
  spawn of that definition", matching the model-class leaf. `status_evidence`
  cites the final tip, the fresh-install gate and the mutation totals.
- 2026-09-26 — text cleanup, no contract change: session identifiers, worker
  labels and paths to the harvest's working records removed; reasons kept in
  words.
- 2026-09-28 — version 0.9, 7.31.0 wave scheduling, joint specify and grill
  pass at design latitude balanced. Still `active`.
  - The owner's decisions:
    - tester REDs run ahead of implementer GREENs in dependency-ordered waves;
    - work runs in cycles: a RED wave, a GREEN wave over the clean increments
      with no ruling pass before it, the tip, then one ruling pass per cycle
      over every flag, and a re-issue of the held increments only;
    - the unit that pauses is the increment, never the batch;
    - spawn sizes stay as `delegation.effort-scale` gives them.
    O-5's timing clause yields for independent work (adr-0012).
  - §0, §1, §2 (session): the version, links, latitude, the eighth summary
    item and the scope bullets. §2's out-of-scope entry now names the declined
    O-18 form precisely.
  - §3.1 (product): the wave behaviour, the cycle, the per-increment hold, the
    tip's expected-red and not-run lists, and the pointer to `delegation.waves`.
  - §4 to §8 (architect): five `GRILL_WAVES_*` contracts; the "Waves" and
    "Wave report" rules; the ruling pass rewritten to the cycle; the
    `delegation.tip-cadence` pointer; an adopted-rule-homes row; eleven
    failures, with `RULING_PASS_SKIPPED` narrowed; examples.
  - §9 (product): AC-14 and AC-19 amended; AC-21 to AC-27 added.
  - §10 (tester): 32 `pending` rows, labels X361 to X380 in
    `tests/test-grill-lint.sh`'s collecting block. This §10 commits with the
    cycle-1 RED, because seed-lint stays red on the new labels until then.
  - Rulings R0.1 to R0.21 settle the joint pass's questions, and the
    refutation of adr-0012 and R0.1. The rulings are kept with the round's
    working records outside the seed.
- 2026-09-28 — version 0.10, the session record, by `architect`, folded into
  7.31.0 at the owner's request before the first RED (adr-0013). Still
  `active`. §0 links and sign-off; §1 the ninth summary item and the contract
  count (seventeen → eighteen); §2 scope lines, and the kernel's out-of-scope
  entry narrowed to exclude the one §3.2 sentence; §4 new
  KERNEL_POINTS_AT_THE_SESSION_RECORD; §6 two adopted rule homes
  (`stewardship-posture.session-record`, `canonize.session-record`) and the
  new "Session record" shape; §7 KERNEL_POINTER_TRIMMED,
  SESSION_RECORD_NOT_KEPT, RECORD_ITEM_LEFT_UNFILED; §8 three examples. No
  contract relaxed. §9 (product) and §10 (tester) follow in their own passes.
- 2026-09-28 — version 0.11, ruling pass 1, by `architect`. Still `active`.
  §1 the contract count (eighteen → nineteen) and the growth-audit test file;
  §2 the session-record scope line names growth-audit; §4 new
  SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD (R2.1: growth-audit read the placed
  form as an unfilled scaffold, so an honest ABSENT `plans/` could never
  pass); §6 the canonize status line reads "awaiting", the doctrine's word
  (R2.2), and the Migration row names where the migration runs for an
  existing and a new plant (adr-0014); §8 the wave-report examples print the
  contract-ref count the tool prints (R2.7). No contract relaxed. The rulings
  are kept with the round's working records outside the seed.
- 2026-09-28 — version 0.11, the product and tester passes. Still `active`.
  §9 (product): AC-26 allows a charter one sentence that names the wave rule
  and ends in its pointer; new AC-32 holds SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD.
  §10 (tester): X361 to X380, their failure rows and the `delegation.waves`
  rule-home row flip to `green` (cycle 1's GREEN); the session-record rule
  homes and the real-tree kernel check stay `red` until their doctrine commits;
  new X382 `red`, in `tests/test-growth-audit.sh`. Product and tester re-signed
  at v0.11.
- 2026-09-28 — version 0.12, final status pass, by `architect`. Still
  `active`; no contract changed. The session-record and plant-pickup
  increments landed, and the final tip ran every step green, with the
  expected-red and `not run` lists empty. §10: X381 (`tests/test-seed-lint.sh`
  ran past its baseline), X382, the kernel check's real-tree row and the two
  session-record `ADOPTED_RULE_HOMES` rows are `green`; every other row keeps
  its status. §10's dated note records the same flips in the tester's pass.
- 2026-09-28 — the owner's latitude rule, by `docs-librarian`. Still `active`;
  no contract id changed. The owner, verbatim: "the 3 values needs to be
  present and those postures/modes need to go akin to Tiers mode - need to be
  engaged based on request/tone/what we are trying to accomplish - or when in
  doubt asked to use at the beginning of the spec definition/request". §3.3,
  §6 "Design latitude" and the joint-pass step 0 row now say the session
  classifies the latitude and asks only in doubt; the three values stay. §9
  AC-16's wording changes the same way. No test covers it: it is
  detective, judged by the reviewer at verify, and it holds against
  `protocols/specify-joint-pass.md` as it reads now.
- 2026-09-28 — version 0.13, by `docs-librarian`. The latitude amendment in the
  entry above is this version, and §0's Version line now says so. Nothing else
  changed.
- 2026-09-29 — version 0.14, test consolidation
  (`docs/plans/grill-test-consolidation.md`, S5), by `architect`. Still
  `active`. §4, narrowing six contracts on the owner's confirmation of that
  plan's §4: DELEGATION_SPLIT_INTO_SIBLINGS drops the `peers:` and
  `## Neighbours` clauses, and its key homes are rows of the
  ADOPTED_RULE_HOMES map (§6 "Adopted rule homes" says so);
  AGENT_DECLARES_EFFORT drops "each shipped agent's effort equals its row in
  the §6 default table", and §6 replaces that table with a pointer to the
  agents' frontmatter, the one home; LEAF_BODY_CEILING_HELD drops the stale-
  and unknown-member clauses (ratchet-lint still refuses growth of
  `OVERSIZED_LEAVES`); ADOPTED_RULE_HOMES drops the wrapped-pointer and the
  front-door and root-prompt scope clauses; KERNEL_POINTS_AT_THE_SESSION_RECORD
  drops the moved-sentence and emptied-directory clauses;
  GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED drops the golden clause. §7
  HOSTILE_TASK_LINE notes that the cap and length boundaries are untested by
  decision. §9 AC-9, AC-10 and AC-28 follow. §10: the rows of deleted cases
  go (the wide-descent warn, the three cap and length cases, the two suffix
  cases, the load-when entry case, the real-roster effort table case, X337,
  X338, X342, X344, X345, X356 to X360, X365, X379); folded cases point at
  their survivors (the promotion rows at
  `test_plan_promotes_expertise_past_the_scored_cut` and
  `test_plan_partial_phrase_does_not_promote`, the inference rows at
  `test_plan_infers_from_extension`, the descent rows at
  `test_plan_descends_on_specific_term`; X339 and X340 at
  `tests/test-ratchet-lint.sh`; X341 in X336; X343 in X347; X350 to X355 as
  rows of the text-rules table; X362 to X364 in X361; X367 to X370 in X366;
  X371 to X376 and X380 in X373; X378 in X377). The coverage-binder sentence
  goes.
- 2026-09-29: consolidation close-out, by the docs-librarian (spawn
  `session.10.docs-librarian.1`). Spec text only; the version stays 0.14. The
  sibling frontmatter paragraph no longer names the retired
  `PREVENTS_OVERLAP_CEILING`; the §10 guard paragraph records where X370, X378
  and X379 went; `status_evidence` adds `tests/test-grill-lint.sh` and
  `tests/test-ratchet-lint.sh`, which hold §10 rows.
- 2026-09-30: version 0.15, 7.35.0, by `architect`, written ahead of its
  RED ([ADR-0022](../decisions/adr-0022-the-plant-model-map.md), from the
  owner's ruling D9). Still `active`. §4 gains AGENT_DECLARES_MODEL_CLASS
  beside AGENT_DECLARES_EFFORT: agent-lint holds `model:` to the closed set
  `opus`, `sonnet`, for plant agents as well. §6 gains "Model class token",
  which names the set and points at the plant's model map. §7 gains
  AGENT_MODEL_OUTSIDE_SET_AFTER_GRAFT. §9 gains AC-33. §10 gains four rows in
  `tests/test_agent_lint.py`: the accept case is a guard, `green` on arrival
  with the RED batch; the three refusal rows are `red`. Until that batch
  lands, `spec-lint.py` counts the contract as uncovered and `seed-lint`
  reports the four test names as missing. No other contract changed.
- 2026-09-30: version 0.15, which has not shipped, 7.35.0, by `architect`: the session's ruling
  S3 on the architect's first findings (kept with the round's working records
  outside the seed), applied before any test of the entry above was written;
  the round's plan of record is `docs/plans/grill-7.35.0-positive-voice.md`.
  AGENT_DECLARES_MODEL_CLASS's closed set widens to `opus`, `sonnet`, `haiku`,
  `inherit`, every alias Claude Code accepts, so a plant agent pinned to
  `haiku` or `inherit` keeps passing after its graft; a missing key and a full
  model id are still refused, and the refusal example is now a full id. §6
  reads `haiku` as the investigation class at low effort and `inherit` as the
  caller's model. AGENT_MODEL_OUTSIDE_SET_AFTER_GRAFT's trigger and recovery,
  and AC-33, follow. §10 is unchanged: the four rows keep their names, and the
  accept guard now covers four tokens. §6 "Adopted rule homes" gains
  `delegation.model-map`, homed in `core/method/delegation-model-classes.md`,
  which already owns it; seed-lint's `ADOPTED_RULE_HOMES` gains the same row in
  the round's tooling wave, green on arrival under the existing contract.
- 2026-10-01: 7.37.0, by the implementer of plan increment 2 (spawn
  `orchestrator.10.implementer.3`), on the orchestrator's ruling Q1. The
  inferred LOAD suffix is `<- inferred from "<path>"`, without
  ` via "<pattern>"`, and the §6 and §8 route examples and the inference
  notice line follow the compact grammar of SPEC-0003 §6 (ADR-0025). The
  pattern stays a node fact, read through `graph-lint.py --show`. Sign-offs
  not re-taken; the status stays `active`.
- 2026-10-01: 7.37.0, by `architect` (spawn `orchestrator.17.architect.1`),
  after increment 3's GREEN met 21 tests in `tests/test_graph_lint.py` that pin
  the node router ADR-0026 replaces. Sign-offs not re-taken; the status stays
  `active`. Code and spec disagreed, and this entry changes the spec on
  purpose rather than the code: SPEC-0002's node-router contracts supersede
  this spec's router clauses. Retired: PLAN_PROMOTES_PHRASE_MATCHED_EXPERTISE
  (to SPEC-0002 GRAPH_ROUTE_PHRASE_LOADS_ITS_NODE and
  PROMOTION_NEEDS_A_CONTIGUOUS_PHRASE) and PLAN_PROMOTED_NODE_TAKES_ITS_CLOSURE
  (to COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE), with the failure modes
  PROMOTION_FLOODS_LOAD (to PHRASE_TIER_FLOODS_LOAD) and
  DESCENT_TEST_NOW_SEEDS_THE_CHILD. Each keeps a `### Retired:` paragraph
  saying what it held. AC-1 and AC-3 are withdrawn. Amended:
  PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES and HOSTILE_TASK_LINE (on an
  inference error the route goes on to the next tier), PATTERN_BRACE_SPLIT
  (the `tsx}` tail seeds nothing), §6 "Trigger phrase" and "Precedence and
  output" (now pointers to SPEC-0002 §6), the §6 and §8 examples. §10 marks
  the retired rows `retired`, says where each test went, and marks the
  rewritten HOSTILE_TASK_LINE and PATTERN_BRACE_SPLIT rows `pending` until the
  tester's rewrite lands.
- 2026-10-01: 7.37.0 release pass, by `architect` (spawn
  `orchestrator.26.architect.1`). `status_date` follows this round's
  amendments. The status stays `active`: the §10 rows still `pending` are
  failure modes held by review, process records or the owner, with no test by
  design, so not every row can read `green`. No contract changed.
- 2026-10-14: the Python floor. §5 "Compatibility" now records the seed's
  minimum Python, 3.14, and is its one home; it had said the minimum was not
  recorded while SPEC-0007 named 3.12, two homes that disagreed. The owner
  decided on 2026-10-14 to keep 3.14. The installer's resolution of an
  interpreter at the floor and the hook commands that name it are SPEC-0001's
  contracts; this spec states only the value. No contract changed.
- 2026-10-14: review fixes. MISSED_OVERLAP's Response cites the two race
  signs at their new home, `delegation.wave-baseline`, where the
  baseline rule moved; §5 "Compatibility" rewrapped, no word changed. No
  contract changed.
- 2026-11-03 — version 0.16, by the session in the 8.3.0 trajectory audit.
  Added GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE: `grill-lint.py --batches`
  prints the spawns the §6 batch table gives each wave, so the orchestrator
  reads batch sizes instead of judging them. §10 rows X486 to X491. No other
  contract changed.
- 2026-11-03 — version 0.17, by the session in the 8.3.0 trajectory audit. The
  owner decided on 2026-11-03 that a worker echoes nothing its caller already
  knows. Retired HANDBACK_CARRIES_EFFORT_AND_EXPERTISE_GAP; added
  HANDBACK_STARTS_AT_STATUS (X350, X351) and SPAWN_LOG_RECORDS_THE_ATTRIBUTION
  (X492, `tests/test-brief.sh`).
- 2026-11-03 — version 0.17, same session. The owner decided on 2026-11-03 to
  improve the close-out so each fact has one home. §6 "Session record": the
  record's resume state becomes "Paused state", only for a live operation
  stopped mid-flight; progress and the next action stay in `grill.md` §15/§14
  and the delivery in the plant `changelog.md`, which `protocol.deliver` now
  writes once. No contract changed (the rule is doctrine held by review;
  ADR-0032).
- 2026-11-09 — version 0.18, by the session porting the 8.3.0 security pass.
  The owner decided on 2026-11-09 that a change to a trust surface takes one
  adversarial security pass after review, set off by the paths a `trust: true`
  crosscut claims or a contract labelled `security`, never by the reviewer's
  rating: one pass, one fixer, one light re-check (`test-first.security-path`).
  Added TRUST_PATH_TAKES_THE_SECURITY_PASS (X494, X495).
  SPAWN_LOG_RECORDS_THE_ATTRIBUTION's Then drops "overrides": this branch's
  spawn log records no batch or held override.
- 2026-11-09 — version 0.18, same session. A graft or a grow settles the trust
  marker: added TRUST_MARKER_IS_SETTLED (X496, X497). graft-run lists each
  crosscut with no `trust:` field and each pathless `trust: true` crosscut as
  a judgment item for the owner, and graph-lint warns on the pathless one.
- 2026-11-09 — version 0.18, same session. The owner decided on 2026-11-09
  that a security contract's RED carries adversarial controls: an A/B of four
  implementers on a static-rule contract passed every planted control while
  each rule stayed evadable. Added SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS
  (X498): the SECURITY PATH block, now its own node `method.security-controls`
  (moved out of `protocols/test-first.md`), asks RED for one negative control per
  evasion class and one test per path to a gated effect, and the security
  pass confirms them.
- 2026-11-09 — version 0.18, same session. The owner decided on 2026-11-09
  that each role always loads its core method nodes: in the cheapest measured
  run no worker loaded a single method node. Each charter names them in
  `always_loads:`, apart from `requires:` so no route changes, and on Claude Code the installer
  composes them into the role's agent file, so they sit in the role's cached
  system prompt; the nodes stay the only home. Added
  ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES (M22, seen red first).
- 2026-11-09 — version 0.19, graft verification. The install fast-forwards a
  node before composing, so a steward who restored a kept or merged
  always-loaded node met a STALE agent whose remedy, re-running the install,
  overwrote the node again. Added AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK
  (M23, seen red first): `--recompose-agents` writes `.claude/agents/` only.
- 2026-11-09 — graft verification. Growth ran no `--trust-unsettled`, so a
  crosscut it authored without `trust:` stayed silent to plain graph-lint and
  growth-audit. TRUST_MARKER_IS_SETTLED gains the arm that
  `grow.gate.disclosure` runs it, held by seed-lint (seen red first).
- 2026-11-09 — graft verification. graft.md's projection-drift row said to
  `diff` each agent against its charter, which reports all 13 composed agents
  as drift. ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES gains the arm that the
  row runs `install.sh claude-code --check`, held by seed-lint (seen red
  first); graft, grow, INSTALL.md and the Claude Code README now point at the
  composition, the spawn log and the resume hook.
- 2026-11-09 — version 0.20, audit of a live run. The orchestrator charter
  and its `always_loads:` never reached the Claude Code main session, which is
  no subagent, so its one-ruling-pass rule never loaded and the run spawned
  five ruling passes. The owner decided on 2026-11-09 that the main session
  runs with them. Added MAIN_SESSION_PLAYS_THE_ORCHESTRATOR (M24, seen red
  first): the composition is placed as the project output style, which keeps
  Claude Code's prompt and CLAUDE.md; an `agent` setting replaces the default
  prompt. AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK now rewrites the style too.
- 2026-11-09 — audit of a live run. A reviewer's trust-path findings went to
  a separate RED/GREEN fix round while the security pass over the same files
  was still owed, so the surface would get two rounds. TRUST_PATH_TAKES_THE_SECURITY_PASS
  gains the arm that those findings are fixed inside the security pass, held
  by seed-lint (seen red first).
- 2026-11-09 — audit of a live run. A generic task line routed the worker's
  own charter and always-loaded nodes, already in its system prompt, and no
  expertise node; the implementer widened to its stack only after writing the
  code. Added PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT (X499, X500) and
  BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE (X500), each seen red first; the
  bootstrap block's step 1 now passes `--role`.
- 2026-11-09 — audit of a live run. A reviewer ran the project's build to
  simulate bypasses, and a ten-minute build outlived its prompt cache. Added
  REVIEWER_RUNS_NO_BUILD, held by seed-lint (seen red first).
- 2026-11-09 — audit of a live run. The orchestrator composed every brief
  with `brief.py --charter` on Claude Code, repeating the charter its agent
  type already carries. Added CHARTER_FLAG_ONLY_FOR_PRIME_AGENT (X501, seen
  red first).
- 2026-11-09 — the owner's cost goal. The composed agents carried whole
  nodes, Neighbours menus and reference lists included: the implementer's
  system prompt was about 16K tokens over about 180 calls an increment. Added
  ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS (M25, seen red first); the
  implementer and tester compose only the build-relevant sections of
  engineering posture, and the implementer only the build-relevant sections
  of design posture.
- 2026-11-09 — audit of a live run. An increment's diff touched eight files
  its trust crosscut claims, and the session never spawned `security`: nothing
  mechanical told it the pass was owed. Added REVIEW_BRIEF_NAMES_THE_SECURITY_PASS
  (X503, seen red first): the reviewer's brief names the pass, and the
  attribution assertion blocks until a `security` spawn follows the review.
- 2026-11-09 — the owner decided on 2026-11-09 that effort follows each
  spawn's role and task kind rather than one level a role, pending
  measurement in the next A/B arm. Added BRIEF_DERIVES_THE_SPAWN_EFFORT (X502,
  seen red first): `brief.py --kind` derives the effort from the table in
  `delegation.effort` and prints it for the caller to pass on the spawn.
- 2026-11-09 — the owner's review of a live run's architecture. Added
  IMPLEMENTER_WRITES_A_DESIGN_NOTE, held by seed-lint (seen red first).
- 2026-11-09 — the owner's review of a live run's tests. Added
  RED_TEST_HOLDS_ITS_EVIDENCE, held by seed-lint (seen red first).
- 2026-11-09 — the owner's review of a live run. The reviewer's checklist
  gains Domain & state and Platform correctness, and its security line points
  at the security controls and the pass that follows the review instead of
  spawning `security`. Added REVIEWER_CHECKS_STATE_AND_PLATFORM, held by
  seed-lint (seen red first).
- 2026-11-09 — effort replays. The owner allowed capping the implementer at
  medium if medium proved good enough; replays measured it so. The implementer
  rows become: increment by label at most medium, flow and trust medium, fix
  and mechanical low. BRIEF_DERIVES_THE_SPAWN_EFFORT now reads the cap (seen
  red first).
- 2026-11-09 — effort replays. A delta replay of a whole increment with the
  implementer at low effort cost $8.17 against $12.68 at medium and graded
  17/24 against 14/24 by the same blind grader, while a single feature built
  alone dropped at low (3/5 against 4/5). The implementer `increment` row
  becomes low by default, medium when the hardest label is medium-hard or
  hard; BRIEF_DERIVES_THE_SPAWN_EFFORT reads it (seen red first).
- 2026-11-10 — a measured run sent its follow-up and fix-round implementers
  to medium as `trust` although each was a fix. Of several task kinds, `fix`,
  `mechanical` or `amend` now wins over `trust` and `red-trust`; a
  trust-surface GREEN stays medium. BRIEF_DERIVES_THE_SPAWN_EFFORT reads it
  (seen red first).
- 2026-11-10 — a measured run's tester writing RED for a security pass's
  findings ran at high because its brief carried `--security-path`. The
  tester gains a `findings` row at medium, starting from the probe and
  control files the security pass wrote; high stays for RED of a security
  contract before its GREEN and for the `security` role.
  BRIEF_DERIVES_THE_SPAWN_EFFORT reads it (seen red first).
- 2026-11-10 — the security path sent its findings to one implementer while
  `delegation.green-self-test` keeps the implementer off test files. The
  findings now go to one tester (RED, medium, from the security pass's probe
  and control files), then one implementer (GREEN, low), then the light
  re-check. TRUST_PATH_TAKES_THE_SECURITY_PASS gains the route, held by
  seed-lint (seen red first).
- 2026-11-10 — a measured run spent two tester spawns and a medium tester
  and implementer around one ruling pass. A ruling's test amendments are now a
  tester `amend` (low) in one spawn after the pass, carrying the test
  questions held meanwhile, and the code follow-up an implementer `fix`
  (low). BRIEF_DERIVES_THE_SPAWN_EFFORT gains the rule, held by seed-lint
  (seen red first).
- 2026-11-10 — the owner decided on 2026-11-10 that implementing spawns run
  at low effort: implementer `flow`, `trust`, `fix` and `mechanical` are low,
  and `increment` is low unless its hardest label is hard (medium); the cap
  stays medium. The review, the high-effort security pass and the findings
  tester are the quality net. BRIEF_DERIVES_THE_SPAWN_EFFORT reads it (seen
  red first).
- 2026-11-10 — the owner's brief of 2026-11-10 asks that token use be visible
  per spawn with no number estimated. `brief.py --tokens` writes one record
  per spawn_id to `tokens.jsonl` beside the spawn log, from a usage file or
  from a Claude Code subagent transcript, and stores `not recorded` for what
  the host did not report (TOKEN_LEDGER_RECORDS_HOST_USAGE,
  TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT, seen red first). The writer
  is a mode of `brief.py`, the spawn log's one writer, so no new script is
  placed in a plant. The transcript shape was read from real subagent
  transcripts on 2026-11-10: a message streams as several records with one
  id and only the last carries its final output count.
- 2026-11-10 — the owner's brief of 2026-11-10 asks that the resume guard
  follow the worker cache lifetime the host is configured for. The hook had
  a fixed five minutes and no contract. Added
  RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME (X507, seen red first).
  The precedence and the controls were read from the Claude Code documentation
  on 2026-11-10; `subagentPromptCacheTtl` and
  `CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL` are documented (v2.1.242),
  `experimental: cacheTtl` is documented (v2.1.248), and the documentation
  pages read did not describe `FORCE_PROMPT_CACHING_5M` or
  `ENABLE_PROMPT_CACHING_1H`; the hook honours both on the owner's account of
  the precedence, unverified. `agentType` in `agent-<id>.meta.json` was read
  from real subagent records on 2026-11-10.
- 2026-11-10 — a devils-advocate press refuted the guard's mitigation: a
  valid `1h` the host ignores (an older host, managed settings, a gateway)
  let a cold resume through for up to an hour. Amended
  RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME in place: a resolved
  `1h` counts only when the worker's transcript shows a one-hour cache write
  (X507, the three new cases seen red first).
- 2026-11-10 — the Claude Code environment-variables and prompt-caching pages,
  read again on 2026-11-10, document `FORCE_PROMPT_CACHING_5M` and
  `ENABLE_PROMPT_CACHING_1H`, each "Set to `1`"; the earlier line calling
  them unverified is superseded. The hook counts the enable variable only at
  `1` (X507 case seen red first).
- 2026-11-10 — the owner's brief of 2026-11-10 asks for one deterministic
  command that prints the state of a build cycle in place of the lead's hand
  bookkeeping. Added the cycle driver, `cycle.py`, and its seven contracts
  (CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE, CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION,
  CYCLE_DRIVER_CHECKS_THE_RED_HASHES, CYCLE_DRIVER_REFUSES_MALFORMED_INPUT,
  CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY, CYCLE_DRIVER_RECORDS_ATOMICALLY,
  CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT; X508 to X514, seen red first). The method
  named "the batch record" in prose only; its location and line format now
  have one home, `delegation.green-self-test` in
  `core/method/delegation-cycle-economy.md`, and what the lead records is
  unchanged. `grill-lint.py` gains `plan_graph` and `pack`, the reading of §9
  and the batch packing it already did, so the driver loads them instead of
  keeping a second copy; its reports are byte-identical.
- 2026-11-10 — the owner's brief of 2026-11-10 asks that the delivery's
  countable lines come from the log. `brief.py --log` now also prints the
  Spawns, Serial waits and Tokens lines of the Session metrics block from the
  spawn log and the token ledger, in the form `session-metrics.py` reads
  (BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS, X515, seen red first). The spawn
  log records composition time, not handback time, so a serial wait is read
  as a gap of more than 60 seconds between two compositions; the lines that
  need judgment stay the lead's.
- 2026-11-10 — the owner's brief of 2026-11-10 asks that an undersized batch
  be visible when it is briefed, as a notice and never a block.
  `brief.py --increments N[,N] --unit U` reads readiness through `cycle.py`
  and the batch through `grill-lint.py`'s `pack`, prints one notice naming
  the table's number and logs it in a new `notice` field of the spawn record
  (BRIEF_NOTICES_AN_UNDERSIZED_BATCH, X516, seen red first). A security or
  concurrency GREEN of one, which the planner cannot read, is named by
  `--security-path` or `--alone REASON`.
- 2026-11-10 — the owner's brief of 2026-11-10 asks for two execution rules
  in the nodes that own them, adding nothing every session pays for. Clause 2
  of `toolcraft.bounded-execution` keeps a command that outlasts the worker's
  cache out of its turn and generalises the reviewer's no-build rule, to which
  the reviewer charter points (SLOW_COMMAND_LEAVES_THE_WORKER_TURN);
  `protocols/verify.md` has a gate return failing ids and a summary, keep its
  exit status and leave its log on disk (GATE_OUTPUT_KEEPS_STATUS_AND_LOG).
  Both seen red first.
- 2026-11-10 — the owner's brief of 2026-11-10 asks that a trial can move a
  role and kind to another model class without changing a default. A class
  table beside the effort table, read by the same loader, reproduces each
  role's `model:`; `brief.py` prints a class only where a row differs
  (BRIEF_DERIVES_THE_MODEL_CLASS, X517, seen red first).
- 2026-11-10 — corrected in place: §6 "Delegation leaves" still gave
  `delegation.light-variants` to `core/method/delegation-model-classes.md`
  after the light-variants section moved verbatim to
  `core/method/delegation-light-variants.md` with the model-class table. The
  model-classes row no longer lists the key, a note under the table names the
  new leaf, and §2 points to it. No contract and no test changed;
  `ADOPTED_RULE_HOMES` in `tests/seed-lint.py` already held the new home.
- 2026-11-10 — corrected in place after an independent review: the cycle
  driver counted an increment as landed when any commit message named its
  slugs, so a RED, spec or plan commit naming the slug skipped the RED-hash
  check. It now reads only GREEN `feat`/`fix` subjects in the
  `test-first.cycle` format and prints `landed (inferred from commit
  subjects)`; CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE and the driver section say
  so (X508, X510, seen red first).
- 2026-11-10 — corrected in place after an independent review: the
  template defines Serial waits by handback order, while `brief.py --log`
  counts issue groups from composition times. The line now says the value is
  inferred and on what basis, and `protocols/deliver.md` has a lead that knows
  the handback order replace the value
  (BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS, X515, seen red first).
- 2026-11-10 — corrected in place after an independent review: three inputs
  crashed with a traceback. A batch record or spawn log that is not UTF-8 now
  gets the driver's exit 2 and one `cycle:` line (X511); a ledger line that is
  not a JSON record refuses `brief.py --tokens` with exit 2 and one line, now
  named in TOKEN_LEDGER_RECORDS_HOST_USAGE; a transcript line that is not a
  JSON object is skipped. Each seen red first.
- 2026-11-10 — corrected in place after an independent review: the resume
  guard's one-hour check read the whole worker transcript. It now reads the
  last 1 MiB, dropping a possibly cut first line, and any read trouble gives
  300 seconds; RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME says so (X507,
  a write before the tail seen counted first, then not).
- 2026-11-10 — opencode became a first-class host (ADR-0033). Its agent type,
  like Claude Code's, carries the charter, so CHARTER_FLAG_ONLY_FOR_PRIME_AGENT
  now refuses `brief.py --charter` on an opencode plant too (X502, seen red
  first).
- 2026-11-10 — version 0.21, the restraint rule reaches the roles that decide.
  The owner decided on 2026-11-10 that a test is owed only where it can catch
  something. `test-first.proportionate-checks` is now the first section of
  its node and the architect, tester and reviewer carry it
  through `always_loads:` and the lead a two-line pointer. Added COMPOSER_SELECTS_A_SECTION_BY_SLUG and
  MUST_REACH_RULE_IS_IN_EACH_NAMED_ROLE_PROMPT (seen red first).
- 2026-11-10 — the authoring surfaces teach the contract
  kinds. The owner decided on 2026-11-10 that the architect sets how each
  contract is checked and the tester can challenge it, and that a RED writer
  may drop or merge a designed case. Added SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS,
  ARCHITECT_SETS_EACH_CONTRACT_KIND, TESTER_MAY_CHALLENGE_A_KIND,
  RED_WRITER_MAY_DROP_OR_MERGE_A_DESIGNED_CASE,
  SPECIFY_DESIGNS_TESTS_ONLY_WHERE_ONE_IS_OWED,
  REVIEWER_REOPENS_A_KIND_THAT_HIDES_LOGIC and
  NO_SURFACE_OWES_EVERY_CONTRACT_A_TEST, each a seed-lint text rule seen red
  first.
- 2026-11-10 — version 0.22, spec-lint reads how each contract is checked.
  The owner decided on 2026-11-10 that the architect sets how each contract is
  checked, that the §10 Covers cell links a test to its contracts in a
  new-form spec, and that a legacy spec accepts a Check label contract by
  contract. Added SPEC_LINT_READS_THE_CONTRACT_FORM,
  SPEC_LINT_HOLDS_EACH_KIND_TO_ITS_EVIDENCE,
  SPEC_LINT_LINKS_A_TEST_CONTRACT_BY_ITS_COVERS_CELL,
  SPEC_LINT_ACCEPTS_A_SPEC_WITH_NOTHING_TO_TEST,
  SPEC_LINT_COUNTS_CONTRACTS_BY_KIND and SPEC_LINT_SLICES_A_NEW_FORM_SPEC
  (X560 to X565, each seen red first). A spec with no Check line lints byte
  for byte as before.
- 2026-11-10 — the owner decided on 2026-11-10 that the architect sets how each
  contract is checked. Added GRILL_TEST_KIND_CITES_A_RISK_ROW,
  GRILL_NO_TEST_KIND_SCHEDULES_NO_RED, GRILL_RUN_AND_REVIEW_NEED_THEIR_FIELDS,
  GRILL_LEGACY_PLAN_LINTS_UNCHANGED, GRILL_READS_A_CHECK_LABEL_IN_A_LEGACY_SPEC
  and BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES (seen red first, the legacy
  one a guard).
- 2026-11-11 — the owner decided on 2026-11-11 that the sentences the
  restraint rule replaced leave every composed prompt and every method node.
  Rewrote `method.engineering-posture` §2 (logic waits on a failing test; a
  declarative or presentational contract is proved by its declared run or
  review; the §10 Covers cell, not the test's name, links a test in a
  kinds-form spec), scoped `delegation.green-self-test`'s production-files
  sentence to outside the merged path, and made the tester's and reviewer's
  pointer to the always-loaded rule position-free. Added
  FORBIDDEN_SENTENCE_IS_IN_NO_COMPOSED_PROMPT and
  FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE (X910, X911, each seen red first).
- 2026-11-11: the token ledger's transcript reader was verified against real Claude Code subagent transcripts (three, 7 to 151 messages): its sums equal an independent computation. Added TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT (X950, seen red against a reader that counts every record). The 1h cache-write path was 0 in every real transcript and stays covered by the synthetic case only; billing is not verified.
- 2026-11-11 — the security review of the worth check (SPEC-0009) found the
  plant's spec lint and the check reading a §10 Test cell differently. The
  lint's Test-cell name now runs to the end of the cell and its path is read
  normalised, as the check reads it; a covered Check line keeps its one-token
  form. Added SPEC_LINT_READS_A_TEST_CELL_AS_THE_WORTH_CHECK_DOES (X941, seen
  red first). Every spec and fixture of the seed lints byte for byte as
  before, plain, with `--warn`, `--list`, the budgets and `--slice`.
- 2026-11-30 — the owner decided on 2026-11-30 that evidence, not a new test,
  authorizes a change and that the default is no new test (ADR-0035). Five
  contract texts follow the amended nodes, each held by the check that held
  it before: TRUST_PATH_TAKES_THE_SECURITY_PASS (a probe failing for the
  right reason is its finding's RED; the tester takes only findings no probe
  pins; seed-lint's row still finds the tester-then-implementer order),
  BRIEF_DERIVES_THE_SPAWN_EFFORT (the ruling follow-up spawns are owed only
  when a ruling amends a test or changes code), SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS
  (the doubt rule; seed-lint's row now requires "on a trust path doubt makes
  the kind `test`"), REVIEWER_REOPENS_A_KIND_THAT_HIDES_LOGIC (logic is a
  finding only where its declared evidence would not catch it), and
  CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE (a `fixes SPEC-NNNN` subject lands its
  increment; X508 extended, seen failing against the old subject pattern,
  then green). `delegation.mutation-at-end` moved verbatim, with its
  survivor classification, to `core/method/mutation-economy.md` under the
  leaf ceiling; its key is unchanged.
- 2026-11-30 — FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE gains `--scan ROOT`,
  the same match over every Markdown file under a root, so the graft's
  evidence-first migration and `skill-corpus/evidence-first-conversion` find
  the retired rule in a plant's own pages (X911 extended, seen red first).
- 2026-11-30 — the seed suite's evidence-first shrink (owner-confirmed): the X375 row recast to
  X373 plus X377 (X375 removed as their duplicate, a `--warn` mutant killed by X377 alone);
  X377's row notes case 16 removed (case 22 holds the orphan rule); the X910 row names the
  X524 and X662 runs that read fresh prompts for both tables; X346 re-pointed to the real-tree
  ADOPTED_RULE_HOMES entry; the duplicated MUST_REACH row ("four roles") removed, the test
  removes the rule from three. No contract changed.
- 2026-11-30 — version 0.25, by the owner's decision of 2026-11-30 to pay the
  spec debt found by the evidence-first conversion of the seed's suite. Added
  REGISTRATION_POINTER, HOOK_REACH and KNOWLEDGE_PATHS, back-written from the
  seed-lint text rules of the same names and the fixture rows that plant a
  violation of each; their §6 finding fragments; AC-34; and three real-tree
  §10 rows. The fixture rows carry no X label, so they are an open question
  (§11) rather than rows. Listed `tiers.contained-lane` and
  `canonize.why-record` in §6 "Adopted rule homes", where `ADOPTED_RULE_HOMES`
  holds them since ADR-0006's amendment of 2026-11-30, with their §10 row.
  Recorded in §11 that four §6 finding fragments no longer match seed-lint's
  text. No existing contract changed; no behavior changed.
- 2026-12-01 — version 0.26, by the owner's decision of 2026-12-01 to take
  first-pass correctness into the seed for 8.8.0. Added the "Design readiness"
  block of §4 (CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN,
  CYCLE_DRIVER_RECORDS_DESIGN_READINESS,
  CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES,
  CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES, CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE,
  BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT, BRIEF_RECORDS_THE_REVIEWED_REVISION;
  X968 to X974, each shown by a mutant it alone or with its neighbours kills),
  AC-35 and their §10 rows. Amended BRIEF_DERIVES_THE_SPAWN_EFFORT: the owner
  decided the same day that the low implementer default of 2026-11-10 no longer
  covers consequential work, so `flow` and `trust` are medium, `increment` and
  `fix` are medium when labelled medium-hard or hard, `trust` wins over `fix`,
  a reviewer `recheck-wide` is medium, and a security-path implementer stays at
  medium; X502 and X517's golden hashes for the four changed rows moved with it.
- 2026-12-01 — version 0.27, by the owner's decision of 2026-12-01 to close
  the code and prompt gaps the first-pass correctness work left. Added the
  "Reading scope and slicing by behavior" block of §4
  (BRIEF_SEPARATES_READING_FROM_WRITING, PLAN_SLICES_BY_COHERENT_BEHAVIOR,
  SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED, each held by seed-lint
  `TEXT_RULES` rows seen red before the text) and, in "Design readiness",
  CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT (X975, which killed four
  mutants): the cycle report names the landed GREEN increments no recorded
  review covers, counts blocking passes per increment and flags a cause first
  named after a fix. AC-36, AC-37 and their §10 rows. No existing contract
  changed; the report gains lines and drops none.
- 2026-12-03 — version 0.28, by the owner's decision of 2026-12-03 that
  interface visual quality is no longer suppressed. Added the "Visual design"
  block of §4 (CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES,
  CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN,
  CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES; X976 to
  X978, each killing its own mutant), AC-38 and their §10 rows, and amended
  CYCLE_DRIVER_RECORDS_DESIGN_READINESS: the design hash also takes the bytes
  of the leaves a row's optional `Visual design:` line names, and a row without
  it hashes as before. The brief's design basis line names those leaves after
  the hash (presentation, inspected; no test). The ui-ux-designer kind
  `visual-original` (high) is a row of `delegation.effort`'s table, which
  BRIEF_DERIVES_THE_SPAWN_EFFORT already reads; that contract is unchanged, and
  X517's golden hashes gain the row's line.
- 2026-12-03 — version 0.29, the latitude's reach, by the owner's decision of
  2026-12-03 (ADR-0036) that design latitude bounds functional scope,
  architecture and structural expansion only. Still `active`; no contract,
  Check line or §10 row changed. Before this entry the spec stated the rule
  without a bound on what it reached: §6 "Design latitude" gave the `simple`
  row alone, "the smallest design that meets the goal; no new gates, kinds,
  agents or renamed concepts; when unsure whether something is in scope, it is
  not", held by "the press and every ruling refuse anything outside the adopted
  scope and send it to the question file"; §3.3 said "Anything outside it is not
  built. It goes to the batch's question file, the ruling refuses it under
  `simple`, and only the owner can widen the scope"; and nothing said the scope
  was functional, so a ruling could refuse typography, layout or color under
  `simple`. Now §3.3 and §6 "Design latitude" say, as
  `protocols/specify-joint-pass.md` does, that the latitude bounds functional
  scope, architecture and structure and never the quality a required interface
  owes; that `simple` authorizes the smallest solution, not a simplistic visual
  experience; and that no press or ruling refuses a reversible visual decision
  inside the approved scope, which is a scope question only when it materially
  changes what the home lists. The three values and the table's shape are
  unchanged; the `simple` row is reworded in place, here and in the home, so
  its own cells carry the bound: "the smallest functional scope, architecture
  and structure that meet the goal; no new gates, kinds, agents or renamed
  concepts; when unsure whether a function or structure is in scope, it is
  not", held by "the press and every ruling refuse a functional, architectural
  or structural addition outside the adopted scope and send it to the question
  file; neither refuses a reversible visual decision inside that scope". AC-16 gains the same clause (detective, judged by the reviewer at
  verify), and the adopted-rule-homes row for `specify.design-latitude` names
  the bound.
- 2026-12-03 — version 0.30, by `architect`, closing a review of the 0.28
  block. Still `active`. CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES
  now says a `Visual design:` path may sit in backticks, as the plan template's
  example does, and is named without them, and that a leaf under a
  `docs/graph/design/` that is itself a symlink to a directory is recorded;
  before, the backticked form was refused as outside the design leaves and the
  symlinked directory stopped `record-design` with a traceback. X978 gains
  both cases, seen red first, and the absolute-path and symlink-out cases the
  contract already named; its §10 row says so. The digest of a row naming a
  leaf in an ordinary `docs/graph/design/` is unchanged.
- 2026-12-04 — version 0.31, by the owner's decision of 2026-12-04 to recover
  execution economy without weakening any assurance. Still `active`. Added
  CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS (X979),
  TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL (X951) and
  BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION (X952), AC-39 and their §10
  rows. Amended CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN and the
  design-hash text of CYCLE_DRIVER_RECORDS_DESIGN_READINESS: the plan's §6 and
  §11 are hashed without their Refutation and Date columns (design-v2), and a
  row recorded with the design-v1 digest stays ready until its inputs change.
  Before this entry a devil's-advocate verdict written into §6 or §11 held
  every governed increment of the plan until each was reconciled again. The
  same version adds BRIEF_BINDS_A_PRECOMPUTED_ROUTE (X953),
  CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN (X980) and
  CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS (X981), each with its §10
  row, under AC-39, and CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED (X982), and
  BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK (X955). TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS (X954) records worker
  time as an informational plant metric that no rule decides on, by the owner's
  decision of 2026-12-04; elapsed time is a seed-trial measure. A `refuted`
  verdict stays in the design digest, and a trust-path review keeps its
  definition's class whatever its kind row says (TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS,
  X957). `cycle.py evidence --tree` takes the whole checkout as the input, so no
  input can be left out of a reuse identity. BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT
  (X958) reads the delivery's two file lists from git. The reviewer `recheck` class row
  moved to the investigation class by the owner's decision of 2026-12-04, which changes
  the one golden hash X517 holds for it.
- 2026-12-04 — version 0.32, by the owner's approval of plan 9.1. Added
  CYCLE_DRIVER_RUNS_A_GATE_QUIETLY (X983),
  CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET (X984),
  CYCLE_DRIVER_PRECHECKS_A_HANDBACK (X985) and
  GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS (X959), AC-40 and their §10 rows.
  CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN now proposes the merged spawn for a RED batch
  that owes no tester.
- 2026-12-13 (version 0.34). Extended X984 with an opt-in early check,
  X989 with a joint review handoff and X987 with behavioral proof. X981
  rejects invalid freshness. Two roles blocking the same first revision
  supply no evidence of an intervening repair (X975).
- 2026-12-13 (version 0.34). One contract read per assigned batch and
  independent worker. X545 covers overlapping and mixed rows. X517 retains
  the same model and effort checks with the shorter bootstrap blocks.
- 2026-12-13 (version 0.34). X953 covers nested plans. The brief tests
  compare shared index reads with ordinary queries before and after a
  dependency change and check the older reader fallback.
- 2026-12-17 — X508 and X511 cover structured assignments, unit and phase
  checks, and historical task parsing. X986 shares one observation across
  row decisions and checks the next observation against changed inputs.
- 2026-12-17 (version 0.36). X545 keeps the full bindings behind shared
  answers. X984 surfaces incomplete references and the first distinguishing
  case. X985 covers an offered multi-row author check. X981 and X987
  protect reuse across checkout, assignment and sheet changes. The slice
  reader refuses a key that has two meanings in the same spec.
- 2026-12-21. A harvest correction. CYCLE_DRIVER_RUNS_A_GATE_QUIETLY refuses a
  backticked word that is no command before any command runs, and
  CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION reads coloured
  output and Vitest summaries.
- 2026-12-22 (version 0.37, ADR-0041). `delegation.tip-cadence` names one owner
  and one full run per batch; `delegation.ruling-amendment` asks the owner only
  for a loss the owner did not choose; added
  CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES (X992). `brief.py`
  prints what each role may run and takes `--owner-order`, which X952 covers.
  X517's snapshot was taken again because every brief gained that line.
- 2026-12-22 (version 0.37). The owner ruled that the logic that creates tests changes, with no
  cap on their number or size. TESTS_COME_FROM_EVENTS_NOT_CONTRACTS replaces
  TESTER_MAY_CHALLENGE_A_KIND, RED_WRITER_MAY_DROP_OR_MERGE_A_DESIGNED_CASE,
  SPECIFY_DESIGNS_TESTS_ONLY_WHERE_ONE_IS_OWED and REVIEWER_REOPENS_A_KIND_THAT_HIDES_LOGIC:
  the tester no longer designs tests at specify, findings start no tester, and
  CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET only reports.
- 2026-12-26 (version 0.38). X510 and X989 distinguish review scope,
  assignment identity, shared RED evidence and the whole-spec integration
  gate. X492 and X952 distinguish dispatch from verdict and usage.
- 2026-12-26 (version 0.39). X510, X983 and X989 cover overlapping writes,
  runner summaries, declared values, contract receipts and test identity.
  Transcript sums retain per-field missingness.
- 2026-12-26 (version 0.40). Follow prerequisite chains across landings, check runner totals, stop interrupted gates and distinguish shared usage.
- 2026-12-26 (version 0.41). Check current authors before work, report the full scope and preserve failures shared by the final gate and individual rows.
- 2026-12-26. Version 0.42 binds the response to the task before issuing a route and checks for graph edits during composition.
- 2026-12-28. Version 0.43: a later review replaces an earlier request per increment, repeated legacy rows count once and `--reconcile` settles a checked collision. Both cases had blocked delivery for good.
- 2026-12-28. A review confirmation keeps punctuation and a leading question.
