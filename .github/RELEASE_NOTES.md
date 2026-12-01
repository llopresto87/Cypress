## 8.7.2 — the seed's own suite, converted to evidence-first (2026-11-30)

The owner decided on 2026-11-30 to run 8.7.1's conversion skill,
`skill-corpus/evidence-first-conversion`, on the seed's own suite. This
release changes nothing a plant receives except the bound-hook documentation,
which is corrected below. It changes how the seed tests itself, and the specs
the seed owes for itself.

### The survey and the two lists

One read-only survey covered every gate step. The owner then confirmed two
numbered lists. The first held duplicate assertions and repeated setup, and
the second held what the survey found among the tests no spec mapped. Every
removal names the test or guarantee that still fails when the removed one
would have. That was shown by a mutant the survivor alone killed, or by a
tree diff for a merge. One confirmed removal was reverted, because it would
have left a SPEC-0007 routing clause with no evidence. Two proposed items were
dropped by the reason-to-exist check, since neither named anyone who would be
hurt.

- The gate runs 57 steps, down from 59. `tests/test-tier-lanes.sh` became two
  `ADOPTED_RULE_HOMES` entries in seed-lint, which also catch a moved rule, a
  case the old script passed. `tests/graph-route-eval.sh` retired into
  `test_graph_eval_gates_per_class`.
- Installs: three suites share one cached base per host, built under a lock,
  so a gate run does 9 base installs instead of 16.
- On one machine, the full gate took 254.7 s after the change against 582.2 s
  for the 8.7.1 release run. Both were single runs under different machine
  load, so treat the figure as indicative.

### Instruments that could not fail

- `PlanRoleTests` (X499) was defined after `unittest.main()` and had not run
  since 8.3.0. It runs now and passes.
- The gate pool's concurrency test counted slots where none are made, so it
  always saw 0. It now counts the held slots and requires at least one.
- K2 failed intermittently under load. macOS `bsdtar` closes the pipe before
  reading the archive's padding, and the writing `tar` then fails under
  `pipefail`. All three `tar` pipes in the suite now go through a file.
- The resume-hook path-traversal case passed with its guard removed. It now
  plants a transcript where the traversal would land.
- The nested-checkout `--route` arm asserted nothing, because `--route` exits
  2 there. Both its `--route` and `--lint` arms now require the exit-2 refusal.
- The bound-hook docstring and the Claude Code README said a fail-open path
  writes one line on stderr. The code writes none, and the docs now say so.

### The spec debt, paid

Eight back-written specs (SPEC-0012 to SPEC-0014, SPEC-0016 to SPEC-0018,
SPEC-0023 and SPEC-0026) now state behavior that
shipped tools already had and tests already asserted:

- SPEC-0012: the graft tools.
- SPEC-0013: the growth-audit coverage gate.
- SPEC-0014: status-migrate, status-register and verify-ledger.
- SPEC-0016: agent-lint's rules.
- SPEC-0017: the corpus gates. The corpus pages stay unspecced, as recorded.
- SPEC-0018: the hook guards.
- SPEC-0023: the plant lint engines.
- SPEC-0026: install behavior that SPEC-0001's form could not carry.

SPEC-0002, SPEC-0005 and SPEC-0001 gained contracts or rows. Every new
contract is `covered` by an existing test, so no test was written to pay the
debt. Live contracts went from 445 to 771. Each spec's §11 lists what no test
asserts and the disagreements between code and docs found while writing it.
Those wait for the owner's decision.

### Owed a decision

- `tests/gate_pool.py` holds up to twice `GATE_JOBS` slots when a run mixes CPU
  and I/O steps, while its docstring says `GATE_JOBS` caps the total.
- `tools/brief.py`'s docstring promises exit 2 for an unknown role, and the
  code exits 1.
