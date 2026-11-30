## 8.7.0 — evidence authorizes a change, and the default is no new test (2026-11-30)

The owner decided on 2026-11-30 that the doctrine the seed ships into a plant
moves from mandatory test-first to mandatory evidence-first, with test-first
where a test is owed
([ADR-0035](docs/decisions/adr-0035-evidence-authorizes-a-change.md)). Until
this release the kernel said that a failing test authorizes production logic
and that untested code is characterized first. A bug got a new regression test
even when an existing check had exposed it, and that test stayed for ever.
Mutation gave a mutant to every increment in a mandatory class, and nothing
classified a survivor. Now every change owes the cheapest evidence that would
show it wrong, and a new test is one kind of that evidence, written failing
first only where it earns its place. ADR-0035 amends ADR-0034 in part; the
architect still sets each contract's kind, the merged path for low-risk logic
stands, and a test that catches nothing is still removed.

This round changes what a plant receives. The seed's own development gate,
`tests/run.sh` and seed-lint, changed only where a shipped node or tool moved
and its existing check had to follow it.

The kernel is 7057 bytes (7043 in 8.6.0). The always-loaded surface measured
by seed-lint's `check_eager_surface` is 66 813 bytes on Claude Code and on
opencode (67 065 in 8.6.0), 24 109 on Codex (24 125), 18 445 on Prime Agent
(18 388) and 29 753 on GitHub Copilot (29 769). No budget moved.

### Evidence authorizes a change

- **The kernel's §3.4 anchor** now reads: "Evidence authorizes production
  code: an existing check, a declared run or review, or, only where one is
  owed, a new test that fails first (RED → GREEN → REFACTOR → COMMIT). The
  default is no new test." The T2 contained lane is pinned by a reproduction
  seen failing before the fix and a recorded why, where it used to be pinned
  by a RED test (`method.tiers`). When the spec is right and the code is
  wrong, the bug is filed, reproduced and fixed.
- **One decision procedure.** `test-first.proportionate-checks` in
  `skill.test-first` decides which evidence a change owes. It names the
  victim, reads the evidence that already exists, classifies the change by its
  consequence, picks the cheapest evidence that would show it wrong, and
  justifies a new test in one line of its spec §10 row. The burden of proof
  sits with the proposed test.
- **Three evidence paths** in `protocol.test-first` (`test-first.cycle`): an
  existing check, a named run or review, or a new test written failing first.
  An increment on the first two paths has no RED phase, no tester spawn and no
  exception to record.
- **Bugs.** A bug an existing check exposed is proved by that check, and no
  second test is written for it. An escaped bug is reproduced and seen failing
  before the fix, then gets the cheapest protection that covers its
  recurrence, the check that missed it corrected or extended first
  (`test-first.known-bug`). Regression protection stays while its contract
  stands.
- **Characterization** is owed only where the behavior a change depends on is
  uncertain and unprotected (`test-first.characterize-first`).
- **A spec turns `active`** in the change that lands the first evidence its
  contracts declare: its first RED for a `test` contract, or the first
  recorded run, review or covered check for a spec that owes no new test
  (`verify.status-evidence`).
- **The contract kind.** In doubt, the architect names the failure it fears: a
  victim no existing check or run would show makes the kind `test`, and so
  does doubt on a trust path (`spec-author.contract-kind`).
- **Who runs the gates.** In `protocol.verify` the session runs the
  deterministic gates itself, the batch tip included; a worker runs a gate
  only where it needs judgment, a host or a credential.
- **The security path.** A probe the security pass left that fails for the
  right reason is that finding's RED, and a fresh tester is spawned only for a
  finding that owes a test no probe pins.
- **Trust paths keep their rigor**: the independent tester, the adversarial
  controls aimed at the enforcement point, the security pass and its mutation
  pass.

### Two nodes split under the leaf ceiling

Two nodes passed the 170-line ceiling for a leaf, and part of each moved into
a new node verbatim. No key changed.

- **`skill.suite-design`** (`skills/suite-design/SKILL.md`) holds designing a
  spec's whole test set once, before any test, and shrinking only a suite no
  design produced, each deletion naming its survivor (`suite-design.set`,
  `suite-design.shrink`). The tester now requires it. The seed ships 16
  skills.
- **`method.mutation-economy`** (`core/method/mutation-economy.md`) holds
  `delegation.mutation-at-end`, which moved out of
  `method.delegation-cycle-economy`. Mutation measures whether the evidence
  can see a meaningful defect and is not a quota: each changed enforcement
  point in the mandatory classes gets a plausible mutant, and each survivor is
  classified before anything is written.

### The tools follow the rule

- **`tools/brief.py --kind merged`** sends an increment that cites no §10 test
  to a GREEN brief before it weighs any tester reason. An increment with no
  test, labelled above the low-risk band, was told it owed a tester RED spawn;
  it no longer is (SPEC-0008 NO_TEST_INCREMENT_OWES_NO_TESTER, case X749).
- **`tools/cycle.py`** lands a bug fix committed as
  `fix(<scope>): <slug> — fixes SPEC-NNNN`, the subject `test-first.cycle`
  defines, so a fix proved by the check that exposed it no longer has to claim
  a regression test it never added. The earlier `adds regression for` subject
  still lands (SPEC-0005, case X508 extended).
- **`tools/delivery_rules.py`**: `MUST_REACH` adds the sentence "The default is
  no new test." for the architect, the tester, the reviewer and the
  implementer, and the implementer now loads `test-first.proportionate-checks`
  through `always_loads:`. `FORBIDDEN` gains eleven sentences of the earlier
  rule, kept out of every composed prompt and method node.
- **The Codex example config** registers `suite-design`, so the snippet the
  installer writes for a Codex plant lists all 16 skills.

### What an existing plant does to receive this release

- **Re-install** places `skill.suite-design` and `method.mutation-economy`,
  fast-forwards the seed-owned kernel, charters, protocols, skills and method
  nodes, and places the new `brief.py` and `cycle.py`, keeping each replaced
  seed-owned file as a timestamped backup. The agent files are recomposed, so
  the implementer's prompt now carries the evidence rule.
- **Graft** reconciles the same seed-owned machinery. A plant that kept its
  own tester or implementer charter through graft adds `skill.suite-design` to
  the tester's `requires:` and `skill.test-first#test-first.proportionate-checks`
  to the implementer's `always_loads:`, then runs
  `install.sh <host> --recompose-agents` and `install.sh <host> --check`. The
  check exits non-zero while a composed prompt lacks the new default or keeps
  a retired sentence.
- **Shape:** nothing. No spec or plan form changed, a plant's records are
  untouched, and existing tests stay where they are.

### Not measured

What this changes in the number of tests a plant writes, and in the tokens it
spends, is not measured. `docs/skills/lever-trial.md` is the measure.
