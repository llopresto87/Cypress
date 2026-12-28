#!/usr/bin/env bash
# test-cycle.sh — tools/cycle.py, the cycle driver (SPEC-0005 "Cycle driver"):
# one read of the plan, the spawn log, the batch record, the question files and
# git prints the state of a build cycle. Every case runs the placed
# docs/graph/cycle.py in a copy of one fresh install, with a hand-written plan
# (tests/fixtures/cycle/grill.md) and golden outputs written by hand beside it.
# Hashes are taken with python3, which every host of the gate has.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PY="${PYTHON:-python3}"
FX="$ROOT/tests/fixtures/cycle"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
fail=0; ok() { echo "  $1 — OK"; }; bad() { echo "  $1 — FAIL: $2"; fail=1; }
G() { git -C "$1" -c user.name=cycle -c user.email=cycle@example.invalid "${@:2}"; }

mkdir "$T/base"
bash "$ROOT/install.sh" claude-code --project-dir "$T/base" >/dev/null 2>&1
setup() {   # a plant copy with the fixture plan and RED files, committed
  cp -R "$T/base" "$1"
  cp "$FX/grill.md" "$1/docs/graph/plans/grill.md"
  mkdir -p "$1/tests"; cp "$FX"/files/tests/* "$1/tests/"
  G "$1" init -q; G "$1" add -A; G "$1" commit -qm "install the seed and open the plan"
}
C() { local d="$1"; shift; (cd "$d" && "$PY" docs/graph/cycle.py "$@"); }
sha() { "$PY" -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"; }
REC=docs/graph/plans/u/batch-record.txt

# X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE
P="$T/p1"; setup "$P"
rc=0; out="$(C "$P" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && [[ "$(sed -n 2p <<<"$out")" == "ready RED tester: increments 1, 2, 8 (hardest low, size 7)" ]] \
  && [[ "$(sed -n 3p <<<"$out")" == "ready prose writer: increment 7 (hardest low)" ]] \
  && grep -qx 'expected-red: none' <<<"$out" \
  && [[ "$(tail -1 <<<"$out")" == "ruling pass: not owed — no unruled question entry and nothing held" ]] \
  && ok "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE: a fresh plan prints the ready RED and prose batches" \
  || bad "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE" "rc $rc: $out"
G "$P" commit -q --allow-empty -m "chore: unrelated tidy (increments 1-8)"
rc=0; out="$(C "$P" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && grep -q ' 0 committed' <<<"$out" \
  && ok "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE: an unrelated commit lands nothing" \
  || bad "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE (unrelated)" "rc $rc: $out"
for s in ALPHA BETA GAMMA; do G "$P" commit -q --allow-empty -m "feat(core): $s — implements SPEC-0001"; done
G "$P" commit -q --allow-empty -m "fix(core): DELTA — fixes SPEC-0001"   # a bug fixed through the check that exposed it
rc=0; out="$(C "$P" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && ! grep -q '^ready RED\|^ready GREEN' <<<"$out" \
  && grep -q ' 7 committed' <<<"$out" && grep -qx 'landed (inferred from commit subjects): increment(s) 1, 2, 3, 4, 5, 6, 8' <<<"$out" \
  && grep -qx 'landed: unknown (no commit names its contracts) — increment(s) 7' <<<"$out" \
  && ok "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE: commits in the existing format (implements, and fixes for a bug a check exposed) land their increments; one with no contract is unknown" \
  || bad "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE (empty)" "rc $rc: $out"

# X509 CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION and X513 CYCLE_DRIVER_RECORDS_ATOMICALLY
P="$T/p2"; setup "$P"
mkdir -p "$P/docs/graph/plans/u/questions"; cp "$FX/questions/batch-1.md" "$P/docs/graph/plans/u/questions/"
rc=0
o1="$(C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one)" || rc=$?
C "$P" record-red 2 --unit u --file tests/test_beta.sh --test beta.case_one >/dev/null || rc=$?
C "$P" record-red 8 --unit u --wrong "fails on a missing fixture, not the contract" >/dev/null || rc=$?
G "$P" commit -q --allow-empty -m "docs: the guide"
o2="$(C "$P" record-tip --unit u --fail 7 guide.links)" || rc=$?
[[ $rc -eq 0 ]] && cmp -s "$FX/record.out" "$P/$REC" \
  && [[ "$o1" == "recorded: increment 1 — 1 file(s), 1 test id(s) in $REC" ]] \
  && [[ "$o2" == "recorded: tip — 2 expected-red, 0 not run, 1 failure(s) attributed in $REC" ]] \
  && ok "X513 CYCLE_DRIVER_RECORDS_ATOMICALLY: record-red and record-tip write the record the fixture holds" \
  || bad "X513 CYCLE_DRIVER_RECORDS_ATOMICALLY" "rc $rc; $o1; $o2; $(diff "$FX/record.out" "$P/$REC" 2>&1 | head -20)"
rc=0; out="$(C "$P" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && [[ "$out" == "$(cat "$FX/held.out")" ]] \
  && ok "X509 CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION: each of the three conditions and two dependents, as held.out" \
  || bad "X509 CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION" "rc $rc; $(diff <(echo "$out") "$FX/held.out" | head -20)"

# X513 a re-record with other hashes needs the ruling, and keeps the old hash
P4="$T/p4"; cp -R "$P" "$P4"
old="$(sha "$P4/tests/test_alpha.sh")"
echo 'echo "alpha.case_one: FAIL (amended)"; exit 1' > "$P4/tests/test_alpha.sh"
before="$(sha "$P4/$REC")"
rc=0; C "$P4" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null 2>"$T/err" || rc=$?
[[ $rc -eq 2 ]] && [[ "$(sha "$P4/$REC")" == "$before" ]] && grep -q -- '--ruling' "$T/err" \
  && C "$P4" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one --ruling R1.9 >/dev/null \
  && grep -qx "ruled R1.9 1 $old tests/test_alpha.sh" "$P4/$REC" \
  && grep -qx "red 1 $(sha "$P4/tests/test_alpha.sh") tests/test_alpha.sh" "$P4/$REC" \
  && ok "X513 CYCLE_DRIVER_RECORDS_ATOMICALLY: other hashes are refused without --ruling and kept as ruled with it" \
  || bad "X513 CYCLE_DRIVER_RECORDS_ATOMICALLY (ruling)" "rc $rc: $(cat "$T/err")"

# X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES
P3="$T/p3"; cp -R "$P" "$P3"
echo 'echo changed' > "$P3/tests/test_alpha.sh"; rm "$P3/tests/test_beta.sh"
now="$(sha "$P3/tests/test_alpha.sh")"
rc=0; out="$(C "$P3" --unit u 2>&1)" || rc=$?
[[ $rc -eq 1 ]] && grep -qx "mismatch: tests/test_alpha.sh — increment 1 recorded a1832c32a429, now ${now:0:12}" <<<"$out" \
  && grep -qx "mismatch: tests/test_beta.sh — increment 2 recorded cdd2f37440bb, now missing" <<<"$out" \
  && ok "X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES: a changed and a removed RED file are mismatches, exit 1" \
  || bad "X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES" "rc $rc: $out"
G "$P3" commit -q --allow-empty -m "feat(core): ALPHA — implements SPEC-0001" && G "$P3" commit -q --allow-empty -m "feat(core): BETA — implements SPEC-0001"
rc=0; out="$(C "$P3" --unit u 2>&1)" || rc=$?
[[ $rc -eq 1 && $(grep -c '^mismatch:' <<<"$out") -eq 2 ]] && ! grep -q '^expected-red: alpha.case_one' <<<"$out" \
  && ok "X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES: landing retires expected failures but preserves proof" \
  || bad "X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES (committed)" "rc $rc: $out"

# X510 a RED committed on its own stays a live lane until its own GREEN commits
P9="$T/p9"; cp -R "$P" "$P9"
C "$P9" record-red 8 --unit u --file tests/test_delta.sh --test delta.case_one >/dev/null
G "$P9" commit -q --allow-empty -m "test: RED increment 8"
G "$P9" commit -q --allow-empty -m "test(core): ALPHA — fails for SPEC-0001"
G "$P9" commit -q --allow-empty -m "docs(spec): ALPHA — implements SPEC-0001 contract text"
G "$P9" commit -q --allow-empty -m "plan: increment 3" -m "feat(core): ALPHA — implements SPEC-0001"
echo 'echo changed' > "$P9/tests/test_delta.sh"; echo 'echo changed' > "$P9/tests/test_alpha.sh"
rc=0; out="$(C "$P9" --unit u 2>&1)" || rc=$?
[[ $rc -eq 1 ]] && grep -qx 'expected-red: delta.case_one' <<<"$out" && grep -q '^mismatch: tests/test_delta.sh ' <<<"$out" \
  && grep -qx 'expected-red: alpha.case_one' <<<"$out" && grep -q '^mismatch: tests/test_alpha.sh ' <<<"$out" \
  && ! grep -q '^landed (inferred' <<<"$out" \
  && ok "X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES: a RED, spec or plan commit naming the slug lands nothing: still expected-red and still checked" \
  || bad "X510 CYCLE_DRIVER_CHECKS_THE_RED_HASHES (RED committed alone)" "rc $rc: $out"

# GREEN evidence can be split across independent repositories in one umbrella.
U="$T/umbrella"; setup "$U"
for child in api ui tmp; do G "$U" init -q "$child"; done
G "$U/ui" commit -q --allow-empty -m "feat(ui): ALPHA — implements SPEC-0999"
out="$(C "$U" --unit u)"
grep -q ' 0 committed' <<<"$out" || bad "X508 a sibling's homonymous contract" "$out"
# An explicitly named checkout controls landing of the pair, even when
# the unqualified RED is recorded against a different local test directory.
sed 's|src/alpha.py|api/src/alpha.py|' "$FX/grill.md" > "$U/docs/graph/plans/grill.md"
G "$U/ui" commit -q --allow-empty -m "feat(ui): ALPHA — implements SPEC-0001"
out="$(C "$U" --unit u)"
grep -q ' 0 committed' <<<"$out" && grep -q 'unknown .*increment(s) 1, 3, 7' <<<"$out" \
  || bad "X508 absent target history stays unknown" "$out"
G "$U/api" commit -q --allow-empty -m "feat(api): ALPHA — implements SPEC-0999"
out="$(C "$U" --unit u)"
grep -q ' 0 committed' <<<"$out" || bad "X508 wrong child or spec" "$out"
G "$U/api" commit -q --allow-empty -m "feat(api): ALPHA — implements SPEC-0001"
G "$U/tmp" commit -q --allow-empty -m "feat(scratch): DELTA — implements SPEC-0001"
ln -s tmp "$U/alias"
out="$(C "$U" --unit u)"
grep -qx 'landed (inferred from commit subjects): increment(s) 1, 3' <<<"$out" \
  && ok "X508 one child lands its contracts; empty, scratch and linked directories add none" \
  || bad "X508 single child" "$out"
G "$U/ui" commit -q --allow-empty -m "feat(ui): GAMMA — implements SPEC-0001"
G "$U" commit -q --allow-empty -m "feat(root): BETA — implements SPEC-0001"
out="$(C "$U" --unit u)"
grep -qx 'landed (inferred from commit subjects): increment(s) 1, 2, 3, 4, 5, 6' <<<"$out" \
  && ok "X508 combine umbrella and sibling GREEN subjects" || bad "X508 multiple children" "$out"
mv "$U/.git" "$T/umbrella-git"
out="$(C "$U" --unit u)"
grep -qx 'landed (inferred from commit subjects): increment(s) 1, 3, 5, 6' <<<"$out" \
  && ok "X508 sibling histories work without umbrella history" || bad "X508 no umbrella git" "$out"

# X508 with no git history, landing is unknown and the driver still reports
P10="$T/p10"; cp -R "$P" "$P10"; rm -rf "$P10/.git"
rc=0; out="$(C "$P10" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && grep -qx 'landed: unknown (no commit names its contracts) — increment(s) 1, 2, 3, 4, 5, 6, 7, 8' <<<"$out" \
  && ok "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE: with no git, every increment is landed: unknown, exit 0" \
  || bad "X508 CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE (no git)" "rc $rc: $out"

# X511 CYCLE_DRIVER_REFUSES_MALFORMED_INPUT
refused() {   # $1 label, $2 plant, $3 stderr prefix; the rest is the command
  local label="$1" d="$2" want="$3"; shift 3
  local rc=0 o
  o="$(C "$d" "$@" 2>"$T/err")" || rc=$?
  [[ $rc -eq 2 && -z "$o" && $(wc -l <"$T/err") -eq 1 ]] && grep -q "^cycle: $want" "$T/err" \
    && ok "X511 CYCLE_DRIVER_REFUSES_MALFORMED_INPUT: $label" \
    || bad "X511 CYCLE_DRIVER_REFUSES_MALFORMED_INPUT: $label" "rc $rc; out: $o; err: $(cat "$T/err")"
}
P5="$T/p5"; cp -R "$P" "$P5"; echo "bogus line" >> "$P5/$REC"
refused "an unknown record kind" "$P5" "$REC:10: " --unit u
P5="$T/p6"; cp -R "$P" "$P5"; echo "not json" >> "$P5/docs/graph/plans/spawns.jsonl"
refused "a spawn log line that is not JSON" "$P5" "docs/graph/plans/spawns.jsonl:1: " --unit u
P5="$T/p11"; cp -R "$P" "$P5"; printf 'test 1 \377\n' >> "$P5/$REC"
refused "a batch record that is not UTF-8" "$P5" "$REC: " --unit u
P5="$T/p12"; cp -R "$P" "$P5"; printf '{"a": "\377"}\n' >> "$P5/docs/graph/plans/spawns.jsonl"
refused "a spawn log that is not UTF-8" "$P5" "docs/graph/plans/spawns.jsonl: " --unit u
P5="$T/p7"; cp -R "$P" "$P5"
"$PY" - "$P5/docs/graph/plans/grill.md" <<'PY'
import sys
p = sys.argv[1]; t = open(p, encoding="utf-8").read()
open(p, "w", encoding="utf-8").write(t.replace("- Effort: low\n- Phase: RED\n- Depends on: none", "- Effort: low\n- Phase: RED\n- Depends on: increment 2", 1))
PY
refused "a forward dependency in §9" "$P5" "docs/graph/plans/grill.md: " --unit u
before="$(sha "$P/$REC")"
refused "record-red of a GREEN" "$P" "docs/graph/plans/grill.md: increment 3 " record-red 3 --unit u --file tests/test_alpha.sh --test x
[[ "$(sha "$P/$REC")" == "$before" ]] || bad "X511 CYCLE_DRIVER_REFUSES_MALFORMED_INPUT" "a refused record-red changed the record"

# X512 CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY
s1="$(G "$P" status --porcelain)"; r1="$(sha "$P/$REC")"
a="$(C "$P" --unit u)"; b="$(C "$P" --unit u)"
[[ "$a" == "$b" && "$s1" == "$(G "$P" status --porcelain)" && "$r1" == "$(sha "$P/$REC")" ]] \
  && ok "X512 CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY: two runs are byte-identical and write nothing" \
  || bad "X512 CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY" "outputs or tree differ"

# X514 CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT: a spawn log brief.py wrote
P="$T/p8"; setup "$P"
printf 'Write the RED test for increment 1.\n' > "$T/part.txt"
(cd "$P" && "$PY" docs/graph/brief.py --role tester --spawn-id orchestrator.1 \
   --task "write the RED test for increment 1" --route "protocol.test-first RED names tester" \
   --effort "low (fixture)" --part "$T/part.txt" >/dev/null 2>&1)
rc=0; out="$(C "$P" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 && "$out" == "$(cat "$FX/fresh.out")" ]] \
  && ok "X514 CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT: the placed tool reads the spawn log brief.py wrote" \
  || bad "X514 CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT" "rc $rc; $(diff <(echo "$out") "$FX/fresh.out" | head -20)"

# X968 to X974 (SPEC-0005 "Design readiness"): a plan whose §0 sets
# `Design readiness: from 1` governs its RED and GREEN increments. One plant,
# the fixture plan with that floor, increment 1 consequential and 2 routine,
# and a spec whose two contracts they cite.
P="$T/design"; setup "$P"
PLAN="$P/docs/graph/plans/grill.md"; SPEC="$P/docs/graph/specs/SPEC-0001-design.md"
edit() { "$PY" -c 'from pathlib import Path; import sys; p=Path(sys.argv[1]); t=p.read_text(); assert sys.argv[2] in t, sys.argv[2]; p.write_text(t.replace(sys.argv[2], sys.argv[3], 1))' "$@"; }
edit "$PLAN" "## 9. Implementation Plan" $'## 0. Metadata\n- Design readiness: from 1\n\n## 9. Implementation Plan'
edit "$PLAN" "- Files touched: \`tests/test_alpha.sh\`" $'- Design: consequential — the transition and its refusal path\n- Files touched: `tests/test_alpha.sh`'
edit "$PLAN" "- Files touched: \`tests/test_beta.sh\`" $'- Design: routine — existing behavior\n- Files touched: `tests/test_beta.sh`'
mkdir -p "$P/docs/graph/specs"
cat > "$SPEC" <<'SPECEOF'
---
status: draft
---
## 0. Metadata
- **Trust path:** no
## 4. Functional contracts
### Contract: ALPHA
- **Then:** alpha is correct
- **Check:** run — command
### Contract: BETA
- **Then:** beta is correct
- **Check:** run — command
## 9. Acceptance criteria
- [ ] AC-1: alpha holds
SPECEOF

# X968 CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN
x=0; out="$(C "$P" --unit u)"
grep -qx 'held: increment 1 — design readiness: no reconciled design recorded' <<<"$out" || x=1
grep -qx 'held: increment 3 — design readiness: name `Design: routine — basis` or `consequential — basis` in §9' <<<"$out" || x=1
grep -q '^ready RED tester: increment 2 ' <<<"$out" || x=1     # routine: its own line is the record
grep -q '^ruling pass: not owed — no unruled question entry; increment(s) 1, 3, .* held for design readiness (record-design)$' <<<"$out" || x=1
cp "$PLAN" "$T/governed.md"; edit "$PLAN" "- Design readiness: from 1" ""
grep -q '^ready RED tester: increments 1, 2, 8' <<<"$(C "$P" --unit u)" || x=1   # no floor: the plan is not governed
cp "$T/governed.md" "$PLAN"
[[ $x == 0 ]] && ok "X968 CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN: from the floor, a consequential increment with no recorded design, or one with no Design line, is held and named; a routine one is ready; without the floor nothing is held" \
  || bad "X968 CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN" "$out"

# A routine GREEN needs no design record until an upstream or recurring
# finding reopens its decision. Independent work stays ready throughout.
(
  P="$T/routine"; setup "$P"
  PL="$P/docs/graph/plans/grill.md"; mkdir -p "$P/docs/graph/plans/u"
  cat >"$PL" <<'PLAN'
## 0. Metadata
- Design readiness: from 01
## 9. Plan
### Increment 01 — first
- Phase: GREEN
- Design: routine — follow the existing rule
- Spec contracts: none
- Files touched: src/first.py
- Depends on: none
- Effort: low
### Increment 2 — unrelated
- Phase: GREEN
- Design: routine — reuse the formatter
- Spec contracts: none
- Files touched: src/other.py
- Depends on: none
- Effort: low
PLAN
  for cause in design:wrong-rule implementation:stale-state; do
    printf 'review 1 r1 reviewer %040d blocked %s\n' 1 "$cause" >"$P/$REC"
    if [[ $cause == implementation:* ]]; then
      C "$P" --unit u | grep -q '^ready GREEN implementer: increments 1, 2 ' || exit 1
      printf 'review 01 r2 reviewer %040d blocked %s\n' 2 "$cause" >>"$P/$REC"
    fi
    out="$(C "$P" --unit u)" || exit 1
    grep -q "^held: increment 1 — design readiness: reopen causal decision: $cause" <<<"$out" \
      && grep -q '^ready GREEN implementer: increment 2 ' <<<"$out" || exit 1
    C "$P" record-design 1 --unit u --evidence settled >/dev/null 2>&1 && exit 1
    C "$P" record-design 01 --unit u --evidence settled --resolution decision-4 >/dev/null || exit 1
    C "$P" --unit u | grep -q '^ready GREEN implementer: increments 1, 2 ' || exit 1
  done
) && ok "X972 routine GREEN holds until an upstream or repeated cause is resolved" \
  || bad "X972 routine review" "$(C "$T/routine" --unit u 2>&1)"

# X969 CYCLE_DRIVER_RECORDS_DESIGN_READINESS
x=0; rc=0; err="$(C "$P" record-design 1 --unit u --evidence reconciled 2>&1)" || rc=$?
[[ $rc -eq 2 ]] && grep -q 'consequential design needs --challenge' <<<"$err" || x=1
[[ ! -f "$P/$REC" ]] || x=1
C "$P" record-design 1 2 --unit u --evidence "plan §8" --challenge "press of the plan" >/dev/null || x=1
grep -qE '^design 1 [0-9a-f]{64} plan §8$' "$P/$REC" && grep -qx 'challenge 1 press of the plan' "$P/$REC" \
  && grep -qE '^design 2 [0-9a-f]{64} plan §8$' "$P/$REC" || x=1
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
[[ $x == 0 ]] && ok "X969 CYCLE_DRIVER_RECORDS_DESIGN_READINESS: record-design writes one design line per increment and the challenge; a consequential design without one is refused and writes nothing" \
  || bad "X969 CYCLE_DRIVER_RECORDS_DESIGN_READINESS" "rc $rc; $err; $(cat "$P/$REC" 2>&1)"

# X970 CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES
x=0
edit "$SPEC" "run — command" "run — command → pass (2026-12-01)"
edit "$SPEC" "- [ ] AC-1" "- [x] AC-1"
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
edit "$SPEC" "alpha is correct" "alpha refuses an invalid state"
out="$(C "$P" --unit u)"
grep -qx 'held: increment 1 — design readiness: approved design is stale; reconcile affected changes and record-design again' <<<"$out" || x=1
grep -q '^ready RED tester: increment 2 ' <<<"$out" || x=1
C "$P" record-design 1 --unit u --evidence "amended §4" --challenge "press of the plan" >/dev/null || x=1
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1   # recorded again, it is ready again
[[ "$(grep -c '^design 1 ' "$P/$REC")" == 1 ]] && grep -qE '^design 1 [0-9a-f]{64} amended §4$' "$P/$REC" || x=1
[[ $x == 0 ]] && ok "X970 CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES: a run result and a ticked criterion keep the design; a changed contract holds only its increment until its design is recorded again" \
  || bad "X970 CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES" "$out"

# X971 CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES
x=0; r1="$(printf '%040d' 1)"; r2="$(printf '%040d' 2)"
cat >> "$P/docs/graph/plans/spawns.jsonl" <<'LOGEOF'
{"spawn_id":"review-1","role":"reviewer","unit":"u","increments":[1],"review_revision":"0000000000000000000000000000000000000001"}
{"spawn_id":"review-2","role":"reviewer","unit":"u","increments":[1],"review_revision":"0000000000000000000000000000000000000002"}
LOGEOF
rc=0; err="$(C "$P" record-review 1 --unit u --spawn review-1 --revision "$r2" --verdict accepted 2>&1)" || rc=$?   # not the revision it was briefed on
[[ $rc -eq 2 ]] && [[ "$err" == "cycle: review-1: no matching independent review brief for increment 1, this unit and revision" ]] || x=1
C "$P" record-review 1 --unit u --spawn review-1 --revision "$r1" --verdict blocked >/dev/null 2>&1 && x=1    # blocked names no cause
C "$P" record-review 1 --unit u --spawn review-1 --revision "$r1" --verdict blocked --cause implementation:stale-state >/dev/null || x=1
grep -qx "review 1 review-1 reviewer $r1 blocked implementation:stale-state" "$P/$REC" || x=1
out="$(C "$P" --unit u)"
grep -qx 'review outcomes (reviewer): 0/1 recorded first passes accepted; 1 blocking pass(es) among 1 recorded; unrecorded not counted' <<<"$out" || x=1
! grep -q 'reopen causal decision' <<<"$out" || x=1   # one implementation cause at one revision holds nothing
[[ $x == 0 ]] && ok "X971 CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES: record-review writes the outcome of a logged review brief at its revision; the report counts first passes by role" \
  || bad "X971 CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES" "$out; $(cat "$P/$REC")"

# X972 CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE
x=0
C "$P" record-review 1 --unit u --spawn review-2 --revision "$r2" --verdict blocked --cause implementation:stale-state >/dev/null || x=1
out="$(C "$P" --unit u)"
grep -q '^held: increment 1 — design readiness: reopen causal decision: implementation:stale-state (review-2)$' <<<"$out" || x=1
rc=0; C "$P" record-design 1 --unit u --evidence again --challenge again >/dev/null 2>&1 || rc=$?
[[ $rc -eq 2 ]] || x=1
cp "$P/$REC" "$T/rec.bak"; echo "review 1 review-3 reviewer $r1 accepted design:x" >> "$P/$REC"
rc=0; C "$P" --unit u >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1    # a cause on an accepted review is malformed
cp "$T/rec.bak" "$P/$REC"
[[ $x == 0 ]] && ok "X972 CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE: the same cause at a second revision holds the increment and record-design refuses until a resolution is named" \
  || bad "X972 CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE" "$out"

# X973 BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT
x=0; printf 'Do the task.\n' > "$P/part.txt"
Bf() { (cd "$P" && "$PY" docs/graph/brief.py --spawn-id "$1" --task t --route r --part part.txt "${@:2}"); }
rc=0; err="$(Bf d1 --role implementer --kind increment --increments 2 --unit u 2>&1 >/dev/null)" || rc=$?
[[ $rc -eq 0 ]] || x=1
rc=0; err="$(Bf d2 --role implementer --kind increment --increments 1 --unit u 2>&1 >/dev/null)" || rc=$?
[[ $rc -eq 2 ]] && grep -q '^brief: design readiness refused: increment 1: reopen causal decision' <<<"$err" || x=1
C "$P" record-design 1 --unit u --evidence again --challenge again --resolution "shared state owner ruled" >/dev/null || x=1
grep -qx 'resolved 1 review-1' "$P/$REC" && grep -qx 'resolution 1 shared state owner ruled' "$P/$REC" || x=1
! grep -q 'reopen causal decision' <<<"$(C "$P" --unit u)" || x=1
rc=0; err="$(Bf d3 --role implementer --kind increment --increments 1 --unit u 2>&1 >"$T/d3.md")" || rc=$?
[[ $rc -eq 0 ]] && grep -q '^effort: medium (consequential design; capped at medium)' <<<"$err" \
  && grep -q '^- increment 1: consequential; design [0-9a-f]\{64\}; the transition and its refusal path; reconciled: again; independent challenge: again$' "$T/d3.md" || x=1
Bf d4 --role implementer --kind fix --no-increment "a contained fix outside the plan" >/dev/null 2>&1 || x=1   # names none, says why: not governed
rc=0; Bf d5 --role implementer --kind fix >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1   # silent about its increments: refused
[[ $x == 0 ]] && ok "X973 BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT: an implementer brief for a held increment is refused; a ready one carries its design basis at medium; a brief naming no increment, with its reason, is not governed, and without one is refused" \
  || bad "X973 BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT" "rc $rc; $err"

# X974 BRIEF_RECORDS_THE_REVIEWED_REVISION
x=0; r3="$(printf '%040d' 3)"
Bf rv3 --role reviewer --kind first --increments 1 --unit u --revision "$r3" >/dev/null 2>&1 || x=1
"$PY" - "$P/docs/graph/plans/spawns.jsonl" "$r3" <<'PY' || x=1
import json, sys
r = [json.loads(l) for l in open(sys.argv[1])][-1]
assert r["spawn_id"] == "rv3" and r["review_revision"] == sys.argv[2] and r["unit"] == "u" and r["increments"] == [1], r
PY
Bf rv4 --role implementer --kind fix --increments 1 --unit u --revision "$r3" >/dev/null 2>&1 && x=1   # only a review role
Bf rv5 --role reviewer --kind first --increments 1 --unit u --revision abc >/dev/null 2>&1 && x=1        # not a 40/64 hex
C "$P" record-review 1 --unit u --spawn rv3 --revision "$r3" --verdict accepted >/dev/null || x=1
[[ $x == 0 ]] && ok "X974 BRIEF_RECORDS_THE_REVIEWED_REVISION: a review brief logs the exact revision, unit and increments record-review checks; another role or a malformed revision is refused" \
  || bad "X974 BRIEF_RECORDS_THE_REVIEWED_REVISION" "see above"

# X975 CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT
x=0
for s in ALPHA BETA; do G "$P" commit -q --allow-empty -m "feat(core): $s — implements SPEC-0001"; done   # lands 1 to 4
out="$(C "$P" --unit u)"
grep -qx 'review unrecorded: increment(s) 3, 4 landed with no recorded reviewer outcome; the first-pass ratios leave them out' <<<"$out" || x=1
grep -qx 'correction rounds: increment 1 — 2 blocking pass(es) recorded' <<<"$out" || x=1
! grep -q '^cause after a fix' <<<"$out" || x=1   # the same cause again is a recurrence, not a new one
r4="$(printf '%040d' 4)"
echo '{"spawn_id":"review-4","role":"reviewer","unit":"u","increments":[1],"review_revision":"'"$r4"'"}' >> "$P/docs/graph/plans/spawns.jsonl"
C "$P" record-review 1 --unit u --spawn review-4 --revision "$r4" --verdict blocked --cause integration:caller-path >/dev/null || x=1
out="$(C "$P" --unit u)"
grep -qx 'correction rounds: increment 1 — 3 blocking pass(es) recorded' <<<"$out" || x=1
[[ "$(grep -c '^cause after a fix' <<<"$out")" == 1 ]] \
  && grep -qx 'cause after a fix: increment 1 — integration:caller-path (review-4), first named after an earlier blocking pass' <<<"$out" || x=1
[[ $x == 0 ]] && ok "X975 CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT: a landed GREEN with no reviewer outcome is named, blocking passes are counted per increment, and a cause first named after a fix is flagged" \
  || bad "X975 CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT" "$out"

# X976 to X978 (SPEC-0005 "Visual design"): a §9 row's optional `Visual design:`
# line names docs/graph/design/ leaves whose bytes join its design. A fresh
# plant holding the governed plan and the spec as X970 left them.
cp "$SPEC" "$T/spec.md"
P="$T/visual"; setup "$P"
PLAN="$P/docs/graph/plans/grill.md"; D="$P/docs/graph/design"
cp "$T/governed.md" "$PLAN"; mkdir -p "$P/docs/graph/specs" "$D"
cp "$T/spec.md" "$P/docs/graph/specs/SPEC-0001-design.md"
printf '# Checkout\n\nPrimary action: filled, brand colour.\n' > "$D/checkout.md"
printf '# Settings\n\nDense list.\n' > "$D/settings.md"

# X976 CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN: the literal is the
# digest 8.8.1's cycle.py recorded for this row (design-v1). A row recorded then
# stays ready after the upgrade; a row recorded now carries the current digest.
x=0
C "$P" record-design 1 2 --unit u --evidence "plan §8" --challenge "press of the plan" >/dev/null || x=1
v2="$(sed -n 's/^design 2 \([0-9a-f]\{64\}\) plan §8$/\1/p' "$P/$REC")"
[[ -n "$v2" && "$v2" != 066a040a0697c8c140c4a984a64fe8e8d7436ce2d84c0fb0c369fcb9d345b524 ]] || x=1
sed -i.bak "s/^design 2 $v2 /design 2 066a040a0697c8c140c4a984a64fe8e8d7436ce2d84c0fb0c369fcb9d345b524 /" "$P/$REC"
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
sed -i.bak "s/^design 2 066a040a[0-9a-f]* /design 2 $v2 /" "$P/$REC"; rm -f "$P/$REC.bak"
[[ $x == 0 ]] && ok "X976 CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN: a row recorded with the release before's digest stays ready; a new record carries the current digest" \
  || bad "X976 CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN" "$(grep '^design 2 ' "$P/$REC")"

# X992 CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES: a decision or a failure
# that names only another increment's contract, and a sign-off tick, hold nothing; one
# that names this increment's contract, or names none, still holds it.
x=0; cp "$PLAN" "$T/plan.pre992"; cp "$P/$REC" "$T/rec.pre992"
own=ALPHA oth=BETA
C "$P" record-design 1 2 --unit u --evidence "base" --challenge "press" >/dev/null || x=1
row() { cp "$T/plan.pre992" "$PLAN"; edit "$PLAN" "## 9. Implementation Plan" $'## 6. Decisions Made\n| Decision | Rationale |\n|---|---|\n| '"$1"$' | ruled |\n\n## 9. Implementation Plan'; C "$P" --unit u; }
row "SPEC-0001/$oth drops the cap" >/dev/null
C "$P" record-design 1 2 --unit u --evidence "base" --challenge "press" >/dev/null || x=1
grep -q 'held: increment 1 ' <<<"$(row "SPEC-0001/$oth keeps the cap")" && x=1
grep -q '^held: increment 1 — design readiness: approved design is stale' <<<"$(row "SPEC-0001/$own drops the cap")" || x=1
grep -q '^held: increment 1 — design readiness: approved design is stale' <<<"$(row "every writer retries")" || x=1
[[ $x == 0 ]] && ok "X992 CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES: a decision naming only another contract holds nothing; one naming this contract, or none, holds it" \
  || bad "X992 CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES" "own $own oth $oth; $(row "SPEC-0001/$oth keeps the cap" | grep held)"
cp "$T/plan.pre992" "$PLAN"; cp "$T/rec.pre992" "$P/$REC"

# X979 CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS: a verdict landing in a shared
# plan table's Refutation column, or a date, is progress and holds nothing; a
# changed decision holds every increment it governs.
x=0
cp "$PLAN" "$T/plan.pre979"; cp "$P/$REC" "$T/rec.pre979"
edit "$PLAN" "## 9. Implementation Plan" $'## 6. Decisions Made\n| Decision | Rationale | Evidence | Reversibility | Refutation | ADR | Date |\n|---|---|---|---|---|---|---|\n| Use queue | fits load | owner | one-way | — | — | 2026-12-01 |\n\n## 9. Implementation Plan'
C "$P" record-design 1 2 --unit u --evidence "with §6" --challenge "press of the plan" >/dev/null || x=1
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
edit "$PLAN" "| one-way | — | — | 2026-12-01 |" "| one-way | could-not-refute spawn-7 | — | 2026-12-04 |"
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
cp "$PLAN" "$T/plan.mid979"
edit "$PLAN" "| could-not-refute spawn-7 |" "| refuted → specify reopened |"
grep -qx 'held: increment 1 — design readiness: approved design is stale; reconcile affected changes and record-design again' <<<"$(C "$P" --unit u)" || x=1
cp "$T/plan.mid979" "$PLAN"
edit "$PLAN" "| could-not-refute spawn-7 |" "| partially refuted: drops on burst |"
grep -qx 'held: increment 1 — design readiness: approved design is stale; reconcile affected changes and record-design again' <<<"$(C "$P" --unit u)" || x=1
cp "$T/plan.mid979" "$PLAN"
edit "$PLAN" "| Use queue | fits load |" "| Use queue | fits a \\| b |"
C "$P" record-design 1 2 --unit u --evidence "pipe" --challenge "press" >/dev/null || x=1
edit "$PLAN" "| Use queue | fits a \\| b |" "| Use queue | fits a \\| c |"
grep -qx 'held: increment 1 — design readiness: approved design is stale; reconcile affected changes and record-design again' <<<"$(C "$P" --unit u)" || x=1
cp "$T/plan.mid979" "$PLAN"
C "$P" record-design 1 2 --unit u --evidence "with §6" --challenge "press of the plan" >/dev/null || x=1
edit "$PLAN" "| Use queue | fits load |" "| Use queue | fits a different load |"
out="$(C "$P" --unit u)"
grep -qx 'held: increment 1 — design readiness: approved design is stale; reconcile affected changes and record-design again' <<<"$out" || x=1
cp "$T/plan.pre979" "$PLAN"; cp "$T/rec.pre979" "$P/$REC"
[[ $x == 0 ]] && ok "X979 CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS: a could-not-refute verdict or a date in a shared plan table keeps the design; a refuted or partly refuted verdict, a change behind an escaped pipe and a changed rationale hold it" \
  || bad "X979 CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS" "$out"

# X977 CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES
x=0
edit "$PLAN" "- Design: routine — existing behavior" $'- Design: routine — existing behavior\n- Visual design: docs/graph/design/checkout.md'
C "$P" record-design 2 --unit u --evidence "checkout leaf" >/dev/null || x=1
printf 'Dense list, two columns.\n' >> "$D/settings.md"                        # a leaf no row names
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
printf 'Primary action: outlined.\n' >> "$D/checkout.md"
out="$(C "$P" --unit u)"
grep -qx 'held: increment 2 — design readiness: approved design is stale; reconcile affected changes and record-design again' <<<"$out" || x=1
grep -q '^ready RED tester: increment 1 ' <<<"$out" || x=1
C "$P" record-design 2 --unit u --evidence "checkout leaf, outlined" >/dev/null || x=1
grep -q '^ready RED tester: increments 1, 2' <<<"$(C "$P" --unit u)" || x=1
[[ $x == 0 ]] && ok "X977 CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES: a changed leaf holds the increment naming it until record-design runs again; a leaf no row names holds nothing" \
  || bad "X977 CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES" "$out"

# X978 CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES: the
# escaping path names a file that exists, so only the containment refuses it
x=0
edit "$PLAN" "docs/graph/design/checkout.md" "design/missing.md"
rc=0; err="$(C "$P" record-design 2 --unit u --evidence again 2>&1)" || rc=$?
[[ $rc -eq 2 && "$err" == "cycle: increment 2: Visual design design/missing.md: no such file under docs/graph/design/" ]] || x=1
edit "$PLAN" "design/missing.md" "design/../specs/SPEC-0001-design.md"
rc=0; err2="$(C "$P" record-design 2 --unit u --evidence again 2>&1)" || rc=$?
[[ $rc -eq 2 && "$err2" == "cycle: increment 2: Visual design design/../specs/SPEC-0001-design.md is outside docs/graph/design/" ]] || x=1
abs="$P/docs/graph/specs/SPEC-0001-design.md"
edit "$PLAN" "design/../specs/SPEC-0001-design.md" "$abs"
rc=0; err3="$(C "$P" record-design 2 --unit u --evidence again 2>&1)" || rc=$?
[[ $rc -eq 2 && "$err3" == "cycle: increment 2: Visual design $abs is outside docs/graph/design/" ]] || x=1
ln -s ../specs/SPEC-0001-design.md "$D/out.md"                                  # a symlink out
edit "$PLAN" "$abs" "design/out.md"
rc=0; err4="$(C "$P" record-design 2 --unit u --evidence again 2>&1)" || rc=$?
[[ $rc -eq 2 && "$err4" == "cycle: increment 2: Visual design design/out.md is outside docs/graph/design/" ]] || x=1
edit "$PLAN" "design/out.md" '`design/missing.md`'                            # the template's backticked form
rc=0; err5="$(C "$P" record-design 2 --unit u --evidence again 2>&1)" || rc=$?
[[ $rc -eq 2 && "$err5" == "cycle: increment 2: Visual design design/missing.md: no such file under docs/graph/design/" ]] || x=1
grep -q '^design 2 .* checkout leaf, outlined$' "$P/$REC" && ! grep -q ' again$' "$P/$REC" || x=1   # nothing written
mv "$D" "$P/shared-design"; ln -s ../../shared-design "$D"                    # the design directory itself a symlink
edit "$PLAN" '`design/missing.md`' '`design/checkout.md`'
C "$P" record-design 2 --unit u --evidence "linked design" >/dev/null 2>&1 || x=1
[[ $x == 0 ]] && ok "X978 CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES: a missing leaf (bare or backticked), a .. path, an absolute path and a symlink out of docs/graph/design/ are refused, naming the increment and the path, and nothing is written; a leaf under a symlinked design directory is not refused" \
  || bad "X978 CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES" "$err; $err2; $err3; $err4; $err5"

# X980 CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN: --next adds, per ready batch, the
# spawn it authorizes with role, kind, label, effort and the record command that
# follows; the plain report is unchanged and nothing is written
x=0; P="$T/p980"; setup "$P"
plain="$(C "$P" --unit u)"; nxt="$(C "$P" --unit u --next)"
[[ "$(head -n "$(wc -l <<<"$plain")" <<<"$nxt")" == "$plain" ]] || x=1
grep -q '^next: spawn tester for increments 1,2,8 (kind red, label low); effort and model: decided at compose' <<<"$nxt" || x=1
grep -q -- '--role tester --kind red --label low --increments 1,2,8 --unit u --spawn-id <mint>' <<<"$nxt" || x=1
grep -q '^  after the handback: cycle.py record-red' <<<"$nxt" || x=1
grep -q '^judgment left to the lead:' <<<"$nxt" || x=1
grep -q '^  transitions: in flight → RED observed (record-red)' <<<"$nxt" || x=1
grep -q '^  direct execution: not eligible: a batch of several increments is a spawn' <<<"$nxt" || x=1
grep -q '^  direct execution: not eligible: the plant marks no trust path' <<<"$nxt" || x=1
[[ ! -e "$P/$REC" ]] || x=1
printf -- '---\nid: crosscut.vault\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: vault\nowns:\n  - vault.menu\nload_when:\n  - "app/vault/**"\nest_tokens: 100\n---\n\nVault.\n' > "$P/docs/graph/nodes/crosscut.vault.md"
marked="$(C "$P" --unit u --next)"            # a plant that marks its trust paths, none of them touched
grep -q '^next: spawn tester for increments 1,2,8 (kind red, label low)' <<<"$marked" || x=1
! grep -q 'kind merged' <<<"$marked" || x=1
grep -q '^  direct execution: candidate: one file (docs/guide.md), no spec contract, no trust claim' <<<"$marked" || x=1
[[ $x == 0 ]] && ok "X980 CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN: --next names each ready batch's spawn with its parameters and the record command after it; the plain report is a prefix and nothing is written" \
  || bad "X980 CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN" "$nxt"

# X981 CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS: a recorded pass is
# reused for the same command, environment and input bytes inside its freshness;
# a changed input, command or environment, an expired result, an external-state
# result, any recorded failure on the identity, an excluded or unknown author, and
# a file nobody named under --tree each say `run`; careless records are refused
x=0; P="$T/p981"; setup "$P"
E() { (cd "$P" && "$PY" docs/graph/cycle.py evidence "$@" --unit u); }
echo 'v1' > "$P/tests/in.txt"
E record --command "make t" --input tests/in.txt --env py --by implementer --result pass --fresh-for 600 >/dev/null || x=1
grep -q '^reuse: pass by implementer' <<<"$(E check --command "make t" --input tests/in.txt --env py)" || x=1
grep -q '^run: no recorded result here was made by a known role outside implementer' <<<"$(E check --command "make t" --input tests/in.txt --env py --not-by implementer || true)" || x=1
grep -q '^run: no recorded result' <<<"$(E check --command "make t2" --input tests/in.txt --env py || true)" || x=1
grep -q '^run: no recorded result' <<<"$(E check --command "make t" --input tests/in.txt --env other || true)" || x=1
echo 'v2' > "$P/tests/in.txt"
grep -q '^run: no recorded result' <<<"$(E check --command "make t" --input tests/in.txt --env py || true)" || x=1
echo 'v1' > "$P/tests/in.txt"
E record --command "make t" --input tests/in.txt --env py --by session --result fail --fresh-for 600 >/dev/null || x=1
grep -q '^run: these inputs have a recorded failure' <<<"$(E check --command "make t" --input tests/in.txt --env py --not-by session || true)" || x=1
echo 'v3' > "$P/tests/in.txt"
E record --command "make t" --input tests/in.txt --env py --by reviewer --result pass --fresh-for 1 >/dev/null || x=1
sleep 2
grep -q '^run: the recorded result is .* s old, fresh for 1 s' <<<"$(E check --command "make t" --input tests/in.txt --env py || true)" || x=1
E record --command "deploy check" --input tests/in.txt --env py --by session --result pass --external >/dev/null || x=1
grep -q '^run: a recorded result depends on external state' <<<"$(E check --command "deploy check" --input tests/in.txt --env py || true)" || x=1
printf '{"id": "x"\n' >> "$P/docs/graph/plans/u/evidence.jsonl"
grep -q '^run: the ledger evidence.jsonl holds a malformed record' <<<"$(E check --command "deploy check" --input tests/in.txt --env py || true)" || x=1
rm "$P/docs/graph/plans/u/evidence.jsonl"
for bad in "--by implementer --fresh-for 9" "--result pass --fresh-for 9" "--by o.9.implementer.3 --result pass --fresh-for 9" "--by session --result pass"; do
  rc=0; E record --command "x" --input tests/in.txt --env py $bad >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1
done
rc=0; E check --command "x" --input tests/missing.txt --env py >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1
rc=0; E check --command "x" --input "$P/tests/in.txt" --env py >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1
rc=0; E check --command "x" --env py >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1
rc=0; E check --command "x" --input tests/in.txt --env " " >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1
E record --command "make all" --tree --env py --by session --result pass --fresh-for 600 >/dev/null || x=1
grep -q '^reuse: pass by session' <<<"$(E check --command "make all" --tree --env py)" || x=1
grep -q '^reuse: pass by session' <<<"$(E check --command "make all" --tree --not-by implementer)" || x=1   # a worker's check, no --env
# A script can stop being executable without changing its bytes.
(
  P="$T/mode981"; setup "$P"
  printf '#!/bin/sh\nexit 0\n' >"$P/script"; chmod 755 "$P/script"
  G "$P" add script; G "$P" update-index --chmod=+x script
  E record --command ./script --tree --env py --by session --result pass --fresh-for 600 >/dev/null || exit 1
  grep -q '^reuse:' <<<"$(E check --command ./script --tree --env py)" || exit 1
  E record --command ./script --input script --env py --by session --result pass --fresh-for 600 >/dev/null || exit 1
  grep -q '^reuse:' <<<"$(E check --command ./script --input script --env py)" || exit 1
  # A local ignore-mode setting cannot make a tracked script runnable.
  G "$P" config core.fileMode false; chmod 644 "$P/script"
  grep -q '^run:' <<<"$(E check --command ./script --tree --env py || true)" || exit 1
  grep -q '^run:' <<<"$(E check --command ./script --input script --env py || true)" || exit 1
  G "$P" update-index --chmod=-x script
  grep -q '^run:' <<<"$(E check --command ./script --tree --env py || true)"
) && ok "X981 executable mode matters to the checkout" || bad "X981 mode change" "a cached pass survived"

# A future or timezone-less timestamp and a non-positive or non-integer TTL cannot authorize reuse.
"$PY" -B - "$P/docs/graph" <<'PY' || x=1
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import cycle
ledger = Path(sys.argv[1]) / "plans/u/evidence.jsonl"
row = cycle.ledger_rows(ledger)[-1]
now = datetime.now(timezone.utc)
cases = [dict(at=(now + timedelta(days=1)).isoformat()), dict(at=now.replace(tzinfo=None).isoformat())]
cases += [dict(at=now.isoformat(), fresh_for=t) for t in (0, -1, True, 600.5, "600", None)]
cases += [dict(by=[]), dict(proof="behavioral-test:v1")]  # invalid, or an old automatic gate pass
cases += [dict(inputs=[]), dict(env=12), dict(command=""), dict(external=None)]
for change in cases:
    verdict, why = cycle.ledger_verdict(ledger, {row["id"]}, [], [row | change])
    if verdict != "run":
        sys.exit(f"invalid freshness {change} allowed reuse: {why}")
PY
rc=0; E record --command "y" --input tests/in.txt --by session --result pass --fresh-for 9 >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1
echo 'new' > "$P/README.extra"
grep -q '^run: no recorded result' <<<"$(E check --command "make all" --tree --env py || true)" || x=1
[[ $x == 0 ]] && ok "X981 CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS: a pass is reused only for the same command, environment and input bytes inside its freshness, by a known role not excluded, with no failure or external result on the identity; careless records and inputs are refused" \
  || bad "X981 CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS" "see the cases above"

# X981 A parent's tree omits a nested checkout's inputs. A second gate must
# actually see the child's changed bytes, including an ignored top-level app.
x=0; P="$T/nested"; setup "$P"
PL="$P/docs/graph/plans/grill.md"
edit "$PL" '- Phase: GREEN' $'- Gate: non-test `grep -qx safe app/input`\n- Phase: GREEN'
mkdir "$P/app"; G "$P/app" init -q; echo safe >"$P/app/input"
G "$P/app" add input; G "$P/app" commit -qm safe
echo '/app/' >>"$P/.gitignore"; G "$P" add -A; G "$P" commit -qm outer
for root in ignored gitlink; do
  if [[ $root == gitlink ]]; then
    G "$P" update-index --add --cacheinfo "160000,$(G "$P/app" rev-parse HEAD),app"
    G "$P" commit -qm linked
  fi
  echo safe >"$P/app/input"
  o="$(C "$P" gate 3 --unit u)" || x=1
  grep -q '^pass:' <<<"$o" || x=1
  rc=0; E record --command check --tree --env py --by session --result pass --fresh-for 600 >"$T/root.out" 2>&1 || rc=$?
  [[ $rc == 2 ]] && grep -q 'nested' "$T/root.out" || x=1
  E record --command check --input app/input --env py --by session --result pass --fresh-for 600 >/dev/null || x=1
  grep -q '^reuse:' <<<"$(E check --command check --input app/input --env py)" || x=1
  echo unsafe >"$P/app/input"
  grep -q '^run:' <<<"$(E check --command check --input app/input --env py || true)" || x=1
  rc=0; o="$(C "$P" gate 3 --unit u)" || rc=$?
  [[ $rc == 1 && $o == FAIL:* ]] || { x=1; echo "$root, changed child: $o"; }
done
[[ $x == 0 ]] && ok "X981 nested checkout reruns, explicit inputs remain usable" \
  || bad "X981 nested checkout" "$o"


# X982 CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED: by default the ready
# RED batch is the table's; with CYCLE_PACK_AFFINITY=1 an increment citing a
# different spec starts its own batch, and no other increment moves
x=0; P="$T/p982"; setup "$P"
python3 - "$P/docs/graph/plans/grill.md" <<'PY'
import sys; p=sys.argv[1]; t=open(p).read()
t=t.replace("- Spec contracts: SPEC-0001/BETA\n","- Spec contracts: SPEC-0002/BETA\n",1); open(p,"w").write(t)
PY
[[ "$(C "$P" --unit u | sed -n 2p)" == "ready RED tester: increments 1, 2, 8 (hardest low, size 7)" ]] || x=1
aff="$(cd "$P" && CYCLE_PACK_AFFINITY=1 "$PY" docs/graph/cycle.py --unit u | grep '^ready RED')"
[[ "$aff" == *"increments 1, 8 (hardest low"* && "$aff" == *"increment 2 (hardest low"* ]] || x=1
[[ $x == 0 ]] && ok "X982 CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED: the default batch is the effort table's; the opt-in arm gives an increment citing another spec its own batch" \
  || bad "X982 CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED" "$aff"

# X983 CYCLE_DRIVER_RUNS_A_GATE_QUIETLY: `gate N` runs the commands of the row's
# Gate: line, prints one line with the counts on a pass, fails a run that
# collected no test, and on failure names each failing test as an error or an
# assertion with the full log's path
x=0; P="$T/p983"; setup "$P"; PL="$P/docs/graph/plans/grill.md"
"$PY" - "$PL" <<'PY'
import sys
p = sys.argv[1]; b = open(p).read().split("### Increment ")
b[1] = b[1].replace("- Phase: RED", "- Gate: `printf '%s\\n' '== 2 passed, 1 skipped in 0.1s =='`\n- Phase: RED", 1)
b[2] = b[2].replace("- Phase: RED", "- Gate: `printf '%s\\n' '== no tests ran in 0.1s =='`\n- Phase: RED", 1)
b[3] = b[3].replace("- Phase: GREEN", "- Gate: `printf '%s\\n' 'FAILED t.py::a - AssertionError: 1 != 2' 'ERROR t.py::b - ImportError: x' '== 1 failed, 1 error =='; exit 1`\n- Phase: GREEN", 1)
open(p, "w").write("### Increment ".join(b))
PY
grep -q '^pass: .* exit 0; 2 passed, 1 skipped$' <<<"$(C "$P" gate 1 --unit u)" || x=1
rc=0; o="$(C "$P" gate 2 --unit u)" || rc=$?; [[ $rc -eq 1 ]] && grep -q 'no test was collected' <<<"$o" || x=1
rc=0; o="$(C "$P" gate 3 --unit u)" || rc=$?
[[ $rc -eq 1 ]] && grep -q '^  assertion: t.py::a' <<<"$o" && grep -q '^  error: t.py::b' <<<"$o" && grep -q '; log docs/graph/plans/u/gates/increment-3-1-' <<<"$o" || x=1
rc=0; C "$P" gate 4 --unit u >/dev/null 2>&1 || rc=$?; [[ $rc -eq 2 ]] || x=1          # no command in its Gate:
[[ $x == 0 ]] && ok "X983 CYCLE_DRIVER_RUNS_A_GATE_QUIETLY: a pass is one line with its counts, nothing collected fails, a failure names each test as error or assertion with the log path" \
  || bad "X983 CYCLE_DRIVER_RUNS_A_GATE_QUIETLY" "$o"

# A duplicated live field invalidates the plan before any command or ledger
# write. An old struck value still gives way to the single current value.
(
  P="$T/dup"; setup "$P"; PL="$P/docs/graph/plans/grill.md"
  for field in 'Gate: `false` non-test' 'Files touched: src/other.py' 'Depends on: none' 'Spec contracts: none' 'Phase: prose' 'Design: routine — repeated'; do
    cp "$FX/grill.md" "$PL"
    edit "$PL" '- Phase: GREEN' "- $field"$'\n- Gate: `touch ran` non-test\n- Phase: GREEN\n- Design: routine — current'
    rc=0; C "$P" gate 3 --unit u >"$T/dup.out" 2>"$T/dup.err" || rc=$?
    [[ $rc == 2 && ! -s "$T/dup.out" && ! -e "$P/ran" && ! -e "$P/docs/graph/plans/u/evidence.jsonl" ]] \
      && grep -q 'is written twice' "$T/dup.err" || exit 1
  done
  cp "$FX/grill.md" "$PL"
  edit "$PL" '- Phase: GREEN' $'- ~~Gate: `false` non-test~~\n- Gate: `true` non-test\n- Phase: GREEN'
  C "$P" gate 3 --unit u | grep -q '^pass: `true`'
) && ok "X511 duplicate live fields refuse execution and preserve struck history" \
  || bad "X511 duplicate live fields" "$(cat "$T/dup.err" "$T/dup.out")"

# A single gate or precheck must preserve the recorded test, even when
# verification would otherwise succeed and even without a grouped brief.
(
  P="$T/red-input"; setup "$P"; PL="$P/docs/graph/plans/grill.md"
  edit "$PL" '- Phase: GREEN' $'- Gate: `sh check.sh` non-test\n- Phase: GREEN'
  echo 'echo ran > docs/graph/plans/u/ran' >"$P/check.sh"
  C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null
  echo changed >>"$P/tests/test_alpha.sh"
  for cmd in gate precheck; do
    rc=0; C "$P" "$cmd" 3 --unit u >"$T/red.out" 2>"$T/red.err" || rc=$?
    [[ $rc == 2 && ! -e "$P/docs/graph/plans/u/ran" ]] && grep -q 'RED 1 changed:' "$T/red.err" || exit 1
  done
  G "$P" checkout -q -- tests/test_alpha.sh
  echo 'echo changed >>tests/test_alpha.sh' >>"$P/check.sh"
  rc=0; C "$P" precheck 3 --unit u >"$T/red.out" 2>"$T/red.err" || rc=$?
  [[ $rc == 2 && -f "$P/docs/graph/plans/u/ran" && ! -e "$P/docs/graph/plans/u/evidence.jsonl" ]] \
    && grep -q 'RED 1 changed:' "$T/red.err"
) && ok "X510 live REDs stay fixed across single gate and handback checks" \
  || bad "X510 handback" "$(cat "$T/red.err" "$T/red.out")"

# X984 CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET: from the plan's
# `Build sheets:` floor, a consequential row or a RED whose GREEN goes to another
# worker is held until its authored sheet exists with every section, no open
# decision and every decision pointing at §6 or an ADR; a routine row with no
# split, and every row of a plan without the line, owes none; `sheet N` prints
# the projection and never writes it
x=0; P="$T/p984"; setup "$P"; PL="$P/docs/graph/plans/grill.md"
edit "$PL" "## 9. Implementation Plan" $'## 0. Metadata\n- Design readiness: from 1\n- Build sheets: from 1\n\n## 6. Decisions Made\n| Decision | Rationale | Evidence | Reversibility | Refutation | ADR | Date |\n|---|---|---|---|---|---|---|\n| a | b | c | reversible | — | — | 2026-12-01 |\n| d | e | f | reversible | — | — | 2026-12-01 |\n\n## 9. Implementation Plan'
edit "$PL" "- Files touched: \`tests/test_alpha.sh\`" $'- Design: consequential — the transition and its refusal path\n- Files touched: `tests/test_alpha.sh`'
edit "$PL" "- Files touched: \`tests/test_beta.sh\`" $'- Design: routine — existing behavior\n- Files touched: `tests/test_beta.sh`'
mkdir -p "$P/docs/graph/specs"; cp "$T/spec.md" "$P/docs/graph/specs/SPEC-0001-design.md"
C "$P" record-design 1 2 --unit u --evidence e --challenge c >/dev/null 2>&1 || true
out="$(C "$P" --unit u)"
grep -q '^held: increment 1 — design readiness: build sheet: no build sheet' <<<"$out" || x=1
grep -q "^contracts: python3 docs/graph/spec-lint.py --slice --refs --body ALPHA" <<<"$(C "$P" sheet 1 --unit u)" || x=1
grep -q '^  confirmed dependents: ' <<<"$(C "$P" sheet 1 --unit u)" && grep -q 'where to start reading, not where to stop' <<<"$(C "$P" sheet 1 --unit u)" || x=1
[[ ! -e "$P/docs/graph/plans/u/build" ]] || x=1                                     # the projection writes nothing
C "$P" sheet 1 --unit u --init >/dev/null || x=1
grep -q '^held: increment 1 — design readiness: build sheet: the build sheet holds 1 open decision' <<<"$(C "$P" --unit u)" || x=1
S="$P/docs/graph/plans/u/build/increment-1.md"
sheet() {  # sheet FILE INTERFACES SHARED DECISIONS ACCEPTANCE: each argument is that section's one bullet
  printf '# s\n## Interfaces\n- %s\n## Shared values\n- %s\n## Decisions\n- %s\n## Acceptance\n- %s\n' "$2" "$3" "$4" "$5" > "$1"
}
NA='n/a — nothing here applies to this row'
OK_ACC='the refusal path is covered by a failing test first'
held() { grep -q "$1" <<<"$(C "$P" --unit u)" || { x=1; echo "missing: $1" >&2; }; }
sheet "$S" '<each interface the spec fixes>' "$NA" "$NA" "$OK_ACC"; held 'still holds a template placeholder'
sheet "$S" "$NA" "$NA" 'none' "$OK_ACC";                            held 'says `none` without a reason'
sheet "$S" "$NA" "$NA" "refusal path owner → §6 row 9" "$OK_ACC";   held 'cites §6 row 9, but §6 holds 2'
sheet "$S" "$NA" "$NA" "retention → ADR-0042" "$OK_ACC";            held 'ADR-0042, which is not filed'
sheet "$S" "$NA" "retry limit — owner: src/a.py" "$NA" "$OK_ACC";   held 'a shared value needs'
sheet "$P/docs/graph/plans/u/build/increment-2.md" "$NA" "retry limit — owner: src/b.py — free" "$NA" "$OK_ACC"
sheet "$S" "$NA" "retry limit — owner: src/a.py — free" "$NA" "$OK_ACC"; held 'one fact has one home'
sheet "$P/docs/graph/plans/u/build/increment-2.md" "$NA" "$NA" "$NA" "$OK_ACC"
sheet "$S" "login screen (user-facing)" "$NA" "$NA" "$OK_ACC";      held 'a user-facing interface names no visual direction'
sheet "$S" "$NA" "$NA" "$NA" "ok";                                  held 'an acceptance item is not a check'
sheet "$S" "$NA" "$NA" "refusal path owner → §6 row 2" "$OK_ACC"
sheet "$P/docs/graph/plans/u/build/increment-2.md" "$NA" "$NA" "$NA" "$OK_ACC"
C "$P" sheet 2 --unit u --init >/dev/null 2>&1 || true               # --init refuses to overwrite
C "$P" record-design 1 2 --unit u --evidence "sheet done" --challenge c >/dev/null || x=1
! grep -q '^held: increment 1 ' <<<"$(C "$P" --unit u)" || x=1
sheet "$S" "$NA" "$NA" "refusal path owner → §6 row 1" "$OK_ACC"      # a changed sheet voids the approval
held 'approved design is stale'
sheet "$S" "$NA" "$NA" "refusal path owner → §6 row 2" "$OK_ACC"
sheet "$S" "$NA" "$NA" "a choice with no home" "$OK_ACC";           held 'has no home in §6 or an ADR'
edit "$PL" $'- Build sheets: from 1\n' ""                                                     # no floor: nothing owed
! grep -q 'build sheet' <<<"$(C "$P" --unit u)" || x=1
[[ $x == 0 ]] && ok "X984 CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET: from the floor a consequential or split row is held until its authored sheet is complete and every decision has a home; the projection writes nothing; without the floor nothing is owed" \
  || bad "X984 CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET" "$(C "$P" --unit u 2>&1 | grep -E 'held|ready')"

# X985 CYCLE_DRIVER_PRECHECKS_A_HANDBACK: `precheck N` runs the gate, names each
# changed file the row does not name, and lists the sheet's acceptance items as
# questions for the handback
x=0; P="$T/p985"; cp -R "$T/p983" "$P"; G "$P" add -A; G "$P" commit -qm base
echo x > "$P/stray.txt"
mkdir -p "$P/docs/graph/plans/u/build"; printf '# s\n## Interfaces\n- none\n## Shared values\n- none\n## Decisions\n- none\n## Acceptance\n- the refusal path is tested\n' > "$P/docs/graph/plans/u/build/increment-1.md"
o="$(C "$P" precheck 1 --unit u)"
grep -q '^pass: ' <<<"$o" && grep -q '^scope: 1 changed file(s) outside the row.s files.*stray.txt' <<<"$o" && grep -q '^  - the refusal path is tested$' <<<"$o" || x=1
[[ $x == 0 ]] && ok "X985 CYCLE_DRIVER_PRECHECKS_A_HANDBACK: the gate, the changed files the row does not name, and the sheet's acceptance items in one call" \
  || bad "X985 CYCLE_DRIVER_PRECHECKS_A_HANDBACK" "$o"

# X993 CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET: test is printed against code and nothing fails; the project report counts both.
x=0; P="$T/p993"; cp -R "$T/p983" "$P"; rm -f "$P/docs/graph/plans/spawns.jsonl"; G "$P" add -A; G "$P" commit -qm base
PL="$P/docs/graph/plans/grill.md"; tf="$(sed -n '/^### Increment 1 /,/^### Increment 2 /p' "$PL" | grep -m1 -oE 'tests/[A-Za-z_./]+')"
printf '{"spawn_id":"i.1","role":"implementer","unit":"u","increments":["1"],"base_head":"%s","base_dirty":[]}\n' "$(G "$P" rev-parse HEAD)" > "$P/docs/graph/plans/spawns.jsonl"
seq 1 90 >> "$P/$tf"; rc=0; o="$(C "$P" precheck 1 --unit u)" || rc=$?
[[ $rc -eq 0 ]] && grep -q '^test size: +90 test lines, +0 code lines; 1 test(s) ordered$' <<<"$o" || x=1
printf 'def test_one():\n    pass\n' > "$P/tests/test_case.py"
s="$(C "$P" test-size --largest 1)"; grep -qE '^test size: [0-9]+ test lines, [0-9]+ code lines .*; 1 tests, ' <<<"$s" && grep -q " $tf\$" <<<"$s" || x=1
[[ $x == 0 ]] && ok "X993 CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET: test is printed against code without failing, the project report names the largest file" \
  || bad "X993 CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET" "file $tf rc $rc; $o; $s"

# X985 One logged implementer assignment can use one invocation. Change the
# last row or fail the first and no subsequent gate may run.
(
  P="$T/group985"; setup "$P"
  PL="$P/docs/graph/plans/grill.md"; U="$P/docs/graph/plans/u"
  mkdir -p "$U/build"; echo task > "$P/part.txt"
  edit "$PL" '- Files touched: `src/alpha.py`' $'- Files touched: `src/alpha.py`\n- Gate: `sh alpha.sh`'
  edit "$PL" '- Files touched: `src/beta.py`' $'- Files touched: `src/beta.py`\n- Gate: `sh beta.sh`'
  edit "$PL" '`src/beta.py`' '`src/beta.py`, `src/b1`, `src/b2`, `src/b3`, `src/b4`, `src/b5`, `src/b6`'
  for n in 3 4; do printf '## Acceptance\n- answer item %s\n' "$n" >"$U/build/increment-$n.md"; done
  cat >"$P/alpha.sh" <<'GATE'
dir=docs/graph/plans/u
echo alpha >> "$dir/ran"
case "$(cat "$dir/mode")" in
  skip) echo '== 3 skipped in 0.1s =='; exit 0 ;;
  stale) echo changed >> "$dir/build/increment-4.md" ;;
  rewrite) echo changed > earlier-input ;;
esac
echo '== 1 passed in 0.1s =='
GATE
  printf 'echo beta >> docs/graph/plans/u/ran\necho "== 2 passed in 0.1s =="\n' >"$P/beta.sh"
  echo ok >"$U/mode"
  C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null
  C "$P" record-red 2 --unit u --file tests/test_beta.sh --test beta.case_one >/dev/null
  G "$P" add -A; G "$P" commit -qm base
  write_brief() {
    Bf "$1" --role implementer --task 'implement after increment 7' --kind increment --label low --unit u --increments 3,4 >"$T/group.brief" 2>"$T/group.err"
  }
  log="$U/../spawns.jsonl"
  # A literal input outside automatic coverage, or an unsafe command
  # rendering, keeps the brief and the lane, without an unusable offer.
  edit "$PL" 'sh beta.sh' 'sh beta.sh docs/graph/plans/other.md'
  write_brief fallback || exit 1
  ! grep -q 'precheck 3,4' "$T/group.brief" || exit 1
  [[ $(C "$P" --unit u | grep -c '^in flight: increment [34] — fallback') == 2 ]] || exit 1
  rm "$log"; G "$P" checkout -q -- docs/graph/plans/grill.md
  if write_brief 'impl.`data`'; then exit 1; fi
  grep -q 'spawn-id' "$T/group.err" && [[ ! -s "$log" ]] || exit 1
  write_brief impl.a || exit 1
  grep -q 'precheck 3,4 .*--spawn impl.a --by implementer.*--rerun' "$T/group.brief" || exit 1
  mkdir -p "$P/src"; echo alpha > "$P/src/alpha.py"; echo beta > "$P/src/beta.py"
  touch "$P"/src/b{1..6}
  group() { C "$P" precheck "$1" --unit u --spawn impl.a --by implementer "${@:2}"; }
  refuses() {
    local rc=0
    group "$@" >"$T/group.out" 2>"$T/group.err" || rc=$?
    [[ $rc == 2 && ! -s "$T/group.out" && ! -f "$U/ran" ]] || exit 1
  }
  for ids in 4,3 3,3 3, 3,4,8 3,9; do refuses "$ids"; done
  refuses 3,4 --by reviewer
  refuses 3,4 --spawn another
  cp "$PL" "$U/../other.md"; refuses 3,4 --plan docs/graph/plans/other.md
  echo bad >>"$P/tests/test_beta.sh"; refuses 3,4; G "$P" checkout -q -- tests/test_beta.sh
  edit "$PL" 'sh beta.sh' 'sh alpha.sh'; refuses 3,4; G "$P" checkout -q -- docs/graph/plans/grill.md
  # Unchanged RED bytes do not imply an unchanged set of test IDs.
  if C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.other 2>/dev/null; then exit 1; fi
  C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.other --ruling R2 >/dev/null || exit 1
  refuses 3,4
  C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one --ruling R3 >/dev/null || exit 1
  # The first command changes the last row's sheet. The second command
  # of the first row is already outside the approved assignment.
  cp "$log" "$U/original"; rm "$log"
  edit "$PL" '`sh alpha.sh`' '`sh alpha.sh` and `sh beta.sh`'
  write_brief impl.a || exit 1
  echo stale >"$U/mode"; rc=0; group 3,4 >"$T/group.out" 2>"$T/group.err" || rc=$?
  [[ $rc == 2 && "$(cat "$U/ran")" == alpha ]] || exit 1
  rm "$U/ran"; mv "$U/original" "$log"
  G "$P" checkout -q -- docs/graph/plans/u/build/increment-4.md docs/graph/plans/grill.md
  echo skip >"$U/mode"; rc=0; group 3,4 >"$T/group.out" 2>"$T/group.err" || rc=$?
  [[ $rc == 1 && "$(cat "$U/ran")" == alpha ]] || exit 1
  grep -qx 'pending: 4' "$T/group.out" || exit 1
  echo stale >"$U/mode"; rc=0; group 3,4 --rerun >"$T/group.out" 2>"$T/group.err" || rc=$?
  [[ $rc == 2 && "$(cat "$U/ran")" == $'alpha\nalpha' ]] || exit 1
  G "$P" checkout -q -- docs/graph/plans/u/build/increment-4.md
  echo ok >"$U/mode"; group 3,4 --rerun >"$T/group.out" || exit 1
  [[ $(grep -c '^pass:' "$T/group.out") == 2 && $(grep -c '^scope:' "$T/group.out") == 2 ]] || exit 1
  [[ $(grep -c 'same assignment' "$T/group.out") == 2 ]] || exit 1
  grep -q 'same assignment.*src/beta.py' "$T/group.out" || exit 1  # seventh file
  ! grep -q 'another live lane' "$T/group.out" || exit 1
  for n in 3 4; do
    grep -qx "precheck: increment $n" "$T/group.out" && grep -qx "  - answer item $n" "$T/group.out" || exit 1
  done
  [[ $(group 3,4 | grep -c '^reused:') == 2 && "$(cat "$U/ran")" == $'alpha\nalpha\nalpha\nbeta' ]] || exit 1
  echo rewrite >"$U/mode"; rc=0; group 3,4 --rerun >"$T/group.out" 2>"$T/group.err" || rc=$?
  [[ $rc != 0 && "$(tail -1 "$U/ran")" == alpha ]] || exit 1
  rm "$P/earlier-input" "$U/ran"
  # A sibling and a separate active writer both claim the changed file.
  echo ok >"$U/mode"; cp "$log" "$U/solo"
  edit "$PL" 'docs/guide.md' 'src/beta.py'
  echo '{"role":"implementer","kind":"increment","unit":"u","increments":[7]}' >> "$log"
  C "$P" precheck 3 --unit u --spawn impl.a --by implementer >"$T/group.out" || exit 1
  grep -q 'another live lane names: src/beta.py' "$T/group.out" || exit 1
  ! grep -q 'same assignment.*src/beta.py' "$T/group.out" || exit 1
  mv "$U/solo" "$log"; rm -f "$U/ran"
  G "$P" checkout -q -- docs/graph/plans/grill.md
  # Single-row precheck must not grant an amended sibling an extra file.
  edit "$PL" '`src/beta.py`' '`src/beta.py`, `src/stray`'
  touch "$P/src/stray"; rc=0
  C "$P" precheck 3 --unit u --by implementer --spawn impl.a >"$T/group.out" || rc=$?
  [[ $rc == 1 ]] && grep -q '^scope: NOT ESTABLISHED' "$T/group.out" || exit 1
  ! grep -q 'same assignment.*stray' "$T/group.out" || exit 1
  rm -f "$U/ran" "$P/src/stray"; G "$P" checkout -q -- docs/graph/plans/grill.md
  # An amendment of 3 leaves 4 reserved and unrelated work visible.
  edit "$PL" '- Phase: GREEN' '- Phase: prose'
  refuses 3,4
  state="$(C "$P" --unit u --next)" || exit 1
  grep -q '^in flight: increment 3 .*reconcile' <<<"$state" && grep -q '^in flight: increment 4 ' <<<"$state" \
    && grep -q '^ready RED tester: increment 8 ' <<<"$state" || exit 1
  G "$P" checkout -q -- docs/graph/plans/grill.md
  # Historical plain briefs cannot poison an unrelated unit. Strict
  # validation remains local to assignments bearing a new marker.
  echo '{"role":"implementer","kind":"increment","unit":"a/b","increments":["1"],"task":"x"}' >>"$log"
  echo '{"role":"implementer","kind":"increment","unit":5,"increments":"1","task":"x"}' >>"$log"
  echo '{"role":"implementer","kind":"increment","unit":"u","increments":[3,3]}' >>"$log"
  state="$(C "$P" --unit u --next)" || exit 1
  [[ $(grep -c '^in flight: increment [34] ' <<<"$state") == 2 ]] || exit 1
  state="$(C "$P" --unit replacement --next)" || exit 1
  [[ $(grep -c '^in flight: increment [34] ' <<<"$state") == 2 ]] || exit 1
  grep -q '^ready RED tester: increments 1, 2, 8 ' <<<"$state" || exit 1
  cp "$P/docs/graph/plans/spawns.jsonl" "$U/dup"; cat "$U/dup" >> "$P/docs/graph/plans/spawns.jsonl"
  refuses 3,4
) && ok "X985 grouped precheck: bind every row, stop on a skip or change, retry and keep separate proof" \
  || bad "X985 grouped precheck" "$(cat "$T/group.err" "$T/group.out" 2>/dev/null)"


# X986 CYCLE_DRIVER_DECIDES_THE_TEST_OWNER_ONCE: a RED/GREEN pair owes a build sheet
# only where an independent tester is owed; a merged pair, however many plan rows it
# has, owes none for that reason; a legacy design digest never authorizes a row whose
# sheet is required or written; a RED whose row cites no test is not ready
x=0; P="$T/split"; setup "$P"; PL="$P/docs/graph/plans/grill.md"
cp "$T/governed.md" "$PL"; mkdir -p "$P/docs/graph/specs"; cp "$T/spec.md" "$P/docs/graph/specs/SPEC-0001-design.md"
edit "$PL" "- Design readiness: from 1" $'- Design readiness: from 1\n- Build sheets: from 1'
SP="$P/docs/graph/specs/SPEC-0001-design.md"
grep -q '^held: increment 2 — design readiness: build sheet: no build sheet' <<<"$(C "$P" --unit u)" || x=1
edit "$PL" '- Tests to write (RED): beta.case_one' $'- Test authorship: mechanical\n- Tests to write (RED): beta.case_one'
edit "$PL" '- Tests to write (RED): alpha.case_one' $'- Test authorship: mechanical\n- Tests to write (RED): alpha.case_one'
sed -i.bak 's/^- \*\*Check:\*\* run .*/- **Check:** test/' "$SP"
cat >> "$SP" <<'MAP'
## 10. Test mapping
| Risk | Test | Covers | Origin | Status |
|---|---|---|---|---|
| alpha output | tests/test_alpha.sh::alpha.case_one | ALPHA | flow | pending |
| beta output | tests/test_beta.sh::beta.case_one | BETA | flow | pending |
MAP
! grep -q '^held: increment 2 — design readiness: build sheet' <<<"$(C "$P" --unit u)" || x=1                  # no trust map, and the spec says no: merged
edit "$SP" "- **Trust path:** no" "- **Owner:** team"
grep -q '^held: increment 2 — design readiness: build sheet: no build sheet' <<<"$(C "$P" --unit u)" || x=1   # neither says: a tester is owed
edit "$SP" "- **Owner:** team" "- **Trust path:** no"
printf -- '---\nid: crosscut.gate\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: gate\nowns:\n  - gate.menu\nload_when:\n  - "app/trusted/**"\nest_tokens: 100\n---\n\nGate.\n' > "$P/docs/graph/nodes/crosscut.gate.md"
! grep -q '^held: increment 2 — design readiness: build sheet' <<<"$(C "$P" --unit u)" || x=1                  # merged: none owed
(
  P="$T/mechanical"; cp -R "$T/split" "$P"
  PL="$P/docs/graph/plans/grill.md"
  edit "$PL" "- Design readiness: from 1" ""
  if C "$P" --unit u --next >"$T/pair.out" 2>"$T/pair.err"; then exit 1; fi
  grep -q 'Design readiness' "$T/pair.err" || exit 1
  edit "$PL" "- Build sheets: from 1" ""
  out="$(C "$P" --unit u --next)" || exit 1
  grep -q -- '--role implementer --kind merged --label low --increments 1,3 ' <<<"$out" \
    && grep -q -- '--role implementer --kind merged --label low --increments 2,4 ' <<<"$out" \
    && grep -q -- '--role tester --kind red --label low --increments 8 ' <<<"$out" || exit 1
  echo task >"$P/part.txt"
  Bf pair --role implementer --kind merged --label low --increments 1,3 --unit u >"$T/pair.brief" 2>"$T/pair.err" || exit 1
  Bf solo --role tester --kind red --label low --increments 8 --unit u >/dev/null 2>>"$T/pair.err" || exit 1
  out="$(C "$P" --unit u --next)" || exit 1
  [[ $(grep -c '^in flight: increment [13] — pair (implementer)' <<<"$out") == 2 ]] \
    && grep -q '^in flight: increment 8 — solo (tester)' <<<"$out"
) && ok "X980 one explicit mechanical pair per brief and a separate tester for ordinary REDs" \
  || bad "X980 merged schedule" "$(cat "$T/pair.err" 2>/dev/null || true)"
C "$P" record-design 2 --unit u --evidence e >/dev/null || x=1
v2="$(sed -n 's/^design 2 \([0-9a-f]\{64\}\) e$/\1/p' "$P/$REC")"
legacy="$(cd "$P" && "$PY" -c 'import importlib.util as u,pathlib;s=u.spec_from_file_location("c","docs/graph/cycle.py");m=u.module_from_spec(s);s.loader.exec_module(m);print(m.Cycle(pathlib.Path("docs/graph/plans/grill.md"),"u").legacy_digest(2))')"
sed -i.bak "s/^design 2 $v2 /design 2 $legacy /" "$P/$REC"
! grep -q '^held: increment 2 ' <<<"$(C "$P" --unit u)" || x=1                                               # legacy stays valid with no sheet
mkdir -p "$P/docs/graph/plans/u/build"; printf '# s\n## Interfaces\n- n/a — the row changes no interface\n' > "$P/docs/graph/plans/u/build/increment-2.md"
grep -q '^held: increment 2 — design readiness: approved design is stale' <<<"$(C "$P" --unit u)" || x=1       # a sheet now exists: the legacy digest no longer authorizes
edit "$PL" "- Tests to write (RED): beta.case_one" "- Tests to write (RED): none"
! grep -q '^ready RED tester: .*2' <<<"$(C "$P" --unit u)" || x=1                                               # no test owed: no RED writer
[[ $x == 0 ]] && ok "X986 CYCLE_DRIVER_DECIDES_THE_TEST_OWNER_ONCE: a sheet is owed for an independent tester and not for a merged or no-test pair; a legacy digest does not bypass a sheet; no RED writer for a row with no test" \
  || bad "X986 CYCLE_DRIVER_DECIDES_THE_TEST_OWNER_ONCE" "$(C "$P" --unit u 2>&1 | grep -E 'held|ready')"

# X986 The plan and §10 are shared within a read of the cycle, but
# decisions stay row-specific. A fresh cycle observes changed authority.
(
  P="$T/shared986"; cp -R "$T/split" "$P"
  PL="$P/docs/graph/plans/grill.md"
  edit "$PL" '- Tests to write (RED): none' '- Tests to write (RED): beta.case_one'
  "$PY" -IB - "$P/docs/graph" <<'PY'
from pathlib import Path
import collections, sys
g=Path(sys.argv[1]).resolve(); sys.path.insert(0,str(g))
import cycle
f=g/"specs/SPEC-0001-design.md"
p=g/"plans/grill.md"
cross=g/"nodes/crosscut.gate.md"
node=cross.read_text()
cross.write_text(node.replace("app/trusted/**","src/alpha.py"))
opens=collections.Counter()
def observe(event, a):
    if event=="open" and a[0] in (str(p), str(f)):
        opens[Path(a[0]).name]+=1
    if event=="subprocess.Popen" and "--trust-claims" in a[1]:
        opens["trust"]+=1
sys.addaudithook(observe)
def roles():
    c=cycle.Cycle(p,"u")
    # The design and test assignment both need this spec.
    return c.test_owner("1"),c.test_owner("2"),c.design_basis("2")[1]
a,b,basis=roles()
assert (a,b)==("tester","merged"), (a,b)
assert (opens[p.name],opens[f.name],opens["trust"])==(1,1,1),opens
cross.write_text(node)
f.write_text(f.read_text().replace("beta is correct", "a different requirement"))
a,b,changed=roles()
assert (a,b)==("merged","merged") and basis!=changed,(a,b,basis,changed)
PY
) && ok "X986 a single plan, spec and trust read with distinct row decisions and fresh invalidation" \
  || bad "X986 shared inputs" "the owner, design or read counts differ"


# X984 A prose link or a partially parsed row can still be governed.
# Preserve every known slug while sending the unresolved part to its owner.
x=0; P="$T/old-link"; setup "$P"; echo read >"$P/part.txt"
PL="$P/docs/graph/plans/grill.md"
edit "$PL" $'GREEN alpha\n- Spec contracts: SPEC-0001/ALPHA' $'GREEN alpha\n- Spec contracts: SPEC-0001 slice A'
edit "$PL" $'GREEN beta\n- Spec contracts: SPEC-0001/BETA' $'GREEN beta\n- Spec contracts: SPEC-0001/BETA, SPEC-0002 slice B'
edit "$PL" '- Spec contracts: none' '- Spec contracts: none (contained lane)'
o="$(Bf old-link --role implementer --increments 3 --unit u 2>/dev/null)" || x=1
grep -q 'contracts: unresolved in §9 increment(s) 3' <<<"$o" && ! grep -q 'contracts: none' <<<"$o" || x=1
for role in reviewer security; do
  o="$(Bf "$role-link" --role "$role" --increments 3,4,7 --unit u 2>/dev/null)" || x=1
  grep -q 'contracts: unresolved in §9 increment(s) 3, 4' <<<"$o" && grep -q -- '--body BETA$' <<<"$o" \
    && grep -q 'increment 4: SPEC-0001/BETA.*unresolved' <<<"$o" && grep -q 'increment 7: none' <<<"$o" || x=1
done
! grep -q 'increment 7: .*unresolved' <<<"$o" || x=1
edit "$PL" 'none (contained lane)' 'none (check SPEC-0002)'
o="$(C "$P" --unit u --next)" || x=1
grep -q 'direct execution: not eligible: .*unresolved' <<<"$o" || x=1
[[ $x == 0 ]] && ok "X984 incomplete contract references stay visible to authors and assessors" \
  || bad "X984 contract recovery" "$(grep -E 'contracts:|^- increment [347]:' <<<"$o")"


# X984 A pointer is an opt-in for one ready GREEN with an approved authored
# sheet. It cannot grant dispatch, copy acceptance text or steer a reviewer.
x=0; P="$T/cue"; cp -R "$T/split" "$P"; PL="$P/docs/graph/plans/grill.md"
cp "$T/governed.md" "$PL"; echo task > "$P/part.txt"
edit "$PL" "- Design readiness: from 1" $'- Design readiness: from 1\n- Build sheets: from 1'
edit "$PL" '- Files touched: `src/alpha.py`' $'- Design: consequential — preserve boundaries\n- Files touched: `src/alpha.py`'
edit "$PL" 'docs/guide.md' 'src/alpha.py'
S="$P/docs/graph/plans/u/build/increment-3.md"
sheet "$P/docs/graph/plans/u/build/increment-1.md" "$NA" "$NA" "$NA" "$OK_ACC"
sheet "$S" "$NA" "$NA" "$NA" 'explicit zero disables retries'
C "$P" record-design 1 3 --unit u --evidence settled --challenge c >/dev/null || x=1
cue() { Bf "$1" --first-case 1 --role implementer --kind increment --increments 3 --unit u "${@:2}"; }
refused() {
  local ret=0
  "$@" >"$T/cue.out" 2>"$T/cue.err" || ret=$?
  [[ $ret == 2 && ! -s "$T/cue.out" ]] || { x=1; echo "expected refusal: $*" >&2; }
}
refused cue pending
C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null || x=1
refused cue wrong --role reviewer
refused cue repair --kind fix
refused cue batch --increments 1,3
refused cue red --increments 1
echo changed >> "$S"; refused cue stale
sheet "$S" "$NA" "$NA" "$NA" 'explicit zero disables retries'
echo changed >> "$P/tests/test_alpha.sh"; refused cue mismatch
cp "$FX/files/tests/test_alpha.sh" "$P/tests/test_alpha.sh"
log="$P/docs/graph/plans/spawns.jsonl"; [[ ! -s "$log" ]] || x=1
refused cue nonexistent --first-case 9
printf '%s\n' '{"role":"implementer","unit":"u","increments":[1],"kind":"merged"}' > "$log"
refused cue merged
rm "$log"
b="$(cue early 2>"$T/cue.err")" || x=1
grep -q 'Before editing, work.*can distinguish' <<<"$b" && ! grep -q 'explicit zero' <<<"$b" && grep -q '"first_case": 1' "$log" || x=1
# X508 The task "t" names no increment. GREEN 3 still owns the file 7 needs.
reserved() {
  local n="$1" report
  report="$(C "$P" --unit u --next)" \
    && grep -qx "in flight: increment $n — early (implementer), not committed" <<<"$report" \
    && grep -qx "waits: increment 7 — shares src/alpha.py with the live lane of increment $n" <<<"$report" \
    && grep -q '^next: nothing to spawn' <<<"$report" \
    || { x=1; echo "X508 missing first-case reservation for $n: $report" >&2; }
}
reserved 3
refused cue duplicate
b="$(Bf plain --role implementer --kind increment --increments 3 --unit u 2>/dev/null)" || x=1
! grep -q 'Before editing, work' <<<"$b" || x=1
# A reviewer still gets the contract command, without computing the author map.
echo 'open("unexpected-map", "w").close()' > "$P/docs/graph/source-index.py"
for role in reviewer security; do
  b="$(Bf "$role" --role "$role" --unit u --increments 3 2>/dev/null)" || x=1
  grep -q 'contracts: .*--body ALPHA' <<<"$b" && ! grep -Eq 'Before editing, work|authored part:' <<<"$b" || x=1
done
[[ ! -e "$P/unexpected-map" ]] || x=1
[[ $x == 0 ]] && ok "X984 early acceptance pointer and independent contract reads" \
  || bad "X984 early acceptance pointer" "$(cat "$T/cue.err")"

# X508, X511 Replay the same assignment with a lettered id and a misleading task.
# Rebuild the record for this variant so no numeric approval can carry over.
x=0; rm "$log" "$P/$REC"
cp "$T/base/docs/graph/source-index.py" "$P/docs/graph/source-index.py"
edit "$PL" "Increment 3 —" "Increment 3d4 —"
edit "$PL" "increment 3," "increment 3d4,"
edit "$PL" "- Design: routine — existing behavior" "- Design: consequential — existing behavior"   # increment 2 stays held, so nothing else is ready
mv "$S" "$P/docs/graph/plans/u/build/increment-3d4.md"
sed -i.bak "s/^- \*\*Trust path:\*\* no$/- **Owner:** team/" "$P"/docs/graph/specs/SPEC-0001-*.md; rm -f "$P"/docs/graph/specs/*.bak   # nobody answers for trust: a sheet is owed
C "$P" record-design 1 3d4 --unit u --evidence settled --challenge c >/dev/null
C "$P" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null
cue early --increments 3d4 --task "after increment 7" >/dev/null 2>"$T/cue.err"
reserved 3d4
# The optional marker cannot change lane ownership. Only a legacy
# assignment without structured IDs uses the task rule.
cp "$log" "$T/lettered.jsonl"
edit "$log" '"first_case": 1, ' ''
reserved 3d4
edit "$log" '"increments": ["3d4"], ' ''
out="$(C "$P" --unit u)" || x=1
grep -qx 'in flight: increment 7 — early (implementer), not committed' <<<"$out" \
  && grep -q '^waits: increment 3d4 .*live lane of increment 7$' <<<"$out" || x=1
mv "$T/lettered.jsonl" "$log"
echo changed >> "$P/docs/graph/plans/u/build/increment-3d4.md"
held '^held: increment 3d4 — design readiness: approved design is stale'
edit "$log" '"first_case": 1' '"first_case": true'
refused C "$P" --unit u --next
grep -qx 'cycle: spawns.jsonl: invalid first-case assignment' "$T/cue.err" || x=1
edit "$log" '"first_case": true' '"first_case": 1'
edit "$PL" '- Phase: GREEN' '- Phase: prose'
out="$(C "$P" --unit u --next)" || x=1
grep -q '^in flight: increment 3d4 .*reconcile' <<<"$out" \
  && grep -q '^waits: increment 7 .*live lane of increment 3d4$' <<<"$out" || x=1
edit "$log" '"unit": "u"' '"unit": "other"'
edit "$log" '"first_case": 1' '"first_case": true'
out="$(C "$P" --unit u)" || x=1
# A foreign assignment cannot authorize a precheck, but it still reserves the same files.
grep -q '^in flight: increment 3d4 .*reconcile' <<<"$out" \
  && grep -q '^waits: increment 7 .*live lane of increment 3d4$' <<<"$out" || x=1
[[ $x == 0 ]] && ok "X508 and X511 first-case reservations and legacy task parsing" \
  || bad "X508 and X511 first-case controls" "$out"

# Design scope and dependency scope use the same canonical IDs, even
# when the suffix itself contains a conjunction or a second letter.
"$PY" -IB - "$P/docs/graph" <<'PY' || bad "X992 canonical design IDs" "scope or ordering differs"
import sys
sys.path.insert(0,sys.argv[1])
import cycle
gl,_ = cycle.grill_lint()
for n in ("12ab", "12a2b", "12b3", "12and", "12to2", "12a02"):
    block = f"Increment 00{n} defines this case."
    assert cycle.own_blocks(block,set(),set(),n,gl) == block
    assert not cycle.own_blocks(block,set(),set(),"12",gl)
    assert gl.increment_refs(block) == [n]
assert gl.increment_refs("increments 01-3, 12ab and 012a2b") == ["1", "2", "3", "12ab", "12a2b"]
PY

# X987 CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION: a run that
# executed only skips, an unrecognized format and a timeout are not passes; a
# declared non-test gate is; omitted failures are counted; a pass is reused through
# the ledger until an input changes, and a timeout records nothing
x=0; P="$T/p987"; setup "$P"; PL="$P/docs/graph/plans/grill.md"
"$PY" - "$PL" <<'PY'
import sys
p = sys.argv[1]; b = open(p).read().split("### Increment ")
def gate(i, g): b[i] = b[i].replace("- Effort:", f"- Gate: {g}\n- Effort:", 1)
gate(1, "`printf '%s\\n' '== 2 passed in 0.1s =='`")
gate(2, "`printf '%s\\n' '== 3 skipped in 0.1s =='`")
gate(3, "`echo all good`")
gate(4, "`echo built` non-test")
gate(5, "`for i in $(seq 1 25); do echo \"FAILED t.py::t$i - AssertionError: x\"; done; exit 1`")
gate(6, "`sleep 5`")
gate(7, "`printf '%s\\n' 'ERROR t.py::a - ImportError: x' '== 1 error =='; exit 1`")
gate(8, "`echo non-test`")
open(p, "w").write("### Increment ".join(b))
PY
G "$P" add -A; G "$P" commit -qm gates
rc=0; o="$(C "$P" gate 2 --unit u)" || rc=$?; [[ $rc -eq 1 ]] && grep -q 'behavioral verification is not established' <<<"$o" && grep -q '^NOT ESTABLISHED' <<<"$o" || x=1
rc=0; o="$(C "$P" gate 3 --unit u)" || rc=$?; [[ $rc -eq 1 ]] && grep -q 'counts not read' <<<"$o" || x=1
rc=0; o="$(C "$P" gate 4 --unit u)" || rc=$?; [[ $rc -eq 0 ]] && grep -q '^pass: `echo built`' <<<"$o" || x=1
rc=0; o="$(C "$P" gate 5 --unit u)" || rc=$?; [[ $rc -eq 1 ]] && grep -q '… 5 more failure(s) not shown' <<<"$o" || x=1
rc=0; o="$(C "$P" gate 6 --unit u --timeout 1)" || rc=$?; [[ $rc -eq 1 ]] && grep -q '^FAIL: `sleep 5` exit .*killed at the timeout' <<<"$o" || x=1
rc=0; o="$(C "$P" gate 7 --unit u)" || rc=$?; [[ $rc -eq 1 ]] && grep -q 'every failure is an error and none an assertion' <<<"$o" || x=1   # a RED that never reached the contract
! grep -q 'sleep 5' "$P/docs/graph/plans/u/evidence.jsonl" || x=1                                                 # a timeout records nothing
# Command text cannot exempt itself. An interrupted child is incomplete,
# so a subsequent complete run on the same inputs can be reused.
ledger="$P/docs/graph/plans/u/evidence.jsonl"; before="$(sha "$ledger")"
rc=0; o="$(C "$P" gate 8 --unit u)" || rc=$?
[[ $rc == 1 && "$o" == "NOT ESTABLISHED:"* && "$(sha "$ledger")" == "$before" ]] || x=1
edit "$PL" '`echo non-test`' '`echo KeyboardInterrupt; exit 130`'
rc=0; o="$(C "$P" gate 8 --unit u)" || rc=$?
[[ $rc == 1 && "$o" == *"interrupted or incomplete"* && "$(sha "$ledger")" == "$before" ]] || x=1
grep -q '^pass: ' <<<"$(C "$P" gate 1 --unit u)" || x=1
grep -q '^reused: ' <<<"$(C "$P" gate 1 --unit u)" || x=1                                                      # same tree: no second run
grep -q '^pass: ' <<<"$(C "$P" gate 1 --unit u --rerun)" || x=1
echo changed > "$P/tests/stray.txt"
grep -q '^pass: ' <<<"$(C "$P" gate 1 --unit u)" || x=1                                                        # an input changed: it runs
echo again >> "$P/tests/stray.txt"
grep -q '^pass: ' <<<"$(C "$P" gate 1 --unit u --by implementer)" || x=1
grep -q '^pass: ' <<<"$(C "$P" gate 1 --unit u --not-by implementer)" || x=1                                    # an author's pass never stands in for an independent run
grep -q '^reused: ' <<<"$(C "$P" gate 1 --unit u --not-by security)" || x=1
[[ $(ls "$P/docs/graph/plans/u/gates" | sort | uniq -d | wc -l) -eq 0 ]] || x=1                                   # no log was overwritten
[[ $x == 0 ]] && ok "X987 CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION: skips-only, an unreadable format and a timeout are not passes, a non-test gate is, omitted failures are counted, and a pass is reused until an input changes" \
  || bad "X987 CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION" "$o"

# X987 Same command and tree, stricter proof. Changing only the excluded plan
# must leave the identity and veto history intact across gate and precheck.
x=0; ledger="$P/docs/graph/plans/u/evidence.jsonl"
rm "$P/tests/stray.txt"   # restore the tree on which gate 4 passed
before="$(sha "$ledger")"
edit "$PL" '`echo built` non-test' '`echo built`'
rc=0; o="$(C "$P" precheck 4 --unit u)" || rc=$?
[[ $rc -eq 1 && "$o" == "NOT ESTABLISHED:"* && "$(sha "$ledger")" == "$before" ]] || x=1
edit "$PL" '`echo built`' '`echo built` non-test'
grep -q '^reused: ' <<<"$(C "$P" gate 4 --unit u)" || x=1
[[ $x == 0 ]] && ok "X987 removing non-test requires execution and restoring it permits reuse" \
  || bad "X987 non-test exemption" "$o"

# An explicit pass is still usable by evidence check. Only a demonstrated
# execution by an eligible role can satisfy an automatic behavioral check.
x=0; cmd="echo '== 1 passed in 0.1s =='"
edit "$PL" '`echo built` non-test' "\`$cmd\`"
gate_env="$(cd "$P/docs/graph" && "$PY" -B -c 'import cycle; print(cycle.GATE_ENV)')"
E record --command "$cmd" --tree --env "$gate_env" --by reviewer --result pass --fresh-for 600 >/dev/null || x=1
grep -q '^reuse: pass by reviewer' <<<"$(E check --command "$cmd" --tree)" || x=1
grep -q '^pass: ' <<<"$(C "$P" gate 4 --unit u --by implementer)" || x=1
grep -q '^pass: ' <<<"$(C "$P" precheck 4 --unit u --not-by implementer --not-by session --by reviewer)" || x=1
grep -q '^reused: .*pass by reviewer' <<<"$(C "$P" gate 4 --unit u --not-by implementer --not-by session)" || x=1
edit "$PL" "\`$cmd\`" "\`$cmd\` non-test"
grep -q '^reused: .*pass by implementer' <<<"$(C "$P" gate 4 --unit u --not-by reviewer)" || x=1
edit "$PL" "\`$cmd\` non-test" "\`$cmd\`"
for veto in "--result fail --fresh-for 600" "--result pass --external"; do
  cp "$ledger" "$T/before-veto"
  E record --command "$cmd" --tree --env "$gate_env" --by session $veto >/dev/null || x=1
  for attempt in 1 2; do
    grep -q '^pass: ' <<<"$(C "$P" gate 4 --unit u --not-by session --by security)" || x=1
  done
  mv "$T/before-veto" "$ledger"
done
[[ $x == 0 ]] && ok "X987 behavioral reuse requires independent proof and respects all same-identity vetoes" \
  || bad "X987 gate proof, roles and vetoes" "$(tail -3 "$ledger")"

# Row 8 can't borrow a pass from row 4 even when neither has a sheet yet.
# The same command may select a scoped input internally.
edit "$PL" '`echo KeyboardInterrupt; exit 130`' "\`$cmd\`"
o="$(C "$P" gate 8 --unit u)"
[[ "$o" == pass:* && "$(C "$P" precheck 8 --unit u)" == reused:* ]] \
  && ok "X987 automatic passes stay with the checked plan and row" || bad "X987 row scope" "$o"

# Unscoped lookup cannot erase the checked row. A separate, explicitly
# recorded observation still works in the general ledger.
only=$(tail -1 "$ledger")
cp "$ledger" "$T/gate-scope"
printf '%s\n' "$only" >"$ledger"
grep -q '^run:' <<<"$(E check --command "$cmd" --tree --env "$gate_env")" \
  && grep -q '^reused:' <<<"$(C "$P" gate 8 --unit u)" \
  && ok "X987 evidence check cannot launder a row-scoped pass" \
  || bad "X987 unscoped lookup" "$only"
# Old proof could mistake a TAP line or a count without a verdict for execution.
printf '%s\n' "$only" | sed 's/behavioral-test:v4/behavioral-test:v3/g' > "$ledger"
[[ "$only" == *behavioral-test:v4* && "$(C "$P" gate 8 --unit u)" == pass:* ]] \
  && ok "X987 legacy behavioral proof requires a fresh run" \
  || bad "X987 legacy proof reused" "$only"
mv "$T/gate-scope" "$ledger"

# Reusing a row number in a changed plan must not revive its gate.
edit "$PL" "RED delta" "RED changed"
[[ "$(C "$P" gate 8 --unit u)" == pass:* ]] \
  && ok "X987 a changed declaration with an unchanged command is rechecked" \
  || bad "X987 the new row borrowed an older pass" "$cmd"

# X987 Even an optional sheet belongs to this row. Its creation invalidates
# the pass above. A real check of its contents must see an edit and a removal.
s=docs/graph/plans/u/build/increment-4.md
mkdir -p "$P/${s%/*}"
sheet "$P/$s" "$NA" "$NA" "$NA" "$OK_ACC"
created="$(C "$P" precheck 4 --unit u)"
check="grep -Fxq -- '- $OK_ACC' $s && $cmd"
edit "$PL" "\`$cmd\`" "\`$check\`"
first="$(C "$P" gate 4 --unit u)"
echo unrelated > "$P/${s%/*}/increment-2.md"
same="$(C "$P" precheck 4 --unit u)"
# Row 8 explicitly names the other sheet. After its removal neither row
# can use a prior pass, even with identical command text.
edit "$PL" "\`$cmd\`" "\`$check\`"
other="$(C "$P" gate 8 --unit u)"
sheet "$P/$s" "$NA" "$NA" "$NA" "a different acceptance check"
rc=0; changed="$(C "$P" gate 4 --unit u)" || rc=$?
rm "$P/$s"
rc2=0; removed="$(C "$P" precheck 4 --unit u)" || rc2=$?
rc3=0; foreign="$(C "$P" gate 8 --unit u)" || rc3=$?
[[ "$created" == pass:* && "$first" == pass:* && "$same" == reused:* && "$other" == pass:* &&
   $rc == 1 && "$changed" == FAIL:* && $rc2 == 1 && "$removed" == FAIL:* && $rc3 == 1 && "$foreign" == FAIL:* ]] \
  && ok "X987 gate and precheck bind the current sheet only, including creation and removal" \
  || bad "X987 sheet reuse" "created: ${created%%$'\n'*}; first: $first; sibling: ${same%%$'\n'*}; other: $other; edited ($rc): $changed; removed ($rc2): ${removed%%$'\n'*}"

# X987 A passing command that changes its inputs cannot supply a pass for
# either end of the run, even if the original bytes are restored.
for target in "$s" tests/self.txt; do
  echo original > "$P/$target"
  mutator="echo changed > $target && $cmd"
  edit "$PL" "\`$check\`" "\`$mutator\`"
  before="$(sha "$ledger")"
  first="$(C "$P" gate 4 --unit u)"
  echo original > "$P/$target"
  again="$(C "$P" precheck 4 --unit u)"
  [[ "$first" == pass:* && "$again" == pass:* && "$(cat "$P/$target")" == changed && "$(sha "$ledger")" == "$before" ]] \
    && ok "X987 a pass that writes $target cannot authorize reuse" \
    || bad "X987 self-changing gate ($target)" "$first; restored: ${again%%$'\n'*}"
  rm "$P/$target"
  check="$mutator"
done

# X988 CYCLE_DRIVER_PRECHECK_ATTRIBUTES_ITS_SCOPE: the files changed since the brief's
# recorded HEAD, committed or not, are the worker's; a file dirty before the brief
# is named as not attributed; with no git the scope is not established, never clean
x=0; P="$T/p988"; cp -R "$T/p987" "$P"
rm -f "$P/tests/stray.txt"; echo pre > "$P/pre.txt"
base="$(git -C "$P" rev-parse HEAD)"
printf '{"spawn_id":"s1","role":"implementer","unit":"u","increments":[1],"base_head":"%s","base_dirty":["pre.txt"]}\n' "$base" > "$P/docs/graph/plans/spawns.jsonl"
echo out > "$P/committed-stray.txt"; G "$P" add committed-stray.txt; G "$P" commit -qm "stray"
o="$(C "$P" precheck 1 --unit u)"
grep -q '^scope: 1 changed file(s) outside the row.s files.*committed-stray.txt' <<<"$o" && grep -q 'dirty before the brief was composed: pre.txt' <<<"$o" || x=1
rc=0; o="$(cd "$P" && mv .git ../p988.git && "$PY" docs/graph/cycle.py precheck 1 --unit u 2>&1)" || rc=$?; mv "$P/../p988.git" "$P/.git"
[[ $rc -eq 1 ]] && grep -q '^scope: NOT ESTABLISHED' <<<"$o" || x=1
[[ $x == 0 ]] && ok "X988 CYCLE_DRIVER_PRECHECK_ATTRIBUTES_ITS_SCOPE: a committed out-of-scope file is found, a file dirty before the brief is not blamed, and a failed git read is not a clean scope" \
  || bad "X988 CYCLE_DRIVER_PRECHECK_ATTRIBUTES_ITS_SCOPE" "$o"

# X989 CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME: a landed governed GREEN is
# accepted by its own recorded, current, accepted outcome and by nothing else: a reviewer
# spawn alone, a blocked pass and an accepted revision since changed each hold it
x=0; P="$T/p989"; cp -R "$T/split" "$P"; PL="$P/docs/graph/plans/grill.md"
cp "$T/governed.md" "$PL"; edit "$PL" "- Design readiness: from 1" $'- Design readiness: from 1\n- Build sheets: from 1'
mkdir -p "$P/src"; echo a > "$P/src/alpha.py"; G "$P" add -A; G "$P" commit -qm "feat(core): ALPHA — implements SPEC-0001"
cp -R "$P" "$T/trust-review"    # independent history for the joint fix below
rev="$(git -C "$P" rev-parse HEAD)"
printf '{"spawn_id":"r1","role":"reviewer","unit":"u","increments":[3],"review_revision":"%s"}\n' "$rev" > "$P/docs/graph/plans/spawns.jsonl"
rc=0; C "$P" --unit u --accepted >/dev/null || rc=$?; [[ $rc -eq 1 ]] || x=1                                         # a reviewer spawn is not an outcome
C "$P" record-design 1 2 3 4 --unit u --evidence e --challenge c >/dev/null 2>&1 || true
C "$P" record-review 3 --unit u --spawn r1 --revision "$rev" --verdict blocked --cause implementation:wrong-branch >/dev/null || x=1
grep -q 'acceptance held: increment 3: the last recorded reviewer pass (r1) is blocked' <<<"$(C "$P" --unit u)" || x=1
printf '{"spawn_id":"r2","role":"reviewer","unit":"u","increments":[3],"review_revision":"%s"}\n' "$rev" >> "$P/docs/graph/plans/spawns.jsonl"
C "$P" record-review 3 --unit u --spawn r2 --revision "$rev" --verdict accepted >/dev/null || x=1
grep -q 'acceptance held: increment 3' <<<"$(C "$P" --unit u)" && x=1
printf '%s\n' '{"role":"tester","unit":"u","increments":[1],"security_path":true}' >> "$P/docs/graph/plans/spawns.jsonl"
grep -q 'acceptance held: increment 3: no recorded security outcome' <<<"$(C "$P" --unit u)" || x=1
sed -i.bak '/"security_path"/d' "$P/docs/graph/plans/spawns.jsonl"
echo b > "$P/src/alpha.py"; G "$P" commit -qam "later change"
grep -q 'acceptance held: increment 3: the reviewer accepted .*src/alpha.py has changed since' <<<"$(C "$P" --unit u)" || x=1
printf -- '---\nid: crosscut.src\ntier: 2\ntrust: true\nkind: crosscut\norigin: project\ntitle: src\nowns:\n  - src.menu\nload_when:\n  - "src/**"\nest_tokens: 100\n---\n\nSrc.\n' > "$P/docs/graph/nodes/crosscut.src.md"
grep -q 'acceptance held: increment 3: no recorded security outcome' <<<"$(C "$P" --unit u)" || x=1          # a trust-path row owes a security outcome
[[ $x == 0 ]] && ok "X989 CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME: no outcome, a blocked pass and a stale accepted revision each hold a landed GREEN; a current accepted outcome releases it" \
  || bad "X989 CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME" "$(C "$P" --unit u 2>&1 | grep -E 'accept|review')"

# X989 Both roles assess the same change before one correction. A stale
# block is a recheck, and no advice here certifies the tip.
x=0
cp "$P/docs/graph/nodes/crosscut.src.md" "$T/trust-review/docs/graph/nodes/"
P="$T/trust-review"
review_move() { grep -q "^handoff: increment 3 — $1" <<<"$(C "$P" --unit u --next)" || { echo "missing move $1" >&2; x=1; }; }
outcome() {
  printf '{"spawn_id":"%s","role":"%s","unit":"u","increments":[3],"review_revision":"%s"}\n' "$1" "$2" "$rev" >> "$P/docs/graph/plans/spawns.jsonl"
  C "$P" record-review 3 --unit u --spawn "$1" --revision "$rev" --verdict "${@:3}" >/dev/null || x=1
}
review_move 'reviewer'
rev="$(git -C "$P" rev-parse HEAD)"
outcome early security accepted
outcome rb reviewer blocked --cause implementation:boundary
review_move 'security.*before fixing'
outcome sb security blocked --cause implementation:boundary --cause implementation:policy
review_move 'one fix round.*implementation:boundary, implementation:policy'
! grep -q '^cause after a fix: increment 3' <<<"$(C "$P" --unit u)" || x=1
echo c > "$P/src/alpha.py"; G "$P" commit -qam 'one correction'
review_move 'reviewer'
rev="$(git -C "$P" rev-parse HEAD)"
outcome premature security accepted
outcome ra reviewer accepted
review_move 'security'
rc=0; C "$P" --unit u --accepted >/dev/null || rc=$?; [[ $rc == 1 ]] || x=1
outcome sa security accepted
! grep -q '^handoff: increment 3 ' <<<"$(C "$P" --unit u --next)" || x=1
C "$P" --unit u --accepted >/dev/null || x=1
# Explicitly assigned security remains owed if a claim disappears.
rm "$P/docs/graph/nodes/crosscut.src.md"
echo d > "$P/src/alpha.py"; G "$P" commit -qam 'second revision'
rev="$(git -C "$P" rev-parse HEAD)"
outcome ra2 reviewer accepted
review_move 'security'
outcome again reviewer blocked --cause implementation:boundary
review_move 'resolve'
[[ $x == 0 ]] && ok "X989 one trust fix round, both rechecks, recurring cause goes upstream" \
  || bad "X989 trust handoff" "$(C "$P" --unit u --next | grep -E 'handoff|acceptance held')"

# X663 CYCLE_DRIVER_NAMES_A_PLAN_WITHOUT_INCREMENTS: a plant's untouched plan
# (the template's one comment line) has no §9 increments; the driver says so
# and prints no empty cycle that reads as "nothing to do".
P="$T/p13"; cp -R "$T/base" "$P"
rc=0; out="$(C "$P" --unit u 2>"$T/err")" || rc=$?
[[ $rc -eq 2 && -z "$out" && $(wc -l <"$T/err") -eq 1 ]] \
  && grep -qx "cycle: docs/graph/plans/grill.md: §9 holds no increments, so there is no cycle to drive; write the plan's §9 (protocol.grill), or name the plan that has one with --plan" "$T/err" \
  && ok "X663 CYCLE_DRIVER_NAMES_A_PLAN_WITHOUT_INCREMENTS: a plan with no §9 increments is named, exit 2, no report" \
  || bad "X663 CYCLE_DRIVER_NAMES_A_PLAN_WITHOUT_INCREMENTS" "rc $rc; out: $out; err: $(cat "$T/err")"

# X664 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE: a plant whose own
# grill-lint.py predates cycle.py (an add-only engine an install never replaces)
# is driven by the seed's template copy placed beside it, and the report names
# that engine; with no usable engine at all the refusal says what to do.
P="$T/p14"; setup "$P"
printf '"""an engine older than cycle.py"""\n\ndef increments(body, errs=None, plan=None):\n    return []\n' > "$P/docs/graph/grill-lint.py"
rc=0; out="$(C "$P" --unit u 2>&1)" || rc=$?
[[ $rc -eq 0 ]] && [[ "$(sed -n 2p <<<"$out")" == "engine: docs/graph/templates/knowledge-graph/grill-lint.py, because docs/graph/grill-lint.py predates cycle.py (no plan_graph or pack); graft the plant to reconcile its engine" ]] \
  && [[ "$(sed -n 3p <<<"$out")" == "ready RED tester: increments 1, 2, 8 (hardest low, size 7)" ]] \
  && ok "X664 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE: an older plant engine is passed over for the template copy, named" \
  || bad "X664 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE" "rc $rc: $out"
cp "$P/docs/graph/grill-lint.py" "$P/docs/graph/templates/knowledge-graph/grill-lint.py"
rc=0; out="$(C "$P" --unit u 2>"$T/err")" || rc=$?
[[ $rc -eq 2 && -z "$out" ]] \
  && grep -qx "cycle: docs/graph/grill-lint.py: predates cycle.py (no plan_graph or pack), and so does every engine beside it; graft the plant" "$T/err" \
  && ok "X664 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE: with no usable engine the refusal says so, exit 2" \
  || bad "X664 CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE (none)" "rc $rc; out: $out; err: $(cat "$T/err")"

# CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION (Vitest, colour): Vitest's `Tests  N passed (M)` line,
# with or without terminal colour codes, shows the tests ran
x=0
"$PY" - "$ROOT/tools/cycle.py" <<'PY' || x=1
import importlib.util, sys
s = importlib.util.spec_from_file_location("cycle", sys.argv[1]); m = importlib.util.module_from_spec(s)
sys.modules["cycle"] = m; s.loader.exec_module(m)
plain = " Test Files  1 passed (1)\n      Tests  5 passed (5)\n"
colour = " \x1b[2m Test Files \x1b[22m 1 passed (1)\n\x1b[2m      Tests \x1b[22m \x1b[1m\x1b[32m5 passed\x1b[39m\x1b[22m\x1b[90m (5)\x1b[39m\n"
for text in (plain, colour):
    r = m.gate_read(text)
    assert r["recognized"] and r["executed"] == 5 and not r["bad"], (text, r)
r = m.gate_read("      Tests  1 failed | 4 passed (5)\n")
assert r["executed"] == 5 and r["bad"] == 1, r
PY
[[ $x == 0 ]] && ok "CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION (Vitest, colour)" || bad "CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION (Vitest, colour)" "see above"

# CYCLE_DRIVER_RUNS_A_GATE_QUIETLY: a backticked identifier in `Gate:` prose is
# refused before any command runs, and no evidence row is written
x=0; P="$T/pname"; setup "$P"
"$PY" -c 'from pathlib import Path; import sys; p=Path(sys.argv[1]); t=p.read_text(); assert "- Phase: RED" in t; p.write_text(t.replace("- Phase: RED", "- Gate: the `UserStore` contract: `touch ran.marker` non-test\n- Phase: RED", 1))' "$P/docs/graph/plans/grill.md"
rc=0; o="$(C "$P" gate 1 --unit u 2>&1)" || rc=$?
[[ $rc -eq 2 ]] && grep -q 'backticks in `Gate:` are commands' <<<"$o" && grep -q UserStore <<<"$o" || x=1
[[ ! -e "$P/ran.marker" && ! -s "$P/docs/graph/plans/u/evidence.jsonl" ]] || x=1
[[ $x == 0 ]] && ok "CYCLE_DRIVER_RUNS_A_GATE_QUIETLY (a backticked name)" || bad "CYCLE_DRIVER_RUNS_A_GATE_QUIETLY (a backticked name)" "rc $rc: $o"

"$PY" -IB "$ROOT/tests/owner-scope.py" || bad "X989 checkout scope" "see above"
"$PY" -IB "$ROOT/tests/cycle-integrity.py" || bad "X989 spec completion" "see above"
if [[ $fail -ne 0 ]]; then echo "cycle driver: FAIL"; exit 1; fi
echo "cycle driver: PASS"
