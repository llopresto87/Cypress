#!/usr/bin/env bash
# grill-lint contract: plants one plan defect at a time on a valid plan and
# asserts the lint names it; then the fence rules, the --waves report
# (SPEC-0005 §6 "Wave report"), the seed ledger layout and external decisions.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/tests/helpers/lintcase.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

G="$TMP/docs/graph"
mkdir -p "$G/plans" "$G/specs" "$G/libraries" "$G/templates"
cp "$ROOT/templates/knowledge-graph/grill-lint.py" "$G/"
cp "$ROOT/templates/grill.template.md" "$G/templates/"
touch "$G/libraries/sqlalchemy.md"
printf -- '- **Status:** active\n\n### Contract: SUBMIT_VALID_FORM\n### Contract: REJECT_BAD_SCHEMA\n' \
  > "$G/specs/SPEC-0001-forms.md"

# The valid plan, inline form (it clears a ledger a previous case left).
# Arguments: DEP1=, DEP2=, NEXT= and "sub:<old>=<new>" edits.
write_plan() {
rm -rf "$G/plans/grill"
python3 - "$G/plans/grill.md" "$@" <<'PY'
import sys, re
from pathlib import Path
out = Path(sys.argv[1]); edits = dict(a.split("=", 1) for a in sys.argv[2:])
plan = """# grill — forms

## 0. Metadata
- Project: forms  - Date: 2026-09-09  - Spec: SPEC-0001

## 1. Artifact Discovery
- Existing files inspected: src/forms/handler.py
- Existing docs inspected: docs/graph/index.md
- Existing tests inspected: tests/test_forms.py
- Existing specs inspected: docs/graph/specs/SPEC-0001-forms.md
- Existing architecture signals: none — greenfield module
- Libraries already wikified: docs/graph/libraries/sqlalchemy.md
- External sources downloaded: none — nothing new
- Constraints discovered: none — see §4

## 2. Shared Understanding
Persist valid submissions; reject bad schemas with 422.

## 3. User Goal
- Primary user: operator  - Primary outcome: durable submissions

## 4. Operating Constraints
- Runtime constraints: python 3.12

## 5. Research Summary
- Wikified libraries (link to docs/graph/libraries/<name>.md): docs/graph/libraries/sqlalchemy.md

## 6. Decisions Made
| Decision | Evidence | Reversibility |
|---|---|---|
| Use the existing session factory | src/db.py | two-way |

## 7. Options Considered
- Raw SQL — rejected: duplicates the schema.

## 8. Architecture Plan
handler -> validator -> store

## 9. Implementation Plan

### Increment 1 — Validate schema
- Spec contracts: SPEC-0001/REJECT_BAD_SCHEMA
- Files touched: src/forms/validate.py
- Tests to write (RED): test_reject_bad_schema
- Behavior added: 422 on schema mismatch
- Gate: unit tests
- Rollback path: revert
- Effort: 1 cycle
- Depends on: DEP1

### Increment 2 — Persist submissions
- Spec contracts: SPEC-0001/SUBMIT_VALID_FORM
- Files touched: src/forms/store.py
- Tests to write (RED): test_submit_valid_form_persists
- Behavior added: durable store
- Gate: integration test
- Rollback path: revert; no migration
- Effort: 1 cycle
- Depends on: DEP2

## 10. Verification Plan
not applicable — the standard gates cover this plan.

## 11. Risks and Mitigations
| Risk | Probability | Impact | Mitigation | Verification |
|---|---:|---:|---|---|
| Session leak | low | high | context manager | test_store_closes_session; devils-advocate orchestrator.3: could-not-refute |

## 12. Open Questions
| # | Question | Why it matters | Current assumption | How to resolve | Owner | Pinned by |
|---:|---|---|---|---|---|---|
| 1 | Retention period? | compliance | 30 days | ask product | product | — |

## 13. Done Criteria
Both contracts green in CI.

## 14. Recommended Next Step
NEXT

## 15. Changelog
- 2026-09-09: grill pass; spawns orchestrator.1 (research-scout), orchestrator.2 (architect).
"""
plan = plan.replace("DEP1", edits.get("DEP1", "none"))
plan = plan.replace("DEP2", edits.get("DEP2", "increment 1 (schema validation); docs/graph/libraries/sqlalchemy.md"))
plan = plan.replace("NEXT", edits.get("NEXT", "Enter test-first for increment 1."))
for k, v in edits.items():
    if k.startswith("sub:"):
        plan = plan.replace(k[4:], v)
out.write_text(plan)
PY
}
# The ledger form: §9 becomes an index of rows, one file per increment.
write_ledger() {   # $1 = optional body override for increment 2's file
python3 - "$G/plans" "${1:-}" <<'PYEOF'
import sys, pathlib, re
plans = pathlib.Path(sys.argv[1]); override = sys.argv[2]
plan = (plans / "grill.md").read_text()
# Replace §9's inline increments with an index pointing at child files.
start = plan.index("## 9. Implementation Plan")
end = plan.index("## 10.")
inline = plan[start:end]
blocks = re.split(r"(?=^### Increment )", inline, flags=re.M)[1:]
(plans / "grill").mkdir(exist_ok=True)
rows = []
for b in blocks:
    n = int(re.match(r"### Increment (\d+)", b).group(1))
    title = re.match(r"### Increment \d+\s*[—-]?\s*(.*)", b).group(1).strip()
    slug = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    rel = f"plans/grill/increment-{n:02d}-{slug}.md"
    body = override if (override and n == 2) else b
    (plans / "grill" / f"increment-{n:02d}-{slug}.md").write_text(body)
    rows.append(f"| {n} | {title} | planned | `{rel}` |")
index = ("## 9. Implementation Plan\n\n"
         "| # | Increment | Status | Detail |\n|---|---|---|---|\n"
         + "\n".join(rows) + "\n\n")
(plans / "grill.md").write_text(plan[:start] + index + plan[end:])
PYEOF
}

# Every plan state and flag set the numbered cases lint is recorded, so X377
# can lint each again with and without --waves.
REC="$TMP/lint-records"
mkdir -p "$REC"
record_lint() {
  local d a
  d="$REC/$(printf '%03d' "$(ls "$REC" | wc -l | tr -d ' ')")"
  mkdir -p "$d/state"
  if [ -d "$G/plans" ]; then cp -R "$G/plans" "$d/state/plans"; fi
  if [ -d "$G/decisions" ]; then cp -R "$G/decisions" "$d/state/decisions"; fi
  : > "$d/args"
  for a in "$@"; do printf '%s\0' "$a" >> "$d/args"; done
}
lint() { record_lint "$@"; python3 "$G/grill-lint.py" "$@"; }
fails() { expect_rc 1 "$1" -- lint; }   # the lint exits 1 and names $1

# 1. clean plan -> PASS; --list prints the increment graph
write_plan
expect_rc 0 '2 Persist submissions  <- 1' -- lint --list
write_plan "sub:Increment 1 —=Increment 35d4 —" DEP2="increment 35d4"
expect_rc 0 '2 Persist submissions  <- 35d4' -- lint --list
write_plan "sub:Increment 1 —=Increment 35d4 —" DEP2="increment 35d"
fails 'increment 35d, which does not exist'
write_plan $'sub:- Depends on: none=- Depends on: none\n- Depends on: none'
fails 'is written twice'
write_plan $'sub:- Depends on: none=- Depends on: none\n- ~~Depends on: increment 9~~ (superseded)'
expect_rc 0 'grill lint: PASS' -- lint
# 2. forward dependency: increment 1 depends on increment 2
write_plan DEP1="increment 2"; fails 'increment 1: depends on increment 2, listed after it'
# 3. dependency on a row that does not exist
write_plan DEP1="increment 9"; fails 'increment 9, which does not exist'
# 4. blank Depends on
write_plan DEP1=""; fails 'increment 1: `Depends on:` is blank'
# 5. §5 silent about a library §9 depends on
write_plan "sub:- Wikified libraries (link to docs/graph/libraries/<name>.md): docs/graph/libraries/sqlalchemy.md=- Key findings: nothing new"
fails '§5: silent about docs/graph/libraries/sqlalchemy.md, which increment 2 depends on'
# 6. a library page the plan names does not exist
write_plan DEP2="increment 1; docs/graph/libraries/redis.md"
fails 'docs/graph/libraries/redis.md is named by the plan but does not exist'
# 7. an invented contract, and then the real contract has no increment
write_plan "sub:SPEC-0001/REJECT_BAD_SCHEMA=SPEC-0001/REJECT_EVERYTHING"
fails 'SPEC-0001/REJECT_EVERYTHING is not a'
fails 'contract REJECT_BAD_SCHEMA appears in no §9 increment'
# 8. §14 is a list
write_plan NEXT=$'- enter test-first\n- also refactor the store'; fails 'one action, not a list'
# 9. a blank §1 line
write_plan "sub:- Existing tests inspected: tests/test_forms.py=- Existing tests inspected:"
fails '§1: `- Existing tests inspected:` has no path'
# 10. [verify] in §9 fails; in §6 only warns
write_plan "sub:- Behavior added: durable store=- Behavior added: durable store [verify]"
fails 'increment 2: carries `[verify]`'
write_plan "sub:| Use the existing session factory | src/db.py | two-way |=| Use the existing session factory [verify] | src/db.py | two-way |"
expect_rc 0 'WARN §6' -- lint
# 11. a section left as the form's own prose is not populated
write_plan "sub:not applicable — the standard gates cover this plan.=Covered by the project's standard gates — see"
fails '§10: not populated'
# 12. --warn reports but exits 0
write_plan DEP1="increment 2"; expect_rc 0 '' -- lint --warn
# 13a. a §11 with no press verdict fails; an owner waiver passes
write_plan "sub:; devils-advocate orchestrator.3: could-not-refute |= |"
fails '§11: no risk carries a press verdict'
write_plan "sub:; devils-advocate orchestrator.3: could-not-refute |=; waived by owner 2026-09-09 |"
expect_rc 0 '' -- lint
# 13. a one-way or expensive decision with no press verdict fails (grill.press); a verdict,
#     an owner waiver, a superseded row, or a fenced example passes
ROW6='| Use the existing session factory | src/db.py | two-way |'
write_plan "sub:$ROW6=| Use the existing session factory | src/db.py | reversible now → one-way after the first release |"
fails '§6: `Use the existing session factory` (reversible now → one-way after the first release) has no press verdict'
write_plan "sub:$ROW6=| Use the existing session factory | src/db.py | reversible now → expensive after go-live |"
fails '§6: `Use the existing session factory` (reversible now → expensive after go-live) has no press verdict'
write_plan "sub:$ROW6=| Use the existing session factory | src/db.py; devils-advocate orchestrator.4: could-not-refute | one-way |"
expect_rc 0 '' -- lint
write_plan "sub:$ROW6=| Use the existing session factory | src/db.py; waived by owner 2026-09-09 | one-way |"
expect_rc 0 '' -- lint
mkdir -p "$G/decisions"; printf -- '- **Status:** accepted\n' > "$G/decisions/adr-0007-session-factory.md"
printf -- '- **Status:** accepted\n' > "$G/decisions/adr-0008-other.md"
write_plan "sub:$ROW6=| Use the existing session factory (ADR-0007) | src/db.py | one-way |"$'\n'"| Press result: ADR-0007 could-not-refute | devils-advocate orchestrator.4 | — |"
expect_rc 0 '' -- lint
write_plan "sub:$ROW6=| Use the existing session factory (ADR-0007) | src/db.py | one-way |"$'\n'"| Press result: ADR-0008 could-not-refute | devils-advocate orchestrator.4 | — |"
fails '§6: `Use the existing session factory (ADR-0007)` (one-way) has no press verdict'
rm -f "$G/decisions/adr-0007-session-factory.md" "$G/decisions/adr-0008-other.md"
write_plan "sub:$ROW6=| ~~Use the existing session factory~~ | src/db.py | ~~one-way~~ |"
expect_rc 0 '' -- lint
write_plan "sub:$ROW6=$ROW6"$'\n\n```\n| Decision | Evidence | Reversibility |\n|---|---|---|\n| Example | — | one-way |\n```'
expect_rc 0 '' -- lint

# 14. the ledger form lints clean, and --list resolves increments through the index
write_plan; write_ledger
expect_rc 0 '2 Persist submissions  <- 1' -- lint --list
# 15. an index row pointing at a file that does not exist
write_plan; write_ledger
rm "$G/plans/grill/increment-02-persist-submissions.md"; fails 'increment 2'
# 17. the required fields are enforced inside the increment's own file
write_plan
write_ledger "### Increment 2 — Persist submissions
- Spec contracts: SPEC-0001/SUBMIT_VALID_FORM
- Tests to write (RED): tests/test_forms.py::test_persist
- Rollback path: revert the commit
"
fails 'Depends on'
# 18. document order, not numeric: an appended out-of-number increment is valid
write_plan
python3 "$ROOT/tests/fixtures/grill/append_order.py" "$G/plans/grill.md"
expect_rc 0 '' -- lint
# 19. an index row may not point outside plans/grill/ (an absolute path)
write_plan; write_ledger
sed -i.bak 's#`plans/grill/increment-02[^`]*`#`/tmp/plans/grill/x.md`#' "$G/plans/grill.md" && rm -f "$G/plans/grill.md.bak"
fails 'points outside plans/grill/'
# 19b. ...nor beside the ledger inside plans/ (plans/other/grill/x.md)
write_plan; write_ledger
mkdir -p "$G/plans/other/grill"
cp "$G/plans/grill/increment-02-persist-submissions.md" "$G/plans/other/grill/"
sed -i.bak 's#`plans/grill/\(increment-02[^`]*\)`#`other/grill/\1`#' "$G/plans/grill.md" && rm -f "$G/plans/grill.md.bak"
grep -q '`other/grill/increment-02' "$G/plans/grill.md" || { echo "fixture: no increment-02 index row to repoint"; exit 1; }
fails 'points outside plans/grill/'
# 20. the index row's number must match the file it points at
write_plan; write_ledger
sed -i.bak 's/^### Increment 2/### Increment 5/' "$G/plans/grill/increment-02-persist-submissions.md" && rm -f "$G/plans/grill/increment-02-persist-submissions.md.bak"
fails 'index says increment 2'
# 21. an index row with extra columns and a markdown link still resolves
write_plan; write_ledger
python3 "$ROOT/tests/fixtures/grill/link_row.py" "$G/plans/grill.md"
expect_rc 0 '' -- lint
# 22. an orphan child under any name, at any depth
write_plan; write_ledger
mkdir -p "$G/plans/grill/2026"
cp "$G/plans/grill/increment-01-validate-schema.md" "$G/plans/grill/2026/inc-99.md"
fails 'inc-99.md is not indexed'
# 23. a decision cited by identifier must be filed; both filename forms resolve
write_plan "sub:| Decision | Evidence | Reversibility |=| Decision | Evidence | Reversibility | ADR |" \
           "sub:| Use the existing session factory | src/db.py | two-way |=| Use the existing session factory | src/db.py | two-way | ADR-0002 |"
fails 'ADR-0002 is named by the plan but is not filed'
mkdir -p "$G/decisions"
printf -- '---\nstatus: proposed\nstatus_date: 2026-09-09\nowner: architect\n---\n\n# ADR-0002: session factory\n' \
  > "$G/decisions/adr-0002-session-factory.md"
expect_rc 0 '' -- lint
mv "$G/decisions/adr-0002-session-factory.md" "$G/decisions/0002-session-factory.md"
expect_rc 0 '' -- lint
rm -rf "$G/decisions"
# 25. an increment heading outside §9 (well formed; only its place is wrong)
CHANGELOG='- 2026-09-09: grill pass; spawns orchestrator.1 (research-scout), orchestrator.2 (architect).'
write_plan "sub:${CHANGELOG}=${CHANGELOG}

## 16. Plan for a second spec

### Increment 9 — orphan
- Spec contracts: SPEC-0001/SUBMIT_VALID_FORM
- Files touched: src/forms/export.py
- Tests to write (RED): test_export_orphan
- Behavior added: export
- Gate: unit tests
- Rollback path: revert
- Effort: 1 cycle
- Depends on: none
"
fails 'outside §9'

# 24, 27-32. The fence rules (CommonMark): a fenced example is not the plan.
# Each snippet lints PASS; misreading its fence exposes a plan defect.
# fence_ok <s9|end> <snippet> [crlf]: place it before §10 or after §15.
fence_ok() {
  if [ "$1" = s9 ]; then write_plan "sub:## 10. Verification Plan=${2}## 10. Verification Plan"
  else write_plan "sub:${CHANGELOG}=${CHANGELOG}"$'\n\n'"$2"; fi
  if [ "${3:-}" = crlf ]; then
    python3 -c 'import sys,pathlib; p=pathlib.Path(sys.argv[1]); p.write_bytes(p.read_bytes().replace(b"\n", b"\r\n"))' "$G/plans/grill.md"
  fi
  expect_rc 0 '' -- lint
}
EX=$'### Increment 3 — example of the shape\n'
FENCE=$'```markdown\n'"$EX"$'- Spec contracts: SPEC-0001/EXAMPLE\n```\n\n'
fence_ok s9 "$FENCE"                                        # 24: not a third increment
fence_ok end $'## 16. Notes\n\n'"$FENCE"                    # 24: not outside §9
fence_ok s9 $'```markdown\n~~~\n'"$EX"$'~~~\n```\n\n'         # 27: ~~~ does not close ```
fence_ok s9 $'~~~markdown\n```\n'"$EX"$'~~~\n\n'              # 27: ``` does not close ~~~
fence_ok s9 $'````markdown\n```\n'"$EX"$'```\n````\n\n'       # 28: a shorter run does not close
fence_ok s9 $'```\n```python\n'"$EX"$'```\n\n'                # 29: an info string does not close
fence_ok end $'```markdown\n### Increment 9 — example, never closed\n- Spec contracts: SPEC-0001/EXAMPLE\n'  # 30: runs to EOF
fence_ok s9 $'```markdown\n'"$EX"$'```\n\n' crlf              # 31: CRLF lints like LF
fence_ok end $'```markdown\n## 9. Implementation Plan\nan example of the header, not the plan\n```\n'  # 32
echo "  cases 24, 27-32: a fenced example is not the plan — OK"

# 26. a field whose value is a fenced block is not blank
write_plan "sub:- Tests to write (RED): test_reject_bad_schema=- Tests to write (RED):
  \`\`\`bash
  pytest tests/test_forms.py::test_reject_bad_schema
  \`\`\`"
expect_rc 0 '' -- lint

# 13. no plan at all -> SKIP, exit 0
rm -rf "$G/plans/grill" "$G/plans/grill.md"
expect_rc 0 '' -- lint
echo "  cases 1-32 — OK"

# ---------------------------------------------------------------------------
# The wave report, `grill-lint.py --waves`. Every label runs through
# collect_case, so each shows its own result in one run (R0.3); the suite exits
# 1 at the end if any failed. Rows of a survivor keep their own label (R1).
# ---------------------------------------------------------------------------
SCHED="$ROOT/tests/fixtures/grill/scheduled_plan.py"
HEADER_3='waves: 3 wave(s), 5 increment(s) — a static schedule from §9; what is committed is not read'
WAVES_5='  wave 1: increment 1 (RED) Reject bad schemas
  wave 1: increment 3 (prose) Document the form
  wave 2: increment 2 (GREEN) Validate schema <- 1
  wave 2: increment 4 (RED) Persist submissions <- 3
  wave 3: increment 5 (GREEN) Store submissions <- 2, 4'
OVERLAP_1_3='^ *WARN §9 increments 1 and 3 may run together and both name tests/test_forms\.py( — .*)?$'
NOT_COMPUTED='^waves: not computed — §9 has dependency defects'

# run the tool unrecorded: WOUT holds stdout and stderr, WRC the exit status
wrun() { WOUT="$(python3 "$G/grill-lint.py" "$@" 2>&1)" && WRC=0 || WRC=$?; }
# the scheduled fixture plan, with KEY=VALUE edits (see scheduled_plan.py)
sched() { write_plan && python3 "$SCHED" "$G/plans/grill.md" "$@"; }
# checks on WOUT/WRC: each prints why and returns 1 when red
has()    { grep -qxF -- "$1" <<<"$WOUT" || { echo "no line '$1'"; return 1; }; }
has_re() { grep -qE -- "$1" <<<"$WOUT" || { echo "no line matching /$1/"; return 1; }; }
lacks()  { ! grep -qE -- "$1" <<<"$WOUT" || { echo "a line matches /$1/: $(grep -m1 -E -- "$1" <<<"$WOUT")"; return 1; }; }
count()  { [ "$(grep -cE -- "$2" <<<"$WOUT")" -eq "$1" ] || { echo "want $1 line(s) matching /$2/"; return 1; }; }
rc()     { [ "$WRC" -eq "$1" ] || { echo "exit $WRC, want $1: $(head -1 <<<"$WOUT")"; return 1; }; }
waves_are() { [ "$(grep -E '^  wave ' <<<"$WOUT")" = "$1" ] || { echo "the wave lines are not: $1"; return 1; }; }
# row <label> <what> <commands>: one table row, run as its own case
row() { ROW="$3"; collect_case "$1" eval_row "$2"; }
eval_row() { set -e; eval "$ROW"; }

case_phase_floors() {
  set -e
  local bad
  # Use a real §0, leaving the fixture's §9 parser and schedule intact.
  with_floors() {
    local floors="$1"; shift
    write_plan "sub:## 0. Metadata=## 0. Metadata
$floors"
    python3 "$SCHED" "$G/plans/grill.md" "$@"
  }
  local both=$'- Design readiness: from 1\n- Build sheets: from 1'
  with_floors "$both" 'P3=prose (documentation)' 'P5=GREEN (after RED)'
  wrun; rc 0; lacks WARN
  for bad in 'RED, then GREEN' 'GREEN then RED' 'GREEN (done) then RED' 'RED + GREEN' 'prose and RED' 'build' 'GREEN,' ''; do
    with_floors "$both" "P5=$bad"
    wrun; rc 1; has_re "§9 increment 5: .*RED, GREEN or prose"
    wrun --batches; rc 1; has_re 'spawn\(s\) for 4 increment'
    wrun --warn; rc 0; has_re 'grill lint: WARN'
  done
  with_floors $'- Design readiness: from 5\n- Build sheets: from 6' P5=bad
  write_ledger; wrun --waves; rc 1; has_re '§9 increment 5: .*bad'
  with_floors $'- Design readiness: from 005d4\n- Build sheets: from 6' N5=5d4 P5=bad P1=build
  wrun; rc 1; has_re '§9 increment 5d4: .*bad'; has_re 'WARN §9 increment 1: .*build'
  # Before an older numeric floor is reached, a lettered sibling cannot
  # be distinguished from history. A reviewed prefix settles the question.
  local future=$'- Design readiness: from 6\n- Build sheets: from 6'
  with_floors "$future" N5=4a
  wrun; rc 1; has_re '§0 .*Legacy increments'
  local history="$future"$'\n- Legacy increments: 1, 02, 3, 4'
  with_floors "$history" P1='GREEN then RED' N5=4a P5=build
  wrun; rc 1; has_re 'WARN §9 increment 1: .*GREEN then RED'; has_re '§9 increment 4a: .*build.*Split mixed'
  with_floors "$history" P1='GREEN then RED' N5=4a P5='GREEN (done)'
  wrun; rc 0; has_re 'WARN §9 increment 1: .*GREEN then RED'
  for bad in '1, 01' '1, 9a' '1-' $'1\n- Legacy increments: 2'; do
    with_floors "$future"$'\n- Legacy increments: '"$bad"
    wrun; rc 1; has_re '§0 Legacy increments'
  done
  # A ledger anchor followed by an inline sibling uses physical order.
  with_floors $'- Design readiness: from 4\n- Build sheets: from 4' P1=build N5=3b P5=build
  python3 - "$G/plans" <<'PY'
from pathlib import Path
import sys
plans = Path(sys.argv[1])
p = plans / 'grill.md'
a, b = p.read_text().split('### Increment 4')
row, tail = b.split('### Increment 3b')
(plans / 'grill').mkdir()
(plans / 'grill/four.md').write_text('### Increment 4' + row)
p.write_text(a + '| 4 | grill/four.md |\n\n### Increment 3b' + tail)
PY
  wrun --list; rc 1; has_re 'WARN §9 increment 1: .*build'; has_re '§9 increment 3b: .*build.*Split mixed'
  lacks 'listed after it'
  with_floors '- Build sheets: from 5'
  wrun; rc 1; has_re 'Build sheets require Design readiness'
  with_floors $'- Design readiness: from 5d4\n- Build sheets: from 5d3'
  wrun; rc 1; has_re 'Build sheets require Design readiness'
  with_floors '- Design readiness: from 5d10' N5=5d4 P5=bad
  wrun; rc 0; has_re 'WARN §9 increment 5d4: .*bad'
  with_floors $'<!-- - Build sheets: from 1 -->\n~~~\n- Design readiness: from 1\n~~~' P1=build
  wrun --waves; rc 0; count 1 'WARN §9 increment 1: .*build'
  wrun; rc 0; lacks WARN  # X646 preserves the pre-floor report without --waves
  for bad in 'Build sheets: from 0' 'Design readiness: from later' 'Build sheets: from 1, 2'; do
    with_floors "- $bad"; wrun; rc 1; has_re '§0 .*from N'
  done
  with_floors "$both"$'\n- Design readiness: from 9'
  wrun; rc 1; has_re '§0 Design readiness.*once'
}
collect_case G-phase case_phase_floors 'invalid phases fail from either floor and warn in earlier history'

case_waves_levels_scheduled_plan() {
  # X361 GRILL_WAVES_LEVELS_FROM_DEPENDS_ON, holds STALE_SCHEDULE; rows X362-X364
  row X361 'GRILL_WAVES_LEVELS_FROM_DEPENDS_ON: the header says static; five wave lines in wave-then-document order' \
    'sched; wrun --waves; has "$HEADER_3"; waves_are "$WAVES_5"; rc 0'
  row X362 'a RED with no dependency rises to wave 1' \
    'sched D4=none; wrun --waves; has "  wave 1: increment 4 (RED) Persist submissions"'
  row X363 'the ledger form prints the same wave lines' \
    'sched; write_ledger; wrun --waves; waves_are "$WAVES_5"'
  row X364 'a library page does not move a wave' \
    'sched D3=docs/graph/libraries/sqlalchemy.md; wrun --waves
     has "  wave 1: increment 3 (prose) Document the form"; has "  wave 2: increment 4 (RED) Persist submissions <- 3"'
}
case_batches_from_effort_table() {
  # --batches: the spawns delegation.effort-scale gives each wave, read from §9
  row X486 'GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE: the scheduled plan: one spawn per increment, counted by worker' \
    'sched; wrun --batches; has "batches: 5 spawn(s) for 5 increment(s) — 2 tester, 2 implementer, 1 prose (delegation.effort-scale; security or concurrency GREEN stays a batch of one)"; rc 0'
  row X487 'two REDs in one wave share one tester spawn' \
    'sched D4=none; wrun --batches; has "  wave 1 RED tester: increments 1, 4 (hardest low, size 7)"'
  row X488 'a hard GREEN is a batch of one; low GREENs share a spawn' \
    'sched D4=none D5="increment 4" E2=hard; wrun --batches
     has "  wave 2 GREEN implementer: increment 2 (hardest hard, size 1)"
     sched D4=none D5="increment 4"; wrun --batches
     has "  wave 2 GREEN implementer: increments 2, 5 (hardest low, size 5)"'
  row X489 'a shared file past the size runs as consecutive batches, never one bigger spawn' \
    'sched D4=none D5="increment 4" E2=hard F5="\`src/forms/validate.py\`"; wrun --batches
     has "  wave 2 GREEN implementer: increment 5 (hardest low, size 5) — after the batch above: they share files"'
  row X490 'an increment with no effort label is batched alone and warned' \
    'sched E1=; wrun --batches; has_re "WARN §9 increment 1: no Effort: label"'
  row X491 'a dependency defect: no batch plan, and the verdict is the plain one' \
    'sched D1="increment 2"; wrun; plain=$WRC; wrun --batches
     has "batches: not computed — §9 has dependency defects or duplicate numbers"; rc "$plain"; rc 1'
}
case_waves_overlap_brace_pair() {
  # X366 GRILL_WAVES_OVERLAP_IS_A_WARNING; rows X367-X370 (X368 holds FALSE_OVERLAP,
  # X369 MISSED_OVERLAP)
  row X366 'GRILL_WAVES_OVERLAP_IS_A_WARNING: one brace group expands; 1 and 3 warn, sequenced 3 and 4 do not' \
    'sched "F3=\`tests/test_{forms,store}.py\`"; wrun --waves
     has_re "$OVERLAP_1_3"; count 1 "may run together"; lacks "increments 3 and 4 may run together"; rc 0'
  row X367 'a glob warns with the path it matches (R0.6)' \
    'sched "F3=\`tests/*.py\`"; wrun --waves; has_re "$OVERLAP_1_3"; rc 0'
  row X368 'a bare name warns with the slashed path; the exit does not change' \
    'sched "F3=\`test_forms.py\`"; wrun; prc=$WRC; wrun --waves; has_re "$OVERLAP_1_3"; rc "$prc"; rc 0'
  row X368-root 'quoted root files collide without a slashed peer of the same type' \
    'for other in src/log.txt src/log.qux; do
       sched "F1=\`./retry.qux:12\`" "F3=\`retry.qux\`" "F5=$other"
       wrun --waves; rc 0; has_re "increments 1 and 3 may run together and both name retry\.qux"
     done'
  row X368-legacy 'a plain basename still matches a slashed file' \
    'sched F3=test_forms.py; wrun --waves; rc 0; has_re "$OVERLAP_1_3"'
  row X369 'prose words, §6, resolve() and a dotted key are not paths' \
    'sched "F1=\`tests/test_forms.py\` (the forms.submit key; see §6 and resolve())" \
           "F3=\`docs/forms.md\` (the forms.submit key; see §6 and resolve())"
     wrun --waves; has "$HEADER_3"; lacks "may run together"'
  row X370 'without --waves the brace-pair plan prints no overlap line' \
    'sched "F3=\`tests/test_{forms,store}.py\`"; wrun; lacks "may run together"; rc 0'
}
case_waves_not_computed_forward_dependency() {
  # X373 GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT; rows X374, X376, X380, and
  # X371-X372 (GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE)
  row X373 'GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT: a forward dependency stops the report; the plain defect line prints' \
    'sched "D1=increment 2"; wrun --waves; has_re "$NOT_COMPUTED"; waves_are ""
     has_re "increment 1: depends on increment 2, listed after it"; rc 1'
  row X374 'the same for a dependency on a missing increment' \
    'sched "D1=increment 9"; wrun --waves; has_re "$NOT_COMPUTED"; waves_are ""
     has_re "increment 9, which does not exist"; rc 1'
  row G-serial 'the final dependency after a serial comma is checked and scheduled' \
    'sched "D5=increments 1, 2, and 04"; wrun --waves; rc 0
     has "  wave 3: increment 5 (GREEN) Store submissions <- 1, 2, 4"
     sched "D5=increments 1, 2, and 04a2"; wrun --waves --batches; rc 1
     has_re "increment 4a2, which does not exist"; has_re "$NOT_COMPUTED"; has_re "^batches: not computed"; waves_are ""'
  row G-blank 'a blank dependency field cannot be scheduled as an explicit root' \
    'sched D5=""; wrun --waves --batches; rc 1; has_re "$NOT_COMPUTED"; has_re "^batches: not computed"; waves_are ""'
  row X376 'a non-dependency defect leaves the wave lines; exit 1' \
    'sched C1=SPEC-0001/REJECT_EVERYTHING C2=SPEC-0001/REJECT_EVERYTHING; wrun --waves
     waves_are "$WAVES_5"; lacks "^waves: not computed"; rc 1'
  row X380 'duplicate increment numbers: no wave map, the plain exit (R0.13)' \
    'sched N3=1 D4=none; wrun; prc=$WRC; wrun --waves
     has "waves: not computed — §9 has duplicate increment numbers"; waves_are ""; rc "$prc"'
  row X371 'GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE: no Phase: field anywhere: unscheduled, nothing more' \
    'write_plan; wrun --waves; has "waves: unscheduled — no §9 increment carries a Phase: field"
     waves_are ""; lacks WARN; rc 0'
  row X372 'a partial phase prints (no phase) and warns once for increment 2' \
    'write_plan $'"'"'sub:- Depends on: none=- Phase: RED\n- Depends on: none'"'"'; wrun --waves
     has_re "^  wave 1: increment 1 \(RED\)"; has_re "^  wave 2: increment 2 \(no phase\)"
     count 1 "WARN §9 increment 2: no Phase: field"; lacks "increment 1: no Phase: field"; rc 0'
}
case_waves_existing_plans_same_exit() {
  # X377 GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED (guard): every recorded plan and
  # flag set, linted with and without --waves: the same exit, every plain line in
  # the --waves output in order, no Traceback (R0.7). X378: no plain run prints
  # a report line.
  set -e
  local d n=0 pout prc a
  for d in "$REC"/*; do
    n=$((n + 1)); rm -rf "$G/plans" "$G/decisions"; mkdir -p "$G/plans"
    if [ -d "$d/state/plans" ]; then rm -rf "$G/plans"; cp -R "$d/state/plans" "$G/plans"; fi
    if [ -d "$d/state/decisions" ]; then cp -R "$d/state/decisions" "$G/decisions"; fi
    ARGS=(); while IFS= read -r -d '' a; do ARGS+=("$a"); done < "$d/args"
    wrun ${ARGS[@]+"${ARGS[@]}"}; pout="$WOUT"; prc=$WRC
    lacks '^waves:|^  wave |may run together and both name|: no Phase: field|is not RED, GREEN or prose'  # X378
    wrun ${ARGS[@]+"${ARGS[@]}"} --waves
    lacks '^Traceback'; rc "$prc"
    python3 -c 'import sys
want = sys.argv[1].splitlines(); have = iter(sys.argv[2].splitlines())
sys.exit(0 if all(any(w == h for h in have) for w in want) else 1)' "$pout" "$WOUT" \
      || { echo "record $(basename "$d"): the plain lines are not all in the --waves output, in order"; return 1; }
  done
  [ "$n" -gt 0 ] || { echo "harness: no lint call was recorded"; return 1; }
}

case_waves_levels_scheduled_plan
case_batches_from_effort_table
case_waves_overlap_brace_pair
case_waves_not_computed_forward_dependency
# The fixture writer rewrites the file it is given. Handed a path that is not a
# plan (its own source, which holds both heading strings inside quotes), it
# once spliced plan text into its own string literal; it now refuses, exit 2,
# and leaves the file's bytes as they were. Run on a copy, never the seed's.
case_sched_refuses_a_non_plan() {
  local c="$TMP/sched-copy.py" before
  cp "$SCHED" "$c"; before="$(cksum <"$c")"
  python3 "$c" "$c" >/dev/null 2>&1 && { echo "the writer exited 0 on its own source"; return 1; }
  [ "$(cksum <"$c")" = "$before" ] || { echo "the writer rewrote its own source"; return 1; }
  printf '# notes\n\nsee "## 9. Implementation Plan" and "## 10." in the template\n' > "$TMP/notes.md"
  before="$(cksum <"$TMP/notes.md")"
  python3 "$SCHED" "$TMP/notes.md" >/dev/null 2>&1 && { echo "the writer exited 0 on a file with no §9 heading"; return 1; }
  [ "$(cksum <"$TMP/notes.md")" = "$before" ] || { echo "the writer rewrote a file with no §9 heading"; return 1; }
}
collect_case G4a case_sched_refuses_a_non_plan 'the scheduled-plan writer refuses a file that is not a plan and leaves it unchanged'
collect_case X377 case_waves_existing_plans_same_exit 'GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED: every recorded plan: same exit and plain lines with --waves; no report line without'

# ---------------------------------------------------------------------------
# The seed layout (ADR-0020): docs/plans/<stem>.md, its ledger in
# docs/plans/<stem>/, specs and decisions named by --specs and --decisions.
# Each case lints a fresh copy of tests/fixtures/grill/seed-ledger/.
# ---------------------------------------------------------------------------
SEEDFX="$TMP/seed-ledger"
seedfx() { rm -rf "$SEEDFX"; cp -R "$ROOT/tests/fixtures/grill/seed-ledger" "$SEEDFX"; }
seedlint() {
  WOUT="$(cd "$SEEDFX" && python3 "$G/grill-lint.py" --plan "$SEEDFX/docs/plans/round.md" \
    --specs "$SEEDFX/docs/specs" --decisions "$SEEDFX/docs/decisions" "$@" 2>&1)" && WRC=0 || WRC=$?
}

case_seed_ledger_lints_in_place() {  # G3a
  set -e; seedfx; seedlint --list; rc 0; has_re '^ *2 Persist the round +<- 1'
}
case_seed_ledger_orphan_leaf() {  # G3b
  set -e; seedfx
  local ledger="$SEEDFX/docs/plans/round"
  cp "$ledger/increment-01-a.md" "$ledger/increment-09-stray.md"
  mkdir "$ledger/notes"
  cp "$ledger/increment-01-a.md" "$ledger/notes/"
  seedlint; rc 1; has_re 'increment-09-stray\.md is not indexed'
  has_re 'plans/round/notes/increment-01-a\.md is not indexed'
}
case_ledger_row_targets() {
  set -e
  sched; write_ledger
  local index="$G/plans/grill.md"
  cp "$index" "$index.orig"
  # A missed middle row need not leave an orphan or a missing contract.
  awk '/^\| 2 / {print "| 1a2 | Another increment | planned | — |"} 1' "$index.orig" > "$index"
  wrun --waves; rc 1; has_re 'increment 1a2 .*no ledger target'; has_re "$NOT_COMPUTED"
  # The first link is valid. Choosing it silently would bless a competing one.
  sed '/^| 5 /s@.md`@.md` or `grill/other.md`@' "$index.orig" > "$index"
  wrun --batches; rc 1; has_re 'increment 5 .*multiple ledger targets'; has_re '^batches: not computed'
  sed '/^| 5 /s@.md`@.md.bak`@' "$index.orig" > "$index"
  wrun; rc 1; has_re 'increment 5 .*no ledger target'
  # A numeric table outside the index is still ordinary plan text.
  awk '/^## 10\./ {print "| # | Cost |\n|---|---|\n| 3 | small |\n"} 1' "$index.orig" > "$index"
  wrun; rc 0
  # A progress table in §9 repeats increments the plan already reads in full.
  awk '/^## 10\./ {print "| # | Increment | Status |\n|---|---|---|\n| 2 | a | done |\n"} 1' "$index.orig" > "$index"
  wrun --waves; rc 0; lacks 'no ledger target'
}
case_plan_arguments() {
  set -e
  write_plan
  wrun --plan "$G/plans/typo.md"; rc 1; has_re 'typo.md'; lacks 'SKIP|Traceback'
  wrun --specs; rc 2; has_re 'error: .*--specs'; lacks 'Traceback'
  wrun --decisions "$G/plans/grill.md"; rc 1; has_re 'is not a directory'
  wrun --plan --waves; rc 2; has_re 'error: .*--plan'; lacks 'Traceback'
  wrun --plan "$G/plans/grill.md" --plan "$G/plans/chosen.md"; rc 2; has_re 'error: .*--plan'
  mv "$G/plans/grill.md" "$G/plans/chosen.md"
  wrun --plan="$G/plans/chosen.md" --list; rc 0; has_re 'grill lint: PASS .*chosen.md'
}
case_seed_ledger_row_outside_refused() {  # G3c: the path still ends round/<file>.md
  set -e; seedfx
  sed -i.bak 's#`docs/plans/round/increment-02-b.md`#`/tmp/docs/plans/round/increment-02-b.md`#' \
    "$SEEDFX/docs/plans/round.md" && rm -f "$SEEDFX/docs/plans/round.md.bak"
  grep -q '/tmp/docs/plans/round/increment-02-b.md' "$SEEDFX/docs/plans/round.md"
  seedlint; rc 1; has_re 'increment 2 points outside'
}
case_seed_ledger_contract_from_specs_flag() {
  # G3d: a contract declared only in --specs resolves; one declared nowhere is
  # "invents a contract". The decoy beside the linter declares neither.
  set -e; seedfx
  printf -- '- **Status:** active\n\n### Contract: DECOY_ONLY\n' > "$G/specs/SPEC-0042-decoy.md"
  trap 'rm -f "$G/specs/SPEC-0042-decoy.md"' RETURN
  seedlint; rc 0; lacks 'SPEC-0042'
  sed -i.bak 's#SPEC-0042/ROUND_ALPHA#SPEC-0042/ROUND_NOWHERE#' "$SEEDFX/docs/plans/round/increment-01-a.md" \
    && rm -f "$SEEDFX/docs/plans/round/increment-01-a.md.bak"
  seedlint; rc 1; has_re 'SPEC-0042/ROUND_NOWHERE is not a .*invents a contract'
}
case_seed_ledger_decision_from_decisions_flag() {  # G3e
  set -e; seedfx; rm -rf "$G/decisions"
  seedlint; lacks 'ADR-0007 is named by the plan but is not filed'; rc 0
  echo 'See other:ADR-0199 for the decision.' >> "$SEEDFX/docs/plans/round/increment-01-a.md"
  seedlint; rc 0; count 1 'other:ADR-0199'
  echo 'See ADR-0199 for the decision.' >> "$SEEDFX/docs/plans/round/increment-01-a.md"
  seedlint; rc 1; has_re 'ADR-0199 is named by the plan but is not filed'
}
case_plant_layout_unchanged() {
  # G3f (guard): the plant ledger form lints exactly as the inline form does.
  local inline
  set -e; write_plan; wrun; inline="$WOUT"
  write_ledger; wrun; rc 0
  [ "$WOUT" = "$inline" ] || { echo "ledger form: '$WOUT', inline form: '$inline'"; return 1; }
}
case_external_decision_reported() {
  # G1a, G1b (ADR-0015): seed:ADR-0009, cited twice, with no local ADR-0009,
  # lints PASS and prints one line naming it as external and not checked.
  local line
  set -e; rm -rf "$G/decisions"
  write_plan 'sub:| Decision | Evidence | Reversibility |=| Decision | Evidence | Reversibility | ADR |' \
    'sub:| Use the existing session factory | src/db.py | two-way |=| Use the existing session factory | src/db.py | two-way | seed:ADR-0009 |' \
    'sub:Persist valid submissions; reject bad schemas with 422.=Persist valid submissions; reject bad schemas with 422 (seed:ADR-0009).'
  [ "$(grep -o 'seed:ADR-0009' "$G/plans/grill.md" | wc -l | tr -d ' ')" -eq 2 ]
  wrun; rc 0; count 1 'seed:ADR-0009'
  line="$(grep 'seed:ADR-0009' <<<"$WOUT")"
  grep -q 'external' <<<"$line" && grep -q 'not checked' <<<"$line" \
    || { echo "the line does not say external and not checked: $line"; return 1; }
}

collect_case G3a case_seed_ledger_lints_in_place 'a seed plan and its ledger lint in place'
collect_case G3b case_seed_ledger_orphan_leaf 'an unindexed leaf is an orphan'
collect_case G-target case_ledger_row_targets 'a ledger row needs one target, unrelated numeric tables need none'
collect_case G-cli case_plan_arguments 'an explicit plan cannot silently skip or select a different plan'
collect_case G3c case_seed_ledger_row_outside_refused 'a row outside the ledger is refused'
collect_case G3d case_seed_ledger_contract_from_specs_flag 'contracts resolve from --specs'
collect_case G3e case_seed_ledger_decision_from_decisions_flag 'decisions resolve from --decisions'
collect_case G3f case_plant_layout_unchanged 'the plant ledger form lints as the inline form'
collect_case G1a case_external_decision_reported 'a qualified decision is reported once as external'

case_retired_spec_status_from_frontmatter() {
  # S1: status is read from frontmatter; the modern body line says "see frontmatter".
  # A retired spec's unplanned contract is not demanded; the plan only warns.
  local active; set -e; active="$(cat "$G/specs/SPEC-0001-forms.md")"
  trap 'printf "%s\n" "$active" > "$G/specs/SPEC-0001-forms.md"' RETURN
  printf -- '---\nstatus: retired\n---\n\n- **Status:** see frontmatter (single home)\n\n### Contract: SUBMIT_VALID_FORM\n### Contract: REJECT_BAD_SCHEMA\n' \
    > "$G/specs/SPEC-0001-forms.md"
  write_plan "sub:- Spec contracts: SPEC-0001/REJECT_BAD_SCHEMA=- Spec contracts: SPEC-0001/SUBMIT_VALID_FORM"
  wrun; lacks 'contract REJECT_BAD_SCHEMA appears in no'; has_re 'SPEC-0001 whose status is retired'; rc 0
}
collect_case S1 case_retired_spec_status_from_frontmatter 'a spec retired in frontmatter is not demanded of the plan'

case_misnamed_spec_refused() {
  # M1: a Markdown file in the specs directory that is not `SPEC-*.md` is a
  # misnamed spec: the pattern skipped it, so a plan over it lint-passed with
  # its contracts unseen. It fails and is named; the index and readme are exempt.
  set -e
  trap 'rm -f "$G/specs/install-placement.md" "$G/specs/index.md" "$G/specs/README.md"' RETURN
  cp "$ROOT/tests/fixtures/misnamed-spec/specs/"*.md "$G/specs/"
  write_plan
  wrun; rc 1
  has_re 'misnamed spec, not checked: install-placement\.md'
  lacks 'misnamed spec, not checked: index\.md'
  lacks 'misnamed spec, not checked: README\.md'
}
collect_case M1 case_misnamed_spec_refused 'a misnamed spec fails and is named; index and readme are exempt'

# Contract kinds (SPEC-0005 X540 to X543). SPEC-0002 declares `Contract form:
# kinds`: one contract each of kind test, run, review and covered. kinds_plan
# adds increment 3 (the test-kind contract) and increment 4 (the other three)
# to the valid plan; KEY=VALUE arguments replace its field values.
kinds_plan() {
  local t3="SPEC-0002 §10 rows: \"A valid submission is refused...\"" t4="none — no contract here holds logic"
  local ph4="GREEN" run4="- Run: \`make build && grep -c Send dist/index.html\`"
  local rev4="- Review: the rejected-form copy in web/errors.html" a
  for a in "$@"; do case "$a" in T3=*) t3="${a#T3=}";; T4=*) t4="${a#T4=}";; PH4=*) ph4="${a#PH4=}";;
    RUN4=*) run4="${a#RUN4=}";; REV4=*) rev4="${a#REV4=}";; esac; done
  cp "$ROOT/tests/fixtures/grill/kinds/SPEC-0002-kinds.md" "$G/specs/"
  write_plan "sub:## 10. Verification Plan=### Increment 3 — Accept valid submissions
- Spec contracts: SPEC-0002/SUBMIT_RETURNS_2XX
- Tests to write (RED): $t3
- Rollback path: revert
- Phase: RED
- Depends on: increment 2

### Increment 4 — Label, copy and redirect
- Spec contracts: SPEC-0002/SUBMIT_LABEL_IS_SEND, SPEC-0002/ERROR_COPY_READS_CLEARLY, SPEC-0002/LEGACY_ROUTE_REDIRECTS
- Tests to write (RED): $t4
$run4
$rev4
- Rollback path: revert
- Phase: $ph4
- Depends on: increment 3

## 10. Verification Plan"
}

case_x540_test_kind_cites_a_risk_row() {
  # X540 GRILL_TEST_KIND_CITES_A_RISK_ROW: a test-kind contract's increment
  # cites a §10 row covering it, by its risk text or its test name.
  set -e; trap 'rm -f "$G/specs/SPEC-0002-kinds.md"' RETURN
  kinds_plan; wrun; rc 0
  kinds_plan T3="test_valid_submit_accepted"; wrun; rc 0
  kinds_plan T3=$'test_valid_submit_accepted\n- Test authorship: mechanical'; wrun; rc 0
  kinds_plan T3=$'test_valid_submit_accepted\n- Test authorship: combined'; wrun; rc 1
  has_re 'use .Test authorship: mechanical. only on a RED'
  kinds_plan T4=$'none\n- Test authorship: mechanical'; wrun; rc 1
  has_re 'use .Test authorship: mechanical. only on a RED'
  kinds_plan T3="the happy path"; wrun; rc 1
  has_re 'grill\.md §9 increment 3: contract SPEC-0002/SUBMIT_RETURNS_2XX has kind test but `Tests to write \(RED\):` cites no SPEC-0002 §10 row covering it; cite the row.s risk text in quotes or its test name \(rows covering it: tests/submit_test\.py::test_valid_submit_accepted\)'
  kinds_plan T3="none — trivial"; wrun; rc 1; has_re 'increment 3: contract SPEC-0002/SUBMIT_RETURNS_2XX has kind test'
}
collect_case X540 case_x540_test_kind_cites_a_risk_row 'GRILL_TEST_KIND_CITES_A_RISK_ROW: a test-kind contract cites a §10 row covering it'

case_x541_no_test_kind_schedules_no_red() {
  # X541 GRILL_NO_TEST_KIND_SCHEDULES_NO_RED: an increment whose contracts are
  # all run, review or covered reads `none — <why>` and is not Phase: RED.
  set -e; trap 'rm -f "$G/specs/SPEC-0002-kinds.md"' RETURN
  kinds_plan T4="test_label_reads_send"; wrun; rc 1
  has_re 'grill\.md §9 increment 4: no contract here has kind test, yet `Tests to write \(RED\):` schedules a RED spawn; write `none — <why>`'
  kinds_plan PH4="RED"; wrun; rc 1
  has_re 'grill\.md §9 increment 4: no contract here has kind test, yet `Phase: RED`; its phase is GREEN'
}
collect_case X541 case_x541_no_test_kind_schedules_no_red 'GRILL_NO_TEST_KIND_SCHEDULES_NO_RED: an increment with no test-kind contract schedules no RED'

case_x542_run_and_review_need_their_fields() {
  # X542 GRILL_RUN_AND_REVIEW_NEED_THEIR_FIELDS: a run contract needs `Run:`,
  # a review contract `Review:`; the label may carry a parenthesis.
  set -e; trap 'rm -f "$G/specs/SPEC-0002-kinds.md"' RETURN
  kinds_plan RUN4="- Gate: unit"; wrun; rc 1
  has_re 'grill\.md §9 increment 4: contract SPEC-0002/SUBMIT_LABEL_IS_SEND has kind run but the increment has no `Run:` field; add `- Run: <the command that proves it>`'
  kinds_plan REV4="- Gate: unit"; wrun; rc 1
  has_re 'grill\.md §9 increment 4: contract SPEC-0002/ERROR_COPY_READS_CLEARLY has kind review but the increment has no `Review:` field; add `- Review: <what the reviewer confirms>`'
  kinds_plan RUN4="- Run (proves the run-kind contracts): \`make build\`"; wrun; rc 0
}
collect_case X542 case_x542_run_and_review_need_their_fields 'GRILL_RUN_AND_REVIEW_NEED_THEIR_FIELDS: a run contract needs Run:, a review contract Review:'

case_x543_legacy_plan_lints_unchanged() {
  # X543 GRILL_LEGACY_PLAN_LINTS_UNCHANGED (guard): a spec with no `Contract
  # form:` line and no `Check:` line is legacy; its contracts read as kind
  # test, and `none — <why>; proved by <run>` still passes.
  set -e; trap 'rm -f "$G/specs/SPEC-0002-kinds.md"' RETURN
  kinds_plan T3="none — a declarative edit; proved by make build" T4="test_label" PH4="RED" RUN4="" REV4=""
  sed -i.bak '/Contract form:/d; /\*\*Check:\*\*/d' "$G/specs/SPEC-0002-kinds.md"; rm -f "$G/specs/SPEC-0002-kinds.md.bak"
  wrun; rc 0; lacks 'has kind|no contract here has kind'
}
collect_case X543 case_x543_legacy_plan_lints_unchanged 'GRILL_LEGACY_PLAN_LINTS_UNCHANGED: a legacy spec plan lints as today'

case_x544_legacy_spec_check_label_is_read() {
  # X544 GRILL_READS_A_CHECK_LABEL_IN_A_LEGACY_SPEC: a spec with no `Contract
  # form:` line may label a contract `Check: run`; that contract needs `Run:`
  # and the spec's unlabelled contract reads as kind test, citing its §10 row.
  set -e; trap 'rm -f "$G/specs/SPEC-0002-kinds.md"' RETURN
  write_plan "sub:## 10. Verification Plan=### Increment 3 — Label and accept
- Spec contracts: SPEC-0002/SUBMIT_LABEL_IS_SEND, SPEC-0002/SUBMIT_RETURNS_2XX
- Tests to write (RED): RUNTESTS
RUNFIELD
- Rollback path: revert
- Phase: RED
- Depends on: increment 2

## 10. Verification Plan"
  cp "$G/plans/grill.md" "$TMP/x544.md"
  printf -- '- **Status:** active\n\n### Contract: SUBMIT_LABEL_IS_SEND\n- **Check:** run\n\n### Contract: SUBMIT_RETURNS_2XX\n\n## 10. Test mapping\n\n| Contract / Failure | Test name | Test file | Level | Status |\n|---|---|---|---|---|\n| SUBMIT_RETURNS_2XX | test_valid_submit_accepted | tests/submit_test.py | unit | red |\n' \
    > "$G/specs/SPEC-0002-kinds.md"
  sed 's/RUNTESTS/the happy path/; s/^RUNFIELD$/- Gate: unit/' "$TMP/x544.md" > "$G/plans/grill.md"
  wrun; rc 1
  has_re 'increment 3: contract SPEC-0002/SUBMIT_LABEL_IS_SEND has kind run but the increment has no `Run:` field'
  has_re 'increment 3: contract SPEC-0002/SUBMIT_RETURNS_2XX has kind test but `Tests to write \(RED\):` cites no SPEC-0002 §10 row covering it'
  sed 's/RUNTESTS/test_valid_submit_accepted/; s/^RUNFIELD$/- Run: `make build`/' "$TMP/x544.md" > "$G/plans/grill.md"
  wrun; rc 0
}
collect_case X544 case_x544_legacy_spec_check_label_is_read 'GRILL_READS_A_CHECK_LABEL_IN_A_LEGACY_SPEC: a Check label in a legacy spec sets its contract kind'

[ "$CASE_FAILED" -eq 0 ] || { echo 'grill lint contract: FAIL (cases above)'; exit 1; }
echo 'grill lint contract: PASS'
