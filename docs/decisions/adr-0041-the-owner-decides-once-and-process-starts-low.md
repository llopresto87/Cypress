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

Seeds 8.0 to 8.6 were read afterwards. In the one plant that can be followed
from 8.0 on, the share of owner turns that answered a question rose from about
27% to 50% by 8.6, then settled near a third. 163 of 330 real stops on those
seeds were avoidable. The rules that produce them entered between 7.30 and 8.0,
and the design, sheet and review records between 8.8 and 9.2.

The owner also asked why a project built entirely with CYPRESS held 2.3 lines of
test Java per line of code. The ratio stood near 2.5 from its first week. Most
test lines came from testers who wrote before the code existed, one of them
5,705 lines for one fix. The rule that a test is cheaper than its subject was
already there, but that worker could not see the subject, two of 534 large
briefs set a limit, and no tool measured it. Two reviewers of 100 random points
would keep about 68% of that test code.

## Decision

1. **Process starts at the lowest tier that fits.** T1 is a direct change:
   change, apply, check, done, in the session. T3 needs a named reason. Doubt
   is not one.
2. **The owner's word settles process.** An order about tier, path or who does
   the work is followed. Only the owner's own chat message counts, and no agent
   records a decision the owner did not write.
3. **Ask, tell or just do.** A first version let agents ask only for what the owner
   alone can give; the owner found on 2026-12-22 that it corrected too hard. The
   test is now whether the owner would be unhappy to find out afterwards, and
   large work starts with one checkpoint on scope. On Claude Code a hook sends a
   question back once before the session waits on it, because wording alone left
   questions already answered or findable. What is asked is asked once, while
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

7. **Events create tests; requirements do not.** In the project with the worst
   ratio, testers took 33% of all agent tokens and implementers 23%. Each step
   turned its own output into tests: every contract owed one, a tester was
   spawned to design them before any code, review rounds grew one spec from 49
   to 303 contracts, and findings and surviving mutants each became more. A test
   is now created only when a user flow is finished, a shipped defect is fixed,
   or someone must be refused access, money or data. The rest is proved by
   running the feature. The test-design step, the tester for findings and the
   test from a mutant are gone, and whoever builds a flow writes its test. The
   owner ruled on 2026-12-22 against refused commits, line limits and counts:
   a cap leaves the cause in place. A finding or a
   surviving mutant is not a new test. This supersedes two owner defaults: one
   RED wave for a whole spec (2026-10-14) and the two-label band (2026-11-10).

## Consequences

- `graft` carries the change into a grown plant through a one-time migration of
  waiting ADRs, contradicting plant text and standing permissions.
- A wrong call on a small change now reaches the owner after it is made rather
  than before. It is a revert away, by the definition of T1.
- The always-loaded surface grows by a few bytes over its recorded ceiling. The
  owner accepted that on 2026-12-22.
- Three small requests on a sample project were lighter than on 12.1.0. An
  earlier wording listed money as a T3 reason and made one of them heavier, so a
  topic is not a reason. Nothing larger is measured yet. The next harvest repeats the count of stops and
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

## Amendment after the v11–v13 review (2026-12-22)

The owner retained proportional checks and rejected combined authorship as
the default. For current work, apply the following changes to the original
decision above.

- Check mandatory T3 reasons first. Owner direction about execution preserves
  independent review. Carry scoped grants forward with expiry and revocation.
  Ask when an unresolved choice has material consequences. The question hook
  is optional.
- Use independent tester RED and implementer GREEN when a new test is owed.
  Allow an explicit mechanical exception for one low-risk contract. Account
  for internal invariants and characterization. Use test size as a prompt to
  review coverage and upkeep. Keep the integrated suite run once per batch.
- Respect historical decision evidence when upgrading. Reconcile test policy
  in specs, plans and assignments together.
