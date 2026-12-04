---
id: method.tiers
tier: 2
kind: method
origin: seed
title: tiers — task classification T0–T3, each tier's execution path, and a project's own authorization levels as a second axis
owns:
  - tiers.definitions
  - tiers.hard-edges
  - tiers.execution-paths
  - tiers.contained-lane
  - tiers.direct-execution
  - tiers.authorization-axes
requires:
peers:
  - method.delegation
load_when:
  - "which tier is this task, classify the task"
  - "is this T1 or T2, does this need the full funnel"
  - "how much process does this change need"
  - "can I just edit this directly, trivial edit"
  - "small fix but no spec covers it, does it really need the full funnel"
  - "two-line bug fix in code no spec covers"
  - "the project has its own authorization levels or permission lanes, how do they relate to tiers"
prevents: Every task handled at the same depth, so a typo fix is routed through the full pass and a migration is treated as a one-liner, or a project's own authorization level read as a tier and its stricter boundary lost.
est_tokens: 1960
---

# Task tiers — classification and execution paths

Process is proportional to risk; the tier is its unit. Classify every
task before acting, say the tier out loud (beside the project's own authorization level, where it keeps one:
`tiers.authorization-axes`), and reclassify upward the moment the work crosses a tier
boundary. Misclassifying down is a violation; escalating up mid-task is
normal and cheap.

## The tiers

| Tier | The task is…                                                     | Execution path                                                                                  |
|------|------------------------------------------------------------------|--------------------------------------------------------------------------------------------------|
| **T0** | a question: nothing changes                                    | Resolve minimal nodes, read, answer with citations. No spawn. Compact delivery (`protocol.deliver`). |
| **T1** | a trivial edit with **no behavior, contract, or spec surface**: typo, comment, doc wording, formatting | The session edits directly. One focused gate. Compact delivery with a one-line canonize self-record. |
| **T2** | a contained change (bounded, local, reversible) reached by either lane: the *covered lane*, already authorized by an active spec contract and plan line; or the *contained lane*, small enough that the evidence for the change plus a why-record are the proportional authorization (`tiers.contained-lane`) | Spawn the minimal worker set, or execute a bounded mechanical change directly (`tiers.direct-execution`). One implementer, briefed with the contract text (covered lane) or the defect and its reproduction or the state, target and check (contained lane), may own RED→GREEN when the increment covers one contract and the RED is mechanical; else split. The reviewer stays independent. Close-out at the depth the work decides (`canonize.depth`) + full delivery. No brainstorm, no specify pass, no grill refutation. |
| **T3** | anything that creates or changes behavior at a scale the contained lane cannot hold, or changes architecture, contracts, dependencies, or is ambiguous, **and anything no other row clearly covers** | Full funnel: brainstorm* → specify → grill → test-first → verify → close-out → deliver. All doing delegated to clean-context specialists. |

**The merged path** (`tiers.execution-paths`), where a test is owed: one
implementer sees it fail for the right reason, then writes the code, and
records both runs. It takes a low-band increment off trust paths
(`delegation.effort-scale`) and a contained-lane defect fix; a spec'd
increment's §10 `bug` row owes a tester.

## T2's contained lane — a small change no spec covers

Routing every small fix to T3 buys a specify and a grill pass for three
lines, so often that the funnel stops being believed. The contained lane is
the proportional answer: the authorization for a small change is **the evidence that
tells success from failure** plus **a recorded why**, not a spec
document: an existing check, a recorded run or review, or a test where
`test-first.proportionate-checks` owes one. For a defect the evidence is a
reproduction seen failing before the fix. For a change that is not a
defect (a presentation adjustment inside an established design, a
declarative value, a configuration refinement, a local component
improvement) it is the existing state read, the target the request
authorizes, and a check seen telling the two apart, run after. No failing run is
manufactured for a change that has no defect to fail on.

A change enters the contained lane only when all of these hold:

- **One surface.** A single module, package, or endpoint; not a
  contract, a public interface, a persisted format, or a schema.
- **No new dependency.** Adding one routes to `protocol.ingest-library`,
  which is T3.
- **Reversible.** Undoing it is a revert, not a migration. No one-way
  door, no data migration, no change to auth, authorization, secrets,
  concurrency, or a security boundary.
- **No spec owns the surface.** If an active spec covers it, this is the
  covered lane instead: amend the contract there and stay honest to
  §3.1.
- **The intent fits in a decision note, and its evidence can be
  established in proportion.** The outcome is clear, and the check that
  tells success from failure exists or is cheap to write. If explaining
  the change honestly requires a spec, or a material ambiguity remains,
  it *is* spec-bearing work: T3.

What the lane produces, and what it does not:

| Produced                                                             | Not produced                          |
|----------------------------------------------------------------------|---------------------------------------|
| The evidence that authorizes the change: for a defect a reproduction seen failing **before** the fix and passing after (the §3.4 obligation in full); for a non-defect the state read, the authorized target and the check run after | A spec document, its §0 sign-offs, or a `specify` pass |
| A **why-record** at close-out: what was wrong or what changed, why this fix, which evidence pins it — an ADR when a real choice was made among options, otherwise the plant `changelog.md` entry (`protocol.canonize`) | A grill refutation spawn, an architect pass, a devil's-advocate pass |
| A `grill.md` line added on entry — bookkeeping, so the plan-of-record stays a record of what happened | A full `grill` pass |
| The independent reviewer audit and the gates the change's blast radius earns (`protocol.verify`) | Any discount on verification — depth follows blast radius, never the lane |

## Direct execution (`tiers.direct-execution`)

The session does deterministic operations itself (reading state, running a
named verification, recording evidence, composing a brief), and on T2's
contained lane a one-file mechanical edit whose exact target the request
states, off every trust path, under no spec. It logs that edit with `brief.py
--direct`, and the independent reviewer still reads the diff
(`delegation.direct-execution`).

## The hard edges

Three edges keep the tiers honest:

- **T1 is defined by what it cannot touch.** If the edit could alter
  behavior, an interface, a persisted format, security posture, or
  anything a spec covers, it is not T1: reclassify. A config value
  change alters behavior; it is never T1.
- **The covered lane requires existing spec authorization.** It opens only
  when an active spec contract covers the change; otherwise the contained
  lane if it qualifies, else T3. A missing grill.md line is bookkeeping:
  add it on entry and stay T2.
- **The contained lane is unanimous.** Every condition above holds, or
  the work is T3. The moment it needs an interface change, a dependency,
  a migration, or a spec to explain itself, stop, say so, and reclassify
  upward.

## A project's own authorization levels are a second axis (`tiers.authorization-axes`)

Some projects already classify what an agent may do, with levels such as
read-only, propose, change and apply, each naming what is permitted on
which target. Those levels and the tiers are two independent axes: the
project's level says what is permitted, and the tier says how much
process the permitted work gets. Classify the task on both and apply
both. Where they disagree, the stricter boundary wins: a T1 edit on a
target the project opens only to reading is not made, and a change the
project permits at its lowest level is still T3 when it touches a
contract.

Never infer one axis from the other or translate between their
vocabularies: a project level is not a tier, and no table maps one onto
the other, because a mapping drops whichever boundary was stricter. When
the two cannot both be satisfied, or it is unclear which is stricter,
stop before any mutation and put the conflict to the owner (`deliver.numbered-decisions`).

The project keeps its own vocabulary on its own axis. A project that
calls its levels "lanes" means its own levels; here the covered and
contained lanes are T2's two entry paths and a write set is a third
meaning (`delegation.lanes`), so qualify the word: "the project's change
lane", "T2's contained lane".

## What every session produces

One of three things: a clarifying question (only when genuinely
ambiguous), a stated protocol invocation, or a verified, attributed
unit of work ending in a delivery.

For T2/T3, *doing* that needs expertise, design judgment or independent
assurance (investigating a subsystem, writing a spec, a test, code, or a
doc) is delegated to a clean-context specialist that obeys the graph
discipline; the session's own work is routing, planning, briefing,
communication, acceptance and its direct execution (`method.delegation`).

## Neighbours

- `method.delegation`: who executes each tier's path; cross when the
  tier is decided and workers must be chosen and briefed.
- `protocol.canonize`: where the contained lane's why-record lands;
  cross at close-out.
- `protocol.specify-joint-pass`: the design latitude, classified from the
  request the way a tier is (`specify.design-latitude`); cross before a
  spec is written.
