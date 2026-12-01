## 8.8.0 — first-pass correctness: a reconciled design before the code, a reviewed diff before the review (2026-12-01)

The owner decided on 2026-12-01 to bring first-pass correctness into the seed.
Too much was found only at review, when a design question or a defect the
implementer could have caught costs a full round to fix. This release moves
that work earlier, where its owner can do it. It adds no gate, no universal
approval stage and no new test owed by a plant.

### A design is reconciled and recorded before the work it governs

- `specify.implementation-readiness` (in `protocols/specify-joint-pass.md`)
  says that before a spec is signed and a plan pressed, the specialists'
  constraints are reconciled into the contracts, design, plan and evidence. The
  architect traces each consequential path through its actual callers,
  authority, effects and recovery, and someone other than the author challenges
  it. That is the existing press, not an extra spawn.
- A plan opts in with `Design readiness: from N` in its §0. The grill template
  starts new plans `from 1`, and each RED or GREEN row from N names
  `Design: routine — <basis>` or `Design: consequential — <basis>`.
- `cycle.py record-design` records the reconciled design against a fingerprint
  of the plan row, the plan's shared design sections and the cited contracts.
  `cycle.py` holds an increment whose design is missing or stale, and
  `brief.py` refuses its implementer or tester brief. Ticking an acceptance
  criterion or recording a run's result does not make a design stale.
- `brief.py --revision` names the exact revision a reviewer reads, and
  `cycle.py record-review` records the verdict against it, with a stable cause
  key for each blocker. A cause that recurs at a second revision, or one from
  upstream of the code, holds the increment until its owner resolves it. The
  report counts recorded first passes by role.
- The new batch-record lines keep the one-fact-per-line form
  `delegation.green-self-test` gives every record line.

### The implementer reviews its own diff

The implementer owns correctness before independent review. It reads its diff,
and the callers and consumers the diff reaches, against `reviewer.checklist`
and fixes what it finds within its scope before it hands back. The sentence is
a delivery rule: `delivery_rules.py` refuses an architect, implementer or
reviewer prompt without it. A review finding goes to the owner of its cause,
grouped by mechanism (`protocol.recover`, "Review findings: correct the
cause").

### Effort for consequential work

The owner decided that the low implementer default of 2026-11-10 no longer
covers consequential work. Consequential designs, a new flow, a
trust-surface change, and an increment or fix set labelled medium-hard or hard
now run at medium, rather than relying on downstream review; settled work and
local fixes stay low. The next tuning compares the whole cycle's cost first. `trust` wins over `fix` for an implementer, a
security-path implementer stays at its medium cap, and a reviewer gains
`recheck-wide` for a correction that changes shared behavior or an accepted
assumption.

### Growth

A plant grown before 8.8.0 needs no conversion. A plan without
`Design readiness` is not governed, and a brief that names no increment is not
plan work, so nothing changes until the plant's next planning pass adds the
line. The always-loaded surface stays at 66 813 bytes.

### Specs and tests

SPEC-0005 gains seven contracts for design readiness and review outcomes
(X968 to X974), each shown by a mutant it kills, and its effort contract
changes with the owner's decision. Live contracts rose from 771 to 778.

### A correction to 8.7.2

The 8.7.2 entry says that `tools/brief.py` exits 1 for an unknown role while
its docstring promises 2. That was wrong: run, it exits 2 with one stderr
line, as documented. The claim was inferred from the code without running it.
The 8.7.2 entry stays as written.
