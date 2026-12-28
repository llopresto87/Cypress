---
name: test-first
description: The workflow that authorizes every production change by its evidence — entry conditions (signed spec, plan, wiki), the three evidence paths (an existing check, a named run or review, a new test written failing first), the phase table that says who owns each phase and which spawn waits for which, RED → GREEN → REFACTOR → COMMIT where a test is owed, characterization where existing behavior is uncertain and unprotected, the review inside COMMIT, the spec's promotion, the bug-fix and pure-refactor variants, the migration safety gate, recorded exceptions, and exit conditions. Use whenever you are about to write or change production code. Which evidence a change owes, and the shape of a test, are the test-first skill.
id: protocol.test-first
tier: 2
kind: protocol
origin: seed
title: test-first — evidence authorizes every production change; a test, where one is owed, fails before the code
owns:
  - rule.test-first
  - test-first.cycle
  - test-first.characterize-first
  - test-first.known-bug
  - test-first.security-path
requires:
  - skill.test-first
peers:
  - method.delegation-cycle-economy
  - method.security-controls
  - protocol.verify
  - protocol.specify
  - skill.holistic-editing
load_when:
  - "about to write or change production code"
  - "RED GREEN REFACTOR, failing test first, TDD"
  - "no new test owed, existing check, run or review as the proof"
  - "bug fix, regression test, a check exposed the bug"
  - "legacy code with no tests, characterization test"
  - "pure refactor, migration safety"
  - "change to a trust surface, security pass, bypass the rule"
prevents: Production changes landed with no evidence that would have shown them wrong, after-the-fact tests that pass on first run and prove nothing, and tests written only because a cycle seemed to demand one.
est_tokens: 5607
command: true
---

# Protocol: test-first

Use this whenever you are about to write or change production code. The
deliverable is a sequence of increments, each tied to one or more
contracts in a spec and each closed by the evidence its contracts owe,
with the verification gates passing at the end.

This node owns **the test-first rule**: evidence authorizes production
code, and a test, where one is owed, fails before the code it
authorizes; you integrate, not bolt on. Every change owes the evidence
`test-first.proportionate-checks` chooses for it, and the default there
is no new test. Where the evidence is a new test, the increment runs RED →
GREEN → REFACTOR → COMMIT and RED comes first: the test encodes a named
contract and fails for the right reason before the code exists. Where it
is an existing check, a declared run or a review, the increment names
that evidence in its `Run:` or `Review:` field, or cites the `covered`
test, and runs no RED (`grill.increment-shape`). Whatever the path, the
change is integrated into the file, not stapled to its edge, and REFACTOR
is not optional when you touched existing code. The exceptions to RED-first
are explicit and recorded in grill.md §9.

## Entry conditions

- A spec in `docs/graph/specs/` covers the behavior being added or
  changed, signed in its §0 (a `draft` with all applicable sign-offs under `spec-author.sign-off` is enough).
- A plan exists in `docs/graph/plans/grill.md` §9 with the increments
  named, in dependency order, `grill-lint.py` green.
- The relevant libraries are wikified in `docs/graph/libraries/`.
- For a whole governed spec, confirm that the lead froze this scope before
  dispatch with `cycle.py start-spec SPEC-NNNN --unit U --approval REF
  --gate COMMAND`. Use the existing authorization and a fresh unit.
  Keep the approved integration command for delivery. A slice can proceed
  on its own evidence without claiming completion of the whole spec.

If any of these is missing, back up to the protocol that produces it
(`specify`, `grill`, `ingest-library`) rather than starting test-first.

**The T2 contained lane substitutes, it does not waive.** A contained
change has no spec over its surface, so the first two conditions are
met differently: the *defect and its reproduction* (for a change that is
no defect, the state, the target and a check seen telling them apart) stand
in for the contract text, and a grill.md entry line stands in for the §9
increment row. Everything below this point (the evidence the change owes, a
defect's reproduction seen failing before the fix, REFACTOR, the independent
REVIEW) applies unchanged. The lane buys its way out of `specify` and the
grill pass, never out of the evidence (`tiers.contained-lane`).

## The three evidence paths (`test-first.cycle`)

Each increment takes the path its contracts' kinds name, as the §9 row
carries them. One increment may mix paths; each contract keeps its own.

- **Path A — an existing check.** A `covered` contract, or a bug an
  existing test, gate or recorded workflow exposes. Name the check, see it
  fail where it reproduces a defect, make the change, re-run it. No test is
  written and no RED is recorded for it.
- **Path B — a named run or review.** A `run` or `review` contract. Capture
  the pre-change condition when it matters (the output that is wrong, the
  workflow that fails), make the change, run the declared command or
  workflow and record its result in the hand-back, or leave the property to
  the reviewer's confirmation. A workflow run is evidence when it states its
  initial state, its inputs, what it did, what it expected and what it saw,
  and would fail if the behavior were absent.
- **Path C — a new test.** A named risk warrants lasting protection
  (`test-first.proportionate-checks`). Cite the §10 row or contained
  reproduction. The tester writes RED independently before GREEN → REFACTOR
  → COMMIT. Characterization first records behavior as it exists today.

REVIEW and COMMIT close every path. One cycle per increment, in grill.md §9
order. Each phase has an owner, and **the table is the spawn order**
(`delegation.sequencing`, `docs/graph/method/delegation-sequencing.md`): the
next increment's RED waits for this increment's COMMIT unless §9's
`Depends on:` rows say the two are independent. How independent REDs run
ahead in a RED wave, and which GREENs follow them, is `delegation.waves`
there; the REDs a separate tester owes share one wave
(`test-first.proportionate-checks`). One spawn carries a batch of
increments: the session spawns the batches `python3 docs/graph/grill-lint.py
--batches` prints (`delegation.effort-scale`); the rest of the cycle's
economy, the question file, the ruling pass and the tip, is
`docs/graph/method/delegation-cycle-economy.md`; the mutation pass is
`docs/graph/method/mutation-economy.md`.

| Phase | Owner | Needs | Hands back |
|---|---|---|---|
| RED (Path C only) | `tester` | the §9 row, the contract text, the target test paths | failing tests that fail for the right reason; spec §10 rows `red` |
| GREEN → REFACTOR | `implementer` | the RED handback (test paths, contract slugs, files), or the §9 row's `Run:`/`Review:` and covered checks | a green, integrated diff; the RED tests, the declared runs and the covered checks run by the implementer itself, with no separate tester spawn and no test or fixture file edited, and a test that looks wrong written up as a question (`delegation.green-self-test`); the diff reviewed by the implementer against `reviewer.checklist` and corrected within its scope before handback; its targeted tests run; spec §10 rows `green`, `run` results recorded |
| REVIEW | `reviewer` | the diff, the §9 row | severity-tagged findings; a Critical/Major goes to the owner of its cause, grouped by mechanism (`protocol.recover`), and a fresh `reviewer` re-checks the fix and the assumptions it touched; Minor findings ride the next cycle's work; each round is an attempt under `protocol.recover` |
| SECURITY | `security`, once, after REVIEW, when the increment takes the security path (`test-first.security-path`; `brief.py` prints `SECURITY PASS REQUIRED` when it composes a review of a trust path) | why the pass is required, the diff and files, every reviewer finding on the covered files whatever its rating | each attempt, blocked or bypass, with the probe or test that pins it, left in the tree; see the security path below for who greens it |
| COMMIT | the session | a clean review | grill.md §15 entry with the `spawn_id`s in issue order; the commit; the spec's status advanced |

An increment on Path A or B alone has no RED phase and no tester spawn:
its §9 row reads `Tests to write (RED): none — …` (`grill.increment-shape`),
`implementer` makes the change and returns the evidence its `Run:` names,
the command with its result, and a `Review:` is confirmed by the reviewer in
REVIEW. Nothing is recorded as red for it, and nothing about it is an
exception.

The merged path (`tiers.execution-paths`) is an opt-in for one mechanical,
single-contract RED/GREEN pair under `delegation.effort-scale`. Mark the RED
`Test authorship: mechanical` and check with `brief.py --kind merged`.
The implementer observes RED before coding and records both runs. The reviewer
stays independent. Otherwise the tester alone amends independent tests and
fixtures. Verify the recorded hashes before committing GREEN and at the tip.
Each worker runs focused checks. One owner runs the suite once per integrated
batch (`delegation.tip-cadence`).

Only the session writes grill.md; workers report what they did in the
handback (`rule.grill`).

**A change to a trust surface takes the security path
(`test-first.security-path`).** A trust surface grants, gates or checks: auth,
a disabled or confirmed action, a secret, a permission, a static rule that
enforces one. The path is set mechanically, never by the reviewer's rating: the
increment writes a file `python3 docs/graph/graph-lint.py --trust-claims
<files>` names (a path a `crosscut` node marked `trust: true` claims by its
`repo:` or a file pattern), or §9 labels one of its contracts `security`.

At RED the tester writes one control of `method.security-controls` for each
point that enforces the rule (`brief.py --role tester --security-path` embeds its block),
each aimed at the enforcement point rather than the surface that presents it:
green then means the threat model holds, beyond the controls the spec plants.
After REVIEW the session spawns `security` once (`brief.py --role security`,
which embeds the same block). Its brief repeats the review's `--unit`,
`--increments` and `--revision`, while that candidate is still staged. Reviews
at different revisions take one such brief each, and a later review of an
increment replaces the earlier one's request. The pass is briefed with why it
is required and every reviewer finding on the covered files whatever its
rating. It confirms the controls,
runs each class against the diff, and leaves in the tree only a probe that failed
and a control no existing test holds; the rest it deletes and names. Each finding is classified before it is fixed (reachable,
what it would permit, and the owner of its cause, `protocol.recover`). A probe the security spawn left that fails for the
right reason is that finding's proof: the session names it with its failing
run in the pass record. A finding alone creates no test. One fresh
`implementer` (`--kind trust,fix`, medium) fixes them all; and one
light `security` re-check of that fix, and of the enforcement and assumptions
it touched, closes the pass: one round, then COMMIT, or `protocol.recover` for
what the re-check still breaks, where a cause that recurs reopens its decision.
The session holds reviewer findings on the covered files for this pass: the
security pass is their one fix round. When the increment's RED predates the security path, the
security spawn writes the missing control as a probe file.

### RED — write the failing test (Path C)

1. Read the §10 tests this increment cites and the contracts they assert
   (`spec-lint.py --slice --refs SLUG`). Each contract is one
   Given/When/Then in the spec §4.
2. Challenge a missing risk or an inadequate check before writing tests.
   State the counterexample and resolve it with the architect. Then write
   only the agreed tests, combining redundant cases (`suite-design.set`). The
   test says what broke; its §10 Covers cell links it to its contracts
   (a legacy spec's test carries each slug).
3. Run the test. **Confirm it fails for the right reason**: through the
   assertion that represents the missing behavior. A missing import, a
   wrong function name, a compile error, a broken fixture or test wiring,
   or an unavailable environment has not yet achieved RED. Where
   compile-time rejection is itself the guarantee, the check is the one
   that proves the rejection.
4. **A test that passes on its first run is classified, never forced red.**
   Either the behavior already exists (the evidence is in hand: the
   contract is `covered` by this test or by the check that already held
   it, and the row says so), or the test does not exercise the contract,
   cannot tell the defect from correct behavior, or its fixture does not
   set up the condition (fix the test). Ask the same of a whole gate phase
   before crediting it as coverage: a phase that would pass identically
   against the pre-change code proved zero coverage of the change, however
   green it is. Discrimination is proven by a planted violation or a
   mutant only where blast radius asks for it, not because a test passed.
5. If you cannot get RED for the right reason, the test is wrong or the
   contract is wrong. Fix the test or revisit the spec.
6. Update the spec §10 (Test mapping) row: status `red`. A tester's RED
   spawn stops here and hands back (`tester.spawn-scope`).

**Inherited suites: prove RED by mutation where the blast radius asks.**
A suite you inherited green, authored without test-first, is untrusted:
you have never watched it fail. Before you rely on a test over high
blast-radius code, reintroduce in the production code the historical
defect it claims to guard against, confirm it fails for *that specific
reason*, then revert. Which code earns this is
`test-first.proportionate-checks`; the mutation pass runs once per spec,
after its last increment (`delegation.mutation-at-end`).

Two corollaries decide whether a mutation result can be read at all.
First, confirm the mutant actually rebuilt before believing it survived:
a toolchain that caches compiled artifacts on a cheap staleness check can
satisfy that check with an edit of the same size made in the same second,
and then runs the *old* artifact: a survived mutation that was never
executed. Second, a check that claims **exact** membership (an allow-list
of hosts, roles, scopes, media types, extensions, flags) needs a mutant
input that is a strict prefix-extension of an allowed value and one that
is a strict suffix-extension. Without both, the suite cannot tell an
exact comparison from a relaxed one, which is precisely the mutation an
attacker would make.

### GREEN — minimum behavior, integrated

One `implementer` builds the increment and keeps its context warm for the
whole increment, in one session: a fresh worker taking over mid-increment
re-reads the same code and writes it to the cache again, and a cache write
costs about 40 cache reads, so the handoff costs more than it saves.

1. Add the minimum *new behavior* the increment's contracts ask for,
   minimum in behavior rather than diff size, integrated into the file's
   existing design per `skill.holistic-editing`. Unrelated fixes are
   filed as their own increment (its scope rule).
2. Run the evidence: the RED tests pass, each declared `Run:` produces
   its expected result, each covered check still passes.
3. When the increment is done, run the tests that cover the files you
   changed, once (`delegation.tip-cadence`). A new green that turns another green
   red is a regression and must be addressed before proceeding.
4. Update the spec §10 row: status `green`, and record each `run`
   result on its Check line once the spec is live.

### REFACTOR — integrate cleanly, with the evidence still green

1. Look at the code you just wrote and the code around it.
2. Remove the duplication your change introduced, delete the branch it
   made dead, fix the names and docstrings it made wrong, move code to
   the right module. This is the integration step: when it is done, the
   file should read as if the requirement had always existed, with no
   visible seam. See `docs/graph/skills/holistic-editing.md`.
3. Re-run the test the refactor could break; it stays green.
4. On a pure addition to green fields the refactor may be trivial, and
   nothing is restructured for ceremony. When you touched existing code,
   an additive-only diff that left duplication or dead code behind is an
   incomplete increment, not a small one.

### COMMIT — record the increment

1. **Review first.** Hand the diff the implementer reviewed itself, its
   evidence and the §9 row to `reviewer`. For governed work stage only the
   candidate in its owning checkout. Use the full `git write-tree` ID for
   `--revision` on each independent brief and verdict. Land that exact
   tree. Recheck a changed candidate. A Critical or Major finding goes
   to the owner of its cause (`protocol.recover`): for the code, a fresh
   `implementer` spawn briefed with the finding and the diff, and a fresh
   `reviewer` checks the fix diff and the assumptions it touched
   (`delegation.continuation`). The gate-failure count is
   `protocol.recover`'s: a gate red twice on the same increment reopens
   `grill` and re-slices.
2. Run the increment's named gate from grill.md §9:
   `docs/graph/protocols/verify.md` owns that per-increment cadence, and
   the full verify pass still runs before close-out and deliver.
3. The session appends to grill.md §15 (Changelog): increment title,
   spec contracts covered, files touched, tests added (or the evidence
   cited instead), gates run with their outcomes, and the cycle's
   `spawn_id`s in the order issued.
4. The spec's §10 (Test mapping) carries the actual test names and
   file paths: the tester wrote the rows at RED, the implementer set
   them `green`. **The spec's status advances in this same change**
   (`verify.status-evidence`): a `draft` spec turns `active` with its
   first RED, or, when it owes no new test, in the change that lands its
   first increment's recorded evidence; the last contract to show its
   evidence marks it `implemented`.
5. Library idioms this increment taught, and any durable tool it built,
   are named in the worker handbacks; the close-out librarian persists
   them (§3.7/§3.8).
6. Commit in the repository that owns the change. Name every contract
   slug the change implements in the GREEN subject:
   `feat(<scope>): <CONTRACT_SLUG>[, <SLUG>…] — implements SPEC-NNNN`
   or `fix(<scope>): <bug slug> — fixes SPEC-NNNN`.
   In an umbrella, `cycle.py` combines the current branch histories of
   the root and its immediate project repositories. Each repository
   contributes its own commits. Scratch directories and linked directories
   contribute none.

### Removing a test that catches nothing

A test catches nothing when `docs/graph/worth-check.py` flags it or the
spec's mutation pass reports it `survived-all` (`delegation.mutation-at-end`).

- **Inside the unit of work that wrote it**, the class of worker that wrote
  it (`tester`, or `implementer` on the merged path) removes it before
  delivery and writes `removed: <reason>` after the status of its §10 row.
  When it was a contract's only evidence, the architect settles that
  contract's kind again, with the tester's challenge where a tester is engaged.
- **An older test** (from an earlier delivery, a graft baseline, or the suite
  before the method) stays until the owner confirms its removal in the chat
  with a reply that names it (kernel §4). `python3 docs/graph/worth-check.py
  --removal-list` prints the numbered batch to confirm; the work that does not
  depend on that removal goes on.
- **A reopened spec** lists its baseline tests for the owner's confirmation
  within that work (`--removal-list --spec SPEC-NNNN`): clean as you touch.
- **Three kinds wait for a decision of their own**: a test whose §10 origin is
  `bug`, a security control, and a test no §10 row maps. A security control
  that kills no mutant is a finding for `security` (the control does not bite),
  answered by making it bite.
- A failing test is never removed because it exposes inconvenient behavior.
- Graft and grow leave every test in place.

## Per-language choice of test framework

The first time a test is owed in a project, the framework is
chosen and wikified. Subsequent increments use the same framework.

Choice criteria:
- Official or near-official for the language's ecosystem.
- Fast feedback (unit tests in seconds, not minutes).
- Good failure messages (the test failure tells you *what*
  changed).
- Support for fakes, fixtures, parametrization, and the test
  levels in `docs/graph/skills/test-first.md`.

The choice is recorded as an ADR.

## Existing code — characterize where behavior is uncertain (`test-first.characterize-first`)

Before you change legacy or adopted code, ask whether the behavior your
change depends on is understood and protected: by an existing test that
actually asserts it, a documented contract, a trace, a reproducible
workflow. Where it is, that evidence is the safety net; nothing new is
written.

Where it is not, and being wrong about it would hurt someone, pin it
first, with the cheapest instrument that will still be there when you
need it: an observation or reproduction recorded in the hand-back for a
one-off change, a **characterization test** when the uncertainty is
material and the code will keep changing. A characterization test pins
what the code does *today*, bug included, and passes on its first run
(it describes reality). Name it so no one mistakes it for a correctness
claim (`characterizes_…`, not `should_…`), and note in its docstring any
behavior you believe is wrong, linking the grill.md item that tracks
fixing it, so observed behavior is never promoted to approved behavior by
accident. When your change then makes it fail in exactly the way you
intended, that failure is your RED, and the cycle resumes.

## Bug fixes (`test-first.known-bug`)

A bug is, by definition, a spec the codebase failed to honor (or a
missing spec). Read the spec: if the contract that was violated is
missing, the spec was incomplete; run `specify` first to add or revise
it. A contained defect uses the reproduction as its contract.
The proof follows how the bug was found.

1. **A check exposed it.** For a shipped defect, have the independent tester
   verify that it reproduces the failure and keeps the regression covered.
   If a one-off run exposed it, retain a regression test under step 2.
   The test, gate or recorded workflow that
   uncovered the bug has already shown it can see the bug: it is the
   bug's acceptance check and its ONLY one. It stays exactly as written,
   carries no marker that expects its failure, and no second test is
   written for the same failure. The session records the bug in grill.md
   §12, names it in the delivery and tells the owner, dispatches
   `implementer` to fix it, then re-runs that same check. An operations or
   verification pass is the exception: it root-causes and lists the bug and
   waits for the owner's go-ahead before any fix (`tester.bug-fix-loop`).
   Until the fix lands, the red is declared in the delivery as WIP with its
   failure record (`protocol.deliver`), never hidden.
2. **It escaped**: it had shipped, or an increment had been accepted with it. Name the requirement it broke, the root cause, and why
   the existing checks missed it. The independent tester reproduces it
   before the fix, including on the contained lane. Keep regression protection
   for shipped defects and verify it passes after the fix. Choose under
   `test-first.proportionate-checks`, cheapest first: correct, extend or
   parameterize the check that should have caught it; strengthen a
   structural guarantee when that suffices for an unshipped defect, or
   write the regression test, RED first. Several
   manifestations of one root cause are covered at the enforcement point
   they share, plus each integration boundary the shared check cannot see.
3. **Out-of-scope bugs found on the way** are recorded with their evidence,
   the contract they break and the proposed fix (grill.md §12), and fixed
   only once authorized; a fix in another place still owes its own evidence.
4. **Regression protection outlives the fix** while its contract stands,
   because deleted protection is how regressions return. Consolidation may
   merge a regression test ONLY into a named survivor that still fails if
   the bug returns (`suite-design.shrink`); its removal is
   the owner's decision.

## Refactoring (no behavior change)

A "pure refactor" (same behavior, different shape of code) is Path A:
1. The existing evidence must pass before you start.
2. You do not write a new test (no new behavior to author).
3. You change the code.
4. The existing evidence must still pass.
5. If any existing test breaks, classify it (`verify-disagreement`):
   either (a) you changed behavior accidentally and must roll back, or
   (b) the test was testing implementation rather than behavior, and
   either the test is wrong (a question for the next tester spawn; the
   implementer never edits it, `delegation.green-self-test`) or the
   refactor is changing the spec (back up to `specify`).

## Migration safety gate

Before any framework, ORM, or runtime **major-version** migration,
confirm the change is observable. "No migrations tool and no tests,
with the schema driven only by the ORM's auto-DDL" is itself a
**blocking** finding that must be closed first, with a behavior baseline
or characterization over the behavior the migration can change (see the
inherited-suites rule under RED), because a migration run against an
unguarded schema is an unverified change waiting to surface in
production.

## Exceptions to RED-first

An increment whose evidence is an existing check, a run or a review is
the ordinary case, not an exception. The exceptions are increments that
owe a test but cannot see it fail first, recorded in grill.md §9 with a
rationale and a date (on the T2 contained lane, in the why-record instead):
- **Throwaway prototypes** to learn about a library or approach.
  Mark the code clearly and keep it out of the main branch: it has no
  evidence behind it.
- **A contract only a deployed build can observe**, with no in-process
  harness or local stack and a deploy that is expensive: the RED runs once
  against the live pre-fix build and the choice between a deploy per
  increment and a single deploy is explicit. The procedure, with the
  exceptions it names for contracts that can fail only after an earlier
  deploy, is the seed's suggested skill
  `skill-corpus/deploy-gated-red-green.md`, which grow seeds into a plant as
  `docs/graph/skills/deploy-gated-red-green.md`.

## Exit conditions

- Every `test` contract of the increment has a passing test, every `run`
  contract its recorded result, every `review` contract its confirmation,
  and every `covered` contract its check still passing; its targeted
  tests pass. The cross-cutting gates and the full suite run once, when
  the batch is done (`delegation.tip-cadence`).
- The increment's named gate ran; the full `verify` pass ran before
  close-out, recorded in the runbook by whoever ran it.
- The review is clean (no Critical or Major open).
- grill.md §15 carries the increment with its `spawn_id`s; spec §10
  carries the tests; the spec's status is `active` (or `implemented`
  when every contract shows its evidence); `spec-lint.py` and
  `grill-lint.py` exit 0.
