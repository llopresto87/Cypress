#!/usr/bin/env bash
# test-prose-lint.sh — the mechanical floor under the humanizer skill does what
# a reviewer relies on it for:
#   plain technical prose PASSES, and the dashes, the "delve"/"not X but Y" and
#     the tells sitting inside a code fence, a table row or the frontmatter are
#     never reported (the tool lints PROSE, so masking is the whole contract);
#   a planted tell FAILS with file:line and the name of the pattern: the § of
#     the humanizer patterns, the letter of the human-prose diagnostics;
#   one weak tell alone passes, three weak tells in one paragraph fail as a
#     "weak cluster", and --strict fails on a single dash;
#   the dash allowance is a rate: 3/1000 by default, the sample's own rate with
#     --sample, zero under --strict; a labelled range (T0–T3, §1–§12) is not
#     a connector dash, a word-led en dash is;
#   --against REV proves the rewrite kept its facts — a dropped number, a
#     reworded heading or a downgraded requirement level FAILS, a pure reword
#     PASSES;
#   a scan that matched nothing REFUSES to print a pass (a lint over an empty
#     set is a green lie), and scan() is importable.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LINT="$ROOT/tools/prose-lint.py"
FIX="$ROOT/tests/fixtures/prose"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fail() { echo "FAIL: $*" >&2; [ -f "$TMP/out" ] && cat "$TMP/out" >&2; exit 1; }

# run <expected-rc> <args...> -> output in $TMP/out
run() {
  local want="$1"; shift
  local rc=0
  python3 "$LINT" "$@" >"$TMP/out" 2>&1 || rc=$?
  [ "$rc" -eq "$want" ] || fail "expected exit $want, got $rc (args: $*)"
}

# 1. Plain technical prose passes, and the summary carries the word count the
#    dash rate is measured against.
run 0 --file "$FIX/clean.md"
grep -q "prose lint: PASS" "$TMP/out" || fail "clean prose did not report PASS"
grep -qE "[0-9]+ words" "$TMP/out" || fail "summary carries no word count"
grep -qE "dashes [0-9.]+/1000" "$TMP/out" || fail "summary carries no dash rate"
grep -q "§" "$TMP/out" && fail "clean prose produced a finding"
echo "  clean prose passes, summary names word count + dash rate — OK"

# 2. Masking is the contract: a code fence, a table row and the frontmatter all
#    hold the exact strings the detectors hunt for (delve, not X but Y, em
#    dashes) and NONE of them may be reported. --strict drops the dash
#    allowance to zero, so a masked dash that leaked would surface here.
run 0 --strict --file "$FIX/clean.md"
grep -q "delve" "$TMP/out" && fail "a word inside a code fence was reported"
grep -q "§8" "$TMP/out" && fail "a dash in a fence/table/frontmatter was counted"
grep -q "§1 " "$TMP/out" && fail "not-X-but-Y inside a code fence was reported"
echo "  fence + table + frontmatter content never reported, even --strict — OK"

# 3. Every planted tell is named with its file, its line and its § number.
run 1 --file "$FIX/telly.md"
grep -q "telly.md:3: §1 strong" "$TMP/out" || fail "§1 not-X-but-Y missed"
grep -q "telly.md:3: §4 strong" "$TMP/out" || fail "§4 staged opener missed"
grep -q "telly.md:5: §12 weak" "$TMP/out" || fail "§12 overused word missed"
[ "$(grep -c "telly.md:5: §12 weak" "$TMP/out")" -ge 2 ] \
  || fail "only one of the two §12 words on line 5 reported"
grep -q "telly.md:9: §19 strong" "$TMP/out" || fail "§19 bold-label run missed"
grep -q "telly.md:13: §22 strong" "$TMP/out" || fail "§22 chatbot residue missed"
grep -q "telly.md:15: W strong" "$TMP/out" || fail "W synthetic friendliness missed"
grep -q "telly.md:17: X strong" "$TMP/out" || fail "X meta-writing residue missed"
grep -q "telly.md:5: §8 strong" "$TMP/out" || fail "§8 dash over the allowance missed"
grep -q "prose lint: FAIL" "$TMP/out" || fail "planted tells did not FAIL"
echo "  planted §1/§4/§8/§12/§19/§22 + W/X each named with file:line — OK"

# 3b. §19 is a prose tell, not a record one. The seed's own spec template carries
#     a mandated metadata block and mandated Given/When/Then contracts in exactly
#     the bullet shape §19 watches for; reporting those would set this linter
#     against spec-lint over the same bytes, while step 3 above proves the tell
#     still fires on a bold-label run written as sentences. It cannot use `run`:
#     that file exits 1 on unrelated §8/§20 findings.
python3 "$LINT" --file "$ROOT/templates/spec.template.md" >"$TMP/out" 2>&1 || true
grep -q "§19" "$TMP/out" && fail "a mandated metadata/contract block reported as a §19 run"
echo "  a record's fields are not a bold-label run; prose still is — OK"

# 4. A weak tell alone is printed and forgiven; three in one paragraph are a
#    cluster and fail. This is the skill's own "weak alone needs company" rule.
run 0 --file "$FIX/weak-alone.md"
grep -q "§18 weak" "$TMP/out" || fail "the lone weak tell was not printed"
grep -q "prose lint: PASS" "$TMP/out" || fail "a lone weak tell must not fail"
run 1 --file "$FIX/weak-cluster.md"
grep -q "weak cluster" "$TMP/out" || fail "three weak tells in a paragraph not clustered"
grep -q "1 weak cluster(s)" "$TMP/out" || fail "summary did not count the cluster"
echo "  weak alone passes, three in one paragraph fail as a cluster — OK"

# 5. The human-prose diagnostics that count per paragraph rather than per
#    phrase: corporate glaze (E), over-transitioning (K), premature conclusion
#    language (V) and empty intensifiers (S). All four are weak, so they are
#    printed and forgiven alone, fail under --strict, and fail unforgiven once
#    three of them share a paragraph.
run 0 --file "$FIX/glaze.md"
grep -q "glaze.md:3: E weak" "$TMP/out" || fail "E corporate glaze missed"
grep -q "glaze.md:7: K weak" "$TMP/out" || fail "K over-transitioning missed"
grep -q "glaze.md:10: V weak" "$TMP/out" || fail "V premature conclusion missed"
grep -q "prose lint: PASS" "$TMP/out" || fail "weak-only diagnostics must not fail alone"
run 1 --strict --file "$FIX/glaze.md"
run 1 --file "$FIX/intensifiers.md"
grep -q "S weak" "$TMP/out" || fail "S empty intensifiers missed"
grep -q "weak cluster" "$TMP/out" || fail "three intensifiers in a paragraph not clustered"
echo "  E/K/V weak alone, three S intensifiers cluster and fail — OK"

# 6. The dash allowance is a rate, and --strict sets it to zero.
printf '# Note\n\nThe cache keeps the last value — the next read returns it.\n' \
  >"$TMP/one-dash.md"
run 1 --strict --file "$TMP/one-dash.md"
grep -q "§8 strong" "$TMP/out" || fail "--strict did not fail on a single dash"
run 1 --file "$FIX/dashy.md"
grep -q "§8 strong" "$TMP/out" || fail "a dash-heavy file passed the 3/1000 allowance"
run 0 --file "$FIX/dashy.md" --sample "$FIX/sample.md"
grep -q "prose lint: PASS" "$TMP/out" \
  || fail "--sample did not raise the allowance to the sample's own rate"
run 1 --strict --file "$FIX/dashy.md" --sample "$FIX/sample.md"
grep -q "§8 strong" "$TMP/out" || fail "--strict did not override --sample"
echo "  dash rate: 3/1000 default, sample's rate with --sample, 0 --strict — OK"

# prepare-release.py requires this separator. A second dash in the
# same heading still belongs to the author, as does one in ordinary text.
printf '## 1.2.3 — read local plans\n' > "$TMP/CHANGELOG.md"
run 0 --strict --file "$TMP/CHANGELOG.md"
cp "$TMP/CHANGELOG.md" "$TMP/guide.md"
run 1 --strict --file "$TMP/guide.md"
printf '## 1.2.3 — read local plans — keep their ids\n' > "$TMP/CHANGELOG.md"
run 1 --strict --file "$TMP/CHANGELOG.md"
[ "$(grep -c '§8 strong' "$TMP/out")" = 1 ] || fail "only the release delimiter is syntax"

# 7. --against REV: the humanizer's "check the draft" step, made mechanical. A
#    rewrite may change every sentence; it may not change the facts.
GR="$TMP/repo"
mkdir -p "$GR"
cat >"$GR/doc.md" <<'MD'
# Cache notes

The cache holds 5000 entries and expires each one after 600 seconds.
A miss goes to the renderer, which writes the result back into the store.
A client must send an ETag header on every conditional request.
MD
git -C "$GR" init -q
git -C "$GR" add doc.md
git -C "$GR" -c user.email=t@example.invalid -c user.name=t \
  -c commit.gpgsign=false commit -q -m base

cat >"$GR/doc.md" <<'MD'
# Cache notes

The cache holds 5000 entries, and each one expires after 600 seconds.
On a miss the renderer builds the page, and the result goes back into the store.
A client must send an ETag header on every conditional request.
MD
run 0 --file "$GR/doc.md" --against HEAD
grep -q "prose lint: PASS" "$TMP/out" || fail "a pure reword was reported as fact drift"

cat >"$GR/doc.md" <<'MD'
# Cache notes

The cache holds 5000 entries and expires each one after ten minutes.
A miss goes to the renderer, which writes the result back into the store.
A client must send an ETag header on every conditional request.
MD
run 1 --file "$GR/doc.md" --against HEAD
grep -q "fact drift" "$TMP/out" || fail "a dropped number was not reported as drift"
grep -q "600" "$TMP/out" || fail "the drift report does not name the dropped number"

cat >"$GR/doc.md" <<'MD'
# Cache behaviour

The cache holds 5000 entries and expires each one after 600 seconds.
A miss goes to the renderer, which writes the result back into the store.
A client must send an ETag header on every conditional request.
MD
run 1 --file "$GR/doc.md" --against HEAD
grep -q "fact drift" "$TMP/out" || fail "a reworded heading was not reported as drift"
grep -q "Cache notes" "$TMP/out" || fail "the drift report does not name the heading"

cat >"$GR/doc.md" <<'MD'
# Cache notes

The cache holds 5000 entries and expires each one after 600 seconds.
A miss goes to the renderer, which writes the result back into the store.
A client should send an ETag header on every conditional request.
MD
run 1 --file "$GR/doc.md" --against HEAD
grep -q "requirement level" "$TMP/out" \
  || fail "must -> should was not reported as a requirement-level change"
grep -qE "requirement level.*dropped.*must" "$TMP/out" \
  || fail "the drift report does not name the dropped requirement level"

printf '# Extra\n\nA short paragraph about the store and the keys it holds.\n' \
  >"$GR/new.md"
run 0 --file "$GR/new.md" --against HEAD
grep -q "new in working copy" "$TMP/out" || fail "a file absent from REV was not reported as new"
# a REV git cannot resolve is a usage error, never a skipped fact check
run 2 --file "$GR/doc.md" --against no-such-rev
grep -q "no-such-rev" "$TMP/out" || fail "an unresolvable REV was not named"
grep -q "prose lint: PASS" "$TMP/out" && fail "an unresolvable REV printed a pass line"
echo "  --against: reword passes; number, heading, must -> should fail — OK"

# 8. A scan that matched no file must not read as a clean one (exit 2, not 0).
run 2 --root "$FIX" --glob '*.rst'
grep -q "refusing a vacuous pass" "$TMP/out" || fail "empty scan not refused"
grep -q "prose lint: PASS" "$TMP/out" && fail "an empty scan printed a pass line"
run 2 --root "$FIX/does-not-exist"
grep -q "no such path" "$TMP/out" || fail "missing root not refused"
run 2 --file "$FIX/clean.md" --sample "$FIX/does-not-exist.md"
echo "  refuses a vacuous scan, a missing path and a missing sample — OK"

# 9. The reuse contract: scan() is importable, so a host linter renders these
#    findings in its own voice instead of parsing this CLI's output.
python3 - "$LINT" "$FIX" <<'PY' >"$TMP/out" 2>&1 || fail "import contract broken"
import importlib.util, sys
from pathlib import Path
spec = importlib.util.spec_from_file_location("prose_lint", sys.argv[1])
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
fix = Path(sys.argv[2])
rep = mod.scan([fix / "telly.md"], relative_to=fix)
seen = {(f.path, f.line, f.rule, f.severity) for f in rep.findings}
assert ("telly.md", 3, "§1", "strong") in seen, sorted(seen)
assert ("telly.md", 13, "§22", "strong") in seen, sorted(seen)
assert ("telly.md", 5, "§12", "weak") in seen, sorted(seen)
assert rep.words > 0 and rep.dashes >= 4, (rep.words, rep.dashes)
clean = mod.scan([fix / "clean.md"], relative_to=fix)
assert clean.findings == [], clean.findings
print("import contract: OK")
PY
grep -q "import contract: OK" "$TMP/out" || fail "import contract assertions did not run"
echo "  scan() importable, returning structured findings — OK"

# 10. A labelled range is not a connector dash. The en dash in `T0–T3` or
#     `§1–§12` spans a range, exactly as `2–3` does; only the bare-digit form was
#     exempt, so the seed's own canonical notation for its tiers and section
#     spans was charged against the §8 rate. That pushes an author toward
#     rewriting correct prose to satisfy the meter, which is the one thing a
#     prose gate must never reward. A real en-dash connector still counts: its
#     left side is a word, not an endpoint.
cat > "$TMP/ranges.md" <<'MD'
# Ranges

Every task is classified T0–T3 before acting, and a spec uses the stable
section numbers §1–§12 so tooling can index into it. The plan keeps §0–§15,
and the kernel anchors run §3.1–§3.8. A scout reads 2–3 nodes, no more.
MD
run 0 --file "$TMP/ranges.md"
grep -q "dashes 0.0/1000" "$TMP/out" || fail "a labelled range still charged the dash rate"

cat > "$TMP/connector.md" <<'MD'
# Connector

The gate depth follows blast radius – and asserts something – before done.
The router resolves nodes – the few a task needs – then declares the skips.
A worker returns evidence – always – and the session records it in the plan.
MD
run 1 --file "$TMP/connector.md"
grep -q "dash as connector" "$TMP/out" || fail "the en-dash connector was not named"
echo "  labelled ranges exempt, en-dash connectors still caught — OK"

echo "test-prose-lint: labelled ranges exempt, connectors still caught — OK"

# --- an inline stylesheet or script is not prose ---------------------------
# An HTML edition carries its stylesheet inline, and a stylesheet's section
# comments are full of dashes and headings that are not sentences. Charging
# them as tells made one edition read as dozens of findings with its prose
# clean. The bodies of <style> and <script> are blanked like an HTML comment,
# newlines kept so a finding after them still names its real line.
HTMP="$(mktemp -d)"; trap 'rm -rf "$TMP" "$HTMP"' EXIT
cat > "$HTMP/edition.html" <<'HTML'
<html><head>
<style>
/* ---- Header — let's dive in — the masthead ---- */
.masthead { color: black; }
/* ---- Body — additionally, delve — the columns ---- */
</style>
<script>
// Let's dive in — the loader — additionally, delve
var x = 1;
</script>
</head><body>
<p>The cache keeps the last value for the next read.</p>
</body></html>
HTML
python3 "$LINT" --file "$HTMP/edition.html" >"$HTMP/out" 2>&1 \
    || { cat "$HTMP/out" >&2; echo "test-prose-lint: FAIL — a <style>/<script> body was scored as prose" >&2; exit 1; }
grep -q "dashes 0.0/1000" "$HTMP/out" \
    || { cat "$HTMP/out" >&2; echo "test-prose-lint: FAIL — a stylesheet dash charged the dash rate" >&2; exit 1; }
# The same tell outside the element is still a tell, on its own line.
cat > "$HTMP/edition-prose.html" <<'HTML'
<html><head>
<style>
.masthead { color: black; }
</style>
</head><body>
<p>Let's dive in. The cache is not just a store, but a contract.</p>
</body></html>
HTML
python3 "$LINT" --file "$HTMP/edition-prose.html" >"$HTMP/out2" 2>&1 \
    && { cat "$HTMP/out2" >&2; echo "test-prose-lint: FAIL — prose after a <style> element stopped being scored" >&2; exit 1; }
grep -q "edition-prose.html:6: §1 strong" "$HTMP/out2" \
    || { cat "$HTMP/out2" >&2; echo "test-prose-lint: FAIL — the tell after <style> lost its line number" >&2; exit 1; }
echo "test-prose-lint: <style>/<script> bodies blanked, prose around them scored — OK"

# --- a verbatim capture under sources/raw/ is not the author's prose -------
# A raw snapshot keeps the source's own wording and punctuation, so a walk
# over a collection does not score it; the same text anywhere else is scored.
cp "$FIX/clean.md" "$HTMP/clean.md"
mkdir -p "$HTMP/walk/sources/raw" "$HTMP/walk/sources/normalized"
cp "$FIX/clean.md" "$HTMP/walk/clean.md"
cp "$FIX/telly.md" "$HTMP/walk/sources/raw/upstream-page.md"
python3 "$LINT" --root "$HTMP/walk" >"$HTMP/out3" 2>&1 \
    || { cat "$HTMP/out3" >&2; echo "test-prose-lint: FAIL — a file under sources/raw/ was scored" >&2; exit 1; }
grep -q "1 file(s)" "$HTMP/out3" \
    || { cat "$HTMP/out3" >&2; echo "test-prose-lint: FAIL — the raw capture was counted as a scanned file" >&2; exit 1; }
cp "$FIX/telly.md" "$HTMP/walk/sources/normalized/upstream-page.md"
python3 "$LINT" --root "$HTMP/walk" >"$HTMP/out4" 2>&1 \
    && { cat "$HTMP/out4" >&2; echo "test-prose-lint: FAIL — the same text outside sources/raw/ was not scored" >&2; exit 1; }
grep -q "normalized/upstream-page.md:3: §1 strong" "$HTMP/out4" \
    || { cat "$HTMP/out4" >&2; echo "test-prose-lint: FAIL — the tell outside sources/raw/ was not named" >&2; exit 1; }
echo "test-prose-lint: sources/raw/ skipped on a walk, the same text elsewhere scored — OK"
echo "test-prose-lint: PASS"
