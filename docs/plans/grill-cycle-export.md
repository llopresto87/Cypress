# grill.md: Plan of Record: the data-only cycle export for the workspace

## 0. Metadata
- Project: CYPRESS seed
- Feature or goal: give the CYPRESS Workspace the cycle statuses that can be read without running a plant's code or git, from the same decision code as `cycle.py`, and say "unavailable" for the rest
- Date: 2026-12-07
- Owner: the steward
- Tier: T2. Protocol: `protocol.grill`; this plan is the record of what lands and why
- Current phase: increment 1 is implemented and green; the release pass is owed at the end of the round that carries it
- Related files: `tools/cycle.py`, `tools/cycle-export.py`, `tests/test-cycle-export.sh`, `tests/fixtures/cycle-export/compare.py`, `tests/run.sh`, `tools/gate-registry.py`
- Related documentation: `docs/plans/workspace-implementation.md` (the gap this closes: "authoritative cycle readiness/acceptance ... unavailable")
- Related ADRs: [ADR-0038](../decisions/adr-0038-the-workspace-reads-the-cycle-through-a-data-only-export.md); [ADR-0003](../decisions/adr-0003-enforcement-layering-honesty.md)
- Related specs: [SPEC-0027](../specs/SPEC-0027-cycle-export.md); [SPEC-0005](../specs/SPEC-0005-cycle-economy.md)
- Related libraries: none (stdlib Python and bash)
- Baseline: 9.2.1 (`1a5aea0`); `bash tests/run.sh` green except the untracked draft SPEC-0006-release-documentation, which this plan does not touch

## 1. Artifact Discovery
- Existing files inspected: `tools/cycle.py` (the `Cycle` class, `state()`, `report()`, `acceptance_holds()`, `design_hold()`, the readers); `templates/knowledge-graph/grill-lint.py` (`increments`, `plan_graph`, `ledger_target`); `tools/source_paths.py` (`open_dir`, `open_regular`); `tests/test-cycle.sh` and `tests/fixtures/cycle/`
- Existing docs inspected: `docs/plans/workspace-implementation.md` (handoff, "Canonical readiness..." paragraph, W04 row); `docs/specs/SPEC-0005-cycle-economy.md`, `SPEC-0010-spec-conversion.md` (shape of a seed-side tool's spec)
- Existing tests inspected: `tests/test-cycle.sh` (X508 to X989)
- Existing specs inspected: SPEC-0005, SPEC-0011
- Existing architecture signals: `grill_lint()` loads the plant's engine first; `Cycle.__init__` runs `git rev-parse`; `_read_commits` runs `git log`; `design_basis`, `sheet_problems` and `test_owner` read specs and build sheets and import `brief.py`; `acceptance_holds` runs `git diff`
- Libraries already wikified: none
- External sources downloaded: none
- Constraints discovered: a hold condition of `delegation.waves` 1 to 3 depends on the plan, the batch record and the question files only, so it is readable without git; "held" for an increment that has not landed is a different statement and needs git

## 2. Shared Understanding
The workspace must show what a plan and its record say about a build cycle from a plant it does not trust. Any status it shows must come from the code the report uses, or be named unavailable.

| Requirement | What it settles | Where it lands |
|---|---|---|
| R1 | the report and the export share one parser and one hold function | increment 1 |
| R2 | no status that needs git is estimated | increment 1 |
| R3 | reads confined under the plant root, no plant code, bounded, no writes | increment 1 |

Success means: X1000 to X1006 green with `tests/test-cycle.sh` unchanged. Out of scope: readiness (needs landed), acceptance, design readiness and token usage.

## 3. User Goal
- Primary user: an owner reading a plant in the CYPRESS Workspace
- Primary outcome: the unruled questions, the hold each increment is under and the RED files that moved, shown from the plant's own records
- Job to be done: tell what is blocking the cycle without running the plant's tools
- Acceptance criteria (link to spec §9): SPEC-0027 AC-1 to AC-3
- Non-goals: a second readiness calculation; running git; reading specs and build sheets

## 4. Operating Constraints
- Technical: stdlib Python ~~3.14~~ (the embedded copy the workspace runs needs 3.10 or newer; see §15, 2026-12-07 second entry); the export is seed-side and never placed in a plant
- Compatibility: `cycle.py`'s output and records are byte-identical to before (X508 to X989)
- Security and privacy: no write, no subprocess, no network, no following a link, bounded reads
- Performance: the read budget is 24 MiB and the document at most 256 KiB
- Operational: the workspace locates a trusted copy of the tool (SPEC-0027 §11)
- Time and release: the version bump and CHANGELOG entry belong to the round's one release pass, not to this plan

## 5. Options Considered
| Option | Pros | Cons |
|---|---|---|
| A. A second reading of the plan and record inside the workspace | no Python | two decision codes that drift |
| B. Call `cycle.py` in the plant | complete | runs plant code and git |
| C. A seed-side export over `cycle.py`'s own parsers and hold function | one decision code; confined; honest about gaps | covers fewer statuses |

## 6. Decisions
| # | Decision | Reason | Refutation |
|---|---|---|---|
| 1 | Option C | the only one that is both confined and not a second calculation | could-not-refute |
| 2 | statuses needing git, specs or `brief.py` are `unavailable` with a reason | an approximation reads as a status | could-not-refute |
| 3 | the export is not installed into plants | a plant's copy is plant code | could-not-refute |

## 7. Data Contracts
The document is `cypress.cycle-export/1`, SPEC-0027 §6.

## 8. Risks
- A null `ruling_hold` read as ready: SPEC-0027 §6 says it is not, and §11 carries the open question for the workspace.

## 9. Implementation Plan

### Increment 1 — the data-only cycle export
- Spec contracts: SPEC-0027/CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT, SPEC-0027/CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS, SPEC-0027/CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT, SPEC-0027/CYCLE_EXPORT_RUNS_NO_PLANT_CODE, SPEC-0027/CYCLE_EXPORT_IS_BOUNDED, SPEC-0027/CYCLE_EXPORT_WRITES_NOTHING, SPEC-0027/CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES
- Files touched: `tools/cycle.py`, `tools/cycle-export.py`, `tests/test-cycle-export.sh`, `tests/fixtures/cycle-export/compare.py`, `tests/run.sh`, `tools/gate-registry.py`
- Tests to write (RED): tests/test-cycle-export.sh::X1000 to X1006
- Rollback path: revert the commit; `cycle.py`'s behavior is unchanged by the refactor
- Effort: medium
- Phase: GREEN
- Depends on: none

## 10. Verification Plan
`bash tests/test-cycle.sh` (unchanged), `bash tests/test-cycle-export.sh`, `python3 tools/gate-registry.py --lint`, `python3 tests/seed-lint.py`, then `bash tests/run.sh`.

## 11. Open Questions
See SPEC-0027 §11.

## 12. Done Criteria
- [x] X1000 to X1006 green and the cycle driver's cases unchanged
- [ ] the round's release pass records the version bump and this entry

## 13. Rollback
Revert the commit.

## 14. Recommended Next Step
The round's release pass, ~~then the workspace calls `cycle-export.py` for its Development view~~ (done in 4469cae; see §15).

## 15. Changelog
- 2026-12-07 steward: plan created with the export built; the independent tester's read of X1000 to X1006 is open. Text for the release entry, to be written by the round's release pass: "`tools/cycle-export.py` prints the git-free part of the cycle's state as one bounded JSON document for a reader that must not run a plant's code; it shares `cycle.py`'s parsers and hold function, lists landed, ready, in-flight, waits, expected-red, design readiness, acceptance and usage as unavailable, and is seed-side only (SPEC-0027, ADR-0038)."
- 2026-12-07 steward: the workspace's Cycle readiness view (commit 4469cae) calls `cycle-export.py` from an embedded copy; the §14 next step "the workspace calls `cycle-export.py`" is done. The release pass is still owed.
- 2026-12-07 steward: the Python floor in §4 is struck through. The workspace runs the embedded copy under Python 3.10 or newer; the export's output was byte-identical on 3.10, 3.11, 3.12 and 3.14 and the tool does not import on 3.9. The seed's own tools keep their 3.14 floor.
