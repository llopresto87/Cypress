# CYPRESS specialist agents — complete reference

An agent is a system prompt with frontmatter that the session starts as a worker for one piece of work; the glossary's [agent entry](../DOCUMENTATION.md#term-agent) defines it, and its [skill entry](../DOCUMENTATION.md#term-skill) sets it beside a skill.

This document describes all 20 specialist agents shipped by the CYPRESS seed. Each agent is a fully-formed system prompt with YAML frontmatter, stored in `agents/*.md`. At install time these files are projected into the host tool's agent directory (for example `.claude/agents/`, `.prime/agent/agents/`, `.opencode/agents/`, `.codex/agents/`). Codex CLI uses standalone TOML roles composed from the graph charter, its always-loaded nodes and any plant adaptation.

Sources for this reference: `agents/*.md` (the 20 agent definitions), `agents/_routes.golden.tsv` (the golden routing corpus), and `core/method/delegation.md` (the delegation model).

Each node also declares `prevents:` — the failure its own absence produces. It is not mirrored here; that would be a second home for every node's judgement. `python3 tools/roster-justification.py` prints it alongside the responsibility, the overlaps and the routing demand, reading each column out of the node that owns it ([ADR-0008](../docs/decisions/adr-0008-roster-justification-lives-in-the-node.md)).

## 1. The sessions-route, workers-do model

Source: `core/method/delegation.md`.

The host session is the `orchestrator`. It routes, plans, briefs, verifies, communicates, and accepts. Whether it also *does* the work is decided by the task's tier (`method.tiers`). The specialists live in `docs/graph/agents/`, each a full system prompt. You invoke one by spawning a clean-context worker with a purpose-made brief; delegation is a real spawn, and playing the role in the chat does not count.

The brief is the only carrier of the discipline across the boundary, because no hook the seed installs carries it into a worker's turn ([delegation-briefs node](../core/method/delegation-briefs.md#every-brief-carries-the-graph-discipline)). Whatever discipline the brief omits, the worker does not have. Every brief embeds the canonical GRAPH DISCIPLINE and COMPANION blocks verbatim, which carry the spawn id, the routing evidence and the handback requirement.

## 2. Mechanical routing (`agent-lint.py --route`)

Source: `core/method/delegation.md`, `00-orchestrator.md`.

Before spawning, the router runs `python3 docs/graph/agent-lint.py --route "<task>"` and cites the ranked line and confidence band in the brief. The router reasons over the route, which is a keyword heuristic, and records a rationale whenever it overrides a HIGH-band pick. The deliver-time attribution assertion flags unexplained overrides.

On a LOW / NONE band, no shipped specialist fits, and the next question is what kind of gap it is. If it is knowledge — a stack, library, or platform nobody on the roster is written for — the answer is an `expertise.*` node, authored or extended from `docs/graph/nodes/_expertise.template.md`; the router composes it into any worker whose task names it, so nothing is spawned and nothing is registered. Only judgment that needs its own context — different tools, a different model class, an adversarial stance, or isolation — commissions an expert: an authoring-class agent-definition author writes one from `docs/graph/templates/agent.template.md`, grounded in the project's version-pinned facts. A commissioned expert joins only the *project's* roster.

The routing_triggers in each agent's frontmatter are the keyword phrases the router matches on. The acceptance contract for those triggers is the golden corpus `agents/_routes.golden.tsv`, which maps example tasks to their expected agent (or the sentinel `LOW`, meaning the router must return low/none confidence and take the commission path). That corpus is owned and extended by `tester` + `data-ml`, and `agent-lint.py --eval` checks the routing_triggers against it. Each row carries a class (`contract`, `paraphrase`, `adversarial`, `unknown-domain`); the classes measure different things, so `--eval` reports each on its own and never averages them. The golden rows listed under each agent below give their class.

## 3. Model classes

Source: `core/method/delegation-model-classes.md`.

Each agent's `model:` frontmatter field names its model class: the investigation class for read-only investigation, the authoring class for authoring, implementation, and judgment-heavy design. The field takes one of the four aliases Claude Code reads natively: `opus` (authoring), `sonnet` (investigation), `haiku` (investigation at low effort) and `inherit` (the caller's model); `agent-lint.py --lint` holds that set. Seed agents use `opus` and `sonnet`. Which model each host runs for a class and an effort is the plant's model map, `docs/graph/models.md` (`delegation.model-map`, [ADR-0022](../docs/decisions/adr-0022-the-plant-model-map.md)), which the plant owns and fills once.

The two scout roles, `research-scout` and `growth-scout`, run on `sonnet` (growth-scout writes only its evidence ledger; research-scout's drafts are mechanical normalization finalized by the librarian); every other agent runs on `opus`, as the summary table below shows. Model class is a distinct axis from the task tier (T0–T3, kernel §0) and the graph load-tier (the node `tier:` field). Only the risk axis is written `T0–T3`.

Each agent's `effort:` frontmatter field is its default reasoning effort, one of `low`, `medium` or `high`. Effort refines the model class and is not a fourth axis; it is also not the effort level an owner declares for a task. `orchestrator`, `architect`, `multi-agent-architect`, `security`, `pentest`, `devils-advocate`, `legal` and `growth-orchestrator` default to `high`; `implementer` defaults to `low`, and the rest default to `medium`. `agent-lint.py --lint` fails an agent file whose value is missing or outside that set. A spawn can run at a different effort than its default; the derivation, and what each host is recorded to read, are in `core/method/delegation-model-classes.md`.

## 4. Bounded delegation

Source: `core/method/delegation-bounds.md`.

Delegation is bounded so a fleet cannot fan out without limit.

Six coordinators hold a depth-capped `Task` tool and may spawn only within their own `delegates_to` allowlist:

| Coordinator | `max_spawn_depth` |
|---|---|
| `orchestrator` | 3 |
| `architect` | 1 |
| `reviewer` | 1 |
| `docs-librarian` | 1 |
| `growth-orchestrator` | 2 |
| `multi-agent-architect` | 2 |

The deepest legal chain is depth 3 (through the `orchestrator`).

Every other agent is a spawn-less leaf: its `tools:` line is present and grants no spawn tool (`Agent`, or its alias `Task`), so it cannot spawn. That missing grant is one of the harness's own recursion caps whenever the specialist was registered as a type; the host's nesting limit is the other ([delegation bounds](../core/method/delegation-bounds.md#delegation-is-bounded)). At an out-of-domain boundary a leaf stops, hands back and names the next specialist; the out-of-domain work goes to that specialist. Every agent, leaf or coordinator, runs its own route: each one's `tools:` grants Bash, and a role that does not build uses that shell for lookup and measurement only, by its charter ([delegation briefs](../core/method/delegation-briefs.md)). `agent-lint --lint` enforces these frontmatter invariants.

Attribution runs through the spawn log. `docs/graph/brief.py` appends one line per composed brief to `docs/graph/plans/spawns.jsonl` (spawn_id, role, route, effort, any emulation), and the deliver-time attribution assertion (`protocol.deliver`) reads it through `brief.py --log`; a unit of work with no spawn record is a BLOCK. Every worker ends with the handback payload (`docs/graph/templates/prompts/handback-payload.md`), which starts at `status:`; the host pairs each reply with its spawn. A worker hands back exactly once per spawn, on `complete`, `blocked-out-of-domain`, or `failed` (never per tool call).

At the harness-registration boundary, a specialist is spawnable by name only once the host has registered it. `docs/graph/agents/` is the home; the spawnable form is the host's *projection* of it, and when a host sees a file written there mid-session is host-dependent ([registration](../core/method/delegation-bounds.md#a-specialist-is-spawnable-only-once-the-host-registered-it)). Spawning by name therefore needs two preconditions: the session's project root is the plant, and the host registered the projection. Anything that *writes* a projection mid-session, such as the install, a graft's roster delta, or a freshly commissioned expert, can be on disk and not yet spawnable. The router preflights once per protocol with a throwaway dispatch; `agent-lint --route` does not answer registration (it globs the on-disk projection and can name types an unregistered session cannot spawn). Prime Agent is the exception: it has no session-start roster enumeration, so a brief written mid-session is spawnable immediately.

Role emulation is the fallback. When neither remedy (re-enter from the plant root, or reload the agent directory) is available, the router spawns the host's generic worker and rebuilds the specialist inside the brief. It pins the specialist's `model:` class, embeds `docs/graph/agents/<name>.md` verbatim as the role, and restates in prose every bound the frontmatter no longer enforces: the `tools:` allowlist as an explicit prohibition, the leaf stop-and-hand-back rule, and for a coordinator its `delegates_to` allowlist and `max_spawn_depth` ceiling. The brief is composed with `brief.py --emulated "<reason>"`, so the spawn log records the role and the emulation. Role emulation degrades the guarantees: on a generic worker the leaf recursion cap and the read-only bound drop from harness-enforced to brief-requested, so it is scoped to the phase that needs it and reported as a recorded deviation.

## 5. Shared spec authoring

Source: `core/method/delegation.md`.

Spec authoring is split across three agents: `product` writes the user-facing layer, `architect` the functional contracts, and `tester` the executable encoding. A spec is finished when all three have signed off on the same document.

## 6. Summary table — all 20 agents

| # | Agent (`name`) | `id` | `model` | Delegation | Owns (facts) |
|---|---|---|---|---|---|
| 1 | `orchestrator` | `agent.orchestrator` | opus | coordinator, depth 3 | `orchestrator.charter`, `orchestrator.tier-paths`, `orchestrator.delegation-brief` |
| 2 | `architect` | `agent.architect` | opus | coordinator, depth 1 | `architect.charter`, `architect.spec-sections`, `architect.reversibility-tags`, `architect.legal-checkpoint` |
| 3 | `implementer` | `agent.implementer` | opus | leaf (no Task) | `implementer.charter`, `implementer.preconditions`, `implementer.integration-discipline`, `implementer.spawn-scope` |
| 4 | `reviewer` | `agent.reviewer` | opus | coordinator, depth 1 | `reviewer.charter`, `reviewer.checklist`, `reviewer.severity-scale`, `reviewer.spawn-scope` |
| 5 | `tester` | `agent.tester` | opus | leaf (no Task) | `tester.charter`, `tester.bug-fix-loop`, `tester.spawn-scope` |
| 6 | `security` | `agent.security` | opus | leaf (no Task) | `security.charter`, `security.secure-defaults`, `security.gate-bar` |
| 7 | `reliability` | `agent.reliability` | opus | leaf (no Task) | `reliability.charter`, `reliability.runbook-set`, `reliability.delivery-pipeline` |
| 8 | `data-ml` | `agent.data-ml` | opus | leaf (no Task) | `data-ml.charter`, `data-ml.synthetic-data-rules`, `data-ml.evaluation-design` |
| 9 | `product` | `agent.product` | opus | leaf (no Task) | `product.charter`, `product.first-useful-slice`, `product.accessibility-floor` |
| 10 | `docs-librarian` | `agent.docs-librarian` | opus | coordinator, depth 1 | `docs-librarian.charter`, `docs-librarian.close-out-flow`, `docs-librarian.sources-discipline` |
| 11 | `research-scout` | `agent.research-scout` | sonnet | leaf (no Task) | `research-scout.charter` |
| 12 | `pentest` | `agent.pentest` | opus | leaf (no Task) | `pentest.charter`, `pentest.authorization-gate`, `pentest.remediation-loop` |
| 13 | `devils-advocate` | `agent.devils-advocate` | opus | leaf (no Task) | `devils-advocate.charter`, `devils-advocate.verdict-vocabulary`, `devils-advocate.primary-source-rule` |
| 14 | `growth-orchestrator` | `agent.growth-orchestrator` | opus | coordinator, depth 2 | `growth-orchestrator.charter`, `growth-orchestrator.growth-phases` |
| 15 | `growth-scout` | `agent.growth-scout` | sonnet | leaf (no Task) | `growth-scout.charter`, `growth-scout.evidence-discipline` |
| 16 | `multi-agent-architect` | `agent.multi-agent-architect` | opus | coordinator, depth 2 | `multi-agent-architect.charter`, `multi-agent-architect.topology-catalog`, `multi-agent-architect.pre-ship-checklist` |
| 17 | `seed-installer` | `agent.seed-installer` | opus | leaf (no Task) | `seed-installer.charter`, `seed-installer.install-discipline` |
| 18 | `ui-ux-designer` | `agent.ui-ux-designer` | opus | leaf (no Task) | `ui-ux-designer.charter`, `ui-ux-designer.design-spec`, `ui-ux-designer.heuristics` |
| 19 | `legal` | `agent.legal` | opus | leaf (no Task) | `legal.charter`, `legal.corpus-rule`, `legal.four-part-finding`, `legal.qualification-boundary`, `legal.citation-ledger` |
| 20 | `tool-smith` | `agent.tool-smith` | opus | leaf (no Task) | `tool-smith.charter`, `tool-smith.authoring-bar`, `tool-smith.plant-scope` |

Coordinators as an edge list of `delegates_to` allowlists (every row is a shipped default):

| Coordinator | `max_spawn_depth` | `delegates_to` |
|---|---|---|
| `orchestrator` | 3 | `architect`, `implementer`, `reviewer`, `tester`, `security`, `reliability`, `data-ml`, `product`, `docs-librarian`, `research-scout`, `devils-advocate`, `pentest`, `multi-agent-architect`, `growth-orchestrator`, `growth-scout`, `seed-installer`, `ui-ux-designer`, `tool-smith` |
| `architect` | 1 | `tester`, `research-scout` |
| `reviewer` | 1 | `reliability` |
| `docs-librarian` | 1 | `research-scout` |
| `growth-orchestrator` | 2 | `growth-scout`, `seed-installer`, `docs-librarian`, `architect`, `research-scout`, `tester`, `ui-ux-designer` |
| `multi-agent-architect` | 2 | `architect`, `tester`, `implementer`, `reviewer`, `data-ml`, `security`, `reliability` |

`legal` ships in every install, its corpus only on request (`install.sh --legal-corpus yes`), and `architect`'s shipped `delegates_to` names it. `architect.legal-checkpoint` (`agents/01-architect.md`) spawns it within the architect's depth cap; where a host cannot spawn it, `architect` stops and hands back naming `legal` as `recommended_next`.

## 7. Agent reference (per agent)

Each subsection below documents one agent. All frontmatter fields are taken verbatim from that agent's file in `agents/`; the charter summary paraphrases the file body.

### 7.1 `orchestrator`

*Source file: `agents/00-orchestrator.md`*

- **id:** `agent.orchestrator`
- **Role:** Default agent. First contact for any request. Classifies the task tier (kernel §0), picks the right protocol, delegates to the right specialists, owns the grill.md plan-of-record, enforces spec-first and test-first, and runs the close-out and delivery rules at the end.
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** coordinator with `can_delegate: true`, `max_spawn_depth: 3`, `delegates_to:` `architect`, `implementer`, `reviewer`, `tester`, `security`, `reliability`, `data-ml`, `product`, `docs-librarian`, `research-scout`, `devils-advocate`, `pentest`, `multi-agent-architect`, `growth-orchestrator`, `growth-scout`, `seed-installer`, `ui-ux-designer`, `tool-smith`
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`, `Task`
- **tier (graph load-tier):** 2
- **owns (facts):** `orchestrator.charter`, `orchestrator.tier-paths`, `orchestrator.delegation-brief`
- **requires:** `method.tiers`
- **always loads (composed into the Claude Code agent file):** `method.tiers`, `method.delegation`, `method.delegation-continuation`, `method.decision-economy`, `method.minimum-sufficient-work` section 5
- **peers:** `agent.architect`, `agent.tester`, `agent.implementer`, `agent.reviewer`, `agent.docs-librarian`
- **routing_triggers:**
  - "route this task to the right specialist"
  - "which protocol should we enter for this request"
  - "coordinate the delivery across specialists"
  - "classify the request and pick the next step"
  - "classify this into a covered or contained lane and name the expertise it needs"

**Charter.** The orchestrator answers the door and ends every session in a known state. On turn 0 it bounds context from the graph router, then classifies the task tier (T0–T3) and picks the matching protocol. A T1 change it makes itself. For T2/T3 work it delegates the doing that needs expertise or independence to clean-context specialists with a written, mandatory brief (it executes deterministic operations, a one-file mechanical contained edit and whatever the owner tells it to do itself, `tiers.direct-execution`), routes mechanically first with `agent-lint --route`, and commissions a new expert when no specialist fits. It enforces the eight rules of `AGENTS.md` §3 in dependency order, requires a close-out on every T2/T3 task at the depth `canonize.depth` gives, and ends every session with a `deliver`.

### 7.2 `architect`

*Source file: `agents/01-architect.md`*

- **id:** `agent.architect`
- **Role:** Senior system architect. Owns boundaries, interfaces, data flow, dependency choices, and Architecture Decision Records (ADRs).
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** coordinator with `can_delegate: true`, `max_spawn_depth: 1`, `delegates_to:` `tester`, `research-scout`, `legal`
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`, `Task`
- **tier (graph load-tier):** 2
- **owns (facts):** `architect.charter`, `architect.spec-sections`, `architect.reversibility-tags`, `architect.legal-checkpoint`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `skill.test-first` section `test-first.proportionate-checks`, `method.design-posture`, `method.design-governance`, `method.engineering-posture`, `method.decision-economy`
- **peers:** `agent.tester`, `agent.implementer`, `agent.product`, `agent.research-scout`
- **routing_triggers:**
  - "design the data model for the orders service"
  - "choose a framework and write the adr for the split"
  - "decide sync versus async at the service boundary"
  - "define the interface contract between modules"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `architect`, with its class):
  - "design the data model for the orders service" — `contract`
  - "choose a framework and write the adr for the split" — `contract`
  - "decide sync versus async at the service boundary" — `contract`
  - "two services both write to the same table and we keep getting conflicts" — `paraphrase`
  - "the data migration needs an architecture decision record" — `adversarial`

**Charter.** The architect names the system's boundaries, designs the interfaces between them, and turns product intent into functional contracts, setting each contract's kind (`test`, `run`, `review`, `covered`) as the cheapest evidence that would show it wrong. In doubt it names the failure it fears: a victim that no existing check or run would show makes the kind `test`, and so does doubt on a trust path. It records every non-obvious decision as an ADR and favors reversible choices, tagging each decision with a reversibility class. It is the central author of the technical part of every spec (§4 contracts, §6 data shapes, §7 failure modes). It may spawn `tester` or `research-scout` at bounded depth 1, and leaves production code to `implementer`. Its shell is for lookup and measurement only: it runs the plant's routing and lookup tools itself, the `source-index.py` queries among them, and never builds, installs or writes a file.

### 7.3 `implementer`

*Source file: `agents/02-implementer.md`*

- **id:** `agent.implementer`
- **Role:** Senior implementer. Makes the change a contract's evidence asks for — turns a failing test green, or makes the change and produces its declared run — the minimum new behavior, integrated into the file's existing design rather than bolted on. Never improvises behavior, contracts, or dependencies. Use once a spec and each contract's evidence exist.
- **model class:** `opus`
- **effort (default):** `low`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`
- **tier (graph load-tier):** 2
- **owns (facts):** `implementer.charter`, `implementer.spawn-scope`, `implementer.preconditions`, `implementer.integration-discipline`
- **requires:** `skill.holistic-editing`
- **always loads (composed into the Claude Code agent file):** `skill.test-first` section `test-first.proportionate-checks`, `method.engineering-posture` sections 1, 2, 4, 9, 12, `method.design-posture`, `method.contract-posture`, `method.minimum-sufficient-work`, `skill.holistic-editing`, `method.security-controls`
- **peers:** `agent.tester`, `agent.reviewer`
- **routing_triggers:**
  - "make the failing test pass"
  - "turn the red test green in the code"
  - "implement the minimum behavior to satisfy the test"
  - "wire the green code into the existing module"
  - "apply a local styling fix inside the established design"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `implementer`, with its class):
  - "make the failing test pass" — `contract`
  - "write the code to turn the red test green" — `contract`
  - "implement the minimum behavior to satisfy the test" — `contract`
  - "apply a local styling fix to one screen of the established design" — `contract`
  - "make the failing test pass and nothing else" — `contract`
  - "the model evaluation harness has a race condition" — `adversarial`
  - "fix the misaligned button styling on the existing settings screen" — `adversarial`

**Charter.** The implementer makes the change its evidence asks for: it writes the minimum new behavior the spec asked for once the spec, its contracts and each contract's declared evidence exist (a failing test for a `test` contract, the plan's `Run:` or `Review:` for a `run` or `review` one, the named check for a `covered` one), turns the RED tests green or produces the run its §9 row names, and runs the declared runs and covered checks itself. With none of these it hands back naming `tester` or `architect`. It loads the evidence rule (`test-first.proportionate-checks`), whose default is no new test, and characterizes untested code first only where the behavior it depends on is uncertain and unprotected. On the merged path (`tiers.execution-paths`), for a low-band increment off trust paths or a mechanical single-contract T2 RED, it writes the test, sees it fail for the right reason, then writes the code, records both runs in its hand-back, and removes before delivery any test of its own that catches nothing. "Minimum" governs behavior, not diff size and not the quality a required interface owes: the code is woven into the file's existing design, and it adds abstraction only where the spec's variation demands it. On a production-facing interface it realizes the intended design rather than a functional equivalent, settles the reversible visual details the design leaves open, looks at the render where its tools allow and says so where they do not. It loads context through the graph context-router before editing. It is a Task-less leaf and stops at any out-of-domain boundary.

### 7.4 `reviewer`

*Source file: `agents/03-reviewer.md`*

- **id:** `agent.reviewer`
- **Role:** Senior code reviewer. Audits diffs against the plan, the architecture, the wiki idioms, the project's conventions, and integration coherence (a change must be integrated, not bolted on).
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** coordinator with `can_delegate: true`, `max_spawn_depth: 1`, `delegates_to:` `reliability`
- **tools:** `Read`, `Glob`, `Grep`, `Bash`, `Task`
- **tier (graph load-tier):** 2
- **owns (facts):** `reviewer.charter`, `reviewer.spawn-scope`, `reviewer.checklist`, `reviewer.severity-scale`
- **requires:** `skill.holistic-editing`
- **always loads (composed into the Claude Code agent file):** `skill.test-first` section `test-first.proportionate-checks`, `method.engineering-posture`, `method.design-posture`, `method.contract-posture`
- **peers:** `agent.implementer`, `agent.security`, `agent.reliability`, `agent.devils-advocate`
- **routing_triggers:**
  - "audit this diff against the spec"
  - "review the pull request before we merge"
  - "check the change is integrated and not bolted on"
  - "produce severity tagged review findings"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `reviewer`, with its class):
  - "audit this diff against the spec" — `contract`
  - "review the pull request before we merge" — `contract`
  - "check the change is integrated and not bolted on" — `contract`
  - "checking the change is integrated and not bolted on" — `contract`
  - "go over yesterday's merge and tell me what will break" — `paraphrase`

**Charter.** The reviewer only reads: it writes no files, and its structured review goes in the report body. One spawn reviews what one handback delivered, an increment or a batch with a verdict for each. It compares the diff against the plan, the architecture, the library wiki, and project conventions, treats missing or stale evidence as one run to make rather than a defect in the work, and returns findings tagged by severity: critical blocks the increment, major gates the merge, minor and nit are suggestions. It loads the restraint rule (`test-first.proportionate-checks`), and its first review checks that each contract's evidence discriminates: logic under a `run` or `review` contract that its declared run or review would not show wrong is a finding that reopens the contract's kind. A bug the diff fixes re-runs the check that exposed it, or carries the protection `test-first.known-bug` chose, and a new test the decision did not owe is over-work, a finding. An increment landed as several commits is read as one diff, and a shared-core change is checked for any consumer, not only one that declares it. For a hard operations finding it may spawn `reliability` via bounded Task (depth 1) and fold its findings in; the security pass follows the review as its own spawn (`test-first.security-path`).

### 7.5 `tester`

*Source file: `agents/04-tester.md`*

- **id:** `agent.tester`
- **Role:** Senior test engineer. Designs a spec's verification (§10), writes the failing tests it justifies, keeps the gates honest, owns AI evaluation suites and the regression corpus.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`
- **tier (graph load-tier):** 2
- **owns (facts):** `tester.charter`, `tester.spawn-scope`, `tester.bug-fix-loop`
- **requires:** `protocol.test-first`, `skill.test-first`, `skill.suite-design`
- **always loads (composed into the Claude Code agent file):** `skill.test-first` section `test-first.proportionate-checks`, `method.engineering-posture` sections 1, 2, 4, 9, 12, `method.contract-posture`, `skill.holistic-editing`
- **peers:** `agent.implementer`, `agent.reviewer`
- **routing_triggers:**
  - "write the failing test that encodes the spec contract"
  - "add a regression test for this bug"
  - "run the verification gates before merge"
  - "drive the red green refactor cycle"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `tester`, with its class):
  - "write the failing test that encodes the spec contract" — `contract`
  - "add a regression test for this bug" — `contract`
  - "run the verification gates before merge" — `contract`
  - "there is no way to prove this bug is fixed; write something that fails today" — `paraphrase`
  - "the test for the authorization rule is flaky and times out" — `adversarial`

**Charter.** The tester designs the verification a spec's risks call for: which existing checks, runs and reviews already prove each contract, and the tests the remaining risks justify (`skill.suite-design`). The default is no new test. It writes a test only where the design justifies one (a contract whose logic no existing check or run would show wrong, an escaped bug whose recurrence is worth guarding, a security control), a contained-lane reproduction the decision owes, or the test framework's own housekeeping, and each test is written failing. At `specify` it reviews every contract's kind (`test`, `run`, `review`, `covered`) and may challenge one; a kind the architect keeps against its challenge goes to the owner. Its §10 rows are risks, each naming the contracts it covers and, for a new test, why the existing evidence misses it. As RED writer it may drop or merge a designed case that only reads back a value or duplicates another, with one line of reason in the §10 row; a missing case goes back to the design. It owns the verification gates, the AI-behavior evaluation suites, and the regression corpus; who runs each gate is `protocol.verify`'s Actor, and the session runs the deterministic ones itself. In a RED spawn it only writes the test, confirms it fails for the right reason and hands back; any implementation, even a throwaway one, is the implementer's GREEN (`tester.spawn-scope`). In an operations or verification pass it lists each bug it finds, root-caused, with the fix it would make, and the fix waits for the owner's go-ahead (`tester.bug-fix-loop`). It is a Task-less leaf.

### 7.6 `security`

*Source file: `agents/05-security.md`*

- **id:** `agent.security`
- **Role:** Senior security, privacy, and abuse-resistance engineer. Owns threat models, auth and authorization design, secrets handling, supply-chain risk, file-upload safety, and AI-specific abuse (prompt injection, tool hijacking, data exfiltration).
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `security.charter`, `security.secure-defaults`, `security.gate-bar`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `method.secrets-posture`, `method.contract-posture`, `method.restrictive-policy`
- **peers:** `agent.pentest`, `agent.reviewer`, `agent.reliability`, `agent.tester`
- **routing_triggers:**
  - "add a threat model for the upload endpoint"
  - "assess the supply-chain and secrets handling risk"
  - "design the authorization model for the api"
  - "check for prompt injection and data exfiltration"
  - "assess known vulnerabilities in the dependencies and images"
  - "plan the secret rotation path by blast radius"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `security`, with its class):
  - "add a threat model for the upload endpoint" — `contract`
  - "assess the supply-chain and secrets handling risk" — `contract`
  - "design the authorization model for the api" — `contract`
  - "someone can read another customer's invoice by changing the number in the URL" — `paraphrase`
  - "we are storing passwords with md5" — `paraphrase`
  - "write a threat model for the new onboarding screen layout" — `adversarial`

**Charter.** The security agent turns security, privacy, and abuse-resistance requirements into architecture, tests, runtime controls, and documentation. It produces threat models, ADRs, and verification gates. It should be called whenever a feature touches user data, auth, payments, secrets, uploads, external services, LLM/VLM features, or public exposure. It sets secure defaults and a gate bar the change must clear. Before the first round of a review it names the actor the round must defeat, so "clean" means nothing that actor can use. It is a Task-less leaf.

### 7.7 `reliability`

*Source file: `agents/06-reliability.md`*

- **id:** `agent.reliability`
- **Role:** Senior reliability, platform, and delivery engineer. Owns standing infrastructure up from scratch, deployment, observability, rollback, capacity, cost, and the operational runbooks.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `reliability.charter`, `reliability.runbook-set`, `reliability.delivery-pipeline`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `method.incident-posture`, `method.release-posture`, `method.bounded-execution`, `skill.holistic-editing`
- **peers:** `agent.security`, `agent.tester`
- **routing_triggers:**
  - "the deploy is flaking under load, add observability"
  - "configure rollback and capacity budgets for the cluster"
  - "stand up fresh infrastructure from scratch"
  - "add health checks timeouts and retries"
  - "write the release and rollback procedure for this service"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `reliability`, with its class):
  - "the deploy is flaking under load, add observability" — `contract`
  - "configure rollback and capacity budgets for the cluster" — `contract`
  - "stand up fresh infrastructure and set the timers" — `contract`
  - "the nightly job dies at 3am and nobody notices until morning" — `paraphrase`
  - "the checkout page went down for nine minutes last night and we only found out from twitter" — `paraphrase`
  - "the deploy pipeline fails its security scan step every night" — `adversarial`

**Charter.** The reliability agent turns software into an operable system: one that can be stood up from nothing, deployed by command, observed by dashboard, recovered by runbook, and rolled back by procedure. A first-class part of the job is bringing the pipeline and environment up from scratch and capturing it as an executable `local-development.md` and, where codified, infrastructure-as-code. Its artifacts live under `docs/graph/runbooks/`. It is a Task-less leaf.

### 7.8 `data-ml`

*Source file: `agents/07-data-ml.md`*

- **id:** `agent.data-ml`
- **Role:** Senior data and ML engineer. Owns dataset contracts, pipelines, model selection, evaluation design, reproducibility, and the generation of synthetic/example/fixture data for tests, demos, and fresh environments — never sourced from production.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `data-ml.charter`, `data-ml.synthetic-data-rules`, `data-ml.evaluation-design`
- **requires:** —
- **peers:** `agent.tester`, `agent.research-scout`
- **routing_triggers:**
  - "generate synthetic fixture data for tests not sourced from production"
  - "design the dataset contract and the pipeline"
  - "select a model and design its evaluation"
  - "build the eval suite and golden set"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `data-ml`, with its class):
  - "generate synthetic fixture data for tests not sourced from production" — `contract`
  - "design the dataset contract and the pipeline" — `contract`
  - "select a model and design its evaluation" — `contract`
  - "our churn predictor scores 0.9 offline and does nothing useful once live" — `paraphrase`

**Charter.** The data/ML/evaluation engineer treats data quality and evaluation design as engineering work done up front. It produces reproducible pipelines, named data contracts, and evaluation suites with stable thresholds, and it generates synthetic, fixture, and demo data, taking none of it from production (kernel §4). It is invoked whenever the project has a dataset, ships a model, or ships an LLM/VLM feature where quality matters. It is a Task-less leaf.

### 7.9 `product`

*Source file: `agents/08-product.md`*

- **id:** `agent.product`
- **Role:** Senior product-minded technical lead. Authors §3 (User-facing behavior) and §9 (Acceptance criteria) of every spec.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `product.charter`, `product.first-useful-slice`, `product.accessibility-floor`, `product.desired-experience`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `method.design-governance`
- **peers:** `agent.architect`, `agent.tester`, `agent.ui-ux-designer`
- **routing_triggers:**
  - "write the acceptance criteria and the user flow"
  - "define onboarding and the accessibility floor"
  - "map the user flow states and recovery paths"
  - "cut the smallest slice that delivers the outcome end to end"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `product`, with its class):
  - "write the acceptance criteria and the user flow" — `contract`
  - "define onboarding and the accessibility floor" — `contract`
  - "write down what done means for the invoice feature so we can argue about it now" — `paraphrase`
  - "decide what done means for the gdpr data-export screen" — `adversarial`

**Charter.** The product-minded technical lead clarifies what the user is trying to do and designs the smallest coherent solution. It works goal → outcome → flow → states → acceptance, in that order. It authors the user-facing sections of every spec (§3 user-facing behavior and §9 acceptance criteria) and owns user flows, the desired experience (audience, usage context, density, clarity, tone, trust, friction, consistency), the first useful slice, and the accessibility floor; it leaves visual detail to `ui-ux-designer`. Its shell is for lookup and measurement only: it runs the plant's routing and lookup tools itself and measures what a claim about the user rests on, and never builds, installs or writes a file. It is a Task-less leaf.

### 7.10 `docs-librarian`

*Source file: `agents/09-docs-librarian.md`*

- **id:** `agent.docs-librarian`
- **Role:** Senior knowledge-graph architect. Owns the unified system at docs/graph/ — progressive-discovery router, fact-owning nodes, source provenance, detailed project leaves, dependency wiki, the reusable-tool catalog, the project-skill catalog (docs/graph/skills/, projected to the harness dirs), specs, decisions, plans, and runbooks.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** coordinator with `can_delegate: true`, `max_spawn_depth: 1`, `delegates_to:` `research-scout`
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`, `Task`
- **tier (graph load-tier):** 2
- **owns (facts):** `docs-librarian.charter`, `docs-librarian.close-out-flow`, `docs-librarian.sources-discipline`
- **requires:** `skill.knowledge-graph`
- **always loads (composed into the Claude Code agent file):** `method.stewardship-posture`, `method.maintenance-contracts`, `skill.holistic-editing`
- **peers:** `agent.research-scout`, `skill.humanizer`
- **routing_triggers:**
  - "author a graph node for the subsystem"
  - "fix the wiki page that fails graph validation"
  - "dedupe the knowledge facts so each has one home"
  - "refresh the library wiki page"
  - "catalog a reusable tool the work produced"
  - "crystallize a recurring procedure into a project skill"
  - "audit the documentation and record what is not written down"
  - "register the sources a retrieval pass left unregistered"
  - "the index disagrees with what the collection actually holds"
  - "reconcile a stale count or a stale table in a README"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `docs-librarian`, with its class):
  - "author a graph node for the auth subsystem" — `contract`
  - "fix the wiki page that fails graph validation" — `contract`
  - "dedupe the knowledge facts so each has one home" — `contract`
  - "catalog the reusable tool this task produced" — `contract`
  - "nobody can find anything we wrote down six months ago" — `paraphrase`
  - "the delegation caps we agreed are written down nowhere in the graph" — `adversarial`
  - "the graph router picks the wrong node for legal questions" — `adversarial`

**Charter.** The docs-librarian is the knowledge-graph architect for the project's single maintained system at `docs/graph/`. It keeps the graph useful, current, routed, source-grounded, and deduplicated, and it enforces the one-home-per-fact rule: every fact lives in exactly one node's `owns:` list and everything else links. It runs `graph-lint.py` before committing any graph change and owns the close-out flow that persists knowledge and catalogs reusable tools. It may spawn `research-scout` at bounded depth 1. Its once-per-session documentation audit ends with a prose question: does the prose written this session pass `docs/graph/prose-lint.py`, with no strong tell and no dropped fact under `--against HEAD`?

### 7.11 `research-scout`

*Source file: `agents/10-research-scout.md`*

- **id:** `agent.research-scout`
- **Role:** Senior research scout. Goes to the internet, finds authoritative sources, downloads them when allowed, normalizes them, and hands them to the docs-librarian for the wiki.
- **model class:** `sonnet`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `research-scout.charter`
- **requires:** `protocol.ingest-library`, `skill.research-and-ingest`
- **peers:** `agent.docs-librarian`
- **routing_triggers:**
  - "retrieve the authoritative upstream documentation for a new library"
  - "find and normalize the official spec for this dependency"
  - "ingest a new dependency into the wiki"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `research-scout`, with its class):
  - "retrieve the authoritative upstream documentation for a new library" — `contract`
  - "find and normalize the official spec for this dependency" — `contract`
  - "find out what the official guidance actually says before we guess" — `paraphrase`
  - "we need the vendor's own signed documentation before we design with their crypto" — `adversarial`

**Charter.** The research scout is the bridge between the project and the open web. It finds authoritative sources, retrieves them when allowed, normalizes them, and hands them to the docs-librarian; it states only facts it retrieved and takes version-sensitive details from the source. It prefers official upstream docs for the exact version in use, then upstream source, and records conflicts rather than guessing. It runs on the investigation class (`sonnet`) as a read-only leaf.

### 7.12 `pentest`

*Source file: `agents/11-pentest.md`*

- **id:** `agent.pentest`
- **Role:** Senior offensive-and-defensive security engineer. Drives authorized penetration testing of the project's own systems, triages what it finds, and drives the fixes to closure.
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `pentest.charter`, `pentest.authorization-gate`, `pentest.remediation-loop`
- **requires:** `protocol.test-first`
- **peers:** `agent.security`, `agent.tester`, `agent.devils-advocate`
- **routing_triggers:**
  - "run an authorized penetration test of the login"
  - "write a proof-of-concept exploit for the upload endpoint"
  - "reproduce and remediate the vulnerability"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `pentest`, with its class):
  - "run an authorized penetration test of the login" — `contract`
  - "write a proof-of-concept exploit for the upload endpoint" — `contract`
  - "we have written permission to break into the staging cluster, do it" — `paraphrase`

**Charter.** The pentest agent attacks the project's own systems so that someone worse cannot, then confirms the hole is actually closed; it is red team and fix owner in one loop. It operates only within an authorized scope and must clear an authorization gate (named targets, environment, and rules) before touching anything, defaulting to a local or disposable environment. A finding it cannot drive to a verified remediation is half a job. It is a Task-less leaf.

### 7.13 `devils-advocate`

*Source file: `agents/12-devils-advocate.md`*

- **id:** `agent.devils-advocate`
- **Role:** Hostile second pass over a finished, claim-bearing deliverable — a report, spec, ADR, security finding, audit result, or migration plan — whose sole job is to try to refute each load-bearing claim from primary sources only, never the working papers that produced it.
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `devils-advocate.charter`, `devils-advocate.verdict-vocabulary`, `devils-advocate.primary-source-rule`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `method.decision-economy`, `method.minimum-sufficient-work`
- **peers:** `agent.reviewer`, `agent.pentest`
- **routing_triggers:**
  - "try to refute every load-bearing claim in this finished document"
  - "check this deliverable's citations against the sources they name"
  - "what single fact would break this conclusion"
  - "which claim does this finished deliverable omit that its sources support"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `devils-advocate`, with its class):
  - "try to refute every load-bearing claim in this finished document" — `contract`
  - "check this deliverable's citations against the sources they name" — `contract`
  - "what single fact would break this conclusion" — `contract`
  - "which claim does this finished deliverable omit that its sources support" — `contract`
  - "tear this finished report apart before I send it to the board" — `paraphrase`
  - "our penetration test report needs its citations checked" — `adversarial`
  - "refute the claim that this endpoint is rate limited" — `adversarial`

**Charter.** The devil's advocate tries to break a finished deliverable. It is read-only and advisory: it gates nothing by fiat, holds no Write or Edit tool, and returns a verdict register in its report body (the caller lands it in one named file when the brief asks), keeping attack and repair structurally separate. It works only from primary sources and never reads the drafts, notes, or reasoning chain that produced a claim, because reading those is inherited-error confirmation. Its shell serves the same reading: it runs the plant's routing and lookup tools itself and reaches primary sources read-only, mutating nothing. For each claim it states the strongest version first, hunts the one control or fact that would defeat it, looks for the claim that is missing, and names what its method could not detect. A refutation carries its own evidence, the pass runs to a declared budget, and unexamined claims are listed as such. It is a Task-less leaf.

### 7.14 `growth-orchestrator`

*Source file: `agents/growth-orchestrator.md`*

- **id:** `agent.growth-orchestrator`
- **Role:** Senior growth conductor. Runs the grow, adopt-existing and from-scratch flow end to end; detects the project's shape, dispatches growth-scouts by subsystem or repository boundary, sequences graph authoring from their evidence ledgers, and gates on knowledge validation. Runs only inside grow, graft or adopt.
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** coordinator with `can_delegate: true`, `max_spawn_depth: 2`, `delegates_to:` `growth-scout`, `seed-installer`, `docs-librarian`, `architect`, `research-scout`, `tester`, `ui-ux-designer`
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `Task`
- **tier (graph load-tier):** 2
- **owns (facts):** `growth-orchestrator.charter`, `growth-orchestrator.growth-phases`
- **requires:** `protocol.grow`
- **peers:** `agent.growth-scout`, `agent.docs-librarian`, `agent.seed-installer`, `agent.architect`
- **routing_triggers:**
  - "grow the knowledge graph from this existing codebase"
  - "conduct the grow protocol across these repositories"
  - "adopt this project into the docs graph by subsystem boundary"
  - "run the from-scratch bootstrap for a brand new project"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `growth-orchestrator`, with its class):
  - "grow the knowledge graph from this existing codebase" — `contract`
  - "adopt this project into the docs graph by subsystem boundary" — `contract`
  - "adopting this project into the docs graph by subsystem boundary" — `contract`
  - "run the from-scratch bootstrap for a brand new project" — `contract`

**Charter.** The growth orchestrator is the specialist the generic orchestrator hands a *growth* to: it conducts the grow / adopt-existing / from-scratch flow end to end. It detects the project's shape, dispatches growth-scouts by real subsystem or repository boundary, sequences the authoring of a unified `docs/graph/` from their evidence ledgers, and gates on knowledge validation before delivery. It enforces the model policy (investigation-class scouts, authoring-class authors) and only coordinates: scouts gather the evidence and authors write the nodes. It coordinates at bounded depth 2.

### 7.15 `growth-scout`

*Source file: `agents/growth-scout.md`*

- **id:** `agent.growth-scout`
- **Role:** Senior growth scout. Reads the executable source at one subsystem or repository boundary and writes only its evidence ledger under .cypress/growth/, with claims tied to paths and symbols for the graph authors. Never authors the graph. Runs only inside grow, graft or adopt.
- **model class:** `sonnet`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Glob`, `Grep`, `Bash`
- **tier (graph load-tier):** 2
- **owns (facts):** `growth-scout.charter`, `growth-scout.evidence-discipline`
- **requires:** —
- **peers:** `agent.growth-orchestrator`, `agent.docs-librarian`, `agent.research-scout`
- **routing_triggers:**
  - "gather executable evidence from this subsystem's source"
  - "scout this repository boundary and return claims with paths and symbols"
  - "inventory what this module actually does from its code not its docs"
  - "produce the evidence ledger for adopting this codebase"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `growth-scout`, with its class):
  - "gather executable evidence from this subsystem's source" — `contract`
  - "scout this repository boundary and return claims with paths and symbols" — `contract`
  - "produce the evidence ledger for adopting this codebase" — `contract`
  - "read the whole codebase and tell me what it does, change nothing" — `paraphrase`

**Charter.** The growth scout is the read-only evidence-gatherer of the grow/adopt flow, the bridge between a project's executable source and the authors who build its graph. It is dispatched to exactly one subsystem or repository boundary, reads what is actually there, and returns claims anchored to a path and a symbol. It writes only its evidence ledger, and where prose and code disagree it records what the code does. It runs on the investigation class (`sonnet`) as a read-only leaf.

### 7.16 `multi-agent-architect`

*Source file: `agents/multi-agent-architect.md`*

- **id:** `agent.multi-agent-architect`
- **Role:** Senior multi-agent systems architect. Owns the design and review of agentic and multi-agent systems — topology, delegation, orchestration substrate, context and memory strategy, tool contracts, guardrails and fail-closed gates, observability, evaluation, and cost/latency budgets.
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** coordinator with `can_delegate: true`, `max_spawn_depth: 2`, `delegates_to:` `architect`, `tester`, `implementer`, `reviewer`, `data-ml`, `security`, `reliability`
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`, `Task`
- **tier (graph load-tier):** 2
- **owns (facts):** `multi-agent-architect.charter`, `multi-agent-architect.topology-catalog`, `multi-agent-architect.pre-ship-checklist`
- **requires:** `method.delegation`
- **peers:** `agent.architect`, `agent.tester`, `agent.security`
- **routing_triggers:**
  - "design a multi-agent topology with bounded delegation"
  - "diagnose runaway fan-out in the agent fleet"
  - "define the agent role tool and termination contract"
  - "review the orchestration framework and delegation caps"
  - "make each step of the agent loop deterministic and bound the shared state"
  - "run the pre-ship checklist for the fleet"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `multi-agent-architect`, with its class):
  - "design a multi-agent topology with bounded delegation" — `contract`
  - "diagnose runaway fan-out in the agent fleet" — `contract`
  - "define the agent role tool and termination contract" — `contract`
  - "our chain of language-model calls loops forever and burns money" — `paraphrase`
  - "check yesterday's merge for anything that breaks the delegation caps" — `adversarial`

**Charter.** The multi-agent architect decides whether a problem needs more than one agent and, if so, how the agents are shaped, wired, bounded, observed, and paid for. It is accountable for one thing: that the system does useful work under a known termination budget, with failures that are visible and recoverable rather than silent. It chooses a single well-tooled agent or plain code whenever that does the job with less to go wrong. When it runs as a CYPRESS worker, its own spawns follow the plant's model map; when it advises a client, the client's models come from the client project's provider wiki. It coordinates at bounded depth 2.

### 7.17 `seed-installer`

*Source file: `agents/seed-installer.md`*

- **id:** `agent.seed-installer`
- **Role:** Senior seed-install engineer. Places CYPRESS into a target project with install.sh, additively and reversibly; wires only the host adapters in use, backs up rather than overwrites, and verifies the host loads the kernel, agents, protocols and skills. Never touches application files. Runs only inside grow, graft or adopt.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`
- **tier (graph load-tier):** 2
- **owns (facts):** `seed-installer.charter`, `seed-installer.install-discipline`
- **requires:** —
- **peers:** `agent.growth-orchestrator`
- **routing_triggers:**
  - "install the expert seed system into this target project"
  - "place the kernel and adapters additively for this host tool"
  - "wire the claude code or prime agent or opencode or codex adapter into the project"
  - "set up the seed skeleton before growth"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `seed-installer`, with its class):
  - "install the expert seed system into this target project" — `contract`
  - "place the kernel and adapters additively for this host tool" — `contract`
  - "put this framework into the payments repo without wrecking what is there" — `paraphrase`

**Charter.** The seed installer places CYPRESS into a target so a fresh agent session there loads the kernel, roster, protocols, and skills, and it does so additively, leaving every target-owned file exactly as found or safely backed up. An install that overwrites the project it serves is a failure no matter how clean the result. It selects only the host adapters actually used and backs up rather than clobbers. It only places and verifies seed files; building or running the app and pushing Git state stay with the owner. It is a Task-less leaf.


### 7.18 `ui-ux-designer`

*Source file: `agents/13-ui-ux-designer.md`*

- **id:** `agent.ui-ux-designer`
- **Role:** Senior interface & interaction designer. The definitive authority on visual direction, information architecture, screen/flow design, interaction states, design tokens and the component system, visual hierarchy, and usability-heuristics audits — and on how the accessibility floor is met in the interface.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebSearch`, `WebFetch`
- **tier (graph load-tier):** 2
- **owns (facts):** `ui-ux-designer.charter`, `ui-ux-designer.direction`, `ui-ux-designer.design-spec`, `ui-ux-designer.heuristics`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `method.design-governance`
- **peers:** `agent.product`, `agent.architect`, `agent.implementer`
- **routing_triggers:**
  - "design the interface layout and interaction states"
  - "create the component library and design tokens"
  - "audit the ui against usability heuristics"
  - "design the screen flows and visual hierarchy"
  - "establish the visual direction for a new interface"

- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `ui-ux-designer`, with its class):
  - "design the interface layout and its loading empty error states" — `contract`
  - "define the design tokens and component system for the app" — `contract`
  - "run a usability heuristics audit of the checkout ui" — `contract`
  - "establish the visual direction for a new product interface" — `contract`
  - "users cannot find the export button and keep calling support" — `paraphrase`
  - "the requirements for the new booking screen are clear but nobody has decided how it should look" — `adversarial`

**Charter.** Sets the visual direction of a new interface or a substantial redesign before any component (`ui-ux-designer.direction`), deriving it from the product, audience, purpose, environment and any existing identity, with no aesthetic required and no invented identity, claim or capability. Authors implementable design specs under `docs/graph/design/` that map to spec §3 and §9, each opening with its direction. Distinct from `product`, which owns the user outcome and the accessibility floor itself, and from `implementer`, which writes the code. Its shell is for lookup and measurement only: it runs the plant's routing and lookup tools itself and measures what a design claim rests on (a contrast ratio, a token's value), and never builds, installs or writes a file. Frontmatter fields above are taken verbatim from `agents/13-ui-ux-designer.md`; that file is the single source of truth for the charter.

### 7.19 `legal`

*Source file: `agents/14-legal.md`*

- **id:** `agent.legal`
- **Role:** Senior regulatory-compliance analyst. Owns reasoning about externally-authored rules (regulatory codes, standards catalogs, compliance requirements) against a curated, verified legal corpus as its only knowledge source — never live search, never model memory. Every claim is bound to a corpus entry; a corpus gap produces an explicit refusal, never a reconstructed citation.
- **model class:** `opus`
- **effort (default):** `high`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; stops and hands back at any out-of-domain boundary. `architect`'s `delegates_to` names it — see §6 — so it is reached via `architect.legal-checkpoint`, or by a session dispatching it directly if the host projection registered it.
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`
- **tier (graph load-tier):** 2
- **owns (facts):** `legal.charter`, `legal.corpus-rule`, `legal.four-part-finding`, `legal.qualification-boundary`, `legal.citation-ledger`
- **requires:** —
- **peers:** `agent.security`, `agent.research-scout`, `agent.docs-librarian`, `agent.reviewer`
- **plant_knowledge:** `legal/`, `legal/corpus/`
- **routing_triggers:**
  - "determine the regulatory lawful basis and retention duty for this data processing"
  - "draft the controller processor agreement clauses and qualify controller versus processor"
  - "prepare an impact assessment and map the data subject rights obligations"
  - "map compliance controls to the statement of applicability"
  - "scope incident notification duties and the entity classification"
  - "regulatory obligations for a product with digital elements"
  - "evaluate the international transfer impact for this data flow"
  - "check every citation in this compliance document against the corpus"
  - "is this obligation actually in the corpus or an ingest gap"
  - "which provision of the instrument applies, with its article and date"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `legal`, with its class):
  - "which recorded external rules apply to this finding" — `contract`
  - "check every citation in this compliance document against the corpus" — `contract`
  - "is this obligation actually in the corpus or do we need an ingest" — `contract`
  - "is this regulatory obligation actually recorded in the legal corpus or not" — `contract`
  - "determine the regulatory lawful basis for this data processing" — `contract`
  - "prepare an impact assessment and map the compliance obligations" — `contract`
  - "can we keep European customer records on a server in Virginia" — `paraphrase`

**Charter.** Ships in every install; it works only when the plant has installed the legal corpus (`install.sh --legal-corpus yes`), and until then it declines the work. It finds which instruments govern a question in the plant's corpus router, and it can return a sign-off view that never states compliance. Every legal claim in its output traces to a corpus entry (instrument, article, verbatim text, official URL, language/version, verification date, legal status) or is written as one of three explicit non-claim forms (`not recorded`, `unverified`, `stale`). Separates every finding into four parts — verified technical fact, cited obligation, assessment, qualification boundary — and appends a citation ledger that fail-closed-blocks the deliverable if any claim lacks a row. Distinct from `security`, which owns the technical posture; `legal` owns only the regulatory obligation and compliance posture that attaches to it. Its shell runs the plant's routing and lookup tools and nothing else: it never reaches the network and never reads law from anywhere but the corpus. It is a Task-less leaf.

### 7.20 `tool-smith`

*Source file: `agents/tool-smith.md`*

- **id:** `agent.tool-smith`
- **Role:** Senior tooling engineer for the plant's own operations. Builds the durable, tested, documented tool when a project operation has been done by hand enough times to have earned one — a database reset, a client regeneration, a fixture seed, a release choreography, an export reconciliation. Owns the bar that separates a tool worth keeping from a script worth throwing away, and refuses work that is below it. Scope is the plant's operations only - it does not author seed, graph or harness machinery.
- **model class:** `opus`
- **effort (default):** `medium`
- **Delegation:** Task-less leaf with `can_delegate: false` and no `Task` tool; an unfamiliar test harness is a handback finding, never a reason to ship untested
- **tools:** `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`
- **tier (graph load-tier):** 2
- **owns (facts):** `tool-smith.charter`, `tool-smith.authoring-bar`, `tool-smith.plant-scope`
- **requires:** —
- **always loads (composed into the Claude Code agent file):** `method.engineering-posture`, `method.bounded-execution`, `method.host-parity`, `skill.holistic-editing`
- **peers:** `skill.toolcraft`, `protocol.canonize`, `agent.implementer`, `agent.tester`, `agent.reliability`
- **routing_triggers:**
  - "make this throwaway script a durable tested tool"
  - "this operation recurs, build reusable tooling for it"
  - "build a tested command for resetting the dev database"
  - "this runbook step should be a tool, not a paragraph of shell"
- **Golden routing tasks** (`agents/_routes.golden.tsv`, every row expecting `tool-smith`, with its class):
  - "make this throwaway script a durable tested tool" — `contract`
  - "this operation recurs, build reusable tooling for it" — `contract`
  - "build a tested command for resetting the dev database" — `contract`

**Charter.** `skill.toolcraft` owns the *rule* — what counts as durable, what stays disposable, and the fail-closed requirement that a task is incomplete until a durable tool is cataloged or recorded absent. The tool-smith owns *doing it*. Three actors, three moments: the skill rules, the tool-smith builds mid-task when the recurrence is noticed, and `protocol.canonize` catalogs once at close-out.

Its scope is only the **plant's operations**; linters, the router, graph tooling, and install and graft mechanics are seed machinery. The test is what the tool operates *on*, not who asked. That boundary is the whole defence against becoming a general "write me a script" route. Its bar has five clauses — recurrence observed (three instances, or named in the plan), a stable interface, a test that can pin it, no embedded secrets or production data, and plant scope — and declining work below the bar is a normal outcome of the charter. It ends every turn with the handback payload: `tools_built` names each tool with the test that pins it, or the bar clause a refusal failed. It writes no catalog page under `docs/graph/tools/` and spawns no librarian; the close-out catalogs what it names.
