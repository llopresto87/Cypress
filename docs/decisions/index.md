# Seed self-docs — Decisions (ADRs)

Durable architecture decisions about the **CYPRESS framework itself**
(not any application built with it). These live under the seed's self-docs tree
(`docs/`, alongside `docs/plans/`) — deliberately **not** under `docs/graph/`,
which is the installed *application* knowledge graph. ADR bodies use
`templates/adr.template.md`.

| ADR | Title | Status | Decided | Source | Plan phase |
|---|---|---|---|---|---|
| [0001](adr-0001-mechanical-agent-router.md) | Mechanical agent-router (`agent-lint.py --route`) fed by `routing_triggers` | accepted | 2026-07-13 | plan §3 ADR-A | P0 |
| [0002](adr-0002-bounded-delegation-hybrid.md) | Bounded-delegation hybrid (originally 5 delegators, now 6 — see amendment; leaf-only allowlists, depth ≤ 3) | accepted (amended 2026-07-23, 2026-08-06, 2026-09-28) | 2026-07-13 | plan §3 ADR-B | P1 |
| [0003](adr-0003-enforcement-layering-honesty.md) | Enforcement layering, honestly labelled (tool-grant hard; caps soft; deliver-time detective) | accepted (amended 2026-09-14, twice 2026-09-24) | 2026-07-13 | plan §3 ADR-C | P2 |
| [0004](adr-0004-pure-graph-architecture.md) | The seed is a pure graph (machinery as routable nodes; kernel is a bootstrap) | accepted | 2026-07-22 | pure-graph-refactor.md | 6.0.0 |
| [0005](adr-0005-composable-expertise-as-graph-nodes.md) | Composable expertise is a node kind and a lazy edge, not a deeper agent tree | accepted | 2026-09-09 | grill-7.5.0-composable-expertise.md | 7.5.0 |
| [0006](adr-0006-t2-contained-lane.md) | T2 gains a contained lane — a small change is authorized by a test and a why, not a spec | accepted (amended in part by ADR-0023, 2026-09-30) | 2026-09-13 | grill-7.14.0-t2-contained-lane.md | 7.14.0 |
| [0007](adr-0007-lifecycle-protocol-ceiling.md) | The cross-project meta-loop answers to a larger body ceiling than the rest of the graph | accepted | 2026-09-14 | grill-7.15.0-remediation.md | 7.16.0 |
| [0008](adr-0008-roster-justification-lives-in-the-node.md) | A component's justification lives in the component (`prevents:`), derived not published; the name-occurrence count is retired | accepted | 2026-09-14 | grill-7.15.0-remediation.md | 7.16.0 |
| [0009](adr-0009-host-support-tiers.md) | Hosts sit in three support tiers (first-class, supported, frozen); `install.sh all` installs only the first two | accepted | 2026-09-23 | grill-7.27.0-host-support-tiers.md | 7.27.0 |
| [0010](adr-0010-context-residency.md) | Text enters a session once, at the lowest residency class that serves it; the per-prompt hooks hold to that per host, and the ledger's threat model | accepted (superseded in part by ADR-0024, 2026-10-01) | 2026-09-23 | grill-7.28.0-context-residency.md | 7.28.0 |
| [0011](adr-0011-donor-token-redaction.md) | Donor-identifying tokens in append-only seed records are replaced in place, under one scoped exception whose home is `CLAUDE.md` Conventions | proposed (limit (a) and the ADR-body bar amended by ADR-0031, 2026-10-14) | 2026-09-24 | grill-7.29.0-front-door.md | 7.29.0 |
| [0012](adr-0012-red-waves-ahead-of-green.md) | Work runs in cycles of a RED wave and a clean GREEN wave; holds are per increment; one ruling pass per cycle rules on what was flagged; `grill-lint.py --waves` reports the schedule | accepted | 2026-09-28 | grill-7.31.0-wave-scheduling.md | 7.31.0 |
| [0013](adr-0013-harness-memory-is-not-a-home.md) | Harness memory is not a home: a session writes what it learns to a session record in the plant (`docs/graph/plans/sessions/`), which canonize files; the kernel's §3.2 points there | accepted | 2026-09-28 | grill-7.31.0-wave-scheduling.md | 7.31.0 |
| [0014](adr-0014-graft-reconciles-every-graph-engine.md) | Graft reconciles every graph engine with the config each one carries (the tool picks it per engine; the audit checks every pair); the installer keeps engines plant-owned | accepted | 2026-09-28 | grill-7.31.0-wave-scheduling.md | 7.31.0 |
| [0015](adr-0015-cross-repository-decision-references.md) | A plan may cite another repository's decision as `<name>:ADR-NNNN`; `grill-lint.py` reports it as external and does not resolve it | proposed | 2026-09-28 | grill-7.32.0-harvest.md | 7.32.0 |
| [0016](adr-0016-stamp-carries-keys-it-does-not-own.md) | The seed stamp is an open record: the installer carries forward every key it does not own | proposed | 2026-09-28 | grill-7.32.0-harvest.md | 7.32.0 |
| [0017](adr-0017-pre-growth-pointers-leave-the-kernel.md) | The pre-growth pointers leave the kernel and live in the placeholder index that grow rewrites | proposed (a consequence amended in part by ADR-0027, 2026-10-01) | 2026-09-28 | grill-7.32.0-harvest.md | 7.32.0 |
| [0018](adr-0018-code-fact-freshness-anchor.md) | Facts the graph states are settled; code facts are checked once per session against an anchor canonize records | proposed | 2026-09-28 | grill-7.32.0-harvest.md | 7.32.0 |
| [0019](adr-0019-no-opus-version-table-in-the-seed.md) | The seed names no Opus version table; a protocol names the model class, and one rule maps the class to a version | proposed (superseded in part by ADR-0022, 2026-09-30) | 2026-09-28 | grill-7.32.0-harvest.md | 7.32.0 |
| [0020](adr-0020-a-plans-ledger-lives-beside-it.md) | A plan's increments live beside it in a directory named for its stem; the seed's round plans are ledgers | proposed | 2026-09-28 | grill-7.32.0-harvest.md | 7.32.0 |
| [0021](adr-0021-seed-only-procedures-stay-home.md) | A seed-only procedure lives under `docs/skills/`, and `check_seed_only_stays_home` proves it never reaches a plant | proposed | 2026-09-30 | owner rulings D1, D2 (kept outside the seed) | 7.35.0 |
| [0022](adr-0022-the-plant-model-map.md) | A plant names its models once, in `docs/graph/models.md`; nodes name the class, and each host reads the map in its own way (supersedes ADR-0019 in part) | proposed | 2026-09-30 | owner ruling D9 (kept outside the seed) | 7.35.0 |
| [0023](adr-0023-a-declarative-edit-is-proved-by-a-run.md) | A declarative edit with nothing to get wrong is proved by a run, not a RED test (amends ADR-0006 in part) | proposed | 2026-09-30 | owner report, a pipeline selector (kept outside the seed) | unreleased |
| [0024](adr-0024-one-hook-core-per-session-residency.md) | One Python hook core gives every hooked host per-session residency; children and non-human turns are not routed (supersedes ADR-0010 in part) | accepted | 2026-10-01 | owner ruling D1 (kept outside the seed) | 7.37.0 |
| [0025](adr-0025-compact-route-lines-json-between-programs.md) | The router talks to models in compact lines that keep every resolved path; JSON is only for programs; nodes are read through `--show` | accepted | 2026-10-01 | owner rulings on JSON, D3, O1 (kept outside the seed) | 7.37.0 |
| [0026](adr-0026-node-router-ladder-and-gated-corpus.md) | The node router ranks named ids and paths above words, abstains with a cheap notice instead of forcing root, and is gated per class on a node-route corpus (a quality change; no token claim) | accepted (amended 2026-10-07, ratified 2026-10-07, "1 ratify": a path route adds the seed skills whose phrase the task holds) | 2026-10-01 | the round's routing investigation (kept outside the seed); amendment: grill-8.1.2-tool-surfacing.md | 7.37.0 |
| [0027](adr-0027-first-move-runs-the-router.md) | The kernel's FIRST MOVE runs the router and `index.md` becomes the fallback map, landed on a measurement that favoured it (amends a consequence of ADR-0017 in part) | accepted | 2026-10-01 | owner ruling D2 (kept outside the seed) | 7.37.0 |
| [0028](adr-0028-harvest-takes-knowledge-whole.md) | Harvest generalizes instead of rejecting, admits the version facts a library documents (security facts, calendar dates and a plant's own version stay out), and classes every fact by provenance | proposed | 2026-10-05 | owner decisions of 2026-10-04 and 2026-10-05 | 8.0.0 |
| [0029](adr-0029-source-index-is-derived-scratch.md) | The source index is derived scratch: self-ignored under `.cypress/source-index/`, rebuilt on any key change, never committed, never canonical | accepted (amended 2026-10-07, ratified: the install runs the build; a donor token recast 2026-10-14 under ADR-0031) | 2026-10-07 | grill-8.1.0-source-index.md; amendment: grill-8.1.2-tool-surfacing.md | 8.1.0 |
| [0030](adr-0030-a-seed-tool-is-surfaced-by-a-seed-skill.md) | A placed seed tool is surfaced by a seed skill node; a plant's `docs/graph/tools/` stays the plant's catalog | accepted | 2026-10-07 | grill-8.1.2-tool-surfacing.md | 8.1.2 |
| [0031](adr-0031-donor-tokens-recast-generically.md) | A donor-identifying token is recast as a generic reference that keeps every fact, in every record, an ADR body included (amends ADR-0011 limit (a) and its ADR-body bar) | accepted | 2026-10-14 | the owner's decision of 2026-10-14 | unreleased |
| [0032](adr-0032-one-home-per-close-out-fact.md) | Each close-out fact has one home: the delivery in the plant changelog, progress in grill §15/§14, and the session record keeps only what no other file holds (amends ADR-0013's resume state) | accepted | 2026-11-03 | the owner's decision of 2026-11-03 | unreleased |
| [0033](adr-0033-opencode-first-class-on-opencode-2.md) | opencode is a first-class host and the seed targets OpenCode 2 only; supersedes ADR-0009's opencode row | accepted | 2026-11-10 | grill-8.4.0-opencode-2 | all |
| [0034](adr-0034-a-test-is-owed-only-where-it-can-catch-something.md) | a test is owed only where it can catch something; the architect sets how each contract is checked; amends ADR-0023 in part | accepted | 2026-11-10 | grill-8.5.0-tester-surfaces | all |
| [0035](adr-0035-evidence-authorizes-a-change.md) | evidence authorizes a change and the default is no new test; test-first where a test is owed; amends ADR-0034 in part | accepted | 2026-11-30 | owner instruction of 2026-11-30 | all |
| [0036](adr-0036-interface-quality-is-required-completeness.md) | interface quality is required completeness; design latitude bounds scope, not visual quality | accepted | 2026-12-03 | owner instruction of 2026-12-03 | all |
| [0037](adr-0037-execution-economy-without-weaker-assurance.md) | execution economy without weaker assurance | accepted | 2026-12-04 | owner brief of 2026-12-04 | all |
| [0038](adr-0038-the-workspace-reads-the-cycle-through-a-data-only-export.md) | the workspace reads the cycle through a data-only export | accepted | 2026-12-07 | owner decision of 2026-12-07 | all |
| [0039](adr-0039-role-adaptation-is-a-plant-owned-method-node.md) | a role adaptation is a plant-owned method node bound by `adapts`, composed by one composer; Prime's child brief carries the effective prompt and its parent opts in; downgrade is coordinated; Codex and Copilot sit outside the boundary | accepted | 2026-12-13 | grill-8.5.1-follow-ups.md (increment 36) | 10.0.0 |
| [0040](adr-0040-codex-cli-first-class.md) | Codex CLI is first-class and joins `all`; supersedes the Codex assignments in ADR-0009, ADR-0033 and ADR-0039 | accepted | 2026-12-13 | owner instruction of 2026-12-13 | 11.0.0 |
| [0041](adr-0041-the-owner-decides-once-and-process-starts-low.md) | Process starts at the lowest tier that fits, the owner's word settles process and is asked for once, a change re-opens only what it changed, and the full suite runs once per batch | accepted | 2026-12-22 | owner instruction of 2026-12-22 | 13.0.0 |

ADRs **0001–0003** were decided inline in the plan-of-record
[`../plans/agent-routing-and-delegation.md`](../plans/agent-routing-and-delegation.md)
§3 and promoted to standalone ADRs on 2026-07-13; the plan's §3 remains their
faithful source. They describe agent-routing mechanics decided under the **pre-6.0
layout** — their agent counts and file paths reflect that era; the underlying
decisions still hold (the mechanical router, bounded delegation, and honest
enforcement layering are all current), and ADR-0002 carries a dated amendment
where the roster later grew. **ADR-0004** records the current governing
architecture (the 6.0.0 pure graph), sourced from
[`../plans/pure-graph-refactor.md`](../plans/pure-graph-refactor.md).
**ADR-0005** extends that architecture with the `expertise` kind and the lazy
`composes:` edge, and is the standing answer to "how does project-specific
expertise compose" — through the router's own edges, never through a deeper
agent tree.
**ADR-0007** records why the three cross-project meta-loop protocols answer to a
larger body ceiling than the rest of the graph, and why that is a second ceiling
rather than an exemption.
**ADR-0008** puts each component's justification in the component — the failure
its absence produces, as a required `prevents:` key — and retires the
name-occurrence count that had been standing in for evidence of use, which
measured how much other prose discusses a component rather than whether anything
needs it. Verified
gate results for each implementation are recorded once, in the owning plan's
changelog. ADRs are append-only: supersede or amend, never rewrite. One scoped
exception to append-only, for other records: [`CLAUDE.md` Conventions](../../CLAUDE.md).
