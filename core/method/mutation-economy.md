---
id: method.mutation-economy
tier: 2
kind: method
origin: seed
title: mutation economy — one batched pass per spec, plausible mutants on the changed enforcement points, survivors classified before anything is written
owns:
  - delegation.mutation-at-end
requires:
peers:
  - method.delegation-cycle-economy
  - protocol.test-first
load_when:
  - "mutation pass at the end of the spec"
  - "a mutant survived, does it need a new test"
  - "how many mutants, which classes need mutation"
prevents: Mutation run as a quota or by every role that touches the work, and every surviving mutant turned into a permanent test whether or not it could ever hurt anyone.
est_tokens: 526
---

## Mutation at the end (`delegation.mutation-at-end`)

Mutation measures whether the evidence can see a meaningful defect; it is
not a quota and it writes no tests by itself. One batched mutation pass runs
per spec, after its last increment, on the investigation class, at the effort
`delegation.effort` derives; no role runs a pass of its own beside it, and an
earlier focused run is justified only when a consequential change cannot
proceed without its answer. It is mandatory for security, data-integrity
and money contracts: the mutant plan is drawn from the commit log and from the
candidates design, review and security named, overlapping candidates merged,
and every enforcement point those classes changed gets at least one plausible
mutant (an inverted comparison, a dropped guard, a loosened membership), never
an equivalent or presentation-only one. Mutation evidence for behavior the
spec did not change is reused, not re-run. Elsewhere mutation runs only on a
named sample the owner adds, and the choice is recorded. Confirm each mutant
was rebuilt and executed before reading it (`protocol.test-first`).

The pass's result carries one line per test of the spec it covers, `killed
<path::name>` or `survived-all <path::name>`; a `survived-all` test goes to
`protocol.test-first`, Removing a test that catches nothing. Each surviving
mutant is classified before anything is written: a reachable violation that
matters is fixed in the code, or the assertion of the existing test that should
have seen it is corrected by its author. A missing consequential invariant
returns to the tester for an evidence decision. A harness
fault or an invalid run is fixed or discarded; an equivalent mutant, an
unreachable condition (its reachability constraint stated) or one that
changes no required outcome is recorded and owes nothing. After a fix only
the affected mutants re-run, and the pass is bounded by `protocol.recover`'s
three attempts.
