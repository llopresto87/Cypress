<!--
Template: prompts/growth-evidence-ledger.md
The canonical schema of the growth evidence ledger — the one structured
artifact that passes between a growth-scout (producer) and a growth
author (consumer). A scout fills one ledger per boundary; the authors
read it and build every growth deliverable from its cited claims,
instead of re-investigating source from scratch.

Where it lives: it is a seed organ. The ledger is growth-time
feedstock, transient to a grow/adopt run, so it is written to the
plant's gitignored seed-adjacent scratch, while docs/graph/ holds
permanent plant knowledge:

    .cypress/growth/<boundary-slug>.ledger.md

Growth ensures `.cypress/growth/` is gitignored in the plant (the
plant-owned `.cypress/seed.json` stamp stays tracked; this transient
does not). After delivery the plant keeps docs/graph and may discard
`.cypress/growth/` — the harvest/graft/grow machinery is a seed organ
the living plant does not carry.

Discipline: protocols/grow.md, agents/growth-scout.md (producer),
agents/growth-orchestrator.md + templates/prompts/growth-author-brief.md
(consumers).
-->

# Growth evidence ledger — {{boundary-slug}}

One boundary, one ledger. Every claim is a fact **from executable
source**, anchored to `path:line` and a **symbol** (function, class,
route, table, config key, entry point). Prose/READMEs are clues until
corroborated; where source and prose disagree, record the disagreement
and believe the source. A fact you cannot establish from source is
written `not recorded` with the evidence a follow-up would need. Terse
claims, not prose.

Each section names the **downstream deliverable** it feeds, so the scout
knows *why* it collects each fact and the author knows *where* each fact
goes. A section with no evidence says `none found`: a real absence is a
fact, and it stands on its own.

## 0 — Boundary & provenance  → root/subsystem node, changelog

- **Boundary**: {{subsystem / repo / path}} and its edges (what it is,
  what it is not).
- **Provenance** (read from Git; its state stays as found): repo path, current
  branch, HEAD short-sha, worktree clean/dirty, stack/manifests.
- **Scout & date**: `produced_by: growth-scout`, run date.

## 1 — Structure & entry points  → architecture/ nodes + components

- Bootstrap, entry points, packages/services, layering, and the
  responsibilities each owns. `path:line` + symbol per claim.

## 2 — Capabilities, actors & flows  → product/ nodes

- Each capability the boundary provides, the actor it serves, and the
  code that implements it (`path:line` + symbol). Observed behavior,
  not aspiration.

## 3 — Contracts (api / messages / jobs)  → api/ nodes

- Inbound routes/messages/jobs and outbound integrations: method, path
  or topic, handler symbol, and the source location. Protocol per edge.

## 4 — Data & entities  → data/ nodes + data-contracts

- Entities/tables/documents owned, constraints, enums, migrations,
  persistence, lineage, and any privacy-sensitive fields. Symbol + path;
  put version-pinned facts here with their lockfile/manifest source.

## 5 — Dependencies  → libraries/ index + rich pages

- Every direct dependency with evidence of *actual use* (import site
  `path:line`), lock/manifest pin location, and whether it is
  architecturally significant / cross-cutting / security- or
  operations-critical (those earn a rich library page; the rest, an
  index line). Read pins from the tree.

## 6 — Prompts & evaluations  → prompts/ + evaluations/ nodes

- AI contracts, call sites, datasets, rubrics, gates, and failure modes,
  each tied to source. `none found` if the boundary has no AI surface.

## 7 — Spec-worthy behaviors  → specs/ feedstock (§3.1 gate)

- Behaviors that carry enough risk/contract weight to deserve an
  executable spec: the behavior in one line, the code that realizes it
  (`path:line` + symbol), and the observable it would assert. This is a
  *candidate list* for the author to formalize — not an authored spec.

## 8 — ADR-worthy decisions  → decisions/ feedstock

- Decisions **visible in the source** (a chosen library over an
  obvious alternative, a boundary drawn deliberately, a config default
  with consequences): decision, evidence path, alternatives/consequences
  the code reveals. Record ONLY rationale the source shows; mark the
  rest `not recorded`. A candidate list, not an authored ADR.

## 9 — Expertise, role and specialist signals  → expertise.* nodes, role adaptations + project-specific expert agents

- **Expertise (the usual outcome).** For each core or significant stack
  element in §5/§0: the libraries and platform pieces it is used *with*
  (call sites, `path:line`); the task shapes each is in play for, in the
  ≥3-character words a developer would type (these become `load_when`);
  what goes wrong without it (the applicability fact); and, from the
  manifests, whether more than one major is in play. This is what an
  `expertise.*` node is authored from; the node routes to the pin and the
  standard and restates neither.
- **Agents (the rare outcome).** Evidence that some sub-work needs its own
  context: different tools, a different model class, an adversarial stance,
  or context isolation. Each signal cites the source, names the recurring
  task shape, the collections or expertise nodes it would read, and the
  `needs` it satisfies. The author decides; the scout only supplies
  grounded evidence.
- **Existing roles (behavioral signals).** Evidence that an existing role
  should work differently in this boundary: a review rule the history
  enforces, an obligation an incident record or the owner's dated words
  impose, a hook or charter in the agent-operations system that changes a
  role's steps. Per signal: the role it concerns, the source (`path:line`
  or the dated record), the task shape, and one class:
  - *missing knowledge* → an expertise or topic node;
  - *routing failure* → a sharper `load_when` on the owner that exists;
  - *shared project rule* → the topic's node, or `crosscut.operator` for a
    rule about working with the owner;
  - *reusable procedure* → a project skill;
  - *role-specific behavioral requirement* → that role's adaptation
    (`docs/graph/_schema.md`, "Role adaptations"), with the scenario where
    the adapted role acts differently;
  - *separate execution context* → the agents half above.
  A technology's presence alone is knowledge, never an adaptation. Record
  every role you assessed, including "assessed, no change: <evidence>" and
  "deferred: <the evidence it needs>"; both are results.
- `none found` is a real answer for each part and a common one for the
  last two; say it explicitly, because an unrecorded decision reads
  exactly like a section nobody opened.

## 10 — Operational evidence  → runbooks/ + verification (discovered)

- Exact commands, test invocations, CI gates, build/deploy/rollback
  descriptors, and observability hooks, each with its source location.
  Everything here is **discovered, not executed** — the author labels it
  so, and a command's result stays unknown until a verifier runs it.

## 11 — Sharp edges  → wherever the owning fact lives

- Surprising coupling, undocumented invariant, config that silently
  changes behavior — the facts the next agent most needs and the code
  least advertises. `path:line` + what makes it sharp.

## 12 — Interface & design surface  → design/ nodes + design specs

- Screens, views, and the flows between them; the component system and where
  its components are defined; design tokens (color, type, spacing scales) and
  their source of truth; interaction states the code actually implements
  (loading, empty, error, success, disabled); and the accessibility
  affordances present — roles, labels, focus handling, contrast decisions.
  `path:line` + symbol per claim, as everywhere else.
- Name the UI framework and its version here too, so the external pass can
  retrieve the design guidance and platform conventions that framework's
  ecosystem is held to. `none found` when the boundary genuinely has no user
  interface — a daemon or a library is a real absence, not an omission.

## 13 — Regulatory exposure  → legal/ nodes (only when the source shows it)

- Evidence that externally-authored rules reach this boundary: personal or
  otherwise regulated data in the entities of §4, the jurisdictions and
  sectors the deployment descriptors and configuration imply, retention or
  consent machinery, audit logging, and any compliance artifact already in
  the tree (a policy document, a data-processing record, a certification
  scope).
- Report what the source shows, never a legal conclusion — qualifying a rule
  against these facts is `agent.legal`'s work against a verified corpus, and
  this section is the technical evidence it qualifies. `none found` is a real
  answer, and it is what makes `legal/` legitimately ABSENT rather than
  merely unexamined.

## 14 — Normative standards  → best-practices/ feedstock

- The external standards, protocols, and community conventions the evidence
  shows this boundary is held to: the language and framework's own published
  guidance, the protocol specifications its contracts implement, the security
  or accessibility baselines its domain carries, the conventions its linters
  and formatters encode.
- For each, name where the project observably stands: the config, the code,
  or the gate that shows it conforming or departing. The external pass
  retrieves the *content* of the standard; your job is to name which standards apply and where this project's stance is
  visible, so `best-practices/` can be written as "the standard says X, and
  this project does Y" rather than as a description of local habit.

## 15 — Uncertainties & cross-boundary notes

- **Uncertainties**: what could not be established from source, each
  with the evidence a follow-up scout would need, marked `not recorded`.
- **Cross-boundary notes**: facts that belong to a neighbouring
  boundary — for the orchestrator to route, not for this scout to chase.

## Handback

The scout ends its turn with the payload from
`docs/graph/templates/prompts/handback-payload.md`, with `in_domain_work_done`
citing the ledger path it wrote.
