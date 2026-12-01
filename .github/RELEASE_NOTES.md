## 8.8.1 — what a worker reads, how a plan slices, and what the review ratios leave out (2026-12-01)

A comparison of 8.8.0 against the first-pass correctness brief it came from
found gaps. Four of them need only code and prompts, and the owner decided on
2026-12-01 to close those four. This release adds no gate, no approval stage
and no increment field.

### What a worker reads is not what it may write

`method.delegation-briefs` now says the write list bounds edits, not
understanding. Beside the paths a worker may write, a brief names by path or
slug what the change must be right against: the contracts, the callers that
reach it, the consumers of its result, the owner of the state and the point
that enforces the invariant. A dependency the worker finds on its own is read
at its source. A change it needs there goes to the question file or to its
owner, never into an edit outside the write list. The implementer's
preconditions point at the rule.

### A plan slices by behavior

`grill.increment-shape` now says an increment is one coherent behavior: one
behavior is not split to make increments look smaller, and unrelated changes
are not packed together to save a spawn. When several increments build one
behavior, the last of them checks the composed behavior at its integration
boundary. An increment that leaves a planned transitional state says what it
keeps and what stays unexposed, and names the increment that completes it, so
the reviewer reads it as planned.

### Siblings outside the write scope are recorded

`protocol.recover` says a finding's sibling manifestation outside the fix's
write scope is recorded for its owner, as a plan §11 entry or a question-file
entry, rather than fixed by an edit outside that scope.

### The review ratios name what they leave out

In a plan with a readiness floor, the `cycle.py` report keeps its first-pass
ratios and adds three lines. It names every landed GREEN increment that has
no recorded reviewer outcome, rather than leaving it silently out of the ratio.
It counts the blocking passes per increment. It flags a cause first named
after an earlier blocking pass, because the fix may have brought it in. A
cause named again stays a recurrence and holds the increment, as in 8.8.0.

### What is measured and what is not

8.8.0 and 8.8.1 change the workflow. Neither is shown yet to raise first-pass
acceptance or lower correction cost. No plant's correction cycles were
surveyed for a baseline, and no trial has compared the lifecycle before and
after. The 8.8.0 effort change rests on the owner's decision, not on a
`docs/skills/lever-trial.md` run. Until such evidence exists, the improvement
is expected, not observed.

### Growth

A plant on 8.8.0 needs no conversion. The new report lines appear only in a
plan with `Design readiness`, and the doctrine changes are prose.

### Specs and tests

SPEC-0005 0.27 gains four contracts. Three are wording rules held by
`tests/seed-lint.py`, seen red before the text. The fourth,
CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT, is X975 in `tests/test-cycle.sh`,
which killed four mutants of the new report code. Live contracts rose from 778
to 782. Plan increment 29.
