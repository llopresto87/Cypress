---
name: release
description: Run a numbered, resumable acceptance round across a multi-component delivery, from preflight and secured release branches through one measured baseline, measure-then-generate package regeneration and an independent adversarial re-check, to a three-state gate and a three-state verdict, leaving signing to the receiving authority. Invoke when a formal acceptance package must be issued or re-issued.
id: skill.release
tier: 2
kind: skill
title: release, the numbered and resumable acceptance round for a multi-component delivery
owns:
  - release.round-phases
  - release.measure-then-generate
  - release.three-state-gate
  - release.three-state-verdict
requires:
load_when:
  - "run the acceptance round for the delivery"
  - "regenerate the acceptance package after the baseline moved"
  - "resume the blocked release round"
  - "formal acceptance package for the receiving party"
prevents: An acceptance package carries figures measured on a version that no longer ships, a generator vouches for its own output, an unreadable baseline is reported as merely incomplete, and the producing side signs the release.
est_tokens: 5048
---

# Suggested skill: release

> Optional procedure — **a template**. A numbered, resumable acceptance round
> across a multi-component delivery: re-measure after the baseline moves,
> re-issue the formal acceptance package from the measured values, have an
> independent reader re-check every statement, close with a report. The round
> produces evidence; signing, declaring conformity and authorising the release
> stay with `<RECEIVING_AUTHORITY>` (phase 7). **Composes**
> `core/method/release-posture.md` (what the round measures against) and
> `agents/12-devils-advocate.md` (phase 6's reader) by reference. What it adds
> is the numbered, resumable round itself: the measure-then-generate ordering,
> the three-state gate, and the three-state verdict.

**Instantiate by supplying:** `<COMPONENTS>` and each one's base reference,
`<BASELINE_ARTIFACT>`, `<PACKAGE_TEMPLATES>` and their placeholder convention,
`<ACCEPTANCE_ENVIRONMENT>`, `<GATE_SCRIPT>` and its three outcomes,
`<RECEIVING_AUTHORITY>`, the two identifier schemes (jointly agreed, which
stays; internal, which is stripped), and `<PACKAGE_LANGUAGE>`.

**Language.** The round's own working record — the baseline, the gate output,
the report — is written in the plant's `deliverable_language`
(`core/method/vcs-posture.md` §4, which also gives the default when none is
declared). `<PACKAGE_LANGUAGE>` is a separate parameter and governs only the
deliverable package of phase 5, because the language a receiving party accepts
a document in is a property of the agreement, not of the procedure: a round run
in one language may have to hand over a package in another. Where a project
declares a deliverable language of its own, that declaration supplies
`<PACKAGE_LANGUAGE>`. Nothing in the procedure depends on the language of either —
the phases, the gate's three outcomes, and the verdict's three states are the
same in any language, and a term that has no clean equivalent is carried in the
original with a gloss on first use rather than translated into a near-miss.

## When to apply

- A delivery spanning several independently versioned components must be
  handed to a receiving party with a formal acceptance package.
- The baseline has moved since the last package was issued, so every figure in
  it is now a claim about a version that no longer ships.
- A previous round was blocked or partially completed and must resume without
  re-running what already held. Rounds are **numbered**; a round is resumable
  by number, and its phases are re-enterable.

## Running the round: stop early, write late, and file the evidence

**Early stop, late write.** The first phases (preflight, branches, baseline)
stop and write nothing on a failure, because upstream there is nothing to tell
yet. The last two (adversarial re-check, close-out) never stop before writing:
an unproven statement found in the re-check does not stop the chain, and
close-out writes the report FIRST and gates AFTER, because stopping without
the report throws away exactly the work the round was run for.

**State files and attachments.** Each phase leaves one state file, and a state
file ASSERTS the phase's outcome, so only one per phase may exist. An
attachment is the EVIDENCE the outcome was read from (test output, the scan
summary, the document checker's report), named with the phase prefix, and
with the commit when a phase is redone on another baseline, so a second run
does not overwrite the first. An outcome without its attachment is a figure
nobody can trace. A FAILED phase writes no state file: it is retried, not
resumed, and a state file written after a failure asserts a measurement that
did not happen. It does write its attachments, because they explain why. The
report is the exception, because it asserts the round's conclusion, and a
blocked round's conclusion is that it is blocked. A resumer reads the report's
verdict, not a count of state files.

**Invocation.** Name the round explicitly when resuming or running a single
phase. A dry-run mode runs only the preflight and lists the chain and the
round it would open. Computing "the next round" from an empty round folder
reopens round 1, so always pass the round.

Observed in practice over the first rounds of one delivery.

## Phase 1 — Preflight

**Gate: every component in scope is clean, remote-aligned, and on a recorded
reference; the auxiliary toolchain is confirmed present.**

- Each of `<COMPONENTS>` is in a known-clean, remote-aligned state on an
  **explicit, decided-and-recorded** reference.
- **Each heterogeneous component releases from its own reference.** They
  release on different cadences; a single shared branch name resolves to
  different content per component and hides that it did.
- **The per-component choice of reference is itself a decision that determines
  what ships**, so it is written down rather than silently inferred from
  whatever is checked out.
- **The auxiliary toolchain the later phases need is confirmed present now** —
  document rendering, checksum tooling, the scanner, the gate interpreter.
  Discovering a missing tool after measurement, testing, and scanning have
  already run is the specific failure this step exists to prevent: the cost is
  not the install, it is re-running everything upstream of it. The preflight
  checks the rendering toolchain before branches, tests and scans run.
- **A tool that returns without working passes a check without checking.**
  Observed in practice: on Windows, an office suite's GUI-subsystem binary
  detaches, converts nothing and returns an empty exit code; call the suite's
  console launcher, and confirm a conversion by its output file.
- **A document generator that stops on a missing required asset is right to
  stop.** A document without the required brand asset opens perfectly and
  passes every structure check, so the stop is the only check that sees it.
- **Run the round from the repository that owns its agents.** Agents defined
  in a nested repository are invisible to a session rooted above it.

## Phase 2 — Release-branch preparation

**Gate: a secured release branch per component, secrets-scanned before use.**

A release branch is the branch, or the equivalent reference in the
component's version control, that this round builds its release on.

- Create the round's release branch per component from the reference phase 1
  recorded, named for the round.
- **Build only on a secured release branch.** A branch is secured once this
  round has created it from the recorded reference and its secrets scan has
  passed, with both facts in the round's record. At an existing branch without
  that record, usually one left from a previous round, stop: it carries that
  round's state, and building on it silently mixes two baselines. A resumed
  round continues on the branch it secured.
- **Run a secrets scan before anything else touches the branch**, with the
  null-result control `protocols/verify.md` requires of a clean scan.
  `core/method/secrets-posture.md` owns what a hit means and the order of
  remediation.

## Phase 3 — Baseline measurement

**Gate: one measured-facts record across the scope, provenance-consistent and
security-scanned.**

Build **one** `<BASELINE_ARTIFACT>` — versions, identifiers, checksums —
covering the whole scope. One record, not one per component and not one per
document.

**The release's own immutable identifier is supplied as an input to this
phase.** Resolving to "the latest built" instead of "the named release"
silently measures the wrong artifact and produces a baseline that is
internally consistent and about the wrong thing.
`core/method/release-posture.md` (`release-posture.artifact-identity`) owns
why identity is immutable. The release tag is a mandatory input: without it,
an image inspect resolves the floating tag and measures a valid identifier of
the wrong image.

- **Every measurable quantity carries a declared state**: measured; carried
  over, with the source commit; or not measured. The writer refuses a
  carried-over value without its source.
- **Two write paths, kept separate.** Measurements go in with their state.
  Bare facts about the release built now (tag, image id, revision, build
  date) go in by direct assignment, because "carried over" on an image id
  would say an old image was installed under the new label.
- **Re-measure at measure time what an earlier phase recorded** (the commit,
  the clean-tree flag): an earlier file is a snapshot, not a source.
- **Enumerate the components from the deploy descriptor**, never from a prose
  table. A count different from the expected one means the descriptor changed
  or the parser is wrong; never "correct the expected number".

## Phase 4 — Acceptance verification

**Gate: none — this phase is deliberately not a hard gate.**

- An item **not yet measurable** is marked with its own explicit **"not
  measured"** state — neither pass nor fail — and the round proceeds. Blocking
  the round on an unmeasurable item converts a known gap into a stall and
  tempts someone to record a pass.
- **Whatever this phase measures is written into the same
  `<BASELINE_ARTIFACT>` from phase 3.**
- **This ordering is load-bearing.** Running acceptance testing *after*
  document generation produces documents whose figures are never updated,
  because nothing routes the test facts back into them (observed: with
  acceptance last, the entries that originate on site stayed empty for two
  rounds). Measure, then generate — in that order, every round, so "every
  figure comes from the baseline and no later phase rewrites it" stays true.
- **A phase that runs and writes the literal "not measured" differs from a
  skipped phase** that leaves placeholders behind.
- **An entry without its evidence artifact** (a screenshot, a record) is
  asserted, not verified. A negative proof (an attempt to reach an internal
  port from outside that MUST fail) is part of the check, and one never made
  is not a verification. A client's promise stays not measured until it is
  seen, and a partial result is never marked positive because the rest "will
  be done next week".
- **Two records, two readers.** The baseline carries the outcome the package
  cites; the acceptance record carries the checklist, the evidence and who
  was present. Writing only one leaves either an empty package or an
  untraceable figure.

`<ACCEPTANCE_ENVIRONMENT>` is named in the instantiated page, along with what
it does and does not reproduce.

## Phase 5 — Package regeneration

**Gate: no placeholder token survives into any rendered output, verified
independently of the generator.**

- Regenerate **every** deliverable document from `<PACKAGE_TEMPLATES>` in
  `<PACKAGE_LANGUAGE>`, using
  **only** the measured baseline's values.
- **Fill every figure by substitution.** A hand-edited figure is a figure with
  no provenance, and it is always the one that turns out to be stale.
- Verify the rendered output **independently** — a separate check that no
  placeholder token remains, not the generator reporting on itself.
- **Substitute into COPIES of the templates in the round folder**, never in
  place: substitution in place consumes the placeholders, so the next round
  has nothing to substitute and a template-coverage guard fails from then
  on. Two rounds give two packages.
- **Read the state before the value**: a value read without its state is how
  a missing measurement becomes a figure. A carried-over entry cites its
  source commit in a fixed form. A not-measured entry is written literally and
  listed under "evidence still to obtain", never as zero, a dash or "in
  progress". Only date formatting may change a value.
- **Reuse the readiness function's list** for the missing-evidence section; a
  list recomputed by hand diverges.
- **A document's title and code come from the generator's manifest.** A
  document missing from it stops and asks: deducing them from the file name
  gives a document another document's header. An internal-copy marker belongs
  to exactly the documents meant to carry it.
- A duplicated convenience copy for recipients is **explicitly marked
  non-authoritative** in the copy itself, so that a stale duplicate cannot be
  mistaken for the record.

## Phase 6 — Independent adversarial re-check

**Gate: every statement re-checked against raw sources by a reader who did not
author the documents.**

This phase is `agents/12-devils-advocate.md`, used as-is; read that file
before running the phase. In this round its primary sources are the measured
baseline, the component references and the scan output, opened directly by
the reader.

The round adds the record, not a new verdict vocabulary: **findings persist
and are tracked open/closed across rounds**, by round number. A finding that
was open in the previous round and is not addressed in this one is carried
forward as open.

- **The reader receives paths**, never the writer's report or a summary: a
  summary decides what deserves attention.
- **Each finding records** its id, severity, document, line, the EXACT QUOTE
  (never a summary), the opposing evidence with file and line, and the
  reference it breaks.
- **Severity grid.** C: violates a non-derogable obligation or gate. A: a
  missing or inconsistent control. M: a threshold below standard, or a weak
  process. D: incomplete traceability with no technical impact. An
  unverifiable claim about a critical guarantee is graded by what is missing,
  not filed as D for convenience.
- **Check first the claims the project already got wrong once**: component
  counts against the descriptor, test figures against their artifacts, a
  scan verdict against BOTH summary fields when they can disagree, image
  identifiers against an inspect run now, commit ids against the release
  branch, problem states against the register.
- **Not a finding**: style; a not-measured entry declared as such; a
  carried-over entry with its source.
- **Close a finding when the EVIDENCE changes**, not when the sentence does.
- **A reader denied editing tools can still write through a shell.** The
  prohibition on fixing is an instruction; the guard is that someone reads
  the findings.

## Phase 7 — Close-out and report

**Gate: `<GATE_SCRIPT>` has run, its output is filed, and the report exists.**

**The report is written every time — including when the round is blocked.**
Its job is to state the conclusion, not merely to gate. A blocked round with
no report leaves the receiving party with silence, which they will read as
either progress or failure, and both readings are guesses.

**The readiness evaluation is mechanical, not prose.** `<GATE_SCRIPT>` is a
script whose exit code carries the outcome, by the durable-gate exit grammar
`skills/toolcraft/` owns (observed: a readiness function that returned a list
and set no exit code meant the declared block existed nowhere executable). It
evaluates the baseline and returns **exactly one of three outcomes**:

| outcome | meaning |
|---|---|
| complete | every required item is measured and passing |
| incomplete | named reasons, item by item |
| **not adjudicable** | the round cannot even be judged — e.g. a baseline that is missing or unreadable |

The third state is the one most gates lack. Without it, an unreadable baseline
is reported as "incomplete", which says the round was judged and fell short —
a different and false statement. `<GATE_SCRIPT>`'s **own output is filed as
the evidence the report's verdict is read from**, so the verdict is traceable
to a machine result rather than to the author's reading of one.

**The round's verdict is likewise exactly one of three states:** ready · ready
with reservations · not ready. An item marked "not measured" in phase 4 counts
as **neither compliant nor non-compliant**, and the verdict says so rather
than resolving the ambiguity in either direction. The conditions are exact:

| verdict | condition |
|---|---|
| ready | no reason from the gate, zero open findings, no failed phase |
| ready with reservations | everything measured, no critical or high finding; carried-over entries or medium findings remain |
| not ready | everything else |

The report's sections, in order: a summary naming the baseline used; findings
by severity; the verdict and the scan's exit code; why this verdict, one
reason per line, each with where the missing evidence will come from; open
findings; acceptance, entry by entry; the not-measured entries, counted
neither compliant nor non-compliant; the authority note.

**Version against round.** The version does not rise between rounds; the
round number and the issue date do, and the documents, the tag and the branch
cite one version string. The annotated release tag is placed at close-out, not
when the branch is created (the image identifiers do not exist yet then), and
its message cites the round, the baseline and the verdict. Close-out also
prepends a dated section to a series-level status file (baseline,
fingerprints, test results, verdict and scan exit code, findings, acceptance,
what remains), also when the verdict is not ready: the state files tell one
round, the status file tells the series. A convenience copy split by recipient
(for the receiving party, internal evidence) is a control, because internal
assessments and people's names must not be forwarded; it is non-authoritative
and loses to the round folder.

**Signing and release authorisation belong to `<RECEIVING_AUTHORITY>`**: a
**named, dated human decision on the receiving party's side**, recorded outside
this process's output. A round
that signs has quietly moved a decision from the party accountable for it to
the party producing the evidence for it.

**Red flags**, each a reason to stop and ask: "urgent, release now and fix
later"; being about to pass a skip flag, raise the blocking threshold, or
re-run the scan until it passes; being about to authorise a go-live or to
write that the receiving party accepted something; being about to change the
signature block (who authorises is the commissioning side's decision: report a
difference, do not interpret it).

**Identifier hygiene at the handover:** internal procedure-reference numbers
are stripped from anything handed to the receiving party; identifiers **jointly
agreed with them** stay. The instantiated page names both schemes explicitly,
because the distinction is not inferable from the identifiers' shapes.

## Reference files

- `core/method/release-posture.md` (artifact identity, readiness, and rollout
  ordering — what the round measures against)
- `agents/12-devils-advocate.md` (phase 6, used as-is)
- `core/method/secrets-posture.md` (phase 2's scan and what a hit obliges)
- `protocols/verify.md` (gate states, and the null-result control a clean scan
  owes)
- `core/method/incident-posture.md` (a carried-forward finding is a named
  residual with an owner and a trigger)
- `protocols/canonize.md` (what the round's durable facts owe the graph at
  close-out)
