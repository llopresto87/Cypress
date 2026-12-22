---
status: accepted
status_date: 2026-12-22
owner: seed steward
---

# ADR-0041: The owner decides once, and process starts low

## Status

Accepted on 2026-12-22. It changes the tier rule of
[ADR-0006](adr-0006-t2-contained-lane.md): a doubt no longer moves a change up.

## Context

The owner reported on 2026-12-22 that plants plan slowly, ask for approvals
already given or never needed, send small changes through the full funnel, and
run the full test suite at every step. The seed read the session records of the
plants it could reach (Claude Code, Codex and OpenCode, seeds 8 to 12, 130
sessions with 4,334 worker runs) and classified every point where a session of
4 December or later stopped or asked.

- Of 1,052 such points, 529 were real stops. 203 needed the owner, 25 needed
  the owner and could not be understood, and 301 (57%) were avoidable: the
  answer existed, the repository or the session's own recommendation settled
  it, or the request was for a ratification, a sign-off or a status change.
- Where a session named a tier after a request, it named T3 117 times, T2 31
  times and T1 14 times. "Deploy and restart" and "add the alias" were T3. The
  text caused it: "when in doubt, classify up", T3 as the row for anything
  unclear, and "a config value change is never T1".
- One session refused a direct order to change one word of a spec for about
  four minutes because delegation was required, then made the change in six.
- Testers ran a broad suite in about 186 of 324 spawns and implementers in 167
  of 322. This count is a pattern match over truncated commands.
- Planning was mostly dispatched in parallel. The time went to later rounds:
  every ruling staled every approved design, ticks were re-collected after
  edits that did not touch them, and specs grew without a bound.
- Extra rounds also caught real defects in 138 of the 315 planning and review
  rounds read, so independent review stays.

The share of avoidable stops did not visibly start at one release. The one
plant with sessions on both sides of 13 December showed no rise.

## Decision

1. **Process starts at the lowest tier that fits.** T1 is a direct change:
   change, apply, check, done, in the session. T3 needs a named reason. Doubt
   is not one.
2. **The owner's word settles process.** An order about tier, path or who does
   the work is followed. Only the owner's own chat message counts, and no agent
   records a decision the owner did not write.
3. **The owner is asked only for what the owner alone can give**, once, while
   everything the answer does not touch goes on. ADR and spec statuses are the
   session's bookkeeping.
4. **An authorization covers the steps its act needs and lasts for the unit of
   work.** Production, repositories shared with others and destructive acts
   still need to be named.
5. **A change re-opens only what it changed.** The design digest leaves out
   blocks that name only other increments' contracts, a tick survives an edit
   outside its ground, the author of a contract aligns the lines that restate
   it, and a gap in the record is not a defect in the work.
6. **A worker runs the smallest check that answers its question.** One owner
   runs the full suite once, when the batch is done. The owner ruled this on
   2026-12-22.

## Consequences

- `graft` carries the change into a grown plant through a one-time migration of
  waiting ADRs, contradicting plant text and standing permissions.
- A wrong call on a small change now reaches the owner after it is made rather
  than before. It is a revert away, by the definition of T1.
- The always-loaded surface grows by a few bytes over its recorded ceiling. The
  owner accepted that on 2026-12-22.
- Nothing here is measured yet. The next harvest repeats the count of stops and
  tiers over sessions run on this release.

## Alternatives considered

- **Record approvals better and keep the approval steps.** Rejected: the seed
  already has homes for decisions, and most avoidable asks were for approvals
  nobody needed.
- **Fewer reviews.** Rejected: reviews caught production defects. Only
  bookkeeping rounds are removed.

## Reversibility

Cheap. The rules are text and two tool changes, and a design recorded under the
earlier digest stays valid.
