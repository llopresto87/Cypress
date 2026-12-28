#!/usr/bin/env bash
# test-session-metrics.sh — tools/session-metrics.py (SPEC-0006), the cases the
# consolidation kept (SPEC-0006 §10): the session's own command passes on its
# entry in either order, the span and block-defect findings with their lines,
# exemptions and --since, the heading forms, the exit codes, the line list taken
# from the deliver node, harvest's --all --json, and grep -n line numbers.
# The unreadable changelog is a row in test-lint-audibility.sh; the fresh plant
# is E14 in test-full-install.sh. Each case builds its input under $TMP from the
# shipped protocols/deliver.md. Run one case: bash tests/test-session-metrics.sh case_<name>
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SM="$ROOT/tools/session-metrics.py"
NODE="$ROOT/protocols/deliver.md"
SINCE="2026-10-05"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
CASE=""     # the contract slugs the current case carries, named in every failure
fail() { echo "FAIL: ${CASE:+[$CASE] }$*" >&2; [ -f "$TMP/out" ] && cat "$TMP/out" >&2; exit 1; }

# run <expected-rc> <args...> -> output (stdout and stderr) in $TMP/out
run() {
  local want="$1" rc=0; shift
  python3 "$SM" "$@" >"$TMP/out" 2>&1 || rc=$?
  [ "$rc" -eq "$want" ] || fail "expected exit $want, got $rc (args: $*)"
}
# groot <name> -> a fresh graph root whose protocols/deliver.md is the shipped node.
groot() { local d="$TMP/$1"; mkdir -p "$d/protocols"; cp "$NODE" "$d/protocols/deliver.md"; echo "$d"; }
# lineof <file> <exact line> -> its 1-based line number.
lineof() {
  local n; n="$(grep -nxF -- "$2" "$1" | head -1 | cut -d: -f1)"
  [ -n "$n" ] || fail "harness: line not found in $1: $2"; echo "$n"
}
# has_finding <line> <CODE> <label>: a finding line names changelog.md:<line>: <CODE> and <label>.
has_finding() {
  grep -F "changelog.md:$1: $2" "$TMP/out" | grep -qF -- "$3" || fail "no $2 finding at changelog.md:$1 naming '$3'"
}
findings() { grep -cE "^  - .*: $1(:|\$)" "$TMP/out" || true; }
pass_counts() {   # pass_counts <text>...: the first line is the PASS headline and counts each <text>
  head -1 "$TMP/out" | grep -q '^session metrics: PASS' || fail "first line is not 'session metrics: PASS'"
  local t; for t in "$@"; do head -1 "$TMP/out" | grep -qE "(^|[^0-9])$t" || fail "the PASS line does not count '$t'"; done
}
# labels -> the --labels output in $TMP/labels.out, run once per invocation: it comes
# from the shipped deliver node, not from any changelog.
labels() { [ -f "$TMP/labels.out" ] || { run 0 --root "$(groot labels)" --labels; cp "$TMP/out" "$TMP/labels.out"; }; }
no_headline() { ! grep -qE '^session metrics: (PASS|FAIL)' "$TMP/out" || fail "a run that judged no entry printed a headline"; }
# metrics [Label=value ...] -> a filled nine-line block; a value DROP removes the line.
metrics() {
  local -A v=([Tier]="T2 covered (reclassified: none)" [Spawns]="3 (tester×1, implementer×2)"
    [Route bands]="HIGH×2 MEDIUM×1 — overrides: none" [Retries]="none" [Gates]="6 run, 1 failed then fixed"
    [Full-suite runs]="2 (1 red)" [Serial waits]="1" [Overflow notes]="none" [Quality]="review 0 Critical / 1 Major")
  local kv k
  for kv in "$@"; do k="${kv%%=*}"; v[$k]="${kv#*=}"; done
  for k in "Tier" "Spawns" "Route bands" "Retries" "Gates" "Full-suite runs" "Serial waits" "Overflow notes" "Quality"; do
    [ "${v[$k]}" = DROP ] && continue
    if [ -z "${v[$k]}" ]; then echo "- $k:"; else echo "- $k: ${v[$k]}"; fi
  done
}

# X399 (and failures BLOCK_BORROWED_FROM_NEXT_ENTRY, NESTED_DELIVERY_HEADING)
case_entry_span() {
  CASE="METRICS_BLOCK_MISSING_FAILS METRICS_DATED_HEADING_ENDS_ENTRY"
  local r f a c d; r="$(groot span)"; f="$r/changelog.md"
  # a: blockless, a nested T3 delivery with its own block below it.
  # c: blockless, a same-level graft entry with a block after it.
  # d: blockless, a dated ## close-out with a block below it.
  { printf '# Delivery — a — 2026-10-05\n\n## Files changed\n- x:a\n\n## T3 delivery — b — 2026-10-05\n\n### Session metrics\n'
    metrics "Tier=T3"
    printf '\n# Delivery — c — 2026-10-05\n\n# Graft — g — 2026-10-05\n\n## Session metrics\n'; metrics
    printf '\n# Delivery — d — 2026-10-05\n\n## Older — canonize close-out — 2026-10-05\n\n### Session metrics\n'; metrics; } >"$f"
  a="$(lineof "$f" '# Delivery — a — 2026-10-05')"; c="$(lineof "$f" '# Delivery — c — 2026-10-05')"
  d="$(lineof "$f" '# Delivery — d — 2026-10-05')"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$a" METRICS_BLOCK_MISSING changelog.md   # NESTED_DELIVERY_HEADING
  has_finding "$c" METRICS_BLOCK_MISSING changelog.md   # BLOCK_BORROWED_FROM_NEXT_ENTRY
  has_finding "$d" METRICS_BLOCK_MISSING changelog.md   # METRICS_DATED_HEADING_ENDS_ENTRY
  [ "$(findings 'METRICS_[A-Z_]+')" -eq 3 ] || fail "expected exactly three findings: b is judged on its own block"
  echo "  X399 a blockless entry fails on its heading; no nested, later or close-out block is borrowed — OK"
}

# X400
case_block_defects() {
  CASE="METRICS_LINE_MISSING_FAILS METRICS_LINE_EMPTY_FAILS METRICS_NOT_RECORDED_WITHOUT_REASON_FAILS METRICS_NOT_RECORDED_WITH_REASON_IS_FILLED"
  local r f b; r="$(groot defects)"; f="$r/changelog.md"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'
    metrics "Serial waits=DROP" "Retries=" "Gates=<run/failed-then-fixed counts>" \
            "Spawns=not recorded" "Overflow notes=not recorded: the host shows no notes"; } >"$f"
  b="$(lineof "$f" '## Session metrics')"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$b" METRICS_LINE_MISSING "Serial waits"
  has_finding "$(lineof "$f" '- Retries:')" METRICS_LINE_EMPTY Retries
  has_finding "$(lineof "$f" '- Gates: <run/failed-then-fixed counts>')" METRICS_LINE_EMPTY Gates
  has_finding "$(lineof "$f" '- Spawns: not recorded')" METRICS_REASON_MISSING Spawns
  [ "$(findings 'METRICS_[A-Z_]+')" -eq 4 ] || fail "expected exactly four findings: 'not recorded: <reason>' is filled"
  echo "  X400 a missing line, a blank, a slot and a bare 'not recorded' each fail on their line — OK"
}

# X404
case_exemptions() {
  CASE="METRICS_LOW_TIER_EXEMPT METRICS_COMPACT_ENTRY_EXEMPT"
  local r; r="$(groot exempt)"
  printf '## T0 delivery — q — 2026-10-05\n\n# Delivery — r — 2026-10-05\n\n## Session metrics\n- Tier: T1 (reclassified: none)\n\n# Delivery (compact) — s — 2026-10-05\n' >"$r/changelog.md"
  run 0 --root "$r" --since "$SINCE"
  pass_counts "3 exempt"
  echo "  X404 T0, T1 and compact entries are exempt — OK"
}

# X406 (and failure PRE_RULE_ENTRY)
case_before_since_not_judged() {
  CASE=METRICS_ENTRIES_BEFORE_SINCE_NOT_JUDGED
  local r; r="$(groot since)"
  { printf '# Delivery — older — 2026-10-04\n\n- a.py:old\n\n# Delivery — new — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$r/changelog.md"
  run 0 --root "$r" --since "$SINCE"
  pass_counts "1 delivery entr" "1 filled"
  echo "  X406 an entry dated before --since is not judged — OK"
}

# X407 (and failures HEADING_NOT_RECOGNIZED, UNDATED_DELIVERY_HEADING)
case_no_entry_since() {
  CASE=METRICS_NO_ENTRY_SINCE_FAILS
  local r u; r="$(groot noentry)"
  { printf '# Delivery — older — 2026-10-01\n\n## Session metrics\n'; metrics
    printf '\n## Add the importer — canonize close-out — 2026-10-05\n\n# Delivery — undated\n'; } >"$r/changelog.md"
  u="$(lineof "$r/changelog.md" '# Delivery — undated')"
  run 1 --root "$r" --since "$SINCE"
  [ "$(findings NO_DELIVERY_ENTRY)" -eq 1 ] || fail "expected exactly one NO_DELIVERY_ENTRY"
  grep -qF "no delivery entry dated on or after $SINCE" "$TMP/out" || fail "the message does not name --since"
  grep -qF '`Delivery — <title> — YYYY-MM-DD`' "$TMP/out" || fail "the template heading form is not named"
  grep -qF '`T<n> delivery — <title> — YYYY-MM-DD`' "$TMP/out" || fail "the tier heading form is not named"
  grep -E '^ *note:' "$TMP/out" | grep -qF "changelog.md:$u:" || fail "no note: line names the undated heading at line $u"
  echo "  X407 no entry since the date fails and names the forms; the undated heading gets a note — OK"
}

# X408
case_missing_changelog() {
  CASE=METRICS_MISSING_CHANGELOG_FAILS
  local r; r="$(groot nochangelog)"
  run 1 --root "$r" --since "$SINCE"
  grep -E ': NO_DELIVERY_ENTRY:' "$TMP/out" | grep -qF "changelog.md does not exist" \
    || fail "no NO_DELIVERY_ENTRY finding saying '<path> does not exist'"
  echo "  X408 a missing changelog is NO_DELIVERY_ENTRY — OK"
}

# X409
case_since_required() {
  CASE=METRICS_SINCE_REQUIRED
  local r; r="$(groot sincereq)"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$r/changelog.md"
  run 2 --root "$r"
  grep -qF -- "--since" "$TMP/out" || fail "no --since: the usage message does not name --since"; no_headline
  run 2 --root "$r" --since 05/10/2026
  grep -qF -- "--since" "$TMP/out" || fail "--since 05/10/2026: the usage message does not name --since"; no_headline
  echo "  X409 --since is required and must be YYYY-MM-DD — OK"
}

# X410
case_entry_headings() {
  CASE="METRICS_ENTRY_HEADINGS_RECOGNIZED METRICS_SECTION_HEADINGS_STAY_IN_ENTRY"
  local r; r="$(groot headings)"
  # b: the T3 form; a: the template form written flat (its sections at ## too);
  # c (fenced), Standalone, Delivery-pipeline and Delivery: are not entries.
  { printf '## T3 delivery — b — 2026-10-05\n\n### Session metrics\n'; metrics "Tier=T3"
    printf '\n## Delivery — a — 2026-10-05\n\n## Files changed\n- x:a\n\n## Gates run\n- unit: executed\n\n## Session metrics\n'; metrics
    printf '\n## Delivery-pipeline cache fix — e — 2026-10-05\n\n## Delivery: moved assets to a CDN — f — 2026-10-05\n'
    printf '\n## Notes\n\n```markdown\n# Delivery — c — 2026-10-05\n```\n\n## Standalone delivery — d — 2026-10-05\n'; } >"$r/changelog.md"
  run 0 --root "$r" --since "$SINCE"
  pass_counts "2 delivery entr" "2 filled"
  echo "  X410 the two taught forms count, a flat entry keeps its block; the look-alikes do not count — OK"
}

# X412 (and failure PLANT_CUSTOMIZED_BLOCK)
case_labels_from_node() {
  CASE=METRICS_LABELS_FROM_DELIVER_NODE
  local r; r="$(groot tokens)"
  sed 's/^- Quality:/- Wall time: <per spawn>\n- Quality:/' "$NODE" >"$TMP/deliver-tokens.md"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$r/changelog.md"
  run 1 --root "$r" --deliver "$TMP/deliver-tokens.md" --since "$SINCE"
  has_finding "$(lineof "$r/changelog.md" '## Session metrics')" METRICS_LINE_MISSING "Wall time"
  [ "$(findings 'METRICS_[A-Z_]+')" -eq 1 ] || fail "expected exactly one finding (Wall time)"
  echo "  X412 the line list comes from the deliver node --deliver names — OK"
}

# X413 (and failure DELIVER_NODE_REWORDED). Reads the shipped node.
case_shipped_deliver_node() {
  CASE=METRICS_SHIPPED_DELIVER_NODE_PARSES
  local l n=0
  run 0 --labels --deliver "$NODE"
  grep -qx 'Tier' "$TMP/out" || fail "the shipped deliver node's labels do not include Tier"
  while IFS= read -r l; do
    grep -qF -- "- $l:" "$NODE" || fail "printed label '$l' is not a '- $l:' item in protocols/deliver.md"
    n=$((n + 1))
  done <"$TMP/out"
  # The shipping condition (§9): deliver tells the session to run the lint on its entry.
  grep -qE 'session-metrics\.py --since .*--entry' "$NODE" \
    || fail "deliver.md lacks the shipping-condition wording: session-metrics.py --since … --entry"
  echo "  X413 the shipped deliver node parses ($n labels) and names the run — OK"
}

# X414
case_deliver_node_unparseable() {
  CASE=METRICS_DELIVER_NODE_UNPARSEABLE_FAILS_LOUD
  local r; r="$(groot nofence)"
  grep -vE '^ {0,3}(```|~~~)' "$NODE" >"$TMP/deliver-nofence.md"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$r/changelog.md"
  run 2 --root "$r" --deliver "$TMP/deliver-nofence.md" --since "$SINCE"
  grep -qF "deliver-nofence.md" "$TMP/out" || fail "the message does not name the deliver node's path"
  grep -qi "no session metrics template" "$TMP/out" || fail "the message does not say no Session metrics template was found"
  no_headline
  echo "  X414 a deliver node with no fenced template exits 2, named — OK"
}

# X416
case_all_json() {
  CASE=METRICS_ALL_REPORTS_EVERY_ENTRY
  local r; r="$(groot all)"
  { printf '## Delivery — one — 2026-10-05\n\n### Session metrics\n'; metrics "Tier=  T3 (reclassified: none)   "
    printf '\n## Delivery — two — 2026-10-03\n\n### Files changed\n- b.py:b\n\n## Delivery (compact) — three — 2026-10-02\n\n## Some heading — a grow report — 2026-10-01\n\n### Session metrics\n'
    metrics; } >"$r/changelog.md"
  run 0 --root "$r" --all --json
  python3 - "$TMP/out" <<'PY' || fail "the --all --json records are not the four expected (see the line above)"
import json, sys
recs = json.load(open(sys.argv[1], encoding="utf-8"))
got = [(r["status"], r["marker"]) for r in recs]
want = [("filled", "delivery"), ("incomplete", "delivery"), ("exempt", "compact"), ("filled", "unmarked")]
if got != want: sys.exit(f"(status, marker) per record {got}, want {want}")
if [r["line"] for r in recs] != sorted(r["line"] for r in recs): sys.exit("records are not in file order")
if recs[0]["lines"].get("Tier") != "T3 (reclassified: none)": sys.exit(f"Tier not trimmed: {recs[0]['lines'].get('Tier')!r}")
if recs[1]["lines"] != {}: sys.exit(f"the entry with no block must carry lines {{}}, got {recs[1]['lines']!r}")
PY
  echo "  X416 --all --json reports every entry in file order with raw values — OK"
}

# X417 (and failures SAME_DAY_EARLIER_ENTRY, ENTRY_LINE_NOT_A_DELIVERY_HEADING, HEADING_NOT_RECOGNIZED; AC-9)
case_other_entry_is_a_note() {
  CASE="METRICS_OTHER_ENTRY_DEFECT_IS_A_NOTE METRICS_FILLED_ENTRY_PASSES METRICS_LEADING_BOM_IGNORED"
  local r f e m; r="$(groot other)"; f="$r/changelog.md"
  # (a) the session's own filled entry below another session's blockless one.
  { printf '# Delivery — earlier — 2026-10-05\n\n- a.py:another session\n\n# Delivery — mine — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$f"
  e="$(lineof "$f" '# Delivery — earlier — 2026-10-05')"; m="$(lineof "$f" '# Delivery — mine — 2026-10-05')"
  run 0 --root "$r" --since "$SINCE" --entry "$m"
  pass_counts "1 filled"
  grep -E '^  note:' "$TMP/out" | grep -F "changelog.md:$e:" | grep -qF METRICS_BLOCK_MISSING \
    || fail "(a) no '  note:' line names line $e and METRICS_BLOCK_MISSING"
  ! grep -q '^  - ' "$TMP/out" || fail "(a) another entry's defect was reported as a finding"
  # (d) newest first, and the file starts with a byte-order mark: own entry on line 1.
  { printf '\xef\xbb\xbf# Delivery — mine — 2026-10-05\n\n## Session metrics\n'; metrics
    printf '\n# Delivery — earlier — 2026-10-05\n\n- a.py:another session\n'; } >"$f"
  e="$(grep -n 'Delivery — earlier' "$f" | cut -d: -f1)"
  run 0 --root "$r" --since "$SINCE" --entry 1
  pass_counts "1 filled"
  grep -E '^  note:' "$TMP/out" | grep -F "changelog.md:$e:" | grep -qF METRICS_BLOCK_MISSING \
    || fail "(d) no '  note:' line names line $e and METRICS_BLOCK_MISSING"
  ! grep -q '^  - ' "$TMP/out" || fail "(d) another entry's defect was reported as a finding"
  # (c) --entry on a heading in a form the reader does not accept.
  CASE=HEADING_NOT_RECOGNIZED
  { printf '# mine — canonize close-out — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$f"
  run 2 --root "$r" --since "$SINCE" --entry 1
  grep -F 'ENTRY_LINE_NOT_A_DELIVERY_HEADING' "$TMP/out" | grep -qF ':1:' || fail "(c) no ENTRY_LINE_NOT_A_DELIVERY_HEADING naming :1:"
  grep -qF 'Delivery — <title> — YYYY-MM-DD' "$TMP/out" || fail "(c) the template heading form is not named"
  grep -qF 'T<n> delivery — <title> — YYYY-MM-DD' "$TMP/out" || fail "(c) the tier heading form is not named"
  no_headline
  echo "  X417 --entry passes on the session's own entry in either order; another entry's defect is a note — OK"
}

# X423
case_lines_as_grep() {
  CASE=METRICS_LINES_COUNTED_AS_GREP_DOES
  local r f n; r="$(groot asgrep)"; f="$r/changelog.md"
  # Lines 3-7 hold U+2028, a form feed, NEL, \x1c and a lone CR: each is one line to grep -n.
  { printf '# Changelog\n\na\xe2\x80\xa8b\n\x0c\nc\xc2\x85d\ne\x1cf\ng\rh\n\n# Delivery — x — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$f"
  n="$(grep -n 'Delivery — x' "$f" | cut -d: -f1)"
  [ "$n" = 9 ] || fail "harness: grep -n puts the heading on line '$n', not 9"
  run 0 --root "$r" --since "$SINCE" --entry "$n"
  pass_counts "1 filled"
  head -1 "$TMP/out" | grep -qF "(line $n)" || fail "the PASS line does not name (line $n)"
  echo "  X423 lines are counted as grep -n counts them — OK"
}

# X484
case_all_zero_entries_named() {
  CASE=METRICS_ZERO_ENTRIES_ARE_NAMED
  local r; r="$(groot zero)"
  printf '# Changelog\n\n## 2026-10-05 — moved the client\n\n- a.py\n\n## Grow report (2026-10-04)\n\n## 2026-10-03 hotfix\n' >"$r/changelog.md"
  python3 "$SM" --root "$r" --all --json >"$TMP/out" 2>"$TMP/err" || fail "the query role exited non-zero on content"
  [ "$(tr -d ' \n' <"$TMP/out")" = "[]" ] || fail "stdout is not the empty JSON array"
  grep -q "0 entries" "$TMP/err" && grep -q "3 dated heading" "$TMP/err" \
    || fail "stderr does not say 0 entries were read from 3 dated headings: $(cat "$TMP/err")"
  grep -qF 'Delivery — <title> — YYYY-MM-DD' "$TMP/err" || fail "stderr does not name the forms the query reads"
  printf '# Changelog\n\nnothing dated yet\n' >"$r/changelog.md"
  python3 "$SM" --root "$r" --all --json >"$TMP/out" 2>"$TMP/err" || fail "the query role exited non-zero on an empty changelog"
  [ ! -s "$TMP/err" ] || fail "a changelog with no dated heading printed a hint: $(cat "$TMP/err")"
  echo "  X484 --all over dated headings in no recognized form names the count and the forms — OK"
}

# X504
case_tokens_line() {
  CASE="METRICS_OPTIONAL_LINE_MAY_BE_ABSENT METRICS_TOKENS_LINE_READ"
  local r f; r="$(groot tokens)"; f="$r/changelog.md"
  labels
  grep -qx 'Tokens' "$TMP/labels.out" || fail "--labels does not print Tokens"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics
    echo '- Tokens: input 1200, cache write 300 (5m 300, 1h 0), cache read 9000, output 400 — 3 of 4 spawns recorded'; } >"$f"
  run 0 --root "$r" --since "$SINCE"
  python3 "$SM" --root "$r" --all --json >"$TMP/out" 2>&1 || fail "--all exited non-zero"
  grep -qF '"Tokens": "input 1200, cache write 300 (5m 300, 1h 0), cache read 9000, output 400 — 3 of 4 spawns recorded"' "$TMP/out" \
    || fail "--all --json does not report the Tokens line verbatim"
  local split
  for split in '5m 250, 1h 100' '5m not recorded, 1h 301'; do
    sed "s/5m 300, 1h 0/$split/" "$f" >"$TMP/split.md"
    run 1 --root "$r" --since "$SINCE" --changelog "$TMP/split.md"
    grep -q 'METRICS_TOKENS_UNREADABLE' "$TMP/out" || fail "accepted impossible cache writes"
  done
  sed 's/5m 300, 1h 0/5m 150, 1h not recorded/' "$f" >"$TMP/split.md"
  run 0 --root "$r" --since "$SINCE" --changelog "$TMP/split.md"
  sed 's/3 of 4 spawns/5 of 2 spawns/' "$f" >"$TMP/bad-coverage"
  cp "$TMP/bad-coverage" "$f"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$(lineof "$f" "$(tail -1 "$f")")" METRICS_TOKENS_UNREADABLE Tokens
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; echo '- Tokens: not recorded: the host reported no usage'; } >"$f"
  run 0 --root "$r" --since "$SINCE"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; echo '- Tokens: about 10k'; } >"$f"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$(lineof "$f" '- Tokens: about 10k')" METRICS_TOKENS_UNREADABLE Tokens
  [ "$(findings 'METRICS_[A-Z_]+')" -eq 1 ] || fail "expected exactly one finding (the unreadable Tokens line)"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; echo '- Tokens:'; } >"$f"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$(lineof "$f" '- Tokens:')" METRICS_LINE_EMPTY Tokens
  echo "  X504 the optional Tokens line, present, is read and its shape held; empty, it fails (absent: X620) — OK"
}

# X620
case_test_counts() {
  CASE="METRICS_TEST_COUNTS_MAY_BE_ABSENT METRICS_TEST_COUNTS_READ METRICS_OPTIONAL_LINE_MAY_BE_ABSENT"
  local r f l; r="$(groot counts)"; f="$r/changelog.md"
  labels
  for l in "Tests written" "Dropped at RED" "Refused by worth check" "Tests removed"; do
    grep -qxF "$l" "$TMP/labels.out" || fail "--labels does not print '$l'"
  done
  # the older form: a delivery written before the counts existed passes unchanged.
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$f"
  run 0 --root "$r" --since "$SINCE"
  pass_counts "1 filled"
  python3 "$SM" --root "$r" --all --json >"$TMP/out" 2>&1 || fail "--all exited non-zero"
  python3 - "$TMP/out" <<'PY' || fail "an absent count does not read 'not recorded' in --all --json"
import json, sys
lines = json.load(open(sys.argv[1], encoding="utf-8"))[0]["lines"]
for l in ("Tests written", "Dropped at RED", "Refused by worth check", "Tests removed"):
    if lines.get(l) != "not recorded": sys.exit(f"{l}: {lines.get(l)!r}")
if "Tokens" in lines: sys.exit("the absent Tokens line was filled in")
PY
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics
    echo '- Tests written: design 4, bug 1, security control 0'
    echo '- Dropped at RED: 2'
    echo '- Refused by worth check: not recorded: the worth check did not run'
    echo '- Tests removed: 1'; } >"$f"
  run 0 --root "$r" --since "$SINCE"
  python3 "$SM" --root "$r" --all --json >"$TMP/out" 2>&1 || fail "--all exited non-zero"
  grep -qF '"Tests written": "design 4, bug 1, security control 0"' "$TMP/out" \
    || fail "--all --json does not report the Tests written line verbatim"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; echo '- Dropped at RED: a few'; } >"$f"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$(lineof "$f" '- Dropped at RED: a few')" METRICS_COUNT_UNREADABLE "Dropped at RED"
  [ "$(findings 'METRICS_[A-Z_]+')" -eq 1 ] || fail "expected exactly one finding (the unreadable count)"
  echo "  X620 the four test counts may be absent (read as not recorded); present, each holds whole numbers — OK"
}

# X721
case_not_checked_count() {
  CASE="METRICS_NOT_CHECKED_COUNT_READ"
  local r f; r="$(groot notchecked)"; f="$r/changelog.md"
  labels
  grep -qxF "Not checked by worth check" "$TMP/labels.out" || fail "--labels does not print 'Not checked by worth check'"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; } >"$f"
  python3 "$SM" --root "$r" --all --json >"$TMP/out" 2>&1 || fail "--all exited non-zero"
  grep -qF '"Not checked by worth check": "not recorded"' "$TMP/out" \
    || fail "an absent Not checked line does not read 'not recorded'"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; echo '- Not checked by worth check: 3'; } >"$f"
  run 0 --root "$r" --since "$SINCE"
  { printf '# Delivery — t — 2026-10-05\n\n## Session metrics\n'; metrics; echo '- Not checked by worth check: some'; } >"$f"
  run 1 --root "$r" --since "$SINCE"
  has_finding "$(lineof "$f" '- Not checked by worth check: some')" METRICS_COUNT_UNREADABLE "Not checked by worth check"
  [ "$(findings 'METRICS_[A-Z_]+')" -eq 1 ] || fail "expected exactly one finding (the unreadable count)"
  echo "  X721 the Not checked by worth check count may be absent (not recorded); present, it holds a whole number — OK"
}

ALL="case_entry_span case_block_defects case_exemptions case_before_since_not_judged
case_no_entry_since case_missing_changelog case_since_required case_entry_headings
case_labels_from_node case_shipped_deliver_node case_deliver_node_unparseable
case_all_json case_other_entry_is_a_note case_lines_as_grep case_all_zero_entries_named case_tokens_line case_test_counts case_not_checked_count"

if [ "$#" -gt 0 ]; then
  for c in "$@"; do "$c"; done
else
  for c in $ALL; do "$c"; done
  echo "session-metrics: PASS ($(wc -w <<<"$ALL" | tr -d ' ') cases)"
fi
