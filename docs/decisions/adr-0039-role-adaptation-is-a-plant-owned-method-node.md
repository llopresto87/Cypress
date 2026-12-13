---
status: accepted
status_date: 2026-12-13
owner: seed steward
---

# ADR-0039: a role adaptation is a plant-owned method node bound by `adapts`, composed by one composer

## Status

See frontmatter (single home). Proposed in round 10.0.0 with the mechanism it
describes; the owner accepted it on 2026-12-13. The plan of record is
[`../plans/grill-8.5.1-follow-ups.md`](../plans/grill-8.5.1-follow-ups.md),
increment 36 and its ledger.

## Date

2026-12-13

## Context

A plant sometimes needs one existing role to behave differently in that plant:
the implementer to follow the plant's commit discipline, the reviewer to read a
plant-specific risk first. Through 9.4.0 a plant had three ways to say so, and
each cost more than the delta was worth:

- edit the seed charter in the plant, which graft then has to reconcile on
  every upgrade as a diverged machinery file;
- author an expert agent, a new roster identity with its own routing triggers,
  which [ADR-0005](adr-0005-composable-expertise-as-graph-nodes.md) reserves
  for a role that differs in tools, model class, adversarial stance or context
  isolation;
- write an ordinary method or knowledge node and hope the router loads it on
  the role's tasks, which ties a standing behavioral rule to a keyword match.

ADR-0005 settled that expertise composes through the graph's own lazy edges.
A role adaptation is a different thing: it is behavior the role carries on
every spawn, so it belongs in the role's system prompt, composed the same way
on every host that composes one.

Two baseline facts shaped the decision. The Claude Code and opencode
projections already composed a charter with its `always_loads:` nodes through
`tools/agent_compose.py`. Prime Agent's `brief.py --charter` carried the raw
charter body only, so a Prime child received less than the same role on the
other two first-class hosts.

## Decision

1. **Representation.** A role adaptation is one `kind: method`,
   `origin: project` node under the plant's `docs/graph/method/`, carrying
   `format: cypress.role-adaptation/1` and `adapts: <agent id>`, an exact
   existing agent id. Only `adapts`, spelled exactly, binds the node to a
   role; every other key is ordinary metadata. A node is a candidate when it
   carries `adapts` or a `format` of the `cypress.role-adaptation/` family,
   and every candidate is either valid or a named error: it is never read as
   an ordinary method and never read as absent. A role has at most one
   adaptation. The node carries no agent or capability field, an empty
   `requires`, no `composes`, and a non-empty body; no other node's
   `requires`, `composes` or `always_loads` names it, so composition is its
   one activation path. It is listed in `index.md` like any node.
2. **One composer.** `tools/agent_compose.py`, placed into every plant as
   `docs/graph/agent_compose.py`, composes a role's effective prompt: the
   charter body, each `always_loads` entry in order, then the adaptation under
   `## Plant adaptation of <agent id> (<node id>)`. It is also the one
   validator. The Claude Code and opencode projections, `brief.py --charter`
   and the status hook all call it, and `--inspect` shows a role's sources
   and text without writing anything.
3. **Routing never sees it.** `graph-lint.py` filters every candidate, valid
   or not, out of routing before any tier runs, and reports each finding as a
   lint error. The candidate predicate is one byte-identical block in the
   composer and the router.
4. **Prime baseline correction.** `brief.py --charter` now carries the
   effective prompt (charter body, `always_loads` nodes, adaptation) in place
   of the raw charter body. This is a declared change in what a Prime child
   receives, and it brings Prime to the composition the other first-class
   hosts already deliver.
5. **Opt-in parent delivery on Prime.** `status-hook.py` takes
   `--role-context=orchestrator`, which only `status-extension.ts` passes. A
   session that reported `--depth=0` receives the orchestrator's effective
   prompt at the head of its context, at every reset event the status text
   already follows. A session with no reported depth receives a line saying
   the role context was not delivered; a child receives nothing; a failed
   composition is named with its repair while the status lines still follow.
   A run without the option prints what it printed before.
6. **Downgrade is coordinated, not transparent.** An older graph engine reads
   `adapts` as an unknown key and routes the body as an ordinary method. A
   plant moving back to an earlier seed restores the machinery, the graph
   sources and the projections together (a graft back to the earlier tag), or
   retires or re-homes each adaptation before the older tooling runs, then
   recomposes the hosts (`graft.reversibility` (e)).
7. **Support boundary.** The adaptation is delivered on Claude Code, opencode
   and Prime Agent. Codex and GitHub Copilot are frozen hosts
   ([ADR-0009](adr-0009-host-support-tiers.md)): they keep their established
   behavior and sit outside the adaptation's support boundary.

## Consequences

- A plant states a role's behavioral delta in one node it owns, and a seed
  upgrade replaces the charter without touching it. Retiring it is deleting
  the node, its index row and any reference, recording the decision in the
  plant's own history, and recomposing the hosts. Re-homing it moves the text
  to its proper owner and removes both `format` and `adapts`.
- A graft keeps every adaptation as the plant wrote it. `graft-audit.py
  --harness` names each one the running seed cannot compose as an
  `ADAPTATION <node>: <class>` finding (an orphaned target, an `adapts`
  naming an `origin: seed` agent the seed no longer ships included; a
  collision; a broken reference; an unsupported format; a malformed node),
  and `graft-run.py`'s routes gate blocks on it. Graft never retargets,
  merges or deletes an adaptation: the owner repairs it and recomposes.
- Three facts stay distinct, each with its own check: canonical validity
  (`agent_compose.py --inspect`, `graph-lint.py`), projection freshness
  (`install.sh <host> --check`), and session activation (a running session
  keeps the prompt it loaded; a new session, or a Prime reset event, picks up
  the change).
- Adding an adaptation to a plant that has none and then retiring it returns
  every Claude Code and opencode output to the same bytes. Round 10.0.0 also
  adds the `delegation.gap-remedy` text to `method.delegation`, which the
  orchestrator always loads, so a composed prompt that includes that node
  differs from 9.4.0's by that text (about 114 bytes of body), with or without
  an adaptation. The Prime child brief changes for every role that names
  `always_loads`, by decision 4.
- `install.sh` validates every adaptation before it places anything: an
  install over a plant with an invalid adaptation exits 1 and writes nothing,
  and an adaptation whose target agent the plant does not have yet is refused
  until that agent exists.
- No live Claude Code, OpenCode or Prime Agent session has run this
  mechanism. The Prime parent's depth rule rests on the recorded live probe
  (`rlmDepth` 0 in a parent session, Prime Agent 0.9.8, 2026-10-01). Whether an
  adaptation changes what an agent does is unmeasured.
- Validity is mechanical; suitability is judgment. The tools prove the node is
  well formed, bound to one existing role and unreachable by routing. Whether
  its text belongs on that role, rather than in a knowledge node, a skill or a
  new specialist, is decided by whoever authors or reviews it, under
  `delegation.gap-remedy`.
- The checks that fail if this decision is reversed silently are SPEC-0001's
  ROLE_ADAPTATION_IS_COMPOSED_ONCE and ROLE_ADAPTATION_BINDING_IS_VALIDATED,
  SPEC-0002's ROLE_ADAPTATION_IS_NEVER_ROUTED, and SPEC-0003's
  PRIME_CHILD_BRIEF_CARRIES_THE_EFFECTIVE_CHARTER.

## Alternatives considered

- **A second registry of adaptations** (a table in `models.md` or the stamp):
  rejected because it is a second home for a binding the node can state
  itself, and the two drift.
- **A new node kind** (`kind: adaptation`): rejected because every engine,
  lint and audit that enumerates kinds would change, and an older engine would
  refuse the whole graph instead of one node.
- **Routing the adaptation lazily, as ADR-0005 routes expertise:** rejected
  because a standing behavioral rule that arrives only on a keyword match is
  absent on exactly the tasks whose wording missed it.
- **Prime parent delivery by default:** rejected in favor of the opt-in,
  because the same status-hook core serves Claude Code and GitHub Copilot,
  whose output stays byte-unchanged.
- **Editing the seed charter in the plant:** rejected because every upgrade
  then reconciles a diverged file the plant did not mean to fork.

## Reversibility

`reversible now → expensive after plants author adaptations`. Removing the
mechanism once plants depend on it means re-homing every adaptation in every
plant, which a graft can name but only each plant's owner can decide.

## References

- Spec: SPEC-0001-install-placement, SPEC-0002-routing-contract,
  SPEC-0003-per-prompt-injection, SPEC-0012-graft-tools,
  SPEC-0013-growth-audit
- Grill: `docs/plans/grill-8.5.1-follow-ups.md`, increment 36
- Related decisions: [ADR-0003](adr-0003-enforcement-layering-honesty.md)
  (the enforcement classes), [ADR-0005](adr-0005-composable-expertise-as-graph-nodes.md)
  (expertise composes lazily; this ADR leaves it unchanged),
  [ADR-0009](adr-0009-host-support-tiers.md) (the frozen hosts),
  [ADR-0024](adr-0024-one-hook-core-per-session-residency.md) (the one hook core)
- Node contract: `templates/knowledge-graph/_schema.md`, the role adaptation rule
