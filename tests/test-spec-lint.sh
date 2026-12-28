#!/usr/bin/env bash
# spec-lint contract. COVERAGE: an uncovered live contract fails, a covered one
# passes, superseded specs are ignored, and zero matching test files is a
# green-lie FAIL. SHAPE: duplicate slugs, a §9 criterion mapping to no
# contract, a signed or live spec missing a §10 row, a live spec nobody signed,
# an implemented spec with a red row; a draft is shape-checked, never counted
# for coverage. Status is read from frontmatter. HEADLINE: names every draft it
# did not coverage-check; a draft whose slugs tests carry is a promotion WARN.
# SLICE: --slice prints one contract's block, its §10 rows and, with --refs,
# pointers. ROW CELLS: a §10 row's cell count must match its header.
# CONTRACT FORM (X560 to X565): Check kinds, their evidence, the Covers link.
# TEST CELL (X941): a §10 Test cell's name runs to the end of the cell and its
# path is read normalised, as the worth check reads it.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
. "$ROOT/tests/helpers/lintcase.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# One harness. run_rc <want> <cmd...> runs cmd, keeps its output in $out and
# fails unless it exits <want>; has/hasnt take grep flags and a pattern.
CASE=""
fail() { echo "FAIL ${CASE:+[$CASE] }$1" >&2; [ -n "${out:-}" ] && echo "$out" >&2; exit 1; }
run_rc() {
  local want="$1"; shift
  out="$("$@" 2>&1)" && rc=0 || rc=$?
  [[ $rc -eq $want ]] || fail "exit $rc, want $want: $*"
}
has() { grep -q "$@" <<<"$out" || fail "output lacks: ${*: -1}"; }
hasnt() { if grep -q "$@" <<<"$out"; then fail "output holds: ${*: -1}"; fi; }

mkdir -p "$TMP/docs/graph/specs" "$TMP/tests"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$TMP/docs/graph/"
lint() { python3 "$TMP/docs/graph/spec-lint.py" "$@"; }
SPECS="$TMP/docs/graph/specs"

# spec NAME STATUS SIGNED(y/n) "SLUG[:rowstatus] ..." [extra-body]
# Shape-conformant by default: frontmatter status, a body "see frontmatter"
# line (the template's form), §0 sign-offs, one §4 contract per slug, a §7
# failure, a §9 criterion per slug, a §10 row per slug with its status.
spec() {
  local name="$1" status="$2" signed="$3" slugs="$4" extra="${5:-}"
  local tick="[ ]"; [[ $signed == y ]] && tick="[x]"
  {
    printf -- '---\nstatus: %s\nstatus_date: 2026-09-09\n---\n\n# %s\n\n## 0. Metadata\n' "$status" "$name"
    printf -- '- **Status:** see frontmatter (single home)\n- **Sign-offs:** product %s · architect %s · tester %s · security [ ]\n\n' "$tick" "$tick" "$tick"
    printf '## 4. Functional contracts\n\n'
    for s in $slugs; do printf '### Contract: %s\n- **Given:** a\n- **When:** b\n- **Then:** c\n\n' "${s%%:*}"; done
    printf '## 7. Failure modes\n\n### Failure: THING_FAILS\n- **Trigger:** x\n\n## 9. Acceptance criteria\n\n'
    local i=1; for s in $slugs; do printf -- '- [ ] AC-%d: does the thing — maps to %s\n' "$i" "${s%%:*}"; i=$((i+1)); done
    printf '\n## 10. Test mapping\n\n| Contract / Failure | Test name | Test file | Level | Status |\n|---|---|---|---|---|\n'
    for s in $slugs; do
      local slug="${s%%:*}" st="pending"; [[ $s == *:* ]] && st="${s#*:}"
      printf '| %s | test_%s | tests/test_forms.py | unit | %s |\n' "$slug" "$(tr 'A-Z' 'a-z' <<<"$slug")" "$st"
    done
    printf '%s\n' "$extra"
  } > "$SPECS/$name.md"
}

# ---- COVERAGE -----------------------------------------------------------------
spec SPEC-0001-forms active y "SUBMIT_VALID_FORM:green REJECT_BAD_SCHEMA:red"
spec SPEC-0002-old superseded y "OLD_RETIRED_THING:green"
printf 'def test_submit():\n    """SUBMIT_VALID_FORM"""\n' > "$TMP/tests/test_forms.py"

# 1. uncovered live contract -> exit 1, names the slug, not the retired one
CASE=1; run_rc 1 lint
has REJECT_BAD_SCHEMA
hasnt OLD_RETIRED_THING

# 2. --warn reports but exits 0
CASE=2; run_rc 0 lint --warn

# 3. covered -> PASS
printf 'def test_reject():\n    """REJECT_BAD_SCHEMA"""\n' >> "$TMP/tests/test_forms.py"
CASE=3; run_rc 0 lint

# 4. zero test files with live contracts -> green-lie FAIL
rm "$TMP/tests/test_forms.py"
CASE=4; run_rc 1 lint
has -i 'green lie'

# 5. prefix slugs: the covered PARSE_JSON_STRICT must not credit PARSE_JSON.
spec SPEC-0003-parse active y "PARSE_JSON:pending PARSE_JSON_STRICT:green"
rm "$SPECS/SPEC-0001-forms.md"
printf 'def test_strict():\n    """PARSE_JSON_STRICT"""\n' > "$TMP/tests/test_parse.py"
CASE=5; run_rc 1 lint
has -- '- PARSE_JSON '
hasnt -- '- PARSE_JSON_STRICT'
# 5b. an unregistered extension slug (PARSE_JSON_V2) must not credit its prefix.
printf 'def test_v2():\n    """PARSE_JSON_V2"""\n' > "$TMP/tests/test_parse.py"
CASE=5b; run_rc 1 lint
has -- '- PARSE_JSON '
# 5c. the test-first naming rule's snake-case form names the contract: a test
#     called test_parse_json_strict covers PARSE_JSON_STRICT, under the same
#     prefix and extension guards (it credits neither PARSE_JSON nor, as
#     test_parse_json_v2, anything).
printf 'def test_parse_json_strict():\n    pass\n' > "$TMP/tests/test_parse.py"
CASE=5c; run_rc 1 lint
has -- '- PARSE_JSON '
hasnt -- '- PARSE_JSON_STRICT'
printf 'def test_parse_json_v2():\n    pass\ndef test_parse_json_strict():\n    pass\n' > "$TMP/tests/test_parse.py"
CASE=5d; run_rc 1 lint
has -- '- PARSE_JSON '
printf 'def test_parse_json():\n    pass\ndef test_parse_json_strict():\n    pass\n' > "$TMP/tests/test_parse.py"
CASE=5e; run_rc 0 lint
rm "$SPECS/SPEC-0003-parse.md" "$TMP/tests/test_parse.py"

# 6. frontmatter status decides liveness; the body "see frontmatter" is not a
#    status.
spec SPEC-0004-front active y "FRONT_ONLY:pending"
printf 'def test_other():\n    """NOTHING_HERE"""\n' > "$TMP/tests/test_other.py"
CASE=6; run_rc 1 lint
has -- '- FRONT_ONLY '
rm "$SPECS/SPEC-0004-front.md" "$TMP/tests/test_other.py"

# ---- SHAPE ----------------------------------------------------------------
printf 'def test_a():\n    """SHAPE_A"""\ndef test_b():\n    """SHAPE_B"""\n' > "$TMP/tests/test_shape.py"
DRAFT="$SPECS/SPEC-0005-draft.md"

# 7. a draft nobody signed is shape-checked but owes no §10 rows and no coverage
spec SPEC-0005-draft draft n "SHAPE_A SHAPE_B"
python3 - "$DRAFT" <<'PY'
import sys, re; p = sys.argv[1]; s = open(p).read()
s = re.sub(r"## 10\. Test mapping.*", "## 10. Test mapping\n", s, flags=re.S); open(p, "w").write(s)
PY
CASE=7; run_rc 0 lint

# 8. ...but a SIGNED draft owes a §10 row per contract (the specify exit condition)
spec SPEC-0005-draft draft y "SHAPE_A SHAPE_B"
python3 - "$DRAFT" <<'PY'
import sys; p = sys.argv[1]; s = open(p).read()
open(p, "w").write("\n".join(ln for ln in s.splitlines() if not ln.startswith("| SHAPE_B")) + "\n")
PY
CASE=8; run_rc 1 lint
has -- 'contract SHAPE_B has no §10 test-mapping row (signed'

# 9. a live spec nobody signed is a promotion nobody signed
spec SPEC-0005-draft active n "SHAPE_A SHAPE_B"
CASE=9; run_rc 1 lint
has -- 'status active but unsigned by product, architect, tester'

# 10. duplicate slug
spec SPEC-0005-draft draft n "SHAPE_A SHAPE_A"
CASE=10; run_rc 1 lint
has -- 'contract SHAPE_A is declared twice'

# 11. §9 maps to a slug the spec does not declare
spec SPEC-0005-draft draft n "SHAPE_A" $'\n- [ ] AC-9: ghost — maps to SHAPE_GHOST\n'
python3 - "$DRAFT" <<'PY'
import sys; p = sys.argv[1]; s = open(p).read()
# move the extra AC line into §9 (it was appended after §10)
extra = "- [ ] AC-9: ghost — maps to SHAPE_GHOST"
s = s.replace(extra + "\n", "").replace("## 10. Test mapping", extra + "\n\n## 10. Test mapping")
open(p, "w").write(s)
PY
CASE=11; run_rc 1 lint
has -- '§9 maps to SHAPE_GHOST, which is not a'

# 12. implemented with a row still red
spec SPEC-0005-draft implemented y "SHAPE_A:green SHAPE_B:red"
CASE=12; run_rc 1 lint
has -- 'implemented, but §10 row SHAPE_B is `red`'
spec SPEC-0005-draft implemented y "SHAPE_A:green SHAPE_B:green"
run_rc 0 lint

# Legacy cells can be histories. An ambiguous history merits a warning,
# never a claim that the first entry is necessarily the current decision.
python3 - "$DRAFT" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
p.write_text(p.read_text().replace("| green |", "| red on A, green on B |", 1))
PY
run_rc 0 lint
has 'mixed RED and GREEN history'
# A Status column under another name is still read, from the last cell.
for header in 'Test status' 'Result'; do
  spec SPEC-0005-draft implemented y "SHAPE_A:green SHAPE_B:red"
  python3 - "$DRAFT" "$header" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
p.write_text(p.read_text().replace("| Status |", "| %s |" % sys.argv[2]))
PY
  run_rc 1 lint
  has -- 'implemented, but §10 row SHAPE_B is `red`'
done
# A '#' in an issue number is no comment on the sign-off line.
spec SPEC-0005-draft implemented y "SHAPE_A:green SHAPE_B:green"
sed -i.bak 's/product \[x\]/product [x] (#12, PR #13)/' "$DRAFT"; rm "$DRAFT.bak"
run_rc 0 lint
# ...while a trailing comment's boxes are not sign-offs.
sed -i.bak 's/tester \[x\]/tester [ ] # tester [x] once run/' "$DRAFT"; rm "$DRAFT.bak"
run_rc 1 lint
has 'unsigned by tester'
# A heading inside a fence is an example, neither a duplicate nor a section.
spec SPEC-0005-draft implemented y "SHAPE_A:green SHAPE_B:green" $'\n```md\n## 9. Example\n## 10. Example\n```'
run_rc 0 lint
hasnt 'duplicate section'
# ---- WHAT THE HEADLINE LEAVES OUT ------------------------------------------
rm -f "$SPECS"/*.md "$TMP"/tests/*

# 14. headline_names_unchecked_drafts: a draft-only tree names the draft
spec SPEC-0006-onlydraft draft y "DRAFT_ONLY_THING"
CASE=14; run_rc 0 lint
has 'not coverage-checked'
has SPEC-0006-onlydraft

# 14b. mixed tree: a covered live spec's PASS headline still names the draft
spec SPEC-0007-live active y "LIVE_COVERED:green"
printf 'def test_live():\n    """LIVE_COVERED"""\n' > "$TMP/tests/test_live.py"
CASE=14b; run_rc 0 lint
out="$(grep '^spec lint: PASS' <<<"$out" || true)"
has 'not coverage-checked'
has SPEC-0006-onlydraft
rm "$SPECS/SPEC-0007-live.md" "$TMP/tests/test_live.py"

# 15. draft_with_tested_slugs_warns: WARN naming the draft, exit 0, not a defect
printf 'def test_draft():\n    """DRAFT_ONLY_THING"""\n' > "$TMP/tests/test_draft.py"
CASE=15; run_rc 0 lint
has 'WARN.*SPEC-0006-onlydraft.*draft'
has -i promot
hasnt -- '^  - .*SPEC-0006-onlydraft'

# 15b. the WARN leaves the ratchet step's exit alone: a live spec inside its
#      uncovered budget still exits 0 with the promotion WARN beside it
spec SPEC-0008-debt active y "DEBT_UNTESTED:pending"
CASE=15b; run_rc 0 lint --uncovered-budget 1
has -i promot
rm "$SPECS/SPEC-0008-debt.md"

# 16. control: the same spec active and covered -> no promotion WARN, PASS
spec SPEC-0006-onlydraft active y "DRAFT_ONLY_THING:green"
CASE=16; run_rc 0 lint
hasnt -i promot
has '^spec lint: PASS — 1 live contract(s) covered'

# 16b. draft_sharing_a_live_slug_does_not_warn: the live spec's test proves the
#      live contract, not a draft re-declaring its slug.
spec SPEC-0009-sharedraft draft y "DRAFT_ONLY_THING"
CASE=16b; run_rc 0 lint
hasnt -i promot
rm -f "$SPECS"/*.md "$TMP"/tests/*

# 12b. `--root DIR` alone checks the specs under DIR, not those beside the script;
#      with none there, the SKIP line names the path it looked at.
OTHER="$TMP/other"; mkdir -p "$OTHER/docs/graph/specs"
printf -- '---\nstatus: stable\n---\n\n# bad\n' > "$OTHER/docs/graph/specs/SPEC-0001-bad.md"
CASE=12b; run_rc 1 lint --root "$OTHER"
has "unknown status 'stable'"
rm -rf "$OTHER/docs"
run_rc 0 lint --root "$OTHER"
has -F "SKIP — no $(cd "$OTHER" && pwd -P)/docs/graph/specs"

# a `--root` that is not a directory is a typo, not a plant without specs
run_rc 1 lint --root "$TMP/no-such-root"
has -F -- "--root"
has "is not a directory"

# 12c. a hyphenated criterion label after `maps to` is not a contract slug
spec SPEC-0010-label draft y "LABELLED_THING"
sed 's/maps to LABELLED_THING/maps to LABELLED_THING (see AC-P23)/' "$SPECS/SPEC-0010-label.md" > "$TMP/label"
mv "$TMP/label" "$SPECS/SPEC-0010-label.md"
CASE=12c; run_rc 0 lint
rm -f "$SPECS"/*.md

# 13. no specs dir at all -> SKIP, exit 0
rm -rf "$SPECS"
CASE=13; run_rc 0 lint

# ---- SLICE ------------------------------------------------------------------
# `--slice SLUG...` prints a `### Contract:`/`### Failure:` block up to the next
# heading of the same or higher level (fenced headings are text), its §10
# row(s) each under its table header, and with --refs file:line pointers to the
# §6/§7 headings it cites. --lines prints ranges. Exit 0 all found, 1 any
# missing or ambiguous (other slugs still printed), 2 usage error.
SL="$TMP/slice"
mkdir -p "$SL/docs/graph/specs"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$SL/docs/graph/"
slice() { python3 "$SL/docs/graph/spec-lint.py" --slice "$@"; }
SPECF="$SL/docs/graph/specs/SPEC-9999-slice.md"
cat > "$SPECF" <<'MD'
---
status: draft
---
# SPEC-9999 slice fixture
## 4. Functional contracts
### 4.1 Group A
### Contract: ALPHA_HOLDS
Alpha body, see §6.2 and §6.3.1 and §7 `BETA_BREAKS`, not §5.
```
### Contract: NOT_A_HEADING_IN_A_FENCE
```
#### A sub-heading inside the block

### Contract: GAMMA_HOLDS
Gamma body.
## 6. Data shapes
### 6.2 The record
Record text.
### 6.3 The run
#### 6.3.1 The detail
## 7. Failure modes
### Failure: BETA_BREAKS
Beta body.
## 10. Test mapping
### Contracts

| Slug | Level | Status |
|---|---|---|
| ALPHA_HOLDS | unit | green |
| GAMMA_HOLDS | unit | pending |

### Failure modes

| Slug | Level | Status |
|---|---|---|
| BETA_BREAKS | unit | green |
| `ALPHA_HOLDS` | structural | green |
## 11. Open questions
| ALPHA_HOLDS | not in the mapping | x |
MD
line_of() { grep -n -F -x -- "$1" "$SPECF" | head -1 | cut -d: -f1; }

# Block bounds (slice_block_runs_to_next_same_or_higher_heading,
# slice_failure_slug_is_sliced_like_a_contract,
# slice_fence_closes_only_on_its_own_marker).
CASE=slice-block; run_rc 0 slice ALPHA_HOLDS
has -F 'Alpha body'
has -F '#### A sub-heading inside the block'
hasnt -F 'Gamma body'
ALPHA_OUT="$out"
run_rc 0 slice BETA_BREAKS
has -F 'Beta body.'
hasnt -F '## 10.'
FENCEF="$SL/docs/graph/specs/SPEC-9998-fence.md"
cat > "$FENCEF" <<'MD'
---
status: draft
---
# SPEC-9998 fence fixture
## 4. Functional contracts
### Contract: BEFORE_FENCE
An example of a spec, fenced:
```markdown
~~~ an unclosed tilde line is fence text, not a fence
### Contract: HIDDEN_EXAMPLE
```
### Contract: AFTER_FENCE
After body.
## 10. Test mapping
MD
run_rc 1 slice HIDDEN_EXAMPLE
run_rc 0 slice AFTER_FENCE
has -F 'After body.'
rm "$FENCEF"

# §10 rows and pointers (slice_rows_come_from_10_only_each_under_its_header,
# slice_refs_are_pointers_never_text,
# slice_lines_prints_ranges_for_several_slugs).
CASE=slice-rows; out="$ALPHA_OUT"
has -F '| ALPHA_HOLDS | unit | green |'
has -F '| `ALPHA_HOLDS` | structural | green |'
hasnt -F 'not in the mapping'
[[ "$(grep -c -F '| Slug | Level | Status |' <<<"$out")" -eq 2 ]] \
  || fail "each row must sit under its own table header (want 2)"
hasnt -F 'GAMMA_HOLDS | unit'
run_rc 0 slice ALPHA_HOLDS --refs
for h in '### 6.2 The record' '#### 6.3.1 The detail' '## 7. Failure modes'; do
  has -F "SPEC-9999-slice.md:$(line_of "$h")	$h"
done
hasnt -F 'Record text.'
hasnt -F '## 5.'
run_rc 0 slice ALPHA_HOLDS --refs --body                # opt-in: the cited section's own text, so no second lookup is owed
has -F 'Record text.'
run_rc 0 slice --lines ALPHA_HOLDS BETA_BREAKS
a="$(line_of '### Contract: ALPHA_HOLDS')"; b="$(line_of '### Failure: BETA_BREAKS')"
has -F "SPEC-9999-slice.md:$a-$((a + 5))	ALPHA_HOLDS contract block"
has -F "SPEC-9999-slice.md:$b-$((b + 1))	BETA_BREAKS failure block"
[[ "$(grep -c -F '§10 row' <<<"$out")" -eq 3 ]] || fail "--lines: want 3 '§10 row' ranges"
hasnt -F 'Alpha body'

# Multiple contracts need every mapping, but only one copy of a shared
# section, test or criterion per source file in a single body read.
cat > "$SL/docs/graph/specs/SPEC-9995-joint.md" <<'MD'
---
status: draft
---
# Joint
## 4. Contracts
### Contract: FIRST
First uses §6.1.
### Contract: SECOND
Second uses §6.1 and §6.2.
## 6. Shapes
### 6.1 Shared
Both need this text.
### 6.2 Second
Only the second needs this.
## 9. Acceptance
- AC-1 FIRST and SECOND agree.
## 10. Tests
| Risk | Test | Covers |
|---|---|---|
| common | shared.py | FIRST, SECOND |
| extra | second.py | SECOND |
| other | unrelated.py | OTHER |
MD
run_rc 0 slice --refs --body FIRST SECOND FIRST
for text in '### Contract: FIRST' '### Contract: SECOND' 'Both need this text.' 'Only the second needs this.' \
    '- AC-1 FIRST and SECOND agree.' '| common | shared.py | FIRST, SECOND |' '| extra | second.py | SECOND |' '| Risk | Test | Covers |'; do
    [[ $(grep -Fxc -- "$text" <<<"$out") == 1 ]] || fail "expected exactly one $text"
done
hasnt -F 'unrelated.py'
run_rc 0 slice --refs --body SECOND
has -F 'Both need this text.'
has -F 'Only the second needs this.'
run_rc 0 slice --lines FIRST SECOND
has -F 'FIRST §10 row'
has -F 'SECOND §10 row'
# Identical positions in distinct source files are independent evidence.
sed -e 's/FIRST/THIRD/g' -e 's/SECOND/FOURTH/g' -e 's/Both need/Other roles need/' \
    "$SL/docs/graph/specs/SPEC-9995-joint.md" > "$SL/docs/graph/specs/SPEC-9994-other.md"
run_rc 0 slice --refs --body FIRST THIRD
for pair in 'FIRST, SECOND' 'THIRD, FOURTH'; do
    has -F "| common | shared.py | $pair |"
done
has -F 'AC-1 FIRST and SECOND agree.'
has -F 'AC-1 THIRD and FOURTH agree.'
has -F 'Both need this text.'
has -F 'Other roles need this text.'

# §9 explicit links take precedence over prose. A legacy criterion can still
# name several keys. Keep fenced content inside the requested block intact.
CASE=slice-links
links="$SL/docs/graph/specs/SPEC-9993-links.md"
cat > "$links" <<'MD'
## 4. Contracts
### Contract: PARSE_JSON
```
Keep this example.
```
### Contract: PARSE_JSON_STRICT
Strict mode.
## 9. Acceptance
- AC-1: reject comments — maps to PARSE_JSON_STRICT
- AC-2: unlike PARSE_JSON, reject comments — maps to PARSE_JSON_STRICT
- AC-3: allow comments — maps to `PARSE_JSON`.
- AC-4: PARSE_JSON and PARSE_JSON_STRICT accept UTF-8.
````markdown
```
- AC-5: reject everything — maps to PARSE_JSON
````
- AC-6: shared — maps to PARSE_JSON_STRICT, PARSE_JSON
- AC-7: PARSE_JSON maps to a single object.
## 10. Tests
~~~md
| Contract | Test |
|---|---|
| PARSE_JSON | fenced |
~~~~
| Risk | Covers | Test | Status |
|---|---|---|---|
| x \| y | PARSE_JSON | loose | red |
| x \| PARSE_JSON | PARSE_JSON_STRICT | strict | green |

**Risk** | Test | **Covers**
---|---|---
encoding | shared | `PARSE_JSON_STRICT`, `PARSE_JSON`

| PARSE_JSON | legacy | pending |
MD
run_rc 0 slice --refs --body PARSE_JSON
has -F 'Keep this example.'
for ac in 3 4 6 7; do has -F "AC-$ac:"; done
hasnt -E 'AC-(1|2|5):|fenced|strict \| green'
has -F '| x \| y | PARSE_JSON | loose | red |'
has -F '**Risk** | Test | **Covers**'
has -F 'encoding | shared'
has -F '| PARSE_JSON | legacy | pending |'
run_rc 0 slice --refs --body PARSE_JSON PARSE_JSON_STRICT
has -F 'AC-1:'
has -F 'AC-2:'
has -F 'strict | green'
hasnt -E 'AC-5:|fenced'
[[ $(grep -c 'encoding | shared' <<<"$out") == 1 ]] || fail "shared Covers row repeated"
run_rc 0 slice --refs --body --lines PARSE_JSON
for marker in 'loose | red' 'encoding | shared' 'legacy | pending'; do
  n="$(grep -nF "$marker" "$links" | cut -d: -f1)"
  has -F "SPEC-9993-links.md:$n-$n	PARSE_JSON §10 row"
done
[[ $(grep -c '§10 row' <<<"$out") == 3 ]] || fail "unexpected mapping in --lines"
[[ $(grep -c '§10 table header' <<<"$out") == 2 ]] || fail "invented a legacy header"

# A parent and child can be requested together or in either order. The
# parent's cap can land inside the child, whose own budget still applies.
CASE=slice-overlap
overlap="$SL/docs/graph/specs/SPEC-9992-overlap.md"
cat > "$overlap" <<'MD'
## 4. Contracts
### Contract: READ_BOTH
See §6 and §6.1.
### Contract: READ_CHILD
See §6.1.9.
### Contract: READ_PARENT
See §6.
## 6. Shapes
Parent field.
### 6.1 Details
Child field.
### 6.2 Sibling
Sibling field.
MD
for request in 'READ_BOTH' 'READ_CHILD READ_PARENT' 'READ_PARENT READ_CHILD'; do
  run_rc 0 slice --refs --body $request
  has -F 'SPEC-9992-overlap.md:8	## 6. Shapes'
  has -F 'SPEC-9992-overlap.md:10	### 6.1 Details'
  for field in Parent Child Sibling; do
    [[ $(grep -Fxc "$field field." <<<"$out") == 1 ]] || fail "wrong $field count for $request"
  done
done
# Place 77 lines above the child heading, so just its first field fits.
awk '/^### 6.1 / {for (i=1; i<=76; i++) print "padding"} {print}
     /^Child field/ {print "Child tail."}' "$overlap" > "$TMP/capped"
cp "$TMP/capped" "$overlap"
run_rc 0 slice --refs --body READ_BOTH READ_PARENT
[[ $(grep -c 'more line(s)' <<<"$out") == 1 ]] || fail "repeated truncation pointer"
[[ $(grep -Fxc 'Child field.' <<<"$out") == 1 ]] || fail "partial overlap repeated"
has -F 'Child tail.'
has -F 'SPEC-9992-overlap.md:88-90'
hasnt -F 'Sibling field.'
rm "$links" "$overlap"

# Exit codes and stderr (slice_unknown_slug_exits_one_and_prints_the_known_ones,
# slice_fenced_heading_is_not_a_slug,
# slice_slug_in_two_specs_notes_both_files, slice_without_slugs_is_a_usage_error).
CASE=slice-exit; errf="$TMP/slice.err"
out="$(slice NOPE_MISSING GAMMA_HOLDS 2>"$errf")" && rc=0 || rc=$?
[[ $rc -eq 1 ]] || fail "unknown slug: exit $rc, want 1"
has -F 'Gamma body.'
out="$(cat "$errf")"; has -F NOPE_MISSING
run_rc 1 slice NOT_A_HEADING_IN_A_FENCE
for f in SPEC-9996-share-a SPEC-9997-share-b; do
  printf -- '---\nstatus: draft\n---\n# fixture\n## 4. Functional contracts\n### Contract: SHARED_TWICE\nShared body.\n' \
    > "$SL/docs/graph/specs/$f.md"
done
# A fenced example of the same key is still part of the second block.
shared="$SL/docs/graph/specs/SPEC-9997-share-b.md"
printf '~~~markdown\n### Failure: SHARED_TWICE\n~~~\n' >> "$shared"
out="$(slice SHARED_TWICE 2>"$errf")" && rc=0 || rc=$?
[[ $rc -eq 0 ]] || fail "slug in two specs: exit $rc, want 0"
has -F 'SPEC-9996-share-a.md:6-7'
has -F 'SPEC-9997-share-b.md:6-10'
has -F '### Failure: SHARED_TWICE'
out="$(cat "$errf")"
has -F SHARED_TWICE
has -F SPEC-9996-share-a.md
has -F SPEC-9997-share-b.md
run_rc 2 slice

# A real collision in the later file invalidates even the earlier match.
printf '### Failure: SHARED_TWICE\nInterrupted.\n' >> "$shared"
slice SHARED_TWICE > "$TMP/actual" 2>"$errf" && rc=0 || rc=$?
out="$(cat "$errf")"
[[ $rc -eq 1 ]] || fail "contract/failure collision: exit $rc, want 1"
[[ ! -s "$TMP/actual" ]] || fail "ambiguous slug printed a slice"
has -F 'ambiguous SHARED_TWICE in docs/graph/specs/SPEC-9997-share-b.md at lines 6 and 11'
has -i 'resolve'
hasnt -F 'no `###'
hasnt -F 'each sliced'

# Repeated contracts and repeated failures must lose only their own output.
# FIRST still needs its shared criterion, row and §6.1, but not SECOND's §6.2.
printf '### Contract: SECOND\nConflicting contract.\n' >> "$SL/docs/graph/specs/SPEC-9995-joint.md"
printf '### Failure: BETA_BREAKS\nConflicting failure.\n' >> "$SPECF"
for mode in --body --lines; do
  slice --refs "$mode" FIRST THIRD > "$TMP/expected" 2>"$errf"
  [[ ! -s "$errf" ]] || fail "unrequested duplicates affected $mode"
  slice --refs "$mode" SECOND FIRST BETA_BREAKS THIRD SECOND > "$TMP/actual" 2>"$errf" && rc=0 || rc=$?
  out="$(cat "$errf")"
  [[ $rc -eq 1 ]] || fail "mixed $mode: exit $rc, want 1"
  has -F 'ambiguous SECOND in docs/graph/specs/SPEC-9995-joint.md'
  has -F 'ambiguous BETA_BREAKS in docs/graph/specs/SPEC-9999-slice.md'
  cmp "$TMP/expected" "$TMP/actual" || fail "mixed $mode changed the unaffected slices"
done
rm "$SL/docs/graph/specs/SPEC-9995-joint.md" "$SL/docs/graph/specs/SPEC-9994-other.md"
CASE=""

# ---- ROW CELLS ------------------------------------------------------------
# A §10 row whose cell count differs from its header reads its status from the
# wrong column. Cases run through collect_case, so no case hides another.
CL="$TMP/cells"
mkdir -p "$CL/docs/graph/specs" "$CL/tests"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$CL/docs/graph/"
printf 'def test_cells():\n    """CELL_ALPHA CELL_BETA"""\n' > "$CL/tests/test_cells.py"
cells_lint() { python3 "$CL/docs/graph/spec-lint.py"; }
# cells_spec NAME ROW_ALPHA ROW_BETA: a signed draft (it owes a §10 row per
# contract) with a five-cell header and the two rows given verbatim.
cells_spec() {
  local f="$CL/docs/graph/specs/$1.md"
  rm -f "$CL"/docs/graph/specs/*.md
  {
    printf -- '---\nstatus: draft\nstatus_date: 2026-09-28\n---\n\n# %s\n\n## 0. Metadata\n' "$1"
    printf -- '- **Status:** see frontmatter (single home)\n- **Sign-offs:** product [x] · architect [x] · tester [x] · security [ ]\n\n'
    printf '## 4. Functional contracts\n\n### Contract: CELL_ALPHA\n- **Given:** a\n\n### Contract: CELL_BETA\n- **Given:** b\n\n'
    printf '## 7. Failure modes\n\n### Failure: CELL_FAILS\n- **Trigger:** x\n\n'
    printf '## 9. Acceptance criteria\n\n- [ ] AC-1: a — maps to CELL_ALPHA\n- [ ] AC-2: b — maps to CELL_BETA\n\n'
    printf '## 10. Test mapping\n\n| Contract / Failure | Test name | Test file | Level | Status |\n|---|---|---|---|---|\n'
    printf '%s\n%s\n' "$2" "$3"
  } > "$f"
  CSPEC="$f"
}
cline() { grep -n -F -x -- "$1" "$CSPEC" | head -1 | cut -d: -f1; }
# one output line holds the spec name, the line number and both counts
cells_named() {  # $1=spec file name $2=line $3=header count $4=row count
  python3 -c '
import re, sys
name, line, h, r, out = sys.argv[1:6]
word = lambda n, s: re.search(r"(?<!\d)" + n + r"(?!\d)", s)
sys.exit(0 if any(name in l and word(line, l) and word(h, l) and word(r, l)
                  for l in out.splitlines()) else 1)' "$1" "$2" "$3" "$4" "$out" \
    || fail "no finding line naming $1, line $2, $3 and $4 cells"
}
GOOD_A='| CELL_ALPHA | test_cells | tests/test_cells.py | unit | red |'

case_row_one_cell_fewer() {
  # G2a: one cell fewer fails, naming spec, line and both counts (5 and 4).
  # G2b (folded): one cell more fails the same way (5 and 6).
  local row n
  row='| CELL_BETA | test_cells | tests/test_cells.py | red |'
  cells_spec SPEC-0101-cells "$GOOD_A" "$row"; n="$(cline "$row")"
  run_rc 1 cells_lint; cells_named SPEC-0101-cells.md "$n" 5 4
  row='| CELL_BETA | test_cells | tests/test_cells.py | unit | red | extra |'
  cells_spec SPEC-0102-cells "$GOOD_A" "$row"; n="$(cline "$row")"
  run_rc 1 cells_lint; cells_named SPEC-0102-cells.md "$n" 5 6
}
case_row_escaped_pipe_is_one_cell() {
  # G2c (guard): an escaped pipe `\|` is one cell.
  # G2d (guard, folded): outer pipes are optional, as GFM allows; the table
  # after §10's is a second table whose rows drop them.
  cells_spec SPEC-0103-cells "$GOOD_A" '| CELL_BETA | test_a\|b | tests/test_cells.py | unit | red |'
  run_rc 0 cells_lint
  cells_spec SPEC-0104-cells "$GOOD_A" '| CELL_BETA | test_cells | tests/test_cells.py | unit | red'
  printf '\n| Note | Detail |\n|---|---|\nfirst | one\n| second | two\nthird | three |\n' >> "$CSPEC"
  run_rc 0 cells_lint
}
collect_case G2a+G2b case_row_one_cell_fewer "a row with a cell count off its header fails, named"
collect_case G2c+G2d case_row_escaped_pipe_is_one_cell "escaped pipes and optional outer pipes are not miscounted"
[ "$CASE_FAILED" -eq 0 ] || { printf 'spec lint contract: FAIL — the row-cell block has failing cases (above)\n'; exit 1; }

# ---- PROVED BY A RUN ----------------------------------------------------------
# P1: a plan increment reading `Tests to write (RED): none — <why>; proved by
# <run>` covers the contracts it names (grill.increment-shape); `none —
# consolidation` covers nothing.
PR="$TMP/proved"
mkdir -p "$PR/docs/graph/specs" "$PR/docs/graph/plans" "$PR/tests"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$PR/docs/graph/"
printf 'def test_sel():\n    """SELECT_TESTED"""\n' > "$PR/tests/test_sel.py"
SPECS="$PR/docs/graph/specs"
spec SPEC-0201-select active y "SELECT_TESTED:green SELECT_BY_LABEL:green"
pr_plan() { printf '## 9. Increments\n\n### Increment 1 — Add the selector\n- Spec contracts: SPEC-0201/SELECT_BY_LABEL\n- Tests to write (RED): %s\n' "$1" > "$PR/docs/graph/plans/grill.md"; }
pr_plan 'none — a declarative selector; proved by `pipeline --dry-run`'
CASE=P1; run_rc 0 python3 "$PR/docs/graph/spec-lint.py"
has 'proved by a run.*SELECT_BY_LABEL'
pr_plan 'none — consolidation'
run_rc 1 python3 "$PR/docs/graph/spec-lint.py"
has -- '- SELECT_BY_LABEL '
# P2: a `none — proved by` row cannot vouch for a contract another increment
# plans a test for (a stub that names every contract it surfaces): the later
# RED row owns that contract's coverage, and until a test carries it, it is
# uncovered.
printf '## 9. Increments\n\n### Increment 1 — Stub\n- Spec contracts: SPEC-0201/SELECT_BY_LABEL\n- Tests to write (RED): none — names only; proved by the RED wave\n\n### Increment 2 — RED\n- Spec contracts: SPEC-0201/SELECT_BY_LABEL\n- Tests to write (RED): §10 `test_select_by_label`\n' > "$PR/docs/graph/plans/grill.md"
CASE=P2; run_rc 1 python3 "$PR/docs/graph/spec-lint.py"
has -- '- SELECT_BY_LABEL '
hasnt 'proved by a run.*SELECT_BY_LABEL'
CASE=""

# M1: a Markdown file in the specs directory that is not `SPEC-*.md` is a
# misnamed spec. Discovery by the pattern skipped it and printed "PASS, 0 live
# spec(s)" over a directory of specs: a green over an empty set. It now fails
# and names the file; the directory's index and readme are exempt, and --slice
# says the same on stderr.
MS="$TMP/misnamed"
mkdir -p "$MS/docs/graph" "$MS/tests"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$MS/docs/graph/"
cp -R "$ROOT/tests/fixtures/misnamed-spec/specs" "$MS/docs/graph/specs"
CASE=M1; run_rc 1 python3 "$MS/docs/graph/spec-lint.py"
has 'misnamed spec, not checked: install-placement.md'
hasnt 'misnamed spec, not checked: index.md'
hasnt 'misnamed spec, not checked: README.md'
hasnt 'PASS'
run_rc 1 python3 "$MS/docs/graph/spec-lint.py" --slice PLACE_EVERY_FILE
has 'misnamed spec, not checked: install-placement.md'
CASE=""

# C1: a slug only a comment carries is a WARN and never coverage: a comment
# asserts nothing. The headline does not count it as covered, and it is not
# failed as uncovered either; a slug in a string, a docstring or a test name
# counts, and a `#` inside a string opens no comment. Comments are read by
# suffix (`#` for Python and shell, `//` and `/* */` for the C family).
CC="$TMP/comment"
mkdir -p "$CC/docs/graph/specs" "$CC/tests"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$CC/docs/graph/"
SPECS="$CC/docs/graph/specs"
spec SPEC-0301-comment active y "COMMENT_ONLY_THING:green CODE_CARRIED_THING:green"
printf 'def test_code():\n    assert run("CODE_CARRIED_THING")\n\ndef test_comment():  # COMMENT_ONLY_THING\n    pass\n' > "$CC/tests/test_c.py"
printf 'it("works", () => {}); // COMMENT_ONLY_THING\n/* COMMENT_ONLY_THING */\n' > "$CC/tests/c.test.ts"
CASE=C1; run_rc 0 python3 "$CC/docs/graph/spec-lint.py"
has 'WARN COMMENT_ONLY_THING (SPEC-0301-comment.md): only a comment carries it'
has '^spec lint: PASS — 1 live contract(s) covered.*1 more of 2 carried only by a comment'
run_rc 0 python3 "$CC/docs/graph/spec-lint.py" --list
has 'COMMENT_ONLY_THING .*COMMENT ONLY, not coverage'
printf 'echo "case # COMMENT_ONLY_THING"  # a trailing comment\n' > "$CC/tests/check.sh"
run_rc 0 python3 "$CC/docs/graph/spec-lint.py"
hasnt 'only a comment carries it'
has '^spec lint: PASS — 2 live contract(s) covered'
CASE=""

# C2: --comment-only-budget N ratchets the comment-only count, so it can only
# fall: above N fails, below N fails until the record is lowered, at N passes;
# it holds beside an uncovered backlog inside its own budget too.
CB="$TMP/comment-budget"
mkdir -p "$CB/docs/graph/specs" "$CB/tests"
cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$CB/docs/graph/"
SPECS="$CB/docs/graph/specs"
spec SPEC-0302-budget active y "COMMENT_ONLY_THING:green CODE_CARRIED_THING:green"
printf 'def test_code():\n    assert run("CODE_CARRIED_THING")\n\ndef test_comment():  # COMMENT_ONLY_THING\n    pass\n' > "$CB/tests/test_c.py"
CASE=C2; run_rc 0 python3 "$CB/docs/graph/spec-lint.py" --comment-only-budget 1
has '^spec lint: PASS — 1 live contract(s) covered.*1 more of 2 carried only by a comment (WARN, not coverage; recorded budget 1)'
run_rc 1 python3 "$CB/docs/graph/spec-lint.py" --comment-only-budget 0
has '^spec lint: FAIL — 1 live contract(s) carried only by a comment, above the recorded budget of 0'
run_rc 1 python3 "$CB/docs/graph/spec-lint.py" --comment-only-budget 2
has '^spec lint: FAIL — 1 live contract(s) carried only by a comment against a recorded budget of 2'
run_rc 1 python3 "$CB/docs/graph/spec-lint.py" --comment-only-budget
has 'comment-only-budget needs a number'
spec SPEC-0303-backlog active y "UNCOVERED_THING:green"
run_rc 0 python3 "$CB/docs/graph/spec-lint.py" --uncovered-budget 1 --comment-only-budget 1
run_rc 1 python3 "$CB/docs/graph/spec-lint.py" --uncovered-budget 1 --comment-only-budget 0
has 'carried only by a comment, above the recorded budget of 0'
CASE=""

# ---- CONTRACT FORM: KINDS ----------------------------------------------------
# A spec whose §0 carries `- **Contract form:** kinds` gives every contract a
# `Check:` line of kind test, run, review or covered, and each kind owes its own
# evidence. A spec without the line lints as before. The fixture is a live
# new-form spec holding one contract of each kind, a declared-values table and
# an accepted, untested §10 row; each case below mutates one copy of it.
KF="$TMP/kinds"
KSPEC="$KF/docs/graph/specs/SPEC-0401-kinds.md"
kinds_reset() {
  rm -rf "$KF"; mkdir -p "$KF/docs/graph/specs" "$KF/tests"
  cp "$ROOT/templates/knowledge-graph/spec-lint.py" "$KF/docs/graph/"
  cp "$ROOT/tests/fixtures/spec-forms/SPEC-0401-kinds.md" "$KSPEC"
  # The test that covers SUBMIT_VALID_FORM_RETURNS_2XX does not carry the slug:
  # the §10 Covers cell is the link (owner decision of 2026-11-10).
  printf 'def test_valid_form_accepted():\n    assert post("/submit").status == 201\n' > "$KF/tests/submit_test.py"
  printf 'def test_legacy_redirect():\n    assert get("/old").status == 301\n' > "$KF/tests/routes_test.py"
}
klint() { python3 "$KF/docs/graph/spec-lint.py" "$@"; }
# kedit OLD NEW: replace OLD (which must be in the spec) with NEW
kedit() {
  python3 - "$KSPEC" "$1" "$2" <<'PY' || fail "kedit: text not in the fixture: $2"
import sys
p, old, new = sys.argv[1:4]
s = open(p, encoding="utf-8").read()
if old not in s:
    sys.exit(1)
open(p, "w", encoding="utf-8").write(s.replace(old, new, 1))
PY
}
RUN_LINE='- **Check:** run — `make build && grep -c Send dist/index.html` → pass (2026-11-12)'
REVIEW_LINE='- **Check:** review — confirmed by reviewer spawn rev-0001 (2026-11-12)'
COVERED_LINE='- **Check:** covered — tests/routes_test.py::test_legacy_redirect'
TEST_ROW='| A valid form is refused and the customer cannot submit | tests/submit_test.py::test_valid_form_accepted | SUBMIT_VALID_FORM_RETURNS_2XX | design | green |'

case_contract_form_is_read() {
  CASE="X560 SPEC_LINT_READS_THE_CONTRACT_FORM"
  # a contract with no Check line in a spec that declares the form fails
  kinds_reset; kedit "$REVIEW_LINE" ''
  run_rc 1 klint
  has -F 'SPEC-0401-kinds.md: contract ERROR_COPY_READS_CLEARLY has no Check line in a spec that declares Contract form: kinds; add "- **Check:** test|run|review|covered"'
  # an unknown kind fails, naming the four
  kinds_reset; kedit "$REVIEW_LINE" '- **Check:** maybe — later'
  run_rc 1 klint
  has -F "contract ERROR_COPY_READS_CLEARLY has kind 'maybe'"
  has -F 'test|run|review|covered'
  # a contract alone creates no test: an unwritten `design` row fails, a flow's does not
  kinds_reset; kedit '| design | green |' '| design | pending |'; run_rc 1 klint; has -F 'plans a test because a contract exists'
  kedit '| design | pending |' '| flow | pending |'; klint > "$TMP/o" 2>&1 || true; out="$(cat "$TMP/o")"; hasnt 'because a contract exists'
  for origin in invariant characterization; do
    kinds_reset; kedit '| design | green |' "| $origin | green |"; run_rc 0 klint
  done
  kinds_reset; kedit 'tester [x]' 'tester [ ]'; run_rc 1 klint
  has -F 'status active but unsigned by tester'
  # the same spec without the form line and without Check lines is legacy:
  # every contract owes a §10 row of its own, as before
  kinds_reset; kedit '- **Contract form:** kinds' ''
  for l in "$RUN_LINE" "$REVIEW_LINE" "$COVERED_LINE" '- **Check:** test' \
           '- **Check:** run — `make routes-check` → pass (2026-11-12)'; do kedit "$l" ''; done
  run_rc 1 klint
  has -F 'contract ERROR_COPY_READS_CLEARLY has no §10 test-mapping row'
  hasnt 'contracts by kind'
  # a legacy spec may label one contract: the labelled run owes a run's
  # evidence, the unlabelled one keeps its slug-in-test link (owner decision
  # of 2026-11-10)
  kinds_reset; rm "$KSPEC"
  SPECS="$KF/docs/graph/specs"
  spec SPEC-0403-mixed active y "MIXED_LABEL_IS_RUN:green MIXED_PLAIN_THING:green"
  printf 'def test_plain():\n    """MIXED_PLAIN_THING"""\n' > "$KF/tests/test_mixed.py"
  KSPEC="$SPECS/SPEC-0403-mixed.md"
  kedit $'### Contract: MIXED_LABEL_IS_RUN\n- **Given:** a\n- **When:** b\n- **Then:** c\n' \
        $'### Contract: MIXED_LABEL_IS_RUN\n- **Given:** a\n- **When:** b\n- **Then:** c\n- **Check:** run — `make check`\n'
  run_rc 1 klint
  has -F 'SPEC-0403-mixed.md: contract MIXED_LABEL_IS_RUN has kind run but no recorded result'
  kedit '`make check`' '`make check` → pass (2026-11-12)'
  run_rc 0 klint
  has -F 'contracts by kind: test 0, run 1, review 0, covered 0, legacy-test 1'
  has '^spec lint: PASS — 2 live contract(s) covered'
  # ...and the unlabelled one is still read as a test by its slug
  printf 'def test_plain():\n    pass\n' > "$KF/tests/test_mixed.py"
  run_rc 1 klint
  has -- '- MIXED_PLAIN_THING '
}

case_each_kind_owes_its_evidence() {
  CASE="X561 SPEC_LINT_HOLDS_EACH_KIND_TO_ITS_EVIDENCE"
  # run: a live spec records the result
  kinds_reset; kedit "$RUN_LINE" '- **Check:** run — `make build && grep -c Send dist/index.html`'
  run_rc 1 klint
  has -F 'SPEC-0401-kinds.md: contract SUBMIT_BUTTON_LABEL_IS_SEND has kind run but no recorded result; add "→ pass (<date>)" after the run on its Check line'
  # ...a draft may carry the command alone (the plan); a run with no command fails
  kedit 'status: active' 'status: draft'
  run_rc 0 klint
  kedit '- **Check:** run — `make build && grep -c Send dist/index.html`' '- **Check:** run — the build'
  run_rc 1 klint
  has -F 'contract SUBMIT_BUTTON_LABEL_IS_SEND has kind run but names no command'
  # A nonempty negative result is still an unresolved run.
  kinds_reset; kedit "$RUN_LINE" "${RUN_LINE/→ pass/→ failed}"
  run_rc 1 klint
  has -F 'has kind run with unresolved result'
  kinds_reset; kedit 'product [x]' 'product [ ] · not-product [x]'
  run_rc 1 klint
  has -F 'unsigned by product'
  # review: a live spec records the reviewer's spawn id; a draft may be pending
  kinds_reset; kedit "$REVIEW_LINE" '- **Check:** review — pending'
  run_rc 1 klint
  has -F 'contract ERROR_COPY_READS_CLEARLY has kind review but no reviewer spawn id'
  kedit 'status: active' 'status: draft'
  run_rc 0 klint
  # punctuation, a revision or the question asked do not unmake a confirmation
  local form
  for form in 'confirmed by reviewer spawn rev-0001, at rev abc' 'confirmed by reviewer spawn rev-0001; rev abc' \
              'confirmed by reviewer spawn rev-0001.' '(confirmed by reviewer spawn rev-0001)' \
              'is the copy true? confirmed by reviewer spawn rev-0001)'; do
    kinds_reset; kedit "$REVIEW_LINE" "- **Check:** review — $form"
    run_rc 0 klint --list
    hasnt -F 'rev-0001.'
  done
  # ...and a sentence about a missing one is still no confirmation
  for form in 'pending; confirmed by reviewer spawn rev-0001' 'not yet confirmed by reviewer spawn rev-0001' \
              'confirmed by reviewer spawn rev-0001/2'; do
    kinds_reset; kedit "$REVIEW_LINE" "- **Check:** review — $form"
    run_rc 1 klint
  done
  # covered: the named test exists in the suite
  kinds_reset; kedit "$COVERED_LINE" '- **Check:** covered — tests/routes_test.py::test_gone'
  run_rc 1 klint
  has -F 'contract LEGACY_ROUTE_STILL_REDIRECTS has kind covered but test tests/routes_test.py::test_gone does not exist'
  kinds_reset; kedit "$COVERED_LINE" '- **Check:** covered — tests/missing_test.py::test_legacy_redirect'
  run_rc 1 klint
  has -F 'test tests/missing_test.py::test_legacy_redirect does not exist'
  # a name only a comment carries is not a test
  kinds_reset; printf '# test_legacy_redirect is still to write\n' > "$KF/tests/routes_test.py"
  run_rc 1 klint
  has -F 'test tests/routes_test.py::test_legacy_redirect does not exist'
  # declared values: one run or review Check line checks the table
  kinds_reset; kedit '- **Check:** run — `make routes-check` → pass (2026-11-12)' ''
  run_rc 1 klint
  has -F 'SPEC-0401-kinds.md: the declared-values table has no Check line'
  kinds_reset; kedit '- **Check:** run — `make routes-check` → pass (2026-11-12)' '- **Check:** run — `make routes-check`'
  run_rc 1 klint
  has -F 'the declared-values table has kind run but no recorded result'
  kinds_reset; kedit '- **Check:** run — `make routes-check` → pass (2026-11-12)' '- **Check:** test'
  run_rc 1 klint
  has -F 'the declared-values table has kind test'
}

case_test_contract_is_linked_by_covers() {
  CASE="X562 SPEC_LINT_LINKS_A_TEST_CONTRACT_BY_ITS_COVERS_CELL"
  # no §10 row covers a test contract: a shape defect, whatever the budget
  kinds_reset; kedit "$TEST_ROW" ''
  run_rc 1 klint --uncovered-budget 5
  has -F 'SPEC-0401-kinds.md: contract SUBMIT_VALID_FORM_RETURNS_2XX has kind test but no §10 row covers it; add a row whose Covers cell names SUBMIT_VALID_FORM_RETURNS_2XX'
  # an accepted, untested row covers nothing
  kinds_reset; kedit 'FAIL_LOG_WORDING | | |' 'FAIL_LOG_WORDING, SUBMIT_VALID_FORM_RETURNS_2XX | | |'
  kedit "$TEST_ROW" ''
  run_rc 1 klint
  has -F 'contract SUBMIT_VALID_FORM_RETURNS_2XX has kind test but no §10 row covers it'
  # the row's test is not in the suite: uncovered, a budget item as before
  kinds_reset; rm "$KF/tests/submit_test.py"
  run_rc 1 klint
  has -F '1/4 live contract(s) have no test'
  has -- '- SUBMIT_VALID_FORM_RETURNS_2XX '
  run_rc 0 klint --uncovered-budget 1
  # ...a dropped row covers nothing and its test is not looked for
  kinds_reset
  printf '| A double submit files twice | tests/submit_test.py::test_gone | SUBMIT_VALID_FORM_RETURNS_2XX | design | skipped dropped: merged scenario |\n' >> "$KSPEC"
  run_rc 0 klint
  kedit "$TEST_ROW" ''
  run_rc 1 klint
  has -F 'contract SUBMIT_VALID_FORM_RETURNS_2XX has kind test but no §10 row covers it'
  # ...a removed row (a test taken out as catching nothing) covers nothing either (X562)
  kinds_reset; kedit "$TEST_ROW" '| A double submit files twice | tests/submit_test.py::test_valid_form_accepted | SUBMIT_VALID_FORM_RETURNS_2XX | design | green kept: it earns its place |'
  run_rc 0 klint
  kinds_reset; kedit "$TEST_ROW" '| A double submit files twice | tests/submit_test.py::test_valid_form_accepted | SUBMIT_VALID_FORM_RETURNS_2XX | design | green removed: caught nothing |'
  run_rc 1 klint
  has -F 'contract SUBMIT_VALID_FORM_RETURNS_2XX has kind test but no §10 row covers it'
  # Covers names only this spec's contracts and failures: a typo is drift
  kinds_reset; kedit '| SUBMIT_VALID_FORM_RETURNS_2XX | design |' '| SUBMIT_VALID_FORM_RETURNS_2XY, SUBMIT_VALID_FORM_RETURNS_2XX | design |'
  run_rc 1 klint
  has -F 'Covers cell names SUBMIT_VALID_FORM_RETURNS_2XY, which is not a contract or failure of this spec'
  # the row's cells: Test is path::name, Origin and Status from their sets
  kinds_reset; kedit 'tests/submit_test.py::test_valid_form_accepted' 'test_valid_form_accepted'
  run_rc 1 klint
  has -F "Test cell 'test_valid_form_accepted' is not file::name"
  kinds_reset; kedit '| design | green |' '| hunch | green |'
  run_rc 1 klint
  has -F "Origin 'hunch'"
  kinds_reset; kedit '| design | green |' '| design | done |'
  run_rc 1 klint
  has -F "Status 'done'"
  # an implemented spec has no row still red or pending
  kinds_reset; kedit 'status: active' 'status: implemented'; kedit '| design | green |' '| design | pending |'
  run_rc 1 klint
  has -F 'implemented, but the §10 row for tests/submit_test.py::test_valid_form_accepted is `pending`'
  # no vacuous pass: live contracts and no test file at all is a green lie
  kinds_reset; rm "$KF"/tests/*
  run_rc 1 klint
  has -i 'green lie'
}

case_nothing_to_test_needs_no_rows() {
  CASE="X563 SPEC_LINT_ACCEPTS_A_SPEC_WITH_NOTHING_TO_TEST"
  # only run and review contracts: no §10 rows and no tester sign-off owed
  kinds_reset
  python3 - "$KSPEC" <<'PY'
import re, sys
p = sys.argv[1]; s = open(p, encoding="utf-8").read()
s = re.sub(r"### Contract: SUBMIT_VALID_FORM_RETURNS_2XX.*?(?=### Contract: SUBMIT_BUTTON)", "", s, flags=re.S)
s = re.sub(r"### Contract: LEGACY_ROUTE_STILL_REDIRECTS.*?(?=### Declared values)", "", s, flags=re.S)
s = s.replace("- [ ] AC-1: a valid form is accepted — maps to SUBMIT_VALID_FORM_RETURNS_2XX\n", "")
s = s.split("## 10.")[0] + "## 10. Test design for risks\n"
s = s.replace("tester [x]", "tester [ ]")
open(p, "w", encoding="utf-8").write(s)
PY
  rm "$KF"/tests/*
  run_rc 0 klint
  has '^spec lint: PASS — 2 live contract(s) covered'
  has -F 'contracts by kind: test 0, run 2, review 1, covered 0, legacy-test 0'
  kedit '- **Contract form:** kinds' $'- **Contract form:** kinds\n- **Trust path:** yes'
  run_rc 1 klint; has -F 'status active but unsigned by tester'
  kedit 'tester [ ]' 'tester [x]'; run_rc 0 klint
}

case_counts_by_kind() {
  CASE="X564 SPEC_LINT_COUNTS_CONTRACTS_BY_KIND"
  # the declared-values table counts by its Check line's kind; a legacy spec
  # beside it counts as legacy-test
  kinds_reset
  SPECS="$KF/docs/graph/specs"
  spec SPEC-0402-legacy active y "OLD_FORM_THING:green"
  printf 'def test_old():\n    """OLD_FORM_THING"""\n' > "$KF/tests/test_old.py"
  run_rc 0 klint
  has -F 'contracts by kind: test 1, run 2, review 1, covered 1, legacy-test 1'
  has '^spec lint: PASS — 5 live contract(s) covered'
  # --list names each new-form contract's evidence
  run_rc 0 klint --list
  has -F 'SUBMIT_BUTTON_LABEL_IS_SEND  (SPEC-0401-kinds.md)  ->  run: `make build && grep -c Send dist/index.html` → pass (2026-11-12)'
  has -F 'ERROR_COPY_READS_CLEARLY  (SPEC-0401-kinds.md)  ->  review: confirmed by reviewer spawn rev-0001'
  has -F 'LEGACY_ROUTE_STILL_REDIRECTS  (SPEC-0401-kinds.md)  ->  covered: tests/routes_test.py::test_legacy_redirect'
  has -F 'SUBMIT_VALID_FORM_RETURNS_2XX  (SPEC-0401-kinds.md)  ->  tests/submit_test.py::test_valid_form_accepted'
  # a tree of legacy specs alone prints no kinds line
  rm "$KSPEC"
  run_rc 0 klint
  hasnt 'contracts by kind'
}

case_slice_reads_the_new_form() {
  CASE="X565 SPEC_LINT_SLICES_A_NEW_FORM_SPEC"
  kinds_reset
  run_rc 0 klint --slice SUBMIT_VALID_FORM_RETURNS_2XX
  has -F -- '- **Check:** test'
  has -F '| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |'
  has -F "$TEST_ROW"
  hasnt -F 'accepted, untested'
  hasnt 'has no §10 test-mapping row'
  run_rc 0 klint --slice FAIL_LOG_WORDING
  has -F 'accepted, untested'
  run_rc 0 klint --slice --lines SUBMIT_VALID_FORM_RETURNS_2XX
  [[ "$(grep -c -F '§10 row' <<<"$out")" -eq 1 ]] || fail "--lines: want 1 '§10 row' range"
  # a run contract has no §10 row and says so
  run_rc 0 klint --slice SUBMIT_BUTTON_LABEL_IS_SEND
  has -F 'Check:** run'
}
case_test_cell_reads_as_the_worth_check_does() {
  CASE="X941 SPEC_LINT_READS_A_TEST_CELL_AS_THE_WORTH_CHECK_DOES"
  # a TypeScript or JavaScript test is named by its title, spaces included,
  # up to the end of the cell; the row is lint-clean and links its contract
  kinds_reset
  printf 'import { expect, test } from "vitest";\n\ntest("frame policy denies embedding", () => {\n  expect(frame("DENY")).toBe(true);\n});\n' > "$KF/tests/frame.test.ts"
  kedit "$TEST_ROW" '| A page is framed by another origin | tests/frame.test.ts::frame policy denies embedding | SUBMIT_VALID_FORM_RETURNS_2XX | security control | green |'
  run_rc 0 klint
  hasnt 'not file::name'
  has '^spec lint: PASS — 4 live contract(s) covered'
  run_rc 0 klint --list
  has -F 'SUBMIT_VALID_FORM_RETURNS_2XX  (SPEC-0401-kinds.md)  ->  tests/frame.test.ts::frame policy denies embedding'
  # a title the suite does not hold leaves the contract uncovered, as a missing test does
  kedit 'frame policy denies embedding |' 'frame policy allows embedding |'
  run_rc 1 klint
  has -- '- SUBMIT_VALID_FORM_RETURNS_2XX '
  # a cell path is read normalised, as the worth check matches it
  kinds_reset; kedit '| tests/submit_test.py::test_valid_form_accepted |' '| ./tests/submit_test.py::test_valid_form_accepted |'
  run_rc 0 klint --list
  has -F 'SUBMIT_VALID_FORM_RETURNS_2XX  (SPEC-0401-kinds.md)  ->  tests/submit_test.py::test_valid_form_accepted'
  # a method of a class is named Class::method, as the worth check names it
  kinds_reset
  printf 'class TestSubmit:\n    def test_valid_form_accepted(self):\n        assert post("/submit").status == 201\n' > "$KF/tests/submit_test.py"
  kedit '| tests/submit_test.py::test_valid_form_accepted |' '| tests/submit_test.py::TestSubmit::test_valid_form_accepted |'
  run_rc 0 klint --list
  has -F 'SUBMIT_VALID_FORM_RETURNS_2XX  (SPEC-0401-kinds.md)  ->  tests/submit_test.py::TestSubmit::test_valid_form_accepted'
  # a cell with no name, and one with no path, are still not file::name
  kinds_reset; kedit 'tests/submit_test.py::test_valid_form_accepted' 'tests/submit_test.py::'
  run_rc 1 klint
  has -F "Test cell 'tests/submit_test.py::' is not file::name"
  kinds_reset; kedit 'tests/submit_test.py::test_valid_form_accepted' '::test_valid_form_accepted'
  run_rc 1 klint
  has -F "Test cell '::test_valid_form_accepted' is not file::name"
}
collect_case X560 case_contract_form_is_read "a spec declaring Contract form: kinds owes a Check line per contract; without it the spec is legacy"
collect_case X561 case_each_kind_owes_its_evidence "run, review and covered each owe their evidence, and a declared-values table one Check line"
collect_case X562 case_test_contract_is_linked_by_covers "a test contract is linked by a §10 Covers cell to a test that exists"
collect_case X563 case_nothing_to_test_needs_no_rows "a new-form spec with nothing to test owes no §10 rows and no tester sign-off"
collect_case X564 case_counts_by_kind "the summary counts contracts by kind, and only when a new-form spec is present"
collect_case X565 case_slice_reads_the_new_form "--slice prints a new-form contract's block and the §10 rows whose Covers names it"
collect_case X941 case_test_cell_reads_as_the_worth_check_does "a §10 Test cell names a spaced title, a normalised path and a class method, as the worth check reads it"
CASE=""
[ "$CASE_FAILED" -eq 0 ] || { printf 'spec lint contract: FAIL — the contract-form block has failing cases (above)\n'; exit 1; }

printf 'spec lint contract: PASS\n'
