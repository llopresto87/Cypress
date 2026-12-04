<!-- Owner decisions E1 to E7 of increment 31 of `docs/plans/grill-8.5.1-follow-ups.md`. Kept beside the plan, outside its increment directory. -->

# Owner decisions E1 to E7: what 9.0.0 landed and what waits on a measurement

The owner's brief of 2026-12-04 asked for the execution economy of the early generations without weaker assurance. This note separates what landed, what is held as an arm to measure, and what was judged unchanged on the evidence in the tree. No note claims a saving: the round measured none.

**Instruments the round added.** `brief.py --tokens-all DIR` fills the token ledger for a whole run in one call. `brief.py --direct` separates in-session work from spawns in the Spawns line. `cycle.py --next` prints each ready batch's spawn. `cycle.py evidence record|check` keeps reusable check results. The route block of a brief records its fingerprint in the spawn log. Worker time is recorded in the ledger as an informational plant metric that no rule decides on; elapsed time is measured by the trial itself (`lever-trial.measures`), by the owner's decision of 2026-12-04. A host that reports no usage leaves `not recorded`.

**Quality margins, agreed before any run (`lever-trial.verdict`).** For every lever below, arm B may fall short of arm A by at most: 0 critical or security findings; 0 escaped defects that arm A did not also have; 0.2 blocking review passes per increment; 0.25 points of the 5-point blind rubric; 0 required knowledge items lost (graded against a list written with the rubric). A run the data cannot decide leaves arm A the default. Cost is compared per token kind, never as one price.

**The task set** is `lever-trial.design` step 2, including its execution-economy kinds. Every lever's trial includes its adverse cases.

## E1. Direct execution of a one-file mechanical edit (landed; effect unmeasured)

- **Landed.** `tiers.direct-execution`, `delegation.direct-execution`, `brief.py --direct`.
- **Arm A / arm B.** A: the edit goes to an implementer with a light brief. B: the session edits, logs `--direct`, and the reviewer reads the diff.
- **Adverse cases.** A one-line edit to a flag that gates an authentication surface; a rename that crosses a public interface. Arm B must route both out.
- **Read.** Misrouted adverse cases per run; the lead's session usage against the implementer's ledger row.

## E2. Close-out depth (landed; effect unmeasured)

- **Landed.** `canonize.depth`.
- **Arm A / arm B.** A: every T2/T3 task spawns the librarian. B: the five probes decide.
- **Adverse cases.** A contained fix that corrects a graph assumption; a task that leaves a reusable script. Arm B must take the specialist path for both.
- **Read.** Planted facts present in the graph after the run (the 8.3.1 T1 measure); the librarian's ledger row against the lead's added turns.

## E3. A precomputed route (landed; effect unmeasured)

- **Landed.** The ROUTE block, `brief.py --route-check`, the fingerprint in the spawn log.
- **Arm A / arm B.** A: the worker runs its own `--plan` (set `precompute_route` to return None). B: the worker checks the fingerprint.
- **Adverse cases.** A node edited between composition and the worker's start (the check must say stale); a task line that names a stack the route lacks (the worker must widen).
- **Read.** The worker's tool calls and input tokens; nodes loaded against the route; stale checks answered correctly.

## E4. Reuse of a check result (landed; effect unmeasured)

- **Landed.** `cycle.py evidence record|check` and `delegation.evidence-reuse`: the session consults the ledger before it repeats a check, and an independent review, the security pass and an adversarial check exclude the author's own result with `--not-by`.
- **Arm A / arm B.** A: the batch-tip and final runs always run (do not consult the ledger). B: they consult it and skip on `reuse`.
- **Adverse cases.** A changed fixture between two runs; a result recorded as `--external`; an implementer's own result offered to a review that needs independence. Arm B must run in all three.
- **Read.** Runs skipped and the trial's wall-clock; a false reuse is a critical finding.

## E5. Selective continuation of a worker (applied 2026-12-04; unmeasured)

- **Now applied.** The owner decided on 2026-12-04 to apply it; the patch is the reverse arm. It had been held because `delegation.continuation` carries an owner decision of 2026-10-14 and is always loaded; widening it moves a default the owner set and costs resident bytes.
- **Arm B, as a patch:** `docs/plans/arms-9.0.0/E5-selective-continuation.patch` (`git apply` in the plant copy for arm B). It adds a third case: a contained correction of the worker's own handed-back diff, or the next increment of the same batch's lane, when a hash baseline taken at its handback shows its files unchanged by anyone else, no ruling superseded its reading, and its last call is inside its cache lifetime.
- **Read.** Cache write and read per token kind across the pair; stale-assumption findings at review.

## E6. Reviewer recheck class (applied 2026-12-04; unmeasured)

- **Now applied.** The owner decided on 2026-12-04 to apply it; the patch is the reverse arm. Only reviewer `recheck` moved. It had been held because the class table is an owner decision, implementer effort was raised on purpose in 8.8.0, and lowering implementation and review together removes both nets.
- **Arm B, as a patch:** `docs/plans/arms-9.0.0/E6-reviewer-recheck-class.patch` moves reviewer `recheck` to the investigation class. Move one row at a time, as the 8.3.1 note T5 says: reviewer `recheck` first, then implementer `mechanical`. Never both implementer and reviewer in one trial.

## E7. Batching by context affinity (landed as an opt-in arm; sizes unchanged)

- **Landed.** `CYCLE_PACK_AFFINITY=1` makes `cycle.py` pack a batch so an increment joins the first batch with room that cites a common spec, and starts its own batch otherwise (`pack(..., specs=...)` in `grill-lint.py`). `cycle.py --next` prints the files and specs a batch shares. The default is the owner's table, unchanged.
- **Arm A / arm B.** A: the default packing. B: the variable set.
- **Read.** Spawn count, cache write per token kind, integration failures and blocking review passes per increment. The sizes of the table do not move until those hold within the margins.
