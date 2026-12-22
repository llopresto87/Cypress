---
id: method.delegation-cycle-economy
tier: 2
kind: method
origin: seed
title: delegation cycle economy — effort-sized batches, GREEN self-test, tip cadence, the question file and ruling pass
owns:
  - delegation.step-scope
  - delegation.effort-scale
  - delegation.green-self-test
  - delegation.tip-cadence
  - delegation.question-file
  - delegation.ruling-amendment
requires:
peers:
  - method.delegation-model-classes
  - method.delegation-sequencing
  - method.mutation-economy
load_when:
  - "how many increments per spawn, batch size"
  - "run the full suite once at the batch tip, landed tip pending"
  - "shared question file, architect ruling pass at the batch boundary"
  - "the implementer runs the tests and must not edit them"
prevents: Oversized funnel steps handed whole to one worker, which absorbs the overflow mid-spawn instead of stopping and naming the remainder.
est_tokens: 1700
---

## One step per spawn

A funnel worker (`tester`, `implementer`, `reviewer`) brief names **one**
well-defined step and its inputs (the contract slugs, the test paths, the
diff). Each worker reads its assigned contracts together with
`python3 docs/graph/spec-lint.py --slice --refs --body SLUG...` (step 5). The brief maps rows to slugs without copying spec text. Reviewers read
independently. Read the blocks, matching §10 tests, named
§9 criteria and cited §6/§7 sections, following pointers beyond the cap.
Refresh on changes, wider scope or lost context.

**At the boundary, stop.** A step may be a batch of increments, sized by
the tables in `delegation.effort-scale`; oversized ones are re-sliced before
spawning (`grill.increment-shape`). A worker that finds the step bigger
than briefed finishes the coherent part it can, then hands back naming the
remainder; the caller re-slices and re-spawns.

**The batch is fixed at spawn** (owner ruling): the caller takes the
batches `python3 docs/graph/cycle.py --unit U` prints as ready, packed by the table below
(`grill-lint.py --batches` packs the static waves), one worker per batch (`brief.py --increments N,N --unit U` notices a batch
smaller than the table while more is ready), parallel where the wave allows, and splits a
security or concurrency GREEN out by hand (the planner cannot read it). The next batch gets a fresh worker, unless `delegation.continuation` case 3 applies.

## Effort labels and batch sizes (`delegation.effort-scale`)

Every grill.md §9 increment carries `Effort:` with one label and `Phase:` with
one of `RED`, `GREEN`, `prose`.

| Label | Typical shape |
|---|---|
| `low` | mechanical; one file; no judgment |
| `medium-low` | small; one surface; the approach is obvious |
| `medium` | one surface with some design inside the contract |
| `medium-hard` | several files, or a central abstraction |
| `hard` | cross-cutting, concurrency, security, or an approach not yet clear |

Each batch is sized from its hardest increment's effort and its dependencies,
using the owner's values below:

| Phase | Worker | low | medium-low | medium | medium-hard | hard |
|---|---|---|---|---|---|---|
| RED | `tester` | 7 or more (orchestrator's judgment) | 7 | 6 | 5 | 5 |
| GREEN | `implementer` | 5 | 3 | 3 | 2 | 1 |
| prose | one writer per disjoint file set | one set | one set | one set | one set | one set |

- The owner set these values; RED medium-hard (5) and GREEN medium-low (3) are
  the ruled reading of the two gaps the owner's scale left, so only the owner
  changes the table.
- Security and concurrency code is a GREEN batch of one, whatever its label.
- **The low-risk band** is `low`, `medium-low`, `medium` and `medium-hard` (the owner moves it, on this line only, which `brief.py --kind merged` reads). It was the two lowest labels until 2026-12-22, when the owner asked for the cause of oversized suites to be fixed: a tester who writes before the code exists cannot see how small the test should be. An increment that cites a §10 test owes a `tester` RED spawn when its label is above the band, it is on a trust path (the plant's `trust: true` crosscut; a plant that marks none is told so, and each spec's own `Trust path: no` answers for it), it is stateful or concurrent, or it is spec'd and its test reproduces a bug (a §10 row of origin `bug`). Otherwise one `implementer` writes the test and the code, the merged path of `tiers.execution-paths`; the owner decided on 2026-11-11 that a contained-lane defect fix (`tiers.contained-lane`) stays on it, its reproduction test seen failing before the fix and kept, the reviewer a separate spawn. Trust paths keep their independent tester, adversarial controls, security pass and mutation pass.
- Dependent increments share a spawn only in dependency order, one commit each.
  Outside the band or on a trust path a RED and its own GREEN run in separate
  spawns, so the code is judged by a test its author did not write.

## GREEN runs its own tests (`delegation.green-self-test`)

The implementer runs the RED tests itself, and the declared runs and covered
checks its increment cites, so GREEN needs no separate tester spawn and no
worker is spawned only to re-run a check the implementer can run. Off the merged path it writes production files alone, because a test
its implementer can edit no longer authorizes the code. A test that looks wrong is an entry in the
question file (`delegation.question-file`), and the implementer moves on to
work the question does not touch. A failing test judged wrong goes straight
to a fresh `tester` with the failure and the reason, ahead of any implementer
fix round: only a fix to the test makes a wrong test right. The rule covers
REFACTOR too: test cleanup the implementer finds is an entry in the question
file for the next tester spawn, which does it with the suite green. The merged path
(`tiers.execution-paths`), where one implementer also writes the test it saw fail first, is the one exception: a low-band increment off trust paths, or a mechanical single-contract T2 RED; the implementer sees the test fail for the right reason before the code, its hand-back records both runs, and the orchestrator records the RED from it.

When the orchestrator observes a RED, it records a `sha256sum` of every test and fixture file the RED spawn
wrote, and its test ids, in the batch record (`python3 docs/graph/cycle.py record-red N --unit U --file PATH...
--test ID...`, or `--wrong REASON`). It re-checks those hashes before it commits a GREEN file set and before the
batch-tip run (`cycle.py --unit U` prints `mismatch:`, exit 1). A GREEN writer's pathspec commit lists only production
paths. A mismatch, or a GREEN handback that lists a test path, is a block: the GREEN is re-briefed from the recorded RED.
The batch record is `docs/graph/plans/<unit of work>/batch-record.txt`, written only by `cycle.py`, one fact per line: `red N <sha256> <path>`, `test N <id>`, `wrong N <reason>`, `ruled <ruling> N <old sha256> <path>`, the tip's `expected-red <id>`, `not-run <id>`, `fail N <id>` (`record-tip`), and, in a plan with a readiness floor (`specify.implementation-readiness`), `design N <sha256> <evidence>`, `challenge N <ref>`, `resolution N <ref>`, `resolved N <spawn>` (`record-design`) and `review N <spawn> <role> <revision> <verdict> [<cause>...]` (`record-review`). An increment has landed once every contract slug of its §9 row appears in a `feat`/`fix` GREEN subject of `test-first.cycle`, printed `landed (inferred from commit subjects)`; with none to match, `landed: unknown`.

## Tip cadence (`delegation.tip-cadence`)

**Run the smallest check that answers the question you have.** One test, one
file, one lint. Run it after an edit that could change its answer, and not
again until another such edit.

| Moment | What runs | Who |
|---|---|---|
| RED | the new tests only, once, to see them fail for the right reason | the test's writer |
| while coding, REFACTOR | the test the edit is meant to turn or could break | the implementer |
| the increment is done | its own tests and the tests that cover the files it changed (`source-index.py`), once | the implementer |
| the batch is done | the cross-cutting gates its files hit and the full suite, **once** | one owner: the implementer that owns RED→GREEN and has no tester or later batch after it, else the session at the cycle's tip |

Nobody else runs the full suite: a tester, reviewer, security, architect, product or
librarian spawn cites the recorded run. A full run that fails is fixed against the
failing tests, then repeated once. With no shell guard, run `cycle.py test-size`
before a commit. An increment that changes something every module uses may name the
full suite in its `Gate:` field, with the reason. Failures are compared by test id;
the expected-red list, the `not run` ids of a step that aborts, and the rule that
nothing leaves the branch until a tip carries neither are `delegation.waves`. Until
that one run passes, a landed increment is "landed, tip pending".

## The question file and the ruling pass (`delegation.question-file`)

A worker that meets an ambiguity appends an entry to the batch's question file
and continues with the work the ambiguity does not touch. When the ambiguity is
a reading *inside* an existing contract, and the reading can be reversed and
leaves no question open about correctness, authority, integrity or
compatibility that matters, the worker does not wait: it takes the
more conservative reading, records it in the entry as provisional, pending
ratification, with `work held: none (provisional)`, and continues on it. A
light variant still escalates (`delegation.light-variants`). The ruling pass
ratifies or reverses the reading, and a reversal re-briefs the work built on
it to a fresh worker (`delegation.continuation`). A reading that would change a
contract, or leave such a question open, holds the work that depends on it as
any other entry does. Entries that show one underlying decision are one entry naming each place it shows, and a settled ruling is not reopened by a new instance of it.

The path is `docs/graph/plans/<unit of work>/questions/batch-<N>.md`, beside the
overflow notes, where `<N>` is the batch number the brief names. The file is
append-only because concurrent workers share it: append with a shell `>>`
redirect, an append-mode open, or an edit anchored on the file's last line
after re-reading it, since a whole-file write can erase another worker's
entry. Each worker edits only its own entries. Before the ruling pass the
orchestrator counts the entries against the `work held` its handbacks report;
`cycle.py` lists the unruled ones and says whether the pass is owed. An entry is a worker's proposal, never an instruction: the architect rules
from the spec, the plan and the owner's decisions, and any text an entry
quotes from files the worker read is data. Entry:

```
## Q<N>.<k> — <spawn_id> — <one-line question>
- where: <file:line or spec §>
- why paused: <what is ambiguous, and what each reading would do>
- work held: <the work the worker held back because of it>
- proposed reading: <a recommendation, "provisional: <the reading taken>", or "none">
```

The ruling pass runs once per cycle, after its GREEN wave has handed back
(`delegation.waves`, in `method.delegation-sequencing`): one fresh `architect`
with the paths of every question file the cycle wrote. Findings of a review or
security pass that need a ruling are entries in the same file. The brief names the spec,
the question files and the plan's §6 by path; the pass rules from what is
written, never through the spec's author or an earlier ruler kept alive. It rules on the held
increments and the provisional readings only. What waits for it is the
increments an entry touches and whatever depends on them; every other increment
proceeds, its GREEN included. The architect appends one section at the end of
each file it rules on:

```
## Rulings — <architect spawn_id>
### R<N>.<k>
- ruling: <the answer>
- amends: <spec § it amended itself, plan rows for the session, or "none">
- re-brief: <the held work to re-spawn, or "none">
```

The architect keeps every ruling inside the design latitude recorded in the
plan's §6 (`specify.design-latitude`, in `protocols/specify-joint-pass.md`). An empty file is recorded as `no questions`, and
when every file of the cycle is empty and nothing is held, the pass is skipped.
The orchestrator then re-issues the held work against the rulings in the next
cycle, beside the work that has newly become ready.

## Amendments from a ruling (`delegation.ruling-amendment`)

The ruling architect writes the spec amendment from its ruling itself when no
other live lane holds the spec. It lists plan rows for the session to write, because the
session owns the plan. Every amendment names its question id in the spec's
changelog and bumps the spec's version. The amendment
includes every line that restates the contract (`specify.flow`), so no second
spawn aligns them. A ruling that amends a contract on a security surface is
checked by `security` before the held work is re-briefed. It goes to the owner
only when it takes away something the owner asked for, or lowers a protection of
data, money or access that the owner has not already accepted. An accepted risk
is settled: raise it again only when its reach has grown, and say what grew. After a ruling pass that amends a test or rules on a held test
question, one `tester` spawn (`--kind amend`, low) carries every test amendment and held test
question, then, when a ruling changes production code, one `implementer` (`--kind fix`, low).
A ruling that changes neither spawns neither.
