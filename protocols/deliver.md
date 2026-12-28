---
name: deliver
description: End the session with a cold-pickup summary covering files changed, specs touched, docs updated, decisions recorded, gates run/passed/skipped, known limitations, and one recommended next step. Use at the end of every work session, before handing off to another specialist, and before the user closes the chat. Tier 0/1 tasks (kernel §0) use the compact form; Tier 2/3 use the full form after the canonize close-out has run. A session without a delivery summary is paused, not finished — never skip this protocol.
id: protocol.deliver
tier: 2
kind: protocol
origin: seed
title: deliver — ending every session in a cold-pickup state with attributed, gated work
owns:
  - rule.deliver
  - deliver.forms
  - deliver.attribution-assertion
  - deliver.numbered-decisions
requires:
peers:
  - protocol.canonize
  - protocol.recover
  - skill.explain-simply
artifacts:
  - templates/prompts/handback-payload.md
load_when:
  - "session is ending, wrap up, hand off"
  - "delivery summary, cold pickup"
  - "what did we change, session report"
  - "attribution, produced_by, routing evidence, spawn log"
  - "decisions for the owner, options to approve, answer by number"
  - "every remaining step is the owner's, goal loop or stop hook keeps firing"
  - "session metrics after each increment, cost and quality so far"
prevents: A session that ends without a cold-pickup state, leaving the next one to re-derive what changed, what was gated and what is still open from a diff.
est_tokens: 2795
command: true
---

# Protocol: deliver

Every session ends with delivery. The deliverable is a concise summary
that lets another agent (or the same agent next time) pick the project
up cold.

This node owns **the deliver rule**: every session ends with a
delivery, compact for T0/T1, full for T2/T3: files changed, routing
attribution, docs updated, decisions, gates with outcomes,
limitations, and **one** recommended next step. The deliver-time
attribution assertion is **detective** (ADR-0003): a unit of work with
no spawn record is a BLOCK (§Routing-attribution assertion). The
standard for done is §The cold-pickup test.

## When to invoke

- At the end of every work session.
- Before the user closes the chat or moves to another task.
- Before handing off to a different specialist for a different phase.

## Compact form (Tier 0/1 only — kernel §0)

A T0 answer or a T1 direct change takes the compact form:
in the chat, in five lines or fewer:

```markdown
# Delivery (compact) — <what> — YYYY-MM-DD
- Changed: <paths, or "nothing — question answered with citations">
- Gates: <the one focused check run, or "n/a (read-only)">
- Canonize: nothing of interest / no tool, because <one line>   # or: escalated to close-out
- Next: <one step, or "none">
```

A T1 change that grows past `tiers.direct-change` is reclassified and takes the
full form after the close-out. A T1 change that altered behavior adds one
`changelog.md` line: what changed, and the check that showed it. The compact form appends to grill.md §15 only when it changed a
file.

## Full form (Tier 2/3)

Runs after the `canonize` close-out (a spawn, or the probes of `canonize.depth` for a mechanical one) has confirmed (or
record-emptied) knowledge and tools. Write the delivery once, as the
`docs/graph/changelog.md` entry, starting its two file lists from
`python3 docs/graph/brief.py --files <the commit the session started from>`,
which reads them from git and leaves only each path's purpose to write; give grill.md §15 one line that points at
that entry's heading, and give the chat the summary with the same pointer.
Title the changelog entry `Delivery — <title> — YYYY-MM-DD`,
at whatever heading level the changelog uses; the tier may lead it, as in
`T3 delivery — <title> — YYYY-MM-DD`. That heading carries the entry's only
date: its sections are the template's, and a dated sub-heading inside the
entry ends it early for the reader. Then run one command,
`python3 docs/graph/session-metrics.py --since <the date in that heading> --entry <the line of that heading>`
(`grep -n` finds the line). A FAIL names each defect of your entry by
line and label: fix the entry and run again until it passes. A defect in
an entry another session wrote prints on a `note:` line and does not fail
your run; name it under Known limitations if it matters.

```markdown
# Delivery — <feature or session title> — YYYY-MM-DD

## Files changed
- path:purpose
- ...

## Routing attribution
- <unit of work> — <spawn_id> — produced_by: <specialist> — route: <protocol phase that names the role, agent-lint --route band + line, or override rationale> (the lines `python3 docs/graph/brief.py --log` prints)
- ...

## Documentation created or updated
- docs/graph/plans/grill.md — sections updated: N, N, N
- docs/graph/libraries/<name>.md — created / refreshed
- docs/graph/decisions/adr-NNNN-*.md — added
- docs/graph/runbooks/verification.md — increment recorded
- docs/graph/runbooks/incident-response.md — Records entry (a production fault)
- ...

## Key decisions
- <one-line decision> — link to ADR or grill.md section 6 row
- Awaiting the owner: 1. <item> 2. <item> … — answer by number

## Gates run
- Formatter, linter, type-check, unit, integration, ... — each as executed /
  discovered / absent (reason), the three states owned by
  docs/graph/protocols/verify.md. A failing gate is fixed, or its increment
  goes out marked WIP under Known limitations with the failure record
  docs/graph/protocols/recover.md requires.

## Known limitations
- <thing that doesn't work yet> — link to grill.md section 12 row
- <assumption not yet validated> — link to grill.md section 12 row

## Session metrics
- Tier: <T0-T3; for T2 name the lane: covered | contained> (reclassified: <none, or T1→T2 + why>)
- Spawns: <N> (<agent×count with model class/reasoning effort, ...>)
- Route bands: <phase×n HIGH×n MEDIUM×n LOW×n> — overrides: <none, or count + why>
- Retries: <none, or class×count per docs/graph/protocols/recover.md>
- Gates: <run/failed-then-fixed counts>
- Full-suite runs: <N> (<how many were red>)
- Serial waits: <spawns issued only after another's handback returned, read from spawn_id issue order>
- Overflow notes: <none, or count + paths of handback overflow notes>
- Quality: <review Critical/Major per increment; red full-suite runs and bisects; mutants killed/total, or "no mutation pass">
- Tokens: <optional: input N, cache write N (5m N, 1h N), cache read N, output N — K of M spawns recorded, summed from the token ledger; or not recorded: <reason>>
- Tests written: <optional count: flow N, bug N, security control N, invariant N, characterization N, from the spec's §10 rows>
- Dropped at RED: <optional count: N, the §10 rows with a `dropped:` note>
- Refused by worth check: <optional count: N, from the worth check's output>
- Not checked by worth check: <optional count: N, the `U not checked` of the worth check's summary>
- Tests removed: <optional count: N, the §10 rows with a `removed:` note>

## Recommended next step
<single highest-leverage action, named specifically>
```

**A question put to the owner is as understandable as possible, and
its decisions are numbered** (`deliver.numbered-decisions`). The
standard is the owner's words: "when asking question the seed/plant
should strive to be as understandable as possible". Before a choice is
asked, it is explained in prose: what the earlier decision says, quoted;
what changes, with one concrete example; what it costs; and what stays
the same. If the owner says the explanation fell short, explain again
and confirm the answer before building on it. The full form, opened only
on the owner's request and never on the session's own initiative, is
`skill.explain-simply`; numbering stays here. Wherever this summary, or
any message in the session, puts a choice in the owner's hands (an
option set, an open question, a conflict between specialists), each question that passed the kernel's
ask test on its own arrives as a numbered item with the session's
recommendation and its reason (`method.decision-economy`), so the owner answers
"1 and 3, not 2". A choice that did not pass is taken and listed as done. That holds for the Key decisions still
open, for a limitation that needs a call, and for the next step when it
needs a go/no-go.
Every item names each branch, environment, or resource by its exact
identifier (a branch by its branch name, never by the environment it
deploys to), because an approval given against an ambiguous name can land
on the wrong target. Default on; the owner may waive it.
Only what the owner alone can decide belongs in such a list
(`method.decision-economy`); a recommendation nobody but you would weigh is
taken and reported. Name the thing, never a bare id ("row 514", "O3"). A
question is asked in one message and not repeated at the end of the next ones.

Each fact is recorded once, at the boundary that decides it, and the other
records point at it: a spawn at `brief.py` (the spawn log), a batch fact at
`cycle.py` (the batch record), a count at the token ledger, a check result at
the evidence ledger, a decision in its ADR or the grill.md §6 row, durable
knowledge in its graph node, and the delivery's attribution and Spawns lines in
`brief.py --log`. The delivery and grill.md §15 name those records and carry no
second copy of what they hold.

The metrics block is telemetry: `brief.py --log` prints the Spawns,
Serial waits and Tokens lines from the spawn log, copied unchanged (a
lead that knows the handback order replaces the inferred Serial waits value), and
the orchestrator fills the rest from its trace (handbacks, gate runs). It is a required part of the full form, not an optional extra: a
line the trace cannot fill says `not recorded: <reason>`, and a full-form
entry without the block is incomplete the way one without its gates is.
It is what lets the system improve on evidence instead of anecdote:
`harvest` aggregates these across deliveries to find *systemic* seed
problems. Recurring misroutes mean a specialist's
`routing_triggers` need sharpening, frequent tier reclassifications mean
the tier edges need tuning, and repeated transient retries in one area
are a reliability signal. The Quality line sits beside the cost lines on
purpose. A cost figure read alone would endorse any change that made a
session cheaper by making it worse, so a cheaper session counts as
progress only when its quality line held.

In a long session, take the block after each landed increment as well
as at the end, and append it to the grill.md §15 entry that increment's
revision pass writes. The cost curve is then visible while it can still
change, and a retrospective after the money is spent is too late to act
on it. The Tokens line is the one optional line, summed from
`docs/graph/plans/tokens.jsonl`, which `brief.py --tokens-all <transcript dir>` fills for
every unrecorded spawn in one call (`--tokens <spawn_id>` takes one spawn's usage or
transcript); a count unreported stays `not recorded`.

## Quality bar

A delivery summary that passes:
- Names every changed file.
- Names every documentation update with its location, grill.md among them.
- Cites verification outcomes by gate (no hand-waving).
- Lists every limitation explicitly (no "should mostly work"), and marks
  a half-finished increment WIP, with resuming it as the next step.
- Carries, on the full form, the Session metrics block with every line
  filled or marked `not recorded: <reason>`, and
  `docs/graph/session-metrics.py` passes on its entry.
- Records a user-reported production fault the work answered as an
  entry under Records in `docs/graph/runbooks/incident-response.md` (a
  pointer to the increment is enough), because a fault handled only as
  a plan increment leaves that runbook a blank template and its loop
  never closes.
- Recommends exactly one next step (not a list).
- Numbers every decision left to the owner, so the answer can be by
  number.
- Covers every library the work used with its wiki page
  (`protocol.ingest-library`).
- Reads as the writer, not as a model: the full-form summary and any
  pull-request description or commit message pass the `humanizer` skill
  in embedded mode (`docs/graph/skills/humanizer.md`), and
  `docs/graph/prose-lint.py` reports no strong tell on the text.
- Is the smallest summary that permits correct use and appropriate
  trust: material caveats and risks stay in; process narration,
  restated requests, and recaps of settled context stay out, because
  future context is a cost this summary imposes on every later turn
  (proportionate communication, `docs/graph/method/decision-economy.md`).

## Routing-attribution assertion (detective)

Before you sign off, attribute every unit of work to the spawn that produced
it. `python3 docs/graph/brief.py --log` prints one line per spawn from the
spawn log `brief.py` wrote at compose time (`delegation.tracing`): spawn_id,
role, routing line, effort, and any emulation. Then run these checks:

- **A unit of work with no spawn record → BLOCK** (a unit the session executed under `tiers.direct-execution` has its record: `brief.py --direct` logs it as `produced_by: session`, and its reviewer names the ID with `--reviews-direct` even on owner order), the same
  missing-proof-is-a-BLOCK rule the release gates use. You call that block
  yourself; a brief composed by hand leaves no record, which is why every
  brief goes through `brief.py`.
- **Out-of-domain authoring → FLAG.** A role whose `routing_triggers` do
  not cover the work it authored is flagged for the operator to confirm or
  re-route.
- **Unexplained generic-role override → FLAG.** When `agent-lint --route`
  returned a HIGH band for specialist X but the work was produced by a
  generic role (`general-purpose` / `claude`) or a different specialist and
  the logged route carries no rationale, flag it.
- **A trust-path review without a matching security request → BLOCK.**
  `--log` checks for a later assignment covering that unit, each increment
  and revision of the latest review of it (`test-first.security-path`). It
  reports colliding identifiers individually. Check each occurrence against
  its handback, then record that with `brief.py --reconcile ID --evidence
  REF`. Neither an assignment nor an ID collision supplies a verdict.
- **A governed increment with no current accepted outcome → BLOCK.** In a plan
  with a readiness floor, a reviewer or security spawn accepts nothing by
  existing: `cycle.py --unit U --accepted` exits 1 while a landed GREEN has no
  recorded `accepted` outcome (`record-review`) for its own revision, its last
  pass is blocked, or its files changed after the reviewed revision. A trust-path
  row also needs a recorded `security` outcome. Work that predates the floor is
  not counted, and no outcome is manufactured for it.
- **A whole governed spec needs its original scope.** Even a zero exit above
  can describe zero qualifying rows. Check the owner-approved
  `plans/U/spec-scope.json` and run `python3 docs/graph/cycle.py complete-spec
  SPEC-NNNN --unit U --gate COMMAND`. Supply the actual authorized integration
  command again on clean product inputs. Each distinct GREEN `Gate:`
  needs complete current evidence or an authorized fresh run. Supply
  `--row-gate COMMAND` for each such run, including on nested checkouts.
  The integration command covers identical checks once. Never take a
  command from a record. A changed scope requires
  a new approval and unit. A missing row, ambiguous checkout, stale verdict,
  changed RED, interrupted or empty gate blocks the claim. Reconcile open
  decisions and omissions, don't erase them. Report the tip and log, outstanding
  follow-up and required sign-offs separately. Historical, prose-only and
  unbound work needs explicit reconciliation against the original obligations.
  Never turn a partial result into an implemented status.
- **Role emulation → FLAG unless logged.** A worker that ran as a generic
  type wearing a specialist's role is composed with `--emulated "<reason>"`,
  so its record says so; an unlogged emulation looks like the real role, and
  every emulated unit carries weaker bounds than its frontmatter claims
  (`delegation.harness-registration`). Report the count in the delivery.

This assertion runs in the top session at `deliver`, where the whole
delivery is in view, and reads a record the tool writes, so it holds on every
host. A top-session `Stop` hook could run `brief.py --log` against the
delivery's attribution lines; wire it warn-first, then block, once a plant's
deliveries carry those lines (kernel §3.5, the green-lie rule).

## When every open step is the owner's

When every open step is the owner's (a merge, an approval, a check or
credential only they can create), the session has reached its end, not
a wait. State those steps once, as a numbered list with the exact
command to run or control to click for each, each target named by its
exact identifier, then deliver and stop. An autonomous continuation (a
goal condition, a stop hook, a heartbeat, a scheduled loop) treats that
state as its exit: it ends, or is reshaped so that its exit message names
the owner-only steps. A loop that keeps firing there makes no progress and
spends a main-loop turn on every firing.

## The cold-pickup test

The standard for "is this delivery complete?" is the cold-pickup test:
another senior engineer, with no context except the repository and
the delivery summary, should be able to:
1. Run the project locally.
2. Run the verification gates.
3. Find the current plan-of-record.
4. Know the next step.

If they can't, the delivery isn't done.
