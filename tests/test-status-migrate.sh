#!/usr/bin/env bash
# test-status-migrate.sh — the one-time body-prose → frontmatter migration is
# exact, idempotent, and never invents a fact:
#   a dry run lists work and exits 1; --write applies and a second run finds nothing;
#   "superseded by ADR-NNNN" becomes superseded + superseded_by; deprecated becomes
#   superseded with a `not recorded` successor (named, not invented); the body
#   status line becomes the pointer; an already-migrated file is untouched;
#   and either written form of a status is read — a `## Status` section or a
#   `- **Status:**` metadata bullet — whichever kind the artifact is.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOOL="$ROOT/tools/status-migrate.py"
SRC="$ROOT/tests/fixtures/status-migrate/docs/graph"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
cp -R "$SRC" "$TMP/graph"
fail() { echo "FAIL: $*" >&2; [ -f "$TMP/out" ] && cat "$TMP/out" >&2; exit 1; }
run() { local want="$1"; shift; set +e; python3 "$TOOL" "$@" >"$TMP/out" 2>&1; local rc=$?; set -e; [ "$rc" = "$want" ] || fail "expected exit $want, got $rc (args: $*)"; }

# 1. dry run lists the work, exits 1, writes nothing
run 1 --root "$TMP/graph"
grep -q "6 to migrate, 1 already in frontmatter, 1 need a decision" "$TMP/out" || fail "dry-run count"
grep -q '^status:' "$TMP/graph/decisions/adr-0001-old.md" && fail "dry run must not write"
echo "  dry run lists work, exits 1, writes nothing — OK"

# 2. write, then verify each mapping
run 0 --root "$TMP/graph" --write
a1="$TMP/graph/decisions/adr-0001-old.md"
grep -q '^status: superseded$' "$a1" || fail "adr-0001 status"
grep -q '^superseded_by: ADR-0002$' "$a1" || fail "adr-0001 superseded_by"
grep -q '^status_date: 2026-03-01$' "$a1" || fail "adr-0001 date from ## Date"
grep -q 'See frontmatter — the single home' "$a1" || fail "adr-0001 body pointer"
grep -q 'superseded by ADR-0002' "$a1" && fail "adr-0001 old body value still present"
a3="$TMP/graph/decisions/adr-0003-gone.md"
grep -q '^status: superseded$' "$a3" || fail "deprecated → superseded"
grep -q '^superseded_by: not recorded — deprecated without a named successor$' "$a3" || fail "deprecated successor must be 'not recorded', never invented"
s1="$TMP/graph/specs/SPEC-0001-old.md"
grep -q '^status: draft$' "$s1" || fail "spec draft"
grep -q '^owner: acme-architect$' "$s1" || fail "spec owner carried"
grep -q '^status_date: 2026-02-02$' "$s1" || fail "spec date from bullet"
grep -q 'Status:\*\* see frontmatter' "$s1" || fail "spec body pointer"
s3="$TMP/graph/specs/SPEC-0003-annotated.md"
grep -q '^status: active$' "$s3" || fail "annotated status must map on its leading token"
grep -q '^status_note: INC-0..INC-3 implemented and verified 2026-07-11; promotes to `implemented` after staging$' "$s3" || fail "annotation must be carried as status_note, not dropped"
grep -q '^status:' "$TMP/graph/specs/SPEC-0004-wrongvocab.md" && fail "a spec using ADR vocabulary (ACCEPTED) is a real inconsistency and must stay a decision, not be migrated"
echo "  annotated status split into token + status_note; wrong-vocabulary spec left for a decision — OK"
# REGRESSION — an ADR may state its status as a metadata bullet instead of a
# `## Status` section. Deciding which form to read from the KIND skipped every
# such record with "no status line found" — the tool could not read the very
# artifacts it exists to migrate, while reading the same bullet fine for specs.
a4="$TMP/graph/decisions/adr-0004-bullets.md"
grep -q '^status: accepted$' "$a4" || fail "an ADR stating its status as a metadata bullet must migrate"
grep -q '^status_date: 2026-06-01$' "$a4" || fail "adr-0004 date from the bullet"
grep -q '^owner: acme-architect$' "$a4" || fail "adr-0004 owner from the bullet"
grep -q 'Status:\*\* see frontmatter' "$a4" || fail "the bullet an ADR was read from must become the pointer"
grep -q '^- \*\*Status:\*\* accepted$' "$a4" && fail "adr-0004 old body value still present — two homes"
grep -q '^status:' "$TMP/graph/decisions/adr-0005-silent.md" && fail "a record stating no status in either form must not be migrated"
grep -q "adr-0005-silent.md: skipped — no status line found" "$TMP/out" || fail "a record stating no status in either form must still be reported skipped"
echo "  both written forms read; a record stating neither is skipped, not invented — OK"
cmp -s "$SRC/specs/SPEC-0002-done.md" "$TMP/graph/specs/SPEC-0002-done.md" || fail "already-migrated file must be untouched"
echo "  mappings exact; not-recorded never invented; pointer written; migrated file untouched — OK"

# 3. idempotent: second run finds nothing
run 0 --root "$TMP/graph"
grep -q "0 to migrate, 7 already in frontmatter, 1 need a decision" "$TMP/out" || fail "second run must find nothing"
echo "  idempotent — OK"

# 4. the migrated tree passes the status linter, if it is present
if [ -f "$ROOT/tools/status-register.py" ]; then
  python3 "$ROOT/tools/status-register.py" --root "$TMP/graph" >"$TMP/out" 2>&1 || fail "migrated tree must lint clean"
  echo "  migrated tree passes status-register lint — OK"
fi
# 5. REGRESSION: a `## Status` paragraph wrapped over two lines lost its second
# line, which was left stranded in the body under the pointer.
mkdir -p "$TMP/g5/decisions"
cat > "$TMP/g5/decisions/adr-0007-wrapped.md" <<'MD'
# ADR-0007: Queue retries

## Status

Accepted — the retry budget holds for the ingest path only; the export path
keeps its own budget until the owner rules on it.

## Date

2026-05-04

## Context

The ingest path retried without a ceiling.
MD
run 0 --root "$TMP/g5" --write
a7="$TMP/g5/decisions/adr-0007-wrapped.md"
grep -q '^status: accepted$' "$a7" || fail "a wrapped status paragraph must still map on its token"
grep -q '^status_note: the retry budget holds for the ingest path only; the export path keeps its own budget until the owner rules on it\.$' "$a7" \
  || { cat "$a7" >&2; fail "the continuation of a wrapped status paragraph was dropped from status_note"; }
grep -q '^keeps its own budget' "$a7" && { cat "$a7" >&2; fail "the continuation line was left in the body under the pointer"; }
grep -q '^## Context$' "$a7" || fail "the section after the status paragraph was lost"
echo "  a wrapped status paragraph moves whole — OK"

# 6. REGRESSION: a status with no recorded date was stamped with today's date,
# a status date the record never held.
mkdir -p "$TMP/g6/decisions"
printf '# ADR-0008: Undated\n\n## Status\n\nAccepted\n\n## Context\n\nNo date anywhere.\n' \
  > "$TMP/g6/decisions/adr-0008-undated.md"
run 1 --root "$TMP/g6"
grep -q "adr-0008-undated.md: no status date recorded" "$TMP/out" || fail "the dry run did not name the undated record"
run 0 --root "$TMP/g6" --write
a8="$TMP/g6/decisions/adr-0008-undated.md"
grep -q '^status: accepted$' "$a8" || fail "an undated status must still migrate"
grep -q '^status_date:' "$a8" && { cat "$a8" >&2; fail "a status date was invented for a record that holds none"; }
echo "  an undated status gets no invented date — OK"
# MIGRATE_KEEPS_THREAT_MODELS_OUT_OF_ADRS
threat_is_not_adr() {
  local f="$TMP/graph/decisions/threat-model-example.md"
  printf '# Risks\n- **Status:** accepted\n- **Date:** 2026-01-02\n' > "$f"
  cp "$f" "$TMP/risk.before"
  run 0 --root "$TMP/graph" --write
  cmp "$TMP/risk.before" "$f" || fail "threat model was silently mapped as an ADR"
  grep -q 'threat-model:.*needs an owner decision' "$TMP/out" || fail "missing threat model decision"
}
threat_is_not_adr
# Partial migrations may already have the owner or date in frontmatter.
# Never append a second copy, or let a stale bullet replace a recorded fact.
partial_frontmatter() {
  local root="$TMP/partial" d name
  d="$root/specs"
  mkdir -p "$d"
  for name in match conflict done; do
    {
      echo '---'
      case "$name" in
        match) echo 'owner: acme-architect'; echo 'status:' ;;
        conflict) echo 'status_date: 2026-03-01' ;;
        done) echo 'status : implemented' ;;
      esac
      echo '---'
      cat "$SRC/specs/SPEC-0001-old.md"
    } > "$d/SPEC-0001-$name.md"
  done
  cp -R "$d" "$TMP/prior"
  run 1 --root "$root"
  grep -q '1 to migrate, 1 already in frontmatter, 1 need a decision' "$TMP/out" || fail "partial migration preview"
  grep -q 'conflict.md: .*status_date' "$TMP/out" || fail "preview must name the conflicting field"
  run 0 --root "$root" --write
  [ "$(grep -c '^owner:' "$d/SPEC-0001-match.md")" -eq 1 ] || fail "owner duplicated"
  [ "$(grep -c '^status:' "$d/SPEC-0001-match.md")" -eq 1 ] || fail "blank status duplicated"
  grep -q '^status: draft$' "$d/SPEC-0001-match.md" || fail "matching facts must allow migration"
  run 0 --root "$root" --write
  grep -q '0 to migrate, 2 already in frontmatter, 1 need a decision' "$TMP/out" || fail "partial migration retry"
  for name in conflict done; do
    cmp "$TMP/prior/SPEC-0001-$name.md" "$d/SPEC-0001-$name.md" || fail "overwrote $name"
  done
}
partial_frontmatter
echo "test-status-migrate: PASS"
