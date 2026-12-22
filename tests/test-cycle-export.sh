#!/usr/bin/env bash
# test-cycle-export.sh — tools/cycle-export.py, the data-only export of the cycle
# state (SPEC-0027 "Cycle export"). Every case builds a plant from one fresh
# install and the hand-written cycle fixture (tests/fixtures/cycle), then runs
# the placed docs/graph/cycle.py inside the plant and the seed's cycle-export.py
# from outside it, and compares what they share.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PY="${PYTHON:-python3}"
FX="$ROOT/tests/fixtures/cycle"
EXPORT="$ROOT/tools/cycle-export.py"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
# A commit can detach a background `git gc --auto` that repacks and deletes loose
# objects while a later `cp -R` of the same plant is still copying them (seen on
# macOS as "No such file" under .git/objects). Switch it off for every git call.
export GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=gc.auto GIT_CONFIG_VALUE_0=0 \
  GIT_CONFIG_KEY_1=maintenance.auto GIT_CONFIG_VALUE_1=false
fail=0; ok() { echo "  $1 — OK"; }; bad() { echo "  $1 — FAIL: $2"; fail=1; }
G() { git -C "$1" -c user.name=cycle -c user.email=cycle@example.invalid "${@:2}"; }
C() { local d="$1"; shift; (cd "$d" && "$PY" docs/graph/cycle.py "$@"); }
E() { local d="$1"; shift; "$PY" -I "$EXPORT" --plant "$d" "$@"; }
digest() { (cd "$1" && find . -path ./.git -prune -o \( -type f -o -type l \) -print0 | sort -z | xargs -0 sha256sum 2>/dev/null; find . -path ./.git -prune -o -print | sort) | sha256sum; }
js() { "$PY" -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print(eval(sys.argv[2]))' "$1" "$2"; }

mkdir "$T/base"
bash "$ROOT/install.sh" claude-code --project-dir "$T/base" >/dev/null 2>&1
setup() {   # a committed plant with the fixture plan, its RED files and an unruled question file
  cp -R "$T/base" "$1"
  cp "$FX/grill.md" "$1/docs/graph/plans/grill.md"
  mkdir -p "$1/tests" "$1/docs/graph/plans/u/questions"
  cp "$FX"/files/tests/* "$1/tests/"; cp "$FX/questions/batch-1.md" "$1/docs/graph/plans/u/questions/"
  G "$1" init -q; G "$1" add -A; G "$1" commit -qm "install the seed and open the plan"
}
record() {   # RED 1 and 2 observed, 8 wrong, a tip failure on 7
  C "$1" record-red 1 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null
  C "$1" record-red 2 --unit u --file tests/test_beta.sh --test beta.case_one >/dev/null
  C "$1" record-red 8 --unit u --wrong "fails on a missing fixture, not the contract" >/dev/null
  C "$1" record-tip --unit u --fail 7 guide.links >/dev/null
}

# X1000 CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT
P="$T/p1"; setup "$P"; record "$P"
echo "# a RED file changed after it was recorded" >> "$P/tests/test_beta.sh"
rm "$P/tests/test_alpha.sh"
rc=0; C "$P" --unit u > "$T/legacy.txt" 2>&1 || rc=$?
E "$P" --unit u > "$T/export.json"
if "$PY" -I "$FX/../cycle-export/compare.py" "$T/legacy.txt" "$T/export.json" > "$T/compare.txt" 2>&1; then
  ok "X1000 CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT: the hold conditions, the unruled and unattributed questions, the tests not run and the RED-hash states are the report's ($(cat "$T/compare.txt"))"
else bad "X1000 CYCLE_EXPORT_AGREES_WITH_THE_CYCLE_REPORT" "$(cat "$T/compare.txt")"; fi

# X1001 CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS
before="$(cat "$T/export.json")"
for s in ALPHA BETA GAMMA; do G "$P" commit -q --allow-empty -m "feat(core): $s — implements SPEC-0001"; done
C "$P" --unit u > "$T/legacy2.txt" 2>&1 || true
after="$(E "$P" --unit u)"
if [[ "$before" == "$after" ]] && ! cmp -s "$T/legacy.txt" "$T/legacy2.txt" \
   && [[ "$(js "$T/export.json" "sorted(d['unavailable'])")" == "['acceptance', 'design_readiness', 'expected_red', 'in_flight', 'landed', 'ready', 'red_hash_watch', 'usage', 'waits']" ]] \
   && [[ "$(js "$T/export.json" "[k for i in d['increments'] for k in i if k in ('landed','ready','committed','held','in_flight')]")" == "[]" ]]; then
  ok "X1001 CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS: landing three increments changes the report and not one byte of the export, and each status that needs git is listed as unavailable with its reason"
else bad "X1001 CYCLE_EXPORT_NEVER_APPROXIMATES_A_GIT_STATUS" "export changed with git history, or an unavailable status is missing"; fi

# The cycle and export agree on suffixes and keep the original numeric JSON types.
L="$T/lettered"; setup "$L"
sed 's/Increment 1 —/Increment 1a2 —/; s/increment 1$/increment 1a2/' "$FX/grill.md" > "$L/docs/graph/plans/grill.md"
C "$L" record-red 1a2 --unit u --file tests/test_alpha.sh --test alpha.case_one >/dev/null
E "$L" --unit u > "$T/lettered.json"
"$PY" - "$T/lettered.json" <<'PYIDS' || bad "X1000 mixed increment IDs" "ID, dependency or RED changed"
import json, sys
rows = json.load(open(sys.argv[1]))["increments"]
assert rows[0]["number"] == "1a2" and rows[0]["red"]["recorded"]
assert rows[2]["number"] == 3 and rows[2]["depends_on"] == ["1a2"]
PYIDS

# Historical padding denotes the same increment in the plan, records and JSON.
L="$T/padded"; setup "$L"; record "$L"
sed 's/Increment 1 —/Increment 01 —/; s/increment 1$/increment 001/' "$FX/grill.md" > "$L/docs/graph/plans/grill.md"
E "$L" --unit u > "$T/padded.json"
"$PY" - "$T/padded.json" <<'PYIDS' || bad "X1000 padded IDs" "plan and record disagree"
import json, sys
rows = json.load(open(sys.argv[1]))["increments"]
assert rows[0]["number"] == 1 and rows[0]["red"]["recorded"]
assert rows[2]["depends_on"] == [1]
PYIDS
sed -i.bak 's/^### Increment 8 —/### Increment 1 —/' "$L/docs/graph/plans/grill.md"
rc=0; E "$L" --unit u > "$T/ambiguous.json" 2>"$T/pad.err" || rc=$?
[[ $rc == 2 && ! -s "$T/ambiguous.json" ]] && grep -q 'duplicate increment' "$T/pad.err" \
  && ok "X1006 canonical IDs connect historical records and refuse duplicate JSON numbers" \
  || bad "X1006 ambiguous IDs" "$(cat "$T/pad.err")"

# X1002 CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT
P="$T/p2"; setup "$P"; record "$P"
OUT="$T/outside.txt"; echo "outside the plant" > "$OUT"
oh="$("$PY" -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$OUT")"
ln -s "$OUT" "$P/tests/link.sh"
printf 'red 3 %s tests/link.sh\nred 4 %s ../../../../../..%s\nred 5 %s /etc/hostname\nred 6 %s tests\\\\x\n' "$oh" "$oh" "$OUT" "$oh" "$oh" >> "$P/docs/graph/plans/u/batch-record.txt"
E "$P" --unit u > "$T/e2.json"
states="$(js "$T/e2.json" "[f['state'] for i in d['increments'] if i['number'] in (3,4,5,6) for f in i['red']['files']]")"
if [[ "$states" == "['refused', 'refused', 'refused', 'refused']" ]]; then
  ok "X1002 CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT: a symlinked RED file, a parent-walking path, an absolute path and a backslash path are each refused, though each hash is right"
else bad "X1002 CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT (record paths)" "$states"; fi
ok_all=1
for victim in docs/graph/plans/u/batch-record.txt docs/graph/plans/grill.md docs/graph/plans/u/questions; do
  Q="$T/p2b"; rm -rf "$Q"; cp -R "$P" "$Q"
  mv "$Q/$victim" "$T/moved.$$"; ln -s "$T/moved.$$" "$Q/$victim"
  rc=0; out="$(E "$Q" --unit u 2>"$T/err.txt")" || rc=$?
  if [[ $rc -ne 2 || -n "$out" || "$(wc -l < "$T/err.txt")" -ne 1 ]]; then ok_all=0; echo "    $victim: rc $rc out '${out:0:40}' err $(cat "$T/err.txt")"; fi
  rm -rf "$T/moved.$$" "$Q"
done
[[ $ok_all -eq 1 ]] \
  && ok "X1002 CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT; failure PLANT_INPUT_ESCAPES_THE_ROOT: a plan, a batch record or a questions directory that is a symlink makes one stderr line, exit 2 and no document" \
  || bad "X1002 CYCLE_EXPORT_READS_ONLY_UNDER_THE_PLANT_ROOT (symlinked input)" "see above"

# X1003 CYCLE_EXPORT_RUNS_NO_PLANT_CODE
P="$T/p3"; setup "$P"; record "$P"; M="$T/marker"
for f in grill-lint.py cycle.py cycle-export.py frontmatter.py; do
  printf 'import pathlib\npathlib.Path(%s).open("a").write("ran %s\\n")\n' "'$M'" "$f" > "$P/docs/graph/$f.evil"
done
cp "$P/docs/graph/grill-lint.py.evil" "$P/docs/graph/grill-lint.py"
printf 'import pathlib\npathlib.Path(%s).open("a").write("ran sitecustomize\\n")\n' "'$M'" > "$P/sitecustomize.py"
cp "$P/sitecustomize.py" "$P/json.py"
rc=0; (cd "$P" && "$PY" -I "$EXPORT" --plant "$P" --unit u > "$T/e3.json") || rc=$?
blocked="$("$PY" -I - "$EXPORT" "$P" <<'PYEOF'
import importlib.util, sys
spec = importlib.util.spec_from_file_location("ce", sys.argv[1]); ce = importlib.util.module_from_spec(spec); spec.loader.exec_module(ce)
from pathlib import Path
ce.build(Path(sys.argv[2]), "docs/graph/plans/grill.md", "u")
import subprocess
try:
    subprocess.run(["true"]); print("ran")
except ce.Refusal:
    print("blocked")
PYEOF
)"
if [[ $rc -eq 0 && ! -e "$M" && "$(js "$T/e3.json" "d['engine']")" == "templates/knowledge-graph/grill-lint.py" && "$blocked" == "blocked" ]]; then
  ok "X1003 CYCLE_EXPORT_RUNS_NO_PLANT_CODE: a plant's own grill-lint.py, sitecustomize.py and json.py are never imported, the engine is the seed's, and a subprocess call raises"
else bad "X1003 CYCLE_EXPORT_RUNS_NO_PLANT_CODE" "rc $rc marker $([[ -e $M ]] && cat $M) blocked $blocked"; fi

# X1004 CYCLE_EXPORT_IS_BOUNDED
P="$T/p4"; setup "$P"
ok4=1
big() { "$PY" -c 'import sys; sys.stdout.write("x"*int(sys.argv[1]))' "$1"; }
cp -R "$P" "$T/p4a"; big 1048577 > "$T/p4a/docs/graph/plans/u/batch-record.txt"
cp -R "$P" "$T/p4b"; { cat "$FX/grill.md"; big 4194400; } > "$T/p4b/docs/graph/plans/grill.md"
cp -R "$P" "$T/p4c"; for i in $(seq 1 65); do echo "x" > "$T/p4c/docs/graph/plans/u/questions/batch-$((i+1)).md"; done
for d in p4a p4b p4c; do
  rc=0; out="$(E "$T/$d" --unit u 2>"$T/err.txt")" || rc=$?
  if [[ $rc -ne 2 || -n "$out" || "$(wc -l < "$T/err.txt")" -ne 1 ]]; then ok4=0; echo "    $d: rc $rc err $(cat "$T/err.txt")"; fi
done
fitted="$("$PY" -I - "$EXPORT" <<'PYEOF'
import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("ce", sys.argv[1]); ce = importlib.util.module_from_spec(spec); spec.loader.exec_module(ce)
def inc(n):
    return {"number": n, "title": "t" * 400, "phase": "RED", "depends_on": [], "contracts": ["C"] * 20,
            "red": {"recorded": True, "wrong_reason": None, "tests": ["t" * 400] * 30,
                    "files": [{"path": "p" * 300, "recorded": "a" * 12, "now": "a" * 12, "state": "match"}] * 30},
            "ruling_hold": "h" * 400, "tip_failures": [], "design_line": None,
            "reviews": [{"spawn": "s", "role": "reviewer", "verdict": "accepted", "causes": []}] * 20, "review_holds": []}
doc = {"schema": ce.SCHEMA, "increments": [inc(n) for n in range(1, 701)], "questions": {"unruled": [], "unattributed": []},
       "not_run": [], "truncated": None}
out = ce.fit(doc)
size = len(json.dumps(out, ensure_ascii=False, separators=(",", ":")).encode())
print(size <= ce.MAX_JSON and out["truncated"] is not None and len(out["increments"]) <= ce.MAX_INCREMENTS)
PYEOF
)"
[[ $ok4 -eq 1 && "$fitted" == "True" ]] \
  && ok "X1004 CYCLE_EXPORT_IS_BOUNDED; failure INPUT_EXCEEDS_ITS_LIMIT: a batch record over 1 MiB, a plan over 4 MiB and 65 question files are refused with one line and exit 2, and an export of 700 heavy increments is cut under 256 KiB and says so" \
  || bad "X1004 CYCLE_EXPORT_IS_BOUNDED" "files ok=$ok4 fit=$fitted"

# X1005 CYCLE_EXPORT_WRITES_NOTHING
P="$T/p5"; setup "$P"; record "$P"
d1="$(digest "$P")"; E "$P" --unit u >/dev/null; E "$P" --unit u --plan docs/graph/plans/nope.md >/dev/null 2>&1 || true; d2="$(digest "$P")"
sd1="$(cd "$ROOT" && find tools templates -name __pycache__ | wc -l)"
[[ "$d1" == "$d2" ]] \
  && ok "X1005 CYCLE_EXPORT_WRITES_NOTHING: the plant's every file and directory entry is the same after a run, and after a refused one" \
  || bad "X1005 CYCLE_EXPORT_WRITES_NOTHING" "the plant changed"

# X1006 CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES
P="$T/p6"; setup "$P"
printf 'red 1 nothex tests/test_alpha.sh\n' >> "$P/docs/graph/plans/u/batch-record.txt"
rc1=0; l="$(C "$P" --unit u 2>&1 >/dev/null)" || rc1=$?
rc2=0; e="$(E "$P" --unit u 2>&1 >/dev/null)" || rc2=$?
if [[ $rc1 -eq 2 && $rc2 -eq 2 && "${l#cycle: }" == "${e#cycle-export: }" ]]; then
  ok "X1006 CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES: a malformed batch record line is refused with the report's own words and exit 2 in both"
else bad "X1006 CYCLE_EXPORT_REFUSES_AS_THE_REPORT_DOES" "report: $rc1 $l / export: $rc2 $e"; fi

[[ $fail -eq 0 ]] && echo "cycle export: PASS" || { echo "cycle export: FAIL"; exit 1; }
