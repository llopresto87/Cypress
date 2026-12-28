#!/usr/bin/env bash
# test-graft-tools.sh — the graft support tools do what graft.md relies on:
#   graft-graph-engine.py  reconciles an engine: adopts the seed body, keeps the
#                          plant config, detects a plant superset.
#   graft-audit.py         classifies backups, gates buried customizations and
#                          knowledge overwrites, and reports unfilled scaffolds.
#   graft-ledger.py        classifies each seed-owned file and finds the base.
#   graft-run.py           drives a graft in a stage and prints the gate table.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENGINE="$ROOT/tools/graft-graph-engine.py"
AUDIT="$ROOT/tools/graft-audit.py"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

# collect_case (tests/helpers/lintcase.sh) runs each case; a case that starts
# with `set -e` (the older GT cases) ends in `return 0`, so a closing
# `grep ... && fail` that finds nothing is a pass.
. "$ROOT/tests/helpers/lintcase.sh"
# GRAFT_ONLY="RA-G1 RA-G3" runs just those labelled cases while iterating (a case
# that builds on an earlier one's files needs that one named too). Never let
# an inherited filter narrow the gate's step.
if [ -n "${GATE_PARENT:-}" ]; then unset GRAFT_ONLY; fi
group_file=
if [ "${1:-}" = __group ]; then
  group_file="$2"
  GRAFT_ONLY="$(paste -sd ' ' "$group_file")"
  [ -n "$GRAFT_ONLY" ] || fail "empty group $group_file"
fi
if [ "${1:-}" = __base ]; then
  collect_case() { :; }
elif [ -n "${GRAFT_ONLY:-}" ]; then
  eval "$(declare -f collect_case | sed '1s/collect_case/collect_case_unfiltered/')"
  collect_case() {
    case " $GRAFT_ONLY " in *" $1 "*)
      collect_case_unfiltered "$@"
      if [ -n "$group_file" ]; then echo "$1" >> "$group_file.ran"; fi
    esac
  }
else
  # Register every call in source order. The default keeps the small tests
  # and their predecessors together, including any newly added cases.
  mkdir "$TMP/groups"
  collect_case() {
    local group
    case "$1" in
      GR-i|GR-ready|GR-codex|RA-G2|RA-G3|RA-G4) group="$1" ;;
      GR-*)             group=GR ;;  # one gr_run_once
      X469|X493|X497)   group=XR ;;  # both xr_run arms
      X499|X500|RA-G1)  group=GK ;;  # one seed copy and gk_fixture
      X647|X648)        group="WB-$1" ;;
      X644|X645|X646)   group=engines ;;
      GA-*|GL-*|X390)   group=ledger ;;
      *)                group=tools ;;
    esac
    echo "$1" >> "$TMP/groups/$group"
  }
fi

# ---- graft-graph-engine.py ------------------------------------------------
# seed engine: new helper line + default KINDS + KIND_PREFIX
case_engine_merge_adopts_body_unions_kinds() {
  # GT01
  set -e
  cat > "$TMP/seed-lint.py" <<'PY'
ROOT_ID = "root"
KINDS = {"root", "subsystem", "stack"}
KIND_PREFIX = {}
def new_helper():  # engine improvement absent from the old plant
    return 1
def check():
    return new_helper()
PY
  # plant engine: OLD (no new_helper), custom KINDS (adds 'devops', LACKS the
  # seed's newer 'stack'), no KIND_PREFIX at all
  cat > "$TMP/plant-lint.py" <<'PY'
ROOT_ID = "root"
KINDS = {"root", "subsystem", "devops"}
def check():
    return 0
PY
  python3 "$ENGINE" "$TMP/plant-lint.py" "$TMP/seed-lint.py" >"$TMP/out" 2>&1 || fail "engine merge exit"
  grep -q "new_helper" "$TMP/plant-lint.py" || fail "engine body not adopted"
  # KINDS is an additive-vocabulary set: the union must keep the plant's own
  # 'devops' AND gain the seed's newer 'stack' — keeping the plant's set
  # wholesale would drop 'stack' and every node of that kind would fail lint.
  grep -q 'KINDS = {"root", "subsystem", "stack", "devops"}' "$TMP/plant-lint.py" || fail "plant KINDS not unioned with the seed's new members"
  grep -q "KIND_PREFIX = {}" "$TMP/plant-lint.py" || fail "seed-default KIND_PREFIX not adopted"
  return 0
}
collect_case GT01 case_engine_merge_adopts_body_unions_kinds "engine merge: adopted body, UNIONED KINDS (kept plant + gained seed), adopted default KIND_PREFIX"

# superset: plant already has everything seed has, plus extra -> KEEP-PLANT
case_engine_merge_superset_keep_plant() {
  # GT03
  set -e
  cat > "$TMP/super.py" <<'PY'
ROOT_ID = "root"
KINDS = {"root", "subsystem", "stack"}
KIND_PREFIX = {}
def new_helper():
    return 1
def check():
    return new_helper()
def extra_capability():
    return 2
PY
  python3 "$ENGINE" "$TMP/super.py" "$TMP/seed-lint.py" 2>&1 | grep -q "KEEP-PLANT" || fail "superset not detected"
  grep -q "extra_capability" "$TMP/super.py" || fail "superset engine mutated (must be untouched)"
  return 0
}
collect_case GT03 case_engine_merge_superset_keep_plant "superset detection (KEEP-PLANT, unchanged)"

# a preserved config value keeps the comment that explains it; the backward
# walk stops at a blank line, so an unrelated module note does not travel.
case_engine_merge_config_keeps_its_comment() {
  # GT04; its second pass holds GT02 (a current engine is a no-op)
  set -e
  cat > "$TMP/cseed.py" <<'PY'
# a module note about the engine as a whole, not about any one knob

ROOT_ID = "root"
KINDS = {"root", "subsystem", "stack"}
KIND_PREFIX = {}
def check():
    return 1
PY
  cat > "$TMP/cplant.py" <<'PY'
# a module note about the engine as a whole, not about any one knob

# the root id is the deploy name rather than the repo name: the router keys on it
ROOT_ID = "app"
# 'operator' is this project's own kind; the seed does not ship it
KINDS = {"root", "subsystem", "operator"}
KIND_PREFIX = {}
PY
  python3 "$ENGINE" "$TMP/cplant.py" "$TMP/cseed.py" >"$TMP/cout" 2>&1 || fail "commented config merge exit"
  grep -q "def check" "$TMP/cplant.py" || fail "engine body not adopted alongside commented config"
  grep -A1 "the root id is the deploy name" "$TMP/cplant.py" | grep -q '^ROOT_ID = "app"$' \
    || { cat "$TMP/cplant.py"; fail "the comment explaining a kept value did not travel with it"; }
  grep -A1 "own kind; the seed does not ship it" "$TMP/cplant.py" | grep -q '^KINDS = {"root", "subsystem", "stack", "operator"}$' \
    || { cat "$TMP/cplant.py"; fail "the comment explaining a unioned value did not travel with it"; }
  [ "$(grep -c "a module note about the engine" "$TMP/cplant.py")" -eq 1 ] \
    || { cat "$TMP/cplant.py"; fail "an unrelated module comment was swallowed by the backward walk"; }
  cp "$TMP/cplant.py" "$TMP/cplant.before"
  python3 "$ENGINE" "$TMP/cplant.py" "$TMP/cseed.py" 2>&1 | grep -q "already current" || fail "commented merge not idempotent"
  cmp -s "$TMP/cplant.py" "$TMP/cplant.before" || fail "a second pass rewrote a file it called current"
  return 0
}
collect_case GT04 case_engine_merge_config_keeps_its_comment "preserved config carries its comment; unrelated module comment untouched"

# ---- graft-audit.py -------------------------------------------------------
# 6.0.0 plant layout: machinery home is docs/graph/{protocols,skills,agents,
# method,templates}/ (seed-owned); tool dirs hold only agent/skill projections;
# everything else under docs/graph/ is plant-authored knowledge.
DATE=20260101
case_audit_classifies_and_gates_buried_customization() {
  # GT05
  set -e
  mkdir -p "$TMP/seed/agents" "$TMP/seed/skills/foo" \
           "$TMP/plant/docs/graph/agents" "$TMP/plant/docs/graph/skills" \
           "$TMP/plant/.claude/agents"
  echo "seed body line one"                      > "$TMP/seed/agents/a.md"   # -> IDENTICAL
  printf 'seed body\ngeneric seed line\n'         > "$TMP/seed/agents/b.md"   # generic seed content
  printf 'seed body v2\nmore generic seed prose\n' > "$TMP/seed/agents/c.md"
  printf 'seed skill body\n'                       > "$TMP/seed/skills/foo/SKILL.md"

  # plant live files (post-FF = seed copies) + backups (pre-FF = what was replaced)
  cp "$TMP/seed/agents/a.md" "$TMP/plant/docs/graph/agents/a.md"
  cp "$TMP/seed/agents/a.md" "$TMP/plant/docs/graph/agents/a.md.bak-$DATE-000000"  # IDENTICAL
  # b.bak = seed content PLUS a plant customization line unique to the backup
  # (token 'widgetco' + generic 'this project') -> CUSTOMIZED
  printf 'seed body\ngeneric seed line\nplant added: this project uses widgetco\n' > "$TMP/plant/docs/graph/agents/b.md.bak-$DATE-000000"
  # c.bak is just an older seed version, no plant signal -> DELTA
  printf 'seed body v1\nolder generic seed prose\n' > "$TMP/plant/docs/graph/agents/c.md.bak-$DATE-000000"
  # flattened skill (docs/graph/skills/foo.md <- seed skills/foo/SKILL.md) -> IDENTICAL
  cp "$TMP/seed/skills/foo/SKILL.md" "$TMP/plant/docs/graph/skills/foo.md.bak-$DATE-000000"
  # harness projection (.claude/agents/ <- seed agents/) -> IDENTICAL
  cp "$TMP/seed/agents/a.md" "$TMP/plant/.claude/agents/a.md.bak-$DATE-000000"

  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=$DATE --tokens=widgetco >"$TMP/aout" 2>&1
  rc=$?
  set -e
  grep -q "'CUSTOMIZED': 1" "$TMP/aout" || { cat "$TMP/aout"; fail "did not flag the one customization"; }
  grep -q "'DELTA': 1" "$TMP/aout" || { cat "$TMP/aout"; fail "did not classify the version delta"; }
  grep -q "'IDENTICAL': 3" "$TMP/aout" || { cat "$TMP/aout"; fail "did not map graph home + flattened skill + projection to their seed sources"; }
  grep -q "knowledge overwrite" "$TMP/aout" && { cat "$TMP/aout"; fail "seed-owned machinery under docs/graph/ wrongly flagged as knowledge"; }
  [ "$rc" -eq 1 ] || fail "audit must exit 1 when a customization is buried (got $rc)"
  return 0
}
collect_case GT05 case_audit_classifies_and_gates_buried_customization "audit classification + gate exit(1) on buried customization"

# clean FF (no customization): exit 0
case_audit_clean_fast_forward_exits_0() {
  # GT06
  set -e
  rm -f "$TMP/plant/docs/graph/agents/b.md.bak-$DATE-000000"
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=$DATE --tokens=widgetco >"$TMP/aout2" 2>&1
  rc2=$?
  set -e
  [ "$rc2" -eq 0 ] || { cat "$TMP/aout2"; fail "clean FF must exit 0 (got $rc2)"; }
  return 0
}
collect_case GT06 case_audit_clean_fast_forward_exits_0 "audit passes a clean fast-forward (exit 0)"

# a backup over plant-authored graph content is a knowledge overwrite, exit 1:
# a node, the plant-instantiated _schema.md, a plant skill with no seed source.
case_audit_flags_plant_graph_overwrite() {
  # GT07; GT12 is its _schema.md row, GT13 its skills/ row
  local rel rc
  for rel in nodes/api.md _schema.md skills/deploy-widgetco.md; do
    mkdir -p "$(dirname "$TMP/plant/docs/graph/$rel")"
    printf 'plant-authored content\n' > "$TMP/plant/docs/graph/$rel.bak-$DATE-000000"
    python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=$DATE --tokens=widgetco >"$TMP/aout3" 2>&1 && rc=0 || rc=$?
    rm -f "$TMP/plant/docs/graph/$rel.bak-$DATE-000000"
    grep -q "knowledge overwrite" "$TMP/aout3" && [ "$rc" -eq 1 ] \
      || { cat "$TMP/aout3"; fail "a $rel overwrite was not flagged as knowledge with exit 1 (got $rc)"; }
  done
  grep -q "UNMAPPED backup" "$TMP/aout3" || { cat "$TMP/aout3"; fail "the plant skill's unmapped backup is not listed"; }
  return 0
}
collect_case GT07 case_audit_flags_plant_graph_overwrite "audit flags node, _schema.md and plant-skill overwrites as knowledge, exit 1"

# a wrong plant root must not read as a clean audit: auditing nothing proves nothing.
case_audit_refuses_non_plant_root() {
  # GT08
  set -e
  mkdir -p "$TMP/notaplant"
  set +e
  python3 "$AUDIT" "$TMP/notaplant" "$TMP/seed" --date=$DATE >"$TMP/aout4" 2>&1
  rc4=$?
  set -e
  grep -q "not a plant root" "$TMP/aout4" || { cat "$TMP/aout4"; fail "wrong root not refused"; }
  [ "$rc4" -eq 1 ] || fail "audit must exit 1 on a non-plant root (got $rc4)"
  return 0
}
collect_case GT08 case_audit_refuses_non_plant_root "audit refuses a vacuous run against a non-plant root (exit 1)"

# zero backups for the requested date while other dates have some is a wrong --date.
case_audit_refuses_wrong_date() {
  # GT09
  set -e
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=19990101 --tokens=widgetco >"$TMP/aout5" 2>&1
  rc5=$?
  set -e
  grep -q "wrong --date" "$TMP/aout5" || { cat "$TMP/aout5"; fail "wrong --date not flagged"; }
  [ "$rc5" -eq 1 ] || fail "audit must exit 1 on a date that audited nothing while backups exist (got $rc5)"
  return 0
}
collect_case GT09 case_audit_refuses_wrong_date "audit refuses a vacuous audit under a wrong --date (exit 1)"

# --date is a prefix of the YYYYMMDD-HHMMSS stamp, so two same-day passes separate.
case_audit_date_is_stamp_prefix() {
  # GT10
  set -e
  PD=20260601
  printf 'seed body v1\nolder generic seed prose\n' > "$TMP/plant/docs/graph/agents/c.md.bak-$PD-160000"
  printf 'seed body v1\nolder generic seed prose\n' > "$TMP/plant/docs/graph/agents/c.md.bak-$PD-170000"
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=$PD --tokens=widgetco >"$TMP/dout1" 2>&1; drc1=$?
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=$PD-16 --tokens=widgetco >"$TMP/dout2" 2>&1; drc2=$?
  set -e
  grep -q "backups audited: 2" "$TMP/dout1" || { cat "$TMP/dout1"; fail "the day form must still audit the whole day"; }
  grep -q "backups audited: 1" "$TMP/dout2" || { cat "$TMP/dout2"; fail "a stamp prefix must narrow to the one pass"; }
  [ "$drc1" -eq 0 ] && [ "$drc2" -eq 0 ] || { cat "$TMP/dout2"; fail "a clean audit under either form must exit 0 ($drc1/$drc2)"; }
  rm -f "$TMP/plant/docs/graph/agents/c.md.bak-$PD-"*
  return 0
}
collect_case GT10 case_audit_date_is_stamp_prefix "audit --date accepts the stamp at the granularity the filename records"

# space-form options behave as the = form; a token-only line makes the token load-bearing.
case_audit_space_form_flags_and_stray_positional() {
  # GT11
  set -e
  printf 'seed body\ngeneric seed line\nwidgetco special retention rule\n' > "$TMP/plant/docs/graph/agents/b.md.bak-$DATE-000000"
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date "$DATE" --tokens widgetco >"$TMP/aout6" 2>&1
  rc6=$?
  set -e
  grep -q "CUSTOMIZED': 1" "$TMP/aout6" || { cat "$TMP/aout6"; fail "space-form --tokens not honored"; }
  [ "$rc6" -eq 1 ] || fail "space-form flags must classify identically (got $rc6)"
  rm -f "$TMP/plant/docs/graph/agents/b.md.bak-$DATE-000000"
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" stray-arg --date=$DATE >"$TMP/aout7" 2>&1
  rc7=$?
  set -e
  [ "$rc7" -eq 2 ] || { cat "$TMP/aout7"; fail "stray positional must exit 2 (got $rc7)"; }
  return 0
}
collect_case GT11 case_audit_space_form_flags_and_stray_positional "audit accepts --flag value form; stray positionals fail loudly"

# REGRESSION — a flag must never swallow a flag: `--tokens --engine=x` once
# consumed "--engine=x" as the token value and audited with defaults.
case_audit_rejects_flag_swallowing_flag() {
  # GT14
  set -e
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --tokens --engine=x >"$TMP/aout10" 2>&1
  rc10=$?
  set -e
  [ "$rc10" -eq 2 ] || { cat "$TMP/aout10"; fail "flag-swallowed-flag must exit 2 (got $rc10)"; }
  return 0
}
collect_case GT14 case_audit_rejects_flag_swallowing_flag "audit rejects a flag consumed as a value (exit 2)"

# ---- delivered-tool registry: status-register.py ---------------------------
# install.sh delivers tools/status-register.py as docs/graph/status-register.py;
# a fast-forward of it must map to that seed source, not read as knowledge.
case_audit_status_register_is_registered() {
  # GT15
  set -e
  mkdir -p "$TMP/seed/tools"
  printf 'seed status register body\n' > "$TMP/seed/tools/status-register.py"
  cp "$TMP/seed/tools/status-register.py" "$TMP/plant/docs/graph/status-register.py.bak-$DATE-000000"
  set +e
  python3 "$AUDIT" "$TMP/plant" "$TMP/seed" --date=$DATE --tokens=widgetco >"$TMP/aout11" 2>&1
  rc11=$?
  set -e
  grep -q "'IDENTICAL': 4" "$TMP/aout11" || { cat "$TMP/aout11"; fail "status-register.py backup not mapped to tools/status-register.py"; }
  grep -q "knowledge overwrite" "$TMP/aout11" && { cat "$TMP/aout11"; fail "status-register.py fast-forward wrongly flagged as knowledge"; }
  [ "$rc11" -eq 0 ] || { cat "$TMP/aout11"; fail "identical status-register.py backup must audit clean (got $rc11)"; }
  rm -f "$TMP/plant/docs/graph/status-register.py.bak-$DATE-000000"
  return 0
}
collect_case GT15 case_audit_status_register_is_registered "an identical status-register.py backup maps to its seed source and audits clean"

# ---- --unfilled: template scaffolds never filled (D-SCAFFOLD, 7.0.0) --------
# install.sh copies templates/docs/<rel> to docs/graph/<rel> when missing; a
# leaf still BYTE-IDENTICAL to its template at grow Phase 6 / graft Phase 7
# was never filled. Fixture: rollback.md identical (unfilled), release.md
# filled, a plant node with no counterpart, api/README.md absent in the plant.
FIX="$ROOT/tests/fixtures/graft"
unfilled_plant() { rm -rf "$TMP/uplant"; cp -R "$FIX/plant" "$TMP/uplant"; }
case_unfilled_reports_identical_scaffold() {
  # GT16
  set -e

  # report only: exactly the identical leaf, exit 1 (a gate), nothing touched
  unfilled_plant
  set +e
  python3 "$AUDIT" "$TMP/uplant" "$FIX/seed" --unfilled >"$TMP/uout1" 2>&1
  urc1=$?
  set -e
  grep -q "^  UNFILLED docs/graph/runbooks/rollback.md" "$TMP/uout1" || { cat "$TMP/uout1"; fail "identical scaffold not reported UNFILLED"; }
  [ "$(grep -c '^  UNFILLED ' "$TMP/uout1")" -eq 1 ] || { cat "$TMP/uout1"; fail "expected exactly one UNFILLED line"; }
  grep -q "unfilled scaffolds: 1 reported" "$TMP/uout1" || { cat "$TMP/uout1"; fail "summary count missing"; }
  [ "$urc1" -eq 1 ] || { cat "$TMP/uout1"; fail "--unfilled must exit 1 while unfilled scaffolds remain (got $urc1)"; }
  [ -f "$TMP/uplant/docs/graph/runbooks/rollback.md" ] || fail "report-only run must not touch the plant"
  [ ! -e "$TMP/uplant/docs/graph/runbooks/rollback.unfilled.md" ] || fail "report-only run must not rename"
  return 0
}
collect_case GT16 case_unfilled_reports_identical_scaffold "--unfilled reports exactly the byte-identical scaffold, exit 1, plant untouched"

# --rename: <name>.unfilled.md, exit 0; a second pass finds nothing
case_unfilled_rename() {
  # GT17
  set -e
  set +e
  python3 "$AUDIT" "$TMP/uplant" "$FIX/seed" --unfilled --rename >"$TMP/uout2" 2>&1
  urc2=$?
  set -e
  [ "$urc2" -eq 0 ] || { cat "$TMP/uout2"; fail "--unfilled --rename must exit 0 (got $urc2)"; }
  [ -f "$TMP/uplant/docs/graph/runbooks/rollback.unfilled.md" ] || { cat "$TMP/uout2"; fail "unfilled scaffold not renamed to rollback.unfilled.md"; }
  [ ! -e "$TMP/uplant/docs/graph/runbooks/rollback.md" ] || fail "original left behind after --rename"
  cmp -s "$TMP/uplant/docs/graph/runbooks/rollback.unfilled.md" "$FIX/seed/templates/docs/runbooks/rollback.md" || fail "rename altered the file body"
  cmp -s "$TMP/uplant/docs/graph/runbooks/release.md" "$FIX/plant/docs/graph/runbooks/release.md" || fail "filled runbook must be untouched"
  [ -f "$TMP/uplant/docs/graph/nodes/acme-api.md" ] || fail "plant node with no template counterpart must be untouched"
  grep -q "unfilled scaffolds: 1 renamed" "$TMP/uout2" || { cat "$TMP/uout2"; fail "rename summary missing"; }
  set +e
  python3 "$AUDIT" "$TMP/uplant" "$FIX/seed" --unfilled >"$TMP/uout3" 2>&1
  urc3=$?
  set -e
  [ "$urc3" -eq 0 ] || { cat "$TMP/uout3"; fail "after --rename a report-only pass must be clean (got $urc3)"; }
  grep -q "unfilled scaffolds: 0" "$TMP/uout3" || { cat "$TMP/uout3"; fail "clean pass must report a zero count"; }
  return 0
}
collect_case GT17 case_unfilled_rename "--unfilled --rename -> <name>.unfilled.md, exit 0, filled + plant files untouched"

# --prune: removed outright, exit 0
case_unfilled_prune() {
  # GT18
  set -e
  unfilled_plant
  set +e
  python3 "$AUDIT" "$TMP/uplant" "$FIX/seed" --unfilled --prune >"$TMP/uout4" 2>&1
  urc4=$?
  set -e
  [ "$urc4" -eq 0 ] || { cat "$TMP/uout4"; fail "--unfilled --prune must exit 0 (got $urc4)"; }
  [ ! -e "$TMP/uplant/docs/graph/runbooks/rollback.md" ] || fail "--prune left the unfilled scaffold"
  [ ! -e "$TMP/uplant/docs/graph/runbooks/rollback.unfilled.md" ] || fail "--prune must remove, not rename"
  [ -f "$TMP/uplant/docs/graph/runbooks/release.md" ] || fail "--prune removed a filled runbook"
  grep -q "unfilled scaffolds: 1 removed" "$TMP/uout4" || { cat "$TMP/uout4"; fail "prune summary missing"; }
  return 0
}
collect_case GT18 case_unfilled_prune "--unfilled --prune removes the scaffold, exit 0"

# ---- the model map is disclosed, not blocked on (S4, ADR-0022) ------------
# A plant whose docs/graph/models.md is still the seed's template has chosen
# "inherit the caller's model"; --unfilled names it on a DISCLOSED line and
# neither gates nor renames it. Fixture: the graft fixture plus the real map
# template; rollback.md is filled in (a), left identical in (b).
map_plant() {  # map_plant <dir> <fill rollback: yes|no>
  rm -rf "$1" "$TMP/mseed"; cp -R "$FIX/plant" "$1"; cp -R "$FIX/seed" "$TMP/mseed"
  cp "$ROOT/templates/docs/models.md" "$TMP/mseed/templates/docs/models.md"
  cp "$ROOT/templates/docs/models.md" "$1/docs/graph/models.md"
  [ "$2" = no ] || printf '\nA filled rollback step.\n' >> "$1/docs/graph/runbooks/rollback.md"
}
case_unfilled_model_map_disclosed() {
  local why=() mrc
  # (a) the map is the only template-identical leaf: exit 0, disclosed, not counted
  map_plant "$TMP/mplant" yes
  python3 "$AUDIT" "$TMP/mplant" "$TMP/mseed" --unfilled >"$TMP/mout1" 2>&1 && mrc=0 || mrc=$?
  [ "$mrc" -eq 0 ] || why+=("(a) exit $mrc, want 0")
  [ "$(grep -cE '^ *DISCLOSED .*docs/graph/models\.md' "$TMP/mout1")" -eq 1 ] || why+=("(a) no single DISCLOSED line names docs/graph/models.md")
  ! grep -qE '^ *UNFILLED .*models\.md' "$TMP/mout1" || why+=("(a) an UNFILLED line names models.md")
  grep -q "unfilled scaffolds: 0 reported" "$TMP/mout1" || why+=("(a) summary is not 'unfilled scaffolds: 0 reported'")
  # (b) guard: rollback.md unfilled too still gates, on rollback only
  map_plant "$TMP/mplant2" no
  python3 "$AUDIT" "$TMP/mplant2" "$TMP/mseed" --unfilled >"$TMP/mout2" 2>&1 && mrc=0 || mrc=$?
  [ "$mrc" -eq 1 ] || why+=("(b) exit $mrc, want 1")
  grep -qE '^ *UNFILLED .*runbooks/rollback\.md' "$TMP/mout2" || why+=("(b) no UNFILLED line names rollback.md")
  ! grep -qE '^ *UNFILLED .*models\.md' "$TMP/mout2" || why+=("(b) an UNFILLED line names models.md")
  grep -qE '^ *DISCLOSED .*docs/graph/models\.md' "$TMP/mout2" || why+=("(b) the DISCLOSED line is not printed")
  # (c) --rename leaves the disclosed map in place
  map_plant "$TMP/mplant" yes
  python3 "$AUDIT" "$TMP/mplant" "$TMP/mseed" --unfilled --rename >"$TMP/mout3" 2>&1 || true
  [ -f "$TMP/mplant/docs/graph/models.md" ] || why+=("(c) --rename moved docs/graph/models.md")
  [ ! -e "$TMP/mplant/docs/graph/models.unfilled.md" ] || why+=("(c) --rename wrote models.unfilled.md")
  [ ${#why[@]} -eq 0 ] || { cat "$TMP/mout1" "$TMP/mout2"; fail "$(printf '%s; ' "${why[@]}")"; }
}
collect_case GT-MAP case_unfilled_model_map_disclosed "an unfilled model map is DISCLOSED: exit 0, not counted, not renamed; rollback still gates"

# verification.md: byte-identical is unfilled unless it carries an executed gate row.
case_unfilled_verification_exemption() {
  # GT19
  set -e
  rm -rf "$TMP/vplant"; mkdir -p "$TMP/vplant/docs/graph/runbooks"
  cp "$FIX/seed/templates/docs/runbooks/verification.md" "$TMP/vplant/docs/graph/runbooks/verification.md"
  set +e
  python3 "$AUDIT" "$TMP/vplant" "$FIX/seed" --unfilled >"$TMP/uout5" 2>&1
  urc5=$?
  set -e
  grep -q "^  UNFILLED docs/graph/runbooks/verification.md" "$TMP/uout5" || { cat "$TMP/uout5"; fail "verification.md with no executed gate not reported"; }
  [ "$urc5" -eq 1 ] || { cat "$TMP/uout5"; fail "verification.md without an executed row must gate (got $urc5)"; }
  cp "$FIX/seed-executed/templates/docs/runbooks/verification.md" "$TMP/vplant/docs/graph/runbooks/verification.md"
  set +e
  python3 "$AUDIT" "$TMP/vplant" "$FIX/seed-executed" --unfilled >"$TMP/uout6" 2>&1
  urc6=$?
  set -e
  grep -q "UNFILLED" "$TMP/uout6" && { cat "$TMP/uout6"; fail "verification.md carrying an executed gate row must be exempt"; }
  [ "$urc6" -eq 0 ] || { cat "$TMP/uout6"; fail "exempt verification.md must not gate (got $urc6)"; }
  return 0
}
collect_case GT19 case_unfilled_verification_exemption "verification.md: unfilled without an executed gate row, exempt with one"

# the real seed layout: templates/docs/<rel> mirrors docs/graph/<rel>
case_unfilled_real_seed_layout() {
  # GT20
  set -e
  rm -rf "$TMP/rplant"; mkdir -p "$TMP/rplant/docs/graph/runbooks"
  cp "$ROOT/templates/docs/runbooks/rollback.md" "$TMP/rplant/docs/graph/runbooks/rollback.md"
  set +e
  python3 "$AUDIT" "$TMP/rplant" "$ROOT" --unfilled >"$TMP/uout7" 2>&1
  urc7=$?
  set -e
  grep -q "^  UNFILLED docs/graph/runbooks/rollback.md" "$TMP/uout7" || { cat "$TMP/uout7"; fail "real seed template not mirrored to docs/graph/"; }
  [ "$urc7" -eq 1 ] || { cat "$TMP/uout7"; fail "real-seed unfilled scaffold must gate (got $urc7)"; }
  return 0
}
collect_case GT20 case_unfilled_real_seed_layout "--unfilled mirrors the real seed's templates/docs/ onto docs/graph/"

# flag discipline: --rename/--prune act only on --unfilled findings, and never both
case_unfilled_flag_discipline() {
  # GT21
  set -e
  set +e
  python3 "$AUDIT" "$TMP/uplant" "$FIX/seed" --prune >"$TMP/uout8" 2>&1; urc8=$?
  python3 "$AUDIT" "$TMP/uplant" "$FIX/seed" --unfilled --rename --prune >"$TMP/uout9" 2>&1; urc9=$?
  python3 "$AUDIT" "$TMP/uplant" "$TMP/notaplant" --unfilled >"$TMP/uout10" 2>&1; urc10=$?
  set -e
  [ "$urc8" -eq 2 ] || { cat "$TMP/uout8"; fail "--prune without --unfilled must exit 2 (got $urc8)"; }
  [ "$urc9" -eq 2 ] || { cat "$TMP/uout9"; fail "--rename with --prune must exit 2 (got $urc9)"; }
  [ "$urc10" -eq 1 ] || { cat "$TMP/uout10"; fail "a seed root without templates/docs/ must be refused (got $urc10)"; }
  grep -q "templates/docs" "$TMP/uout10" || { cat "$TMP/uout10"; fail "seed-root refusal must name templates/docs/"; }
  return 0
}
collect_case GT21 case_unfilled_flag_discipline "--unfilled flag discipline (prune needs unfilled; rename xor prune; seed root checked)"

# ---- kernel currency: STALE vs plant-extended vs standing deviation ---------
# an old body is STALE; seed-current plus plant lines is EXTENDED unless a deviation records it.
KD="20260907"
kaudit() { set +e; python3 "$AUDIT" "$TMP/kplant" "$TMP/kseed" --date=$KD --tokens=widgetco >"$TMP/kout" 2>&1; krc=$?; set -e; }
case_audit_kernel_currency() {
  # GT22
  set -e
  rm -rf "$TMP/kseed" "$TMP/kplant"
  mkdir -p "$TMP/kseed/core" "$TMP/kseed/templates/docs" "$TMP/kplant/docs/graph/nodes"
  printf '# kernel\nline one\nline two\nline three\n' > "$TMP/kseed/core/AGENTS.md"
  # identical -> current, exit 0
  cp "$TMP/kseed/core/AGENTS.md" "$TMP/kplant/AGENTS.md"
  kaudit; [ "$krc" -eq 0 ] && grep -q "kernel: current" "$TMP/kout" || { cat "$TMP/kout"; fail "identical kernel must read current, exit 0 (got $krc)"; }
  # old body (a seed line missing) -> STALE, exit 1
  printf '# kernel\nline one\nline three\n' > "$TMP/kplant/AGENTS.md"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL STALE" "$TMP/kout" || { cat "$TMP/kout"; fail "old kernel body must be STALE and exit 1 (got $krc)"; }
  # seed body + 2 plant lines, no deviation -> EXTENDED, exit 1, never STALE
  printf '# kernel\nline one\nline two\nline three\n- plant rule a\n- plant rule b\n' > "$TMP/kplant/AGENTS.md"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL EXTENDED" "$TMP/kout" && ! grep -q "KERNEL STALE" "$TMP/kout" \
    || { cat "$TMP/kout"; fail "extended kernel without a deviation must be EXTENDED (not STALE), exit 1 (got $krc)"; }
  grep -q "2 plant-authored line" "$TMP/kout" || { cat "$TMP/kout"; fail "EXTENDED must count the plant lines"; }
  # a deviation node that is NOT standing, or covers another fact -> still EXTENDED
  cat > "$TMP/kplant/docs/graph/nodes/deviation.kernel-boundary.md" <<'MD'
---
id: deviation.kernel-boundary
kind: deviation
status: closed
departs_from: kernel.body
ends_when: the lines have a graph home
---
MD
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL EXTENDED" "$TMP/kout" || { cat "$TMP/kout"; fail "a closed deviation must not cover the kernel (got $krc)"; }
  sed -i.bak 's/^status: closed$/status: standing/; s/^departs_from: kernel.body$/departs_from: secrets-posture.lifetime/' "$TMP/kplant/docs/graph/nodes/deviation.kernel-boundary.md" && rm -f "$TMP/kplant/docs/graph/nodes/deviation.kernel-boundary.md.bak"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL EXTENDED" "$TMP/kout" || { cat "$TMP/kout"; fail "a deviation on another fact must not cover the kernel (got $krc)"; }
  # standing deviation on kernel.body -> recognised, exit 0, no !! line
  sed -i.bak 's/^departs_from: .*$/departs_from: kernel.body   # the plant kernel carries lines the seed does not/' "$TMP/kplant/docs/graph/nodes/deviation.kernel-boundary.md" && rm -f "$TMP/kplant/docs/graph/nodes/deviation.kernel-boundary.md.bak"
  kaudit; [ "$krc" -eq 0 ] && grep -q "standing deviation deviation.kernel-boundary" "$TMP/kout" && ! grep -q "!! KERNEL" "$TMP/kout" \
    || { cat "$TMP/kout"; fail "standing kernel.body deviation must clear the kernel check, exit 0 (got $krc)"; }
  grep -q "ends_when: the lines have a graph home" "$TMP/kout" || { cat "$TMP/kout"; fail "the recognised deviation must surface its ends_when"; }
  # the deviation covers ADDITIONS only: an old body stays STALE even with the node
  printf '# kernel\nline one\nline three\n- plant rule a\n' > "$TMP/kplant/AGENTS.md"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL STALE" "$TMP/kout" || { cat "$TMP/kout"; fail "a deviation must not excuse an old kernel body (got $krc)"; }
  # a blank form (_deviation.template.md) never counts as a deviation
  printf '# kernel\nline one\nline two\nline three\n- plant rule a\n' > "$TMP/kplant/AGENTS.md"
  mv "$TMP/kplant/docs/graph/nodes/deviation.kernel-boundary.md" "$TMP/kplant/docs/graph/nodes/_deviation.template.md"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL EXTENDED" "$TMP/kout" || { cat "$TMP/kout"; fail "a blank template must not read as a deviation (got $krc)"; }
  return 0
}
collect_case GT22 case_audit_kernel_currency "kernel currency: STALE blocks, EXTENDED blocks, standing kernel.body deviation clears"

# ---- kernel currency in compose mode (the stamp's kernel_mode: compose) -------
# AGENTS.md is the plant's own hub and is not compared; CLAUDE.md is compared
# after its import line and the blank line, so a stale kernel there still blocks.
case_audit_kernel_currency_compose() {
  local why="HUB_KEPT_CANONICAL_IN_COMPOSE_MODE"
  rm -rf "$TMP/kseed" "$TMP/kplant"
  mkdir -p "$TMP/kseed/core" "$TMP/kseed/templates/docs" "$TMP/kplant/.cypress" "$TMP/kplant/docs/graph/nodes"
  printf '# kernel\nline one\nline two\nline three\n' > "$TMP/kseed/core/AGENTS.md"
  printf '# Team rules\n\n- Every change ships with its migration script.\n' > "$TMP/kplant/AGENTS.md"
  { printf '@AGENTS.md\n\n'; cat "$TMP/kseed/core/AGENTS.md"; } > "$TMP/kplant/CLAUDE.md"
  printf '{\n  "kernel_mode": "compose"\n}\n' > "$TMP/kplant/.cypress/seed.json"
  kaudit; [ "$krc" -eq 0 ] && grep -q "kernel: current" "$TMP/kout" && ! grep -q "!! KERNEL" "$TMP/kout" \
    || { cat "$TMP/kout"; fail "$why: a current compose plant must pass the kernel check, exit 0 (got $krc)"; }
  # The generated import alone cannot prove a recorded plant rule survived.
  printf '# Graft — kernel — 2026-10-15\n\n## Merged\n- `CLAUDE.md` — team rule\n' >"$TMP/record"
  expect_rc 1 'LOST' -- python3 "$AUDIT" "$TMP/kplant" "$TMP/kseed" --record "$TMP/record" || return 1
  echo 'Team rule' >>"$TMP/kplant/CLAUDE.md"
  expect_rc 0 'KEPT' -- python3 "$AUDIT" "$TMP/kplant" "$TMP/kseed" --record "$TMP/record" || return 1
  # Dropping only the import silently stops loading the team's hub.
  cp "$TMP/kseed/core/AGENTS.md" "$TMP/kplant/CLAUDE.md"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL STALE: CLAUDE.md" "$TMP/kout" \
    || { cat "$TMP/kout"; fail "$why: a seed kernel with no hub import passed"; }
  # a stale kernel under the import line still blocks
  printf '@AGENTS.md\n\n# kernel\nline one\nline three\n' > "$TMP/kplant/CLAUDE.md"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL STALE: CLAUDE.md" "$TMP/kout" \
    || { cat "$TMP/kout"; fail "$why: a stale kernel under CLAUDE.md's import line must be STALE, exit 1 (got $krc)"; }
  # with no compose stamp the same tree is a replace-mode plant: both files compared
  { printf '@AGENTS.md\n\n'; cat "$TMP/kseed/core/AGENTS.md"; } > "$TMP/kplant/CLAUDE.md"
  rm -f "$TMP/kplant/.cypress/seed.json"
  kaudit; [ "$krc" -eq 1 ] && grep -q "KERNEL STALE: AGENTS.md" "$TMP/kout" \
    || { cat "$TMP/kout"; fail "$why: without kernel_mode: compose the hub is compared as a kernel (got $krc)"; }
  return 0
}
collect_case X485 case_audit_kernel_currency_compose "HUB_KEPT_CANONICAL_IN_COMPOSE_MODE: GA-K5: kernel currency in compose mode: the hub is not compared, CLAUDE.md is compared after its import line"

# ---- engine currency: a multi-line config assignment is not a stale line ----
# config assignments are plant-specific and excluded, continuation lines too.
case_audit_engine_currency_multiline_config() {
  # GT23
  set -e
  rm -rf "$TMP/ec"; mkdir -p "$TMP/ec"
  cat > "$TMP/ec/seed.py" <<'PY2'
ROOT_ID = "root"
KINDS = {"root", "subsystem",
         "deviation", "method"}
def shared():
    return 1
PY2
  cat > "$TMP/ec/plant.py" <<'PY2'
ROOT_ID = "app"
KINDS = {"root", "subsystem", "deviation", "method", "operator"}
def shared():
    return 1
PY2
  python3 - "$AUDIT" "$TMP/ec" <<'PY2'
import importlib.util, sys
from pathlib import Path
spec = importlib.util.spec_from_file_location("ga", sys.argv[1])
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
d = Path(sys.argv[2])
import io, contextlib
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    m._engine_currency(f"{d}/plant.py:{d}/seed.py")
out = buf.getvalue()
assert "current" in out and "STALE" not in out, f"multi-line config read as stale: {out!r}"
# a real engine improvement absent from the plant still reports STALE
(d / "seed.py").write_text((d / "seed.py").read_text() + "def added_helper():\n    return 2\n")
buf = io.StringIO()
with contextlib.redirect_stdout(buf):
    m._engine_currency(f"{d}/plant.py:{d}/seed.py")
out = buf.getvalue()
assert "STALE" in out and "2 seed engine line" in out, f"real drift not reported: {out!r}"
PY2
  return 0
}
collect_case GT23 case_audit_engine_currency_multiline_config "engine currency: multi-line config excluded, real drift still STALE"

# ---- the customization audit must not cry wolf on a pristine file ---------
# a generic phrase the seed itself writes is not a plant customization.
case_audit_generic_seed_phrase_is_not_signal() {
  # GT24
  set -e
  rm -rf "$TMP/sig"; mkdir -p "$TMP/sig/seedroot/protocols" "$TMP/sig/plant/docs/graph/protocols"
  cat > "$TMP/sig/seedroot/protocols/alpha.md" <<'MD'
# Alpha
Write in this project's idiom; the pins are often old on purpose.
A brand new seed sentence that the old body did not have.
MD
  # the backup: the SAME generic phrase, differently worded around it, and no
  # plant-specific content whatsoever.
  cat > "$TMP/sig/plant/docs/graph/protocols/alpha.md.bak-20260101-000000" <<'MD'
# Alpha
Write in this project's idiom — the pins are often old on purpose.
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" || true
  grep -q "FF-overwritten plant customization" <<<"$out" \
      && { printf '%s\n' "$out" >&2; fail "a phrase the seed itself ships was read as plant signal"; }
  return 0
}
collect_case GT24 case_audit_generic_seed_phrase_is_not_signal "a generic phrase the seed also ships is not plant signal"

# the true positives must still fire: an explicit --tokens match, and a generic
# phrase that appears in the backup but NOT in the seed source.
case_audit_true_signals_still_fire() {
  # GT25
  set -e
  cat > "$TMP/sig/plant/docs/graph/protocols/alpha.md.bak-20260102-000000" <<'MD'
# Alpha
Write in this project's idiom; the pins are often old on purpose.
A brand new seed sentence that the old body did not have.
Deploy notes for zamber-corp live beside this file.
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260102 --tokens=zamber-corp 2>&1)" || true
  grep -q "FF-overwritten plant customization" <<<"$out" \
      || { printf '%s\n' "$out" >&2; fail "an explicit plant token stopped being reported"; }
  cat > "$TMP/sig/plant/docs/graph/protocols/alpha.md.bak-20260103-000000" <<'MD'
# Alpha
Write in this project's idiom; the pins are often old on purpose.
A brand new seed sentence that the old body did not have.
Our stack pins the broker one minor behind on purpose.
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260103 2>&1)" || true
  grep -q "FF-overwritten plant customization" <<<"$out" \
      || { printf '%s\n' "$out" >&2; fail "a generic phrase absent from the seed source stopped being reported"; }
  return 0
}
collect_case GT25 case_audit_true_signals_still_fire "explicit tokens and seed-absent generic phrases still fire"

# ...and a short explicit token matches only at word edges.
case_audit_token_matches_at_word_edges() {
  # GT26
  set -e
  cat > "$TMP/sig/plant/docs/graph/protocols/alpha.md.bak-20260104-000000" <<'MD'
# Alpha
Write in this project's idiom; the pins are often old on purpose.
A brand new seed sentence that the old body did not have.
The rollback step is replaced during a release.
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260104 --tokens=ace 2>&1)" || true
  grep -q "FF-overwritten plant customization" <<<"$out" \
      && { printf '%s\n' "$out" >&2; fail "a token matched inside an ordinary word was reported as a buried customization"; }
  cat > "$TMP/sig/plant/docs/graph/protocols/alpha.md.bak-20260105-000000" <<'MD'
# Alpha
Write in this project's idiom; the pins are often old on purpose.
A brand new seed sentence that the old body did not have.
The ace gateway is pinned one minor behind.
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260105 --tokens=ace 2>&1)" || true
  grep -q "FF-overwritten plant customization" <<<"$out" \
      || { printf '%s\n' "$out" >&2; fail "a token standing as its own word stopped being reported"; }
  grep -q "signal: ace" <<<"$out" \
      || { printf '%s\n' "$out" >&2; fail "the finding must name the token that matched"; }
  return 0
}
collect_case GT26 case_audit_token_matches_at_word_edges "an explicit token matches at word edges, not inside a word"

# ---- --engine refuses to report a check it did not run --------------------
# (a malformed pair is X389's, first and second position)
case_audit_missing_engine_file_fails_loudly() {
  # GT27
  set -e
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 \
          --engine="$TMP/nope.py:$TMP/also-nope.py" 2>&1)" && rc=0 || rc=$?
  [ "${rc:-0}" -ne 0 ] || fail "an --engine naming a missing file did not fail"
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" || true
  grep -qi "graph engine" <<<"$out" && fail "--engine omitted still reported an engine verdict"
  return 0
}
collect_case GT27 case_audit_missing_engine_file_fails_loudly "an --engine naming a missing file fails; omitted stays silent"

# ---- the node schema is machinery too, and can cross a graft stale --------
case_audit_schema_currency() {
  # GT28
  set -e
  mkdir -p "$TMP/sig/seedroot/templates/knowledge-graph"
  cat > "$TMP/sig/seedroot/templates/knowledge-graph/_schema.md" <<'MD'
# Schema

## Frontmatter

Every node begins with YAML frontmatter.

```yaml
id: {{kind}}.{{name}}
kind: {{kind}}
status: open
```

## Lifecycle status

Anything that can be open carries its status in frontmatter, never in prose.

| value | means |
|---|---|
| `open` | live, unresolved |
| `closed` | resolved with evidence |
MD
  cp "$TMP/sig/seedroot/templates/knowledge-graph/_schema.md" "$TMP/sig/plant/docs/graph/_schema.md"
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" || true
  grep -q "node schema: current" <<<"$out" || { printf '%s\n' "$out" >&2; fail "a current schema was not reported current"; }
  printf '# Schema\n' > "$TMP/sig/plant/docs/graph/_schema.md"
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" || true
  grep -q "node schema STALE" <<<"$out" || { printf '%s\n' "$out" >&2; fail "a stale schema was not reported"; }
  # a plant that EXTENDS the schema is not stale, and staleness does not gate
  { cat "$TMP/sig/seedroot/templates/knowledge-graph/_schema.md"; printf 'A line this plant added.\n'; } \
    > "$TMP/sig/plant/docs/graph/_schema.md"
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" && rc=0 || rc=$?
  grep -q "node schema: current" <<<"$out" || fail "a plant extension was misread as staleness"
  [ "${rc:-0}" -eq 0 ] || fail "schema currency must report, not gate"
  return 0
}
collect_case GT28 case_audit_schema_currency "schema currency: current / STALE / extended, reports without gating"

# a contract is what it requires, not the sentences it is written in.
case_audit_schema_currency_by_contract_terms() {
  # GT29
  set -e
  cat > "$TMP/sig/plant/docs/graph/_schema.md" <<'MD'
# This project's node contract

## Frontmatter

Each node opens with a small YAML header, keys only — no nested maps:

```yaml
id: subsystem.billing
kind: subsystem
status: open
```

## Lifecycle status

We keep the state in the header and never in the body, so an agent reads a
field instead of inferring one.

| value | what it means here |
|---|---|
| `open` | somebody still owes work on it |
| `closed` | done, with the evidence named |
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" || true
  grep -q "node schema: current" <<<"$out" \
    || { printf '%s\n' "$out" >&2; fail "a re-integrated schema keeping every contract term was reported stale"; }
  # ...and a term the contract genuinely lost is named, not counted
  cat > "$TMP/sig/plant/docs/graph/_schema.md" <<'MD'
# This project's node contract

## Frontmatter

Each node opens with a small YAML header:

```yaml
id: subsystem.billing
kind: subsystem
```

## Lifecycle status

| value | what it means here |
|---|---|
| `open` | somebody still owes work on it |
MD
  out="$(python3 "$AUDIT" "$TMP/sig/plant" "$TMP/sig/seedroot" --date 20260101 2>&1)" || true
  grep -q "node schema STALE" <<<"$out" || { printf '%s\n' "$out" >&2; fail "a genuinely missing contract term was not reported"; }
  grep -q "status" <<<"$out" && grep -q "closed" <<<"$out" \
    || { printf '%s\n' "$out" >&2; fail "the missing terms must be named, not counted"; }
  return 0
}
collect_case GT29 case_audit_schema_currency_by_contract_terms "schema currency compares what the contract names, not its sentences"

# ---- every graph engine is reconciled with its own config -----------------
# the plants are built from the seed's real engines.
KG="$ROOT/templates/knowledge-graph"
EW="$TMP/engines"; mkdir -p "$EW"
# a graph-lint.py whose config the plant changed (ROOT_ID, KIND_PREFIX), body current
configured_graph_lint() {
  sed -e 's/^ROOT_ID = "root"$/ROOT_ID = "app"/' \
      -e 's/^KIND_PREFIX = {}$/KIND_PREFIX = {"operator": "op."}/' "$KG/graph-lint.py" > "$1"
  grep -qx 'ROOT_ID = "app"' "$1" && grep -qx 'KIND_PREFIX = {"operator": "op."}' "$1" \
    || { echo "fixture: the seed's graph-lint.py no longer carries ROOT_ID = \"root\" and KIND_PREFIX = {}"; return 1; }
}

case_engine_reconcile_stale_grill_lint() {
  # X383 ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE
  local d="$EW/x383" rc
  mkdir -p "$d"
  grep -v waves "$KG/grill-lint.py" > "$EW/x383.stale"
  cmp -s "$EW/x383.stale" "$KG/grill-lint.py" && { echo "fixture: the stale body equals the seed's"; return 1; }
  cp "$EW/x383.stale" "$d/grill-lint.py"
  python3 "$ENGINE" "$d/grill-lint.py" "$KG/grill-lint.py" >"$EW/x383.out" 2>&1; rc=$?
  [ "$rc" -eq 0 ] || { echo "a stale grill-lint.py reconciled with no --preserve exited $rc: $(tr '\n' ' ' <"$EW/x383.out")"; return 1; }
  cmp -s "$d/grill-lint.py" "$KG/grill-lint.py" || { echo "grill-lint.py is not byte-identical to the seed's after the reconcile"; return 1; }
  [ "$(ls "$d" | grep -c '^grill-lint\.py\.bak-')" -eq 1 ] || { echo "expected exactly one grill-lint.py.bak-*, found: $(ls "$d" | tr '\n' ' ')"; return 1; }
  cmp -s "$d"/grill-lint.py.bak-* "$EW/x383.stale" || { echo "the backup does not hold the older body"; return 1; }
}

case_engine_reconcile_explicit_preserve_wins() {
  # X385 ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE (guard: passes on the unmodified tool)
  local d="$EW/x385" rc
  mkdir -p "$d"
  configured_graph_lint "$d/graph-lint.py" || return 1
  python3 "$ENGINE" "$d/graph-lint.py" "$KG/graph-lint.py" --preserve=ROOT_ID >"$EW/x385.out" 2>&1; rc=$?
  [ "$rc" -eq 0 ] || { echo "--preserve=ROOT_ID on graph-lint.py exited $rc: $(tr '\n' ' ' <"$EW/x385.out")"; return 1; }
  grep -qx 'ROOT_ID = "app"' "$d/graph-lint.py" || { echo "--preserve=ROOT_ID did not keep the plant's ROOT_ID"; return 1; }
  grep -qx 'KIND_PREFIX = {}' "$d/graph-lint.py" && ! grep -q '"operator": "op."' "$d/graph-lint.py" \
    || { echo "--preserve=ROOT_ID still kept the plant's KIND_PREFIX: the per-engine set won over the explicit one"; return 1; }
}

case_engine_reconcile_other_name_takes_graph_lint_set() {
  # X386 ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE (guard: passes on the unmodified tool)
  local d="$EW/x386" rc
  mkdir -p "$d"
  configured_graph_lint "$d/project-lint.py" || return 1
  python3 "$ENGINE" "$d/project-lint.py" "$KG/graph-lint.py" >"$EW/x386.out" 2>&1; rc=$?
  [ "$rc" -eq 0 ] || { echo "a project-lint.py reconciled with no --preserve exited $rc: $(tr '\n' ' ' <"$EW/x386.out")"; return 1; }
  grep -qx 'ROOT_ID = "app"' "$d/project-lint.py" && grep -qx 'KIND_PREFIX = {"operator": "op."}' "$d/project-lint.py" \
    || { echo "an engine under another name lost its ROOT_ID or KIND_PREFIX: it did not take the graph-lint.py set"; return 1; }
}

# the audit fixture for X387-X389: a current graph-lint.py and a stale grill-lint.py
AP="$EW/audit"; mkdir -p "$AP/plant/docs/graph" "$AP/seed"
cp "$KG/graph-lint.py" "$AP/plant/docs/graph/graph-lint.py"
grep -v waves "$KG/grill-lint.py" > "$AP/plant/docs/graph/grill-lint.py"
PAIR_CURRENT="$AP/plant/docs/graph/graph-lint.py:$KG/graph-lint.py"
PAIR_STALE="$AP/plant/docs/graph/grill-lint.py:$KG/grill-lint.py"
PAIR_MALFORMED="$AP/plant/docs/graph/grill-lint.py"

case_engine_audit_one_line_per_pair() {
  # X387 ENGINE_AUDIT_CHECKS_EVERY_PAIR, ENGINE_LEFT_STALE_BY_GRAFT
  local out n
  out="$(python3 "$AUDIT" "$AP/plant" "$AP/seed" --engine="$PAIR_CURRENT" --engine="$PAIR_STALE" 2>&1)" || true
  n="$(grep -c "graph engine" <<<"$out")" || true
  [ "$n" -eq 2 ] || { echo "two --engine pairs printed $n engine-currency line(s): $(tr '\n' ' ' <<<"$out")"; return 1; }
  grep "graph engine" <<<"$out" | grep "graph-lint.py" | grep -q "current" \
    || { echo "no current line naming the plant's graph-lint.py: $(tr '\n' ' ' <<<"$out")"; return 1; }
  grep "graph engine STALE" <<<"$out" | grep -q "grill-lint.py" \
    || { echo "no graph engine STALE line naming the plant's grill-lint.py: $(tr '\n' ' ' <<<"$out")"; return 1; }
}

case_engine_audit_malformed_first_pair_fails() {
  # X389 ENGINE_AUDIT_CHECKS_EVERY_PAIR; X388 is its malformed-second row
  local out rc order
  python3 "$AUDIT" "$AP/plant" "$AP/seed" --engine="$PAIR_CURRENT" >"$EW/x389.ctl" 2>&1 \
    || { echo "control: the current pair alone did not exit 0: $(tr '\n' ' ' <"$EW/x389.ctl")"; return 1; }
  for order in first second; do
    if [ "$order" = first ]; then set -- "$PAIR_MALFORMED" "$PAIR_CURRENT"; else set -- "$PAIR_CURRENT" "$PAIR_MALFORMED"; fi
    out="$(python3 "$AUDIT" "$AP/plant" "$AP/seed" --engine="$1" --engine="$2" 2>&1)" && rc=0 || rc=$?
    [ "$rc" -ne 0 ] || { echo "a malformed $order --engine pair exited 0: the check it asked for did not run"; return 1; }
    grep -q -- "--engine wants <plant-file>:<seed-file>" <<<"$out" \
      || { echo "a malformed $order --engine pair did not say what was wrong: $(tr '\n' ' ' <<<"$out")"; return 1; }
  done
}

collect_case X383 case_engine_reconcile_stale_grill_lint "ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE: a stale grill-lint.py adopts the seed's body with no --preserve, one backup"
collect_case X385 case_engine_reconcile_explicit_preserve_wins "ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE: an explicit --preserve wins over the per-engine set"
collect_case X386 case_engine_reconcile_other_name_takes_graph_lint_set "ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE: an engine under another name takes the graph-lint.py set"
collect_case X387 case_engine_audit_one_line_per_pair "ENGINE_AUDIT_CHECKS_EVERY_PAIR: two --engine pairs print two lines, each naming its plant file"
collect_case X389 case_engine_audit_malformed_first_pair_fails "ENGINE_AUDIT_CHECKS_EVERY_PAIR: a malformed first or second (X388) --engine pair exits non-zero"

# ---- round 7.32.0: graft-audit false alarms, graft ledger, graft run -------
# Labels: GA-C1..GA-C4 are graft-audit's four false alarms
# (GA-C3 runs under X390, with X391 and X392 as its rows, and asserts SPEC-0001
# EVERY_BACKUP_IS_CLASSIFIABLE; the others are SPEC-0012's); GL-a..GL-d are tools/graft-ledger.py;
# GR-a..GR-g are tools/graft-run.py. Every fixture is synthetic.
LEDGER="$ROOT/tools/graft-ledger.py"
RUN="$ROOT/tools/graft-run.py"
RW="$TMP/round"; mkdir -p "$RW"
flat() { tr '\n' ' ' <"$1"; }
# git for the synthetic repositories only: no user or system config, no background gc.
sgit() { GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 git -c user.name=fixture \
           -c user.email=fixture@example.invalid -c init.defaultBranch=main \
           -c maintenance.auto=false -c gc.auto=0 \
           -c commit.gpgsign=false -c tag.gpgsign=false "$@"; }

# -- GA-C1: a backup byte-identical to the seed at --base <rev> is DELTA ------
case_audit_base_identical_is_delta() {
  local s="$RW/c1seed" p="$RW/c1plant" base rc
  mkdir -p "$s/protocols" "$p/docs/graph/protocols"
  printf '# Alpha\nRun the cypress checks before a release.\n' > "$s/protocols/alpha.md"
  sgit -C "$s" init -q && sgit -C "$s" add -A && sgit -C "$s" commit -q -m base \
    || { echo "fixture: the synthetic seed repository could not be committed"; return 1; }
  base="$(sgit -C "$s" rev-parse HEAD)"
  printf '# Alpha\nRun the release checks.\nA newer seed line.\n' > "$s/protocols/alpha.md"
  sgit -C "$s" commit -q -am head || { echo "fixture: second seed commit failed"; return 1; }
  cp "$s/protocols/alpha.md" "$p/docs/graph/protocols/alpha.md"
  sgit -C "$s" show "$base:protocols/alpha.md" > "$p/docs/graph/protocols/alpha.md.bak-20260301-000000"
  # without --base: today's verdict, kept (the default stays conservative)
  python3 "$AUDIT" "$p" "$s" --date=20260301 --tokens=cypress >"$RW/c1.nobase" 2>&1 && rc=0 || rc=$?
  grep -q "'CUSTOMIZED': 1" "$RW/c1.nobase" && [ "$rc" -eq 1 ] \
    || { echo "control: without --base the base-identical backup must stay CUSTOMIZED, exit 1 (got $rc): $(flat "$RW/c1.nobase")"; return 1; }
  # with --base: the backup is the seed at that revision, so the plant authored nothing in it
  python3 "$AUDIT" "$p" "$s" --date=20260301 --tokens=cypress --base "$base" >"$RW/c1.base" 2>&1 && rc=0 || rc=$?
  grep -q "'DELTA': 1" "$RW/c1.base" && grep -q "'CUSTOMIZED': 0" "$RW/c1.base" \
    || { echo "a backup byte-identical to the seed at --base was not classed DELTA: $(flat "$RW/c1.base")"; return 1; }
  [ "$rc" -eq 0 ] || { echo "a base-identical backup under --base must audit clean, exit 0 (got $rc): $(flat "$RW/c1.base")"; return 1; }
  # guard: --base is no blanket pardon; a plant line absent from the base still fires
  { sgit -C "$s" show "$base:protocols/alpha.md"; printf 'The cypress mirror lives on the build host.\n'; } \
    > "$p/docs/graph/protocols/alpha.md.bak-20260302-000000"
  python3 "$AUDIT" "$p" "$s" --date=20260302 --tokens=cypress --base "$base" >"$RW/c1.guard" 2>&1 && rc=0 || rc=$?
  grep -q "'CUSTOMIZED': 1" "$RW/c1.guard" && [ "$rc" -eq 1 ] \
    || { echo "under --base, a backup carrying a plant line the base lacks must stay CUSTOMIZED, exit 1 (got $rc): $(flat "$RW/c1.guard")"; return 1; }
}

# -- GA-C2: an engine backup whose signal lines survive in the current engine --
case_audit_engine_signal_survives() {
  local s="$RW/c2seed" p="$RW/c2plant" b rc
  mkdir -p "$s/templates/knowledge-graph" "$p/docs/graph"
  cat > "$s/templates/knowledge-graph/graph-lint.py" <<'PY'
ROOT_ID = "root"
KINDS = {"root", "subsystem"}
KIND_PREFIX = {}
def check():
    return helper()
def helper():
    return 0
PY
  # the plant's engine before the graft: an older body and a commented config
  cat > "$p/docs/graph/graph-lint.py" <<'PY'
# zamber: this plant routes on the deploy name, not the repository name
ROOT_ID = "app"
KINDS = {"root", "subsystem"}
KIND_PREFIX = {}
def check():
    return 0
PY
  python3 "$ENGINE" "$p/docs/graph/graph-lint.py" "$s/templates/knowledge-graph/graph-lint.py" >"$RW/c2.engine" 2>&1 \
    || { echo "fixture: graft-graph-engine.py did not reconcile the engine: $(flat "$RW/c2.engine")"; return 1; }
  grep -q "zamber: this plant routes" "$p/docs/graph/graph-lint.py" && grep -q "def helper" "$p/docs/graph/graph-lint.py" \
    || { echo "fixture: the reconciled engine lost its config comment or did not adopt the body"; return 1; }
  b="$(ls "$p/docs/graph/" | grep '^graph-lint\.py\.bak-' | head -1)"
  [ -n "$b" ] || { echo "fixture: the engine tool wrote no backup"; return 1; }
  python3 "$AUDIT" "$p" "$s" --date="${b#graph-lint.py.bak-}" --tokens=zamber >"$RW/c2.out" 2>&1 && rc=0 || rc=$?
  grep -q "'CUSTOMIZED': 0" "$RW/c2.out" \
    || { echo "an engine backup whose every signal line survives in the plant's current engine was classed CUSTOMIZED: $(flat "$RW/c2.out")"; return 1; }
  [ "$rc" -eq 0 ] || { echo "an engine backup with nothing lost must audit clean, exit 0 (got $rc): $(flat "$RW/c2.out")"; return 1; }
  # guard: a signal line the current engine does not carry is still a buried customization
  { cat "$p/docs/graph/$b"; printf '# zamber keeps a local retention rule here\n'; } \
    > "$p/docs/graph/graph-lint.py.bak-20260303-000000"
  python3 "$AUDIT" "$p" "$s" --date=20260303 --tokens=zamber >"$RW/c2.guard" 2>&1 && rc=0 || rc=$?
  grep -q "'CUSTOMIZED': 1" "$RW/c2.guard" && [ "$rc" -eq 1 ] \
    || { echo "an engine backup carrying a signal line the current engine lost must stay CUSTOMIZED, exit 1 (got $rc): $(flat "$RW/c2.guard")"; return 1; }
}

# -- X390 (GA-C3): the projection of a plant-owned node is classified ----------
# Rows: X390 .claude/agents, X391 .claude/skills, X392 the Copilot .github/agents.
case_audit_plant_agent_projection() {
  local row label kind node proj ghost name s p rc
  for row in \
      "X390 agent agents/billing-auditor.md .claude/agents/billing-auditor.md .claude/agents/ghost.md" \
      "X391 skill skills/billing-rules.md .claude/skills/billing-rules/SKILL.md .claude/skills/ghost/SKILL.md" \
      "X392 agent agents/billing-auditor.md .github/agents/billing-auditor.agent.md .github/agents/ghost.agent.md"; do
    set -- $row; label="$1" kind="$2" node="$3" proj="$4" ghost="$5"
    name="$(basename "$node" .md)"; s="$RW/$label-seed"; p="$RW/$label-plant"
    mkdir -p "$s/agents" "$s/skills/spec-author" "$p/docs/graph/$(dirname "$node")" \
             "$p/$(dirname "$proj")" "$p/$(dirname "$ghost")"
    printf 'seed agent body\n' > "$s/agents/05-reviewer.md"
    printf 'seed skill body\n' > "$s/skills/spec-author/SKILL.md"
    printf -- '---\nname: %s\nid: %s.%s\nkind: %s\norigin: project\n---\n# %s\n' \
      "$name" "$kind" "$name" "$kind" "$name" > "$p/docs/graph/$node"
    printf -- '---\nname: %s\n---\n# %s\n' "$name" "$name" > "$p/$proj"
    printf -- '---\nname: %s\n---\n# %s, older\n' "$name" "$name" > "$p/$proj.bak-20260304-000000"
    python3 "$AUDIT" "$p" "$s" --date=20260304 >"$RW/$label.out" 2>&1 && rc=0 || rc=$?
    grep -q "backups audited: 1" "$RW/$label.out" || { echo "$label fixture: expected one backup audited: $(flat "$RW/$label.out")"; return 1; }
    grep -q "'UNMAPPED': 0" "$RW/$label.out" && ! grep -q "UNMAPPED backup" "$RW/$label.out" && [ "$rc" -eq 0 ] \
      || { echo "$label: the $proj backup of an origin: project $kind was UNMAPPED or not exit 0 (got $rc): $(flat "$RW/$label.out")"; return 1; }
    # guard: a projection with no seed source and no plant node stays UNMAPPED, exit 1
    printf 'a projection nobody owns\n' > "$p/$ghost.bak-20260305-000000"
    python3 "$AUDIT" "$p" "$s" --date=20260305 >"$RW/$label.guard" 2>&1 && rc=0 || rc=$?
    grep -q "'UNMAPPED': 1" "$RW/$label.guard" && [ "$rc" -eq 1 ] \
      || { echo "$label: the $ghost backup with no seed source and no plant node must stay UNMAPPED, exit 1 (got $rc): $(flat "$RW/$label.guard")"; return 1; }
  done
}

case_audit_codex_provenance() {
  python3 -B - "$AUDIT" "$RW/codex-audit" <<'PY'
import json
from pathlib import Path
import runpy
import subprocess
import sys

audit, root = sys.argv[1], Path(sys.argv[2])
seed, plant = root / "seed", root / "plant"

def put(root, rel, text):
    dest = root / rel
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(text)

def charter(role, origin):
    return f"---\nname: {role}\nid: agent.{role}\nkind: agent\norigin: {origin}\n---\nReview the change.\n"

def projection(role, body, origin=None):
    mark = "# Generated by CYPRESS from docs/graph/agents/.\n"
    if origin:
        mark += f"# origin: {origin}\n"
    return mark + f'name = "{role}"\ndeveloper_instructions = {json.dumps(body, ensure_ascii=False)}\n'

def check(*args, rc=0):
    result = subprocess.run([sys.executable, "-B", audit, plant, seed, *args],
                            capture_output=True, text=True)
    assert result.returncode == rc, result.stdout + result.stderr
    return result.stdout

seed_charter = charter("reviewer", "seed")
seed_command = "---\norigin: seed\ncommand: true\n---\nRun the recovery protocol.\n"
wrapper = "---\nname: cypress-recover\norigin: seed\n---\nRead docs/graph/protocols/recover.md.\n"
hook_config = '{\n  "command": "python3 -I -B .codex/hook.py"\n}\n'
put(seed, "agents/03-reviewer.md", seed_charter)
put(seed, "protocols/recover.md", seed_command)
put(seed, "integrations/codex/hooks.json", hook_config)
put(plant, "docs/graph/agents/03-reviewer.md", seed_charter)
put(plant, "docs/graph/agents/42-auditor.md", charter("auditor", "project"))
put(plant, "docs/graph/skills/local.md", "---\norigin: project\n---\nLocal skill.\n")
put(plant, "docs/graph/skills/corpus.md", "---\norigin: corpus@1\n---\nCorpus skill.\n")
put(plant, "docs/graph/protocols/recover.md", seed_command)
put(plant, "docs/graph/protocols/inert.md", "---\norigin: project\ncommand: false\n---\nReference only.\n")
put(plant, ".agents/skills/cypress-recover/SKILL.md", wrapper)
put(plant, ".agents/skills/cypress-inert/SKILL.md", "A stale command wrapper.\n")
put(plant, "docs/graph/method/retention.md", """---
id: method.retention
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.reviewer
---
Read the \"quokka-ledger\" before reviewing.
""")
block = runpy.run_path(audit)["adaptation_blocks"](plant)["agent.reviewer"]
retired = ".codex/agents/retired.toml"
orphan = ".codex/agents/handmade.toml"
put(plant, retired, projection("retired", "Old role.", "seed"))
put(plant, orphan, 'name = "handmade"\ndeveloper_instructions = "Project prompt."\n')
put(plant, ".agents/skills/handmade/SKILL.md", "A local skill with no graph home.\n")
put(plant, ".codex/agents/reviewer.toml", projection("reviewer", "Review the change.\n\n" + block, "seed"))
put(plant, ".codex/agents/auditor.toml", projection("auditor", "Project prompt.", "project"))
put(plant, ".agents/skills/local/SKILL.md", "Local skill.\n")
report = check("--harness")
assert f"RETIRED {retired}:" in report and f"ORPHAN {orphan}:" in report, report
assert "ORPHAN .agents/skills/handmade/SKILL.md:" in report, report
assert "ORPHAN .agents/skills/cypress-inert/SKILL.md: no graph home (docs/graph/protocols/inert.md)" in report, report
assert "auditor.toml" not in report and "reviewer.toml" not in report and "local/SKILL.md" not in report, report
assert "cypress-recover/SKILL.md" not in report, report

stamp = ".bak-20261213-100000"
(plant / retired).rename(plant / (retired + stamp))
put(plant, ".codex/agents/03-reviewer.md" + stamp, seed_charter)
put(plant, ".codex/agents/reviewer.toml" + stamp, (plant / ".codex/agents/reviewer.toml").read_text())
put(plant, ".codex/agents/auditor.toml" + stamp, (plant / ".codex/agents/auditor.toml").read_text())
put(plant, ".agents/skills/local/SKILL.md" + stamp, "Local skill.\n")
put(plant, ".agents/skills/corpus/SKILL.md" + stamp, "Old corpus skill.\n")
put(plant, ".agents/skills/cypress-recover/SKILL.md" + stamp, wrapper)
put(plant, ".codex/hooks.json" + stamp, hook_config.replace("python3", "python3.14"))
report = check("--date=20261213", "--tokens=quokka-ledger")
for cls, count in {"IDENTICAL": 2, "GENERATED": 2, "RETIRED": 1, "PLANT-OWNED": 2,
                   "CORPUS-PLACED": 1, "UNMAPPED": 0, "CUSTOMIZED": 0}.items():
    assert f"'{cls}': {count}" in report, report

for ending in ("", "\n\n" + block):
    put(plant, ".codex/agents/reviewer.toml" + stamp,
        projection("reviewer", "Review the change.\nquokka-ledger stays local." + ending, "seed"))
    report = check("--date=20261213", "--tokens=quokka-ledger", rc=1)
    assert "'CUSTOMIZED': 1" in report and "[signal: quokka-ledger]" in report, report
PY
}

# -- GA-C4: backups inside a nested plant copy are not this plant's -----------
case_audit_skips_nested_plant_copy() {
  local s="$RW/c4seed" p="$RW/c4plant" n rc
  mkdir -p "$s/agents" "$p/docs/graph/agents" "$p/.cypress"
  printf '{"seed": "cypress", "version": "1.0.0"}\n' > "$p/.cypress/seed.json"
  printf 'seed agent body\n' > "$s/agents/reviewer.md"
  cp "$s/agents/reviewer.md" "$p/docs/graph/agents/reviewer.md"
  cp "$s/agents/reviewer.md" "$p/docs/graph/agents/reviewer.md.bak-20260306-000000"
  # a scratch copy of a plant under this plant's root, with backups of its own
  n="$p/.scratch/plant-copy"
  mkdir -p "$n/.cypress" "$n/docs/graph/agents" "$n/docs/graph/nodes"
  cp "$p/.cypress/seed.json" "$n/.cypress/seed.json"
  printf 'nested copy body\n' > "$n/docs/graph/agents/other.md.bak-20260306-000000"
  printf 'nested plant fact\n' > "$n/docs/graph/nodes/api.md.bak-20260306-000000"
  printf 'nested plant fact, later\n' > "$n/docs/graph/nodes/api.md.bak-20260307-000000"
  python3 "$AUDIT" "$p" "$s" --date=20260306 >"$RW/c4.out" 2>&1 && rc=0 || rc=$?
  grep -q "backups audited: 1 " "$RW/c4.out" \
    || { echo "backups inside a directory holding its own .cypress/seed.json were counted: $(flat "$RW/c4.out")"; return 1; }
  ! grep -q "UNMAPPED backup\|knowledge overwrite" "$RW/c4.out" \
    || { echo "a nested copy's backups were classified as this plant's: $(flat "$RW/c4.out")"; return 1; }
  [ "$rc" -eq 0 ] || { echo "the plant's own clean backup must audit exit 0 (got $rc): $(flat "$RW/c4.out")"; return 1; }
  # the default --date is this plant's newest stamp, not a nested copy's
  python3 "$AUDIT" "$p" "$s" >"$RW/c4.dflt" 2>&1 && rc=0 || rc=$?
  grep -q "backups audited: 1 " "$RW/c4.dflt" && [ "$rc" -eq 0 ] \
    || { echo "with --date omitted, a nested copy's newer stamp chose the day audited (exit $rc): $(flat "$RW/c4.dflt")"; return 1; }
}

# GA-C5: a seed checkout vendored under the plant (its manifest, installer and
# kernel, no stamp of its own) is foreign to the walk, like a nested plant: its
# backups and its graph-shaped files are not this plant's.
case_audit_skips_nested_seed_checkout() {
  local s="$RW/c5seed" p="$RW/c5plant" n rc
  mkdir -p "$s/agents" "$p/docs/graph/agents" "$p/.cypress"
  printf '{"seed": "cypress", "version": "1.0.0"}\n' > "$p/.cypress/seed.json"
  printf 'seed agent body\n' > "$s/agents/reviewer.md"
  cp "$s/agents/reviewer.md" "$p/docs/graph/agents/reviewer.md"
  cp "$s/agents/reviewer.md" "$p/docs/graph/agents/reviewer.md.bak-20260306-000000"
  n="$p/vendor/seed-checkout"
  mkdir -p "$n/core" "$n/agents" "$n/docs/graph/nodes"
  printf '{"name": "seed", "version": "1.1.0"}\n' > "$n/manifest.json"
  printf '#!/usr/bin/env bash\n' > "$n/install.sh"
  printf '# kernel\n' > "$n/core/AGENTS.md"
  printf 'a seed agent\n' > "$n/agents/x.md.bak-20260306-000000"
  printf 'a checkout fact\n' > "$n/docs/graph/nodes/api.md.bak-20260306-000000"
  python3 "$AUDIT" "$p" "$s" --date=20260306 >"$RW/c5.out" 2>&1 && rc=0 || rc=$?
  grep -q "backups audited: 1 " "$RW/c5.out" \
    || { echo "backups inside a vendored seed checkout were counted: $(flat "$RW/c5.out")"; return 1; }
  [ "$rc" -eq 0 ] || { echo "the plant's own clean backup must audit exit 0 (got $rc): $(flat "$RW/c5.out")"; return 1; }
}

# -- GL: the graft ledger ------------------------------------------------------
# A synthetic seed repository with three tagged releases, and a plant stamped at
# the second. Each seed file is set so that one class is the only right answer:
#   file                        v1.0.0   v1.1.0 (base)  v1.2.0 (seed)   plant
#   protocols/ff.md             ff1      ff2            ff3             ff2            FAST-FORWARD
#   protocols/ff2.md            gg1      gg2            gg3             gg2            FAST-FORWARD
#   protocols/keep.md           k1       k1             k1              k1 + plant     KEEP-PLANT
#   protocols/merge.md          m1       m1             m1 + seed       m1 + plant     MERGE
#   protocols/current.md        c1       c1             c1              c1             CURRENT
#   core/method/moved.md        v1       v1             v2              v2             CURRENT
#   protocols/new.md            -        -              n1              -              SEED-NEW
#   agents/harvested.md         h1       h1             h1 + plant + s  h1 + plant     HARVESTED
#   agents/deleted.md           d1 d2 d3 d1 d2 d3       d1 d2 d3 + p + s d1 d3 + p     MERGE
# agents/deleted.md: the plant deleted d2 the seed still carries; adopting the
# seed would bring d2 back, so it is MERGE (GL-b2), not HARVESTED (GL-b).
# docs/graph/nodes/own.md is the plant's own node: no row. Byte-equal files at
# v1.1.0: ff.md, ff2.md, current.md (3); at v1.2.0: current.md, moved.md (2);
# at v1.0.0: current.md, moved.md (2). So content lineage finds v1.1.0, from 3.
GL_SEED="$RW/glseed"; GL_PLANT="$RW/glplant"
gl_release() {  # $1 version; the files are written by the caller
  printf '{"name": "cypress", "version": "%s"}\n' "$1" > "$GL_SEED/manifest.json"
  sgit -C "$GL_SEED" add -A && sgit -C "$GL_SEED" commit -q -m "release $1" && sgit -C "$GL_SEED" tag "v$1"
}
gl_fixture() {
  [ -f "$RW/gl.ready" ] && return 0
  local s="$GL_SEED" p="$GL_PLANT"
  mkdir -p "$s/protocols" "$s/core/method" "$s/agents"
  sgit -C "$s" init -q || { echo "fixture: git init failed"; return 1; }
  printf 'ff1\n' > "$s/protocols/ff.md"; printf 'gg1\n' > "$s/protocols/ff2.md"
  printf 'k1\n' > "$s/protocols/keep.md"; printf 'm1\n' > "$s/protocols/merge.md"
  printf 'c1\n' > "$s/protocols/current.md"; printf 'v1\n' > "$s/core/method/moved.md"
  printf 'h1\n' > "$s/agents/harvested.md"
  printf 'd1\nd2\nd3\n' > "$s/agents/deleted.md"
  gl_release 1.0.0 || { echo "fixture: release 1.0.0 failed"; return 1; }
  printf 'ff2\n' > "$s/protocols/ff.md"; printf 'gg2\n' > "$s/protocols/ff2.md"
  gl_release 1.1.0 || { echo "fixture: release 1.1.0 failed"; return 1; }
  # the plant, as the v1.1.0 install left it, then edited by the plant
  mkdir -p "$p/.cypress" "$p/docs/graph/protocols" "$p/docs/graph/method" "$p/docs/graph/agents" "$p/docs/graph/nodes"
  printf '{"seed": "cypress", "version": "1.1.0", "tools": "claude-code"}\n' > "$p/.cypress/seed.json"
  for f in ff ff2 keep merge current; do cp "$s/protocols/$f.md" "$p/docs/graph/protocols/$f.md"; done
  cp "$s/agents/harvested.md" "$p/docs/graph/agents/harvested.md"
  printf 'd1\nd3\na plant line the seed later harvests\n' > "$p/docs/graph/agents/deleted.md"
  printf 'k1\na plant rule\n' > "$p/docs/graph/protocols/keep.md"
  printf 'm1\na plant merge line\n' > "$p/docs/graph/protocols/merge.md"
  printf 'h1\na plant addition\n' > "$p/docs/graph/agents/harvested.md"
  printf 'v2\n' > "$p/docs/graph/method/moved.md"
  printf -- '---\nid: subsystem.own\n---\n# own\n' > "$p/docs/graph/nodes/own.md"
  # v1.2.0: the seed moves on, and harvests the plant's addition
  printf 'ff3\n' > "$s/protocols/ff.md"; printf 'gg3\n' > "$s/protocols/ff2.md"
  printf 'm1\na seed merge line\n' > "$s/protocols/merge.md"
  printf 'v2\n' > "$s/core/method/moved.md"; printf 'n1\n' > "$s/protocols/new.md"
  printf 'h1\na plant addition\na later seed line\n' > "$s/agents/harvested.md"
  printf 'd1\nd2\nd3\na plant line the seed later harvests\na later seed line\n' > "$s/agents/deleted.md"
  gl_release 1.2.0 || { echo "fixture: release 1.2.0 failed"; return 1; }
  touch "$RW/gl.ready"
}
gl_need() { [ -f "$LEDGER" ] || { echo "tools/graft-ledger.py does not exist"; return 1; }; }
# the one class on the one row that names a file (its plant path, or its seed path)
gl_class_of() {  # $1 output file, $2 plant path, $3 seed path
  python3 - "$1" "$2" "$3" <<'PY'
import re, sys
text = open(sys.argv[1]).read().splitlines()
want = {sys.argv[2], sys.argv[3]}
classes = re.compile(r"(?<![A-Z-])(FAST-FORWARD|KEEP-PLANT|MERGE|CURRENT|SEED-NEW|HARVESTED)(?![A-Z-])")
rows = [l for l in text if want & set(re.split(r"[\s|,`]+", l))]
if len(rows) != 1:
    print(f"{len(rows)} rows name {sys.argv[2]}"); sys.exit(1)
found = classes.findall(rows[0])
if len(found) != 1:
    print(f"the row for {sys.argv[2]} carries {len(found)} classes: {rows[0]!r}"); sys.exit(1)
print(found[0])
PY
}

case_ledger_classifies_three_ways() {
  local rc got want row path seedpath
  gl_need || return 1; gl_fixture || return 1
  python3 "$LEDGER" "$GL_PLANT" "$GL_SEED" >"$RW/gla.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "graft-ledger.py exited $rc: $(flat "$RW/gla.out")"; return 1; }
  for row in \
      "docs/graph/protocols/ff.md protocols/ff.md FAST-FORWARD" \
      "docs/graph/protocols/ff2.md protocols/ff2.md FAST-FORWARD" \
      "docs/graph/protocols/keep.md protocols/keep.md KEEP-PLANT" \
      "docs/graph/protocols/merge.md protocols/merge.md MERGE" \
      "docs/graph/protocols/current.md protocols/current.md CURRENT" \
      "docs/graph/method/moved.md core/method/moved.md CURRENT" \
      "docs/graph/protocols/new.md protocols/new.md SEED-NEW" \
      "docs/graph/agents/harvested.md agents/harvested.md HARVESTED" \
      "docs/graph/agents/deleted.md agents/deleted.md MERGE"; do
    set -- $row; path="$1"; seedpath="$2"; want="$3"
    got="$(gl_class_of "$RW/gla.out" "$path" "$seedpath")" || { echo "$got: $(flat "$RW/gla.out")"; return 1; }
    [ "$got" = "$want" ] || { echo "$path classed $got, want $want: $(flat "$RW/gla.out")"; return 1; }
  done
  ! grep -q "nodes/own\.md" "$RW/gla.out" || { echo "the plant's own node got a machinery row: $(flat "$RW/gla.out")"; return 1; }
}

case_ledger_base_from_tag() {
  local rc
  gl_need || return 1; gl_fixture || return 1
  python3 "$LEDGER" "$GL_PLANT" "$GL_SEED" --base >"$RW/glc.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "graft-ledger.py --base exited $rc: $(flat "$RW/glc.out")"; return 1; }
  grep -q "v1\.1\.0" "$RW/glc.out" || { echo "--base did not print the stamped version's tag v1.1.0: $(flat "$RW/glc.out")"; return 1; }
  grep -qi "tag" "$RW/glc.out" && ! grep -qi "inferred" "$RW/glc.out" \
    || { echo "--base did not say the base came from the tag: $(flat "$RW/glc.out")"; return 1; }
}

case_ledger_batched_history() {
  gl_need || return 1; gl_fixture || return 1
  python3 - "$LEDGER" "$GL_SEED" "$GL_PLANT" <<'PY'
from pathlib import Path
import runpy, subprocess, sys
from unittest.mock import patch

ledger = runpy.run_path(sys.argv[1])
seed, plant = map(Path, sys.argv[2:])
commits = ledger['git'](seed, 'rev-list', 'HEAD').split()
# Jump across revisions in both directions. The added file disappears
# and returns. An equal pair has an empty diff and still needs a row.
order = [commits[0], commits[2], commits[2], commits[1], commits[0]]
paths = {'manifest.json', 'protocols/new.md', 'protocols/ff.md'}
slow = ledger['Blobs'](seed)
expected = [{p: oid for p, oid in slow.tree(c).items() if p in paths} for c in order]
fast = ledger['Blobs'](seed)
assert list(ledger['lineage_trees'](fast, order, paths)) == expected
assert len(fast._trees) == 1, 'unexpected full scan per revision'
with patch.object(subprocess, 'check_output', return_value=b'truncated'):
    assert list(ledger['lineage_trees'](slow, order, paths)) == expected
# One unchanged file ties all three revisions. Prefer the stamp, else newest.
pairs = {'docs/graph/protocols/current.md': 'protocols/current.md'}
infer = ledger['infer_base']
assert infer(plant, pairs, fast, '1.1.0') == (commits[1], 1, 1, 3, True, True)
assert infer(plant, pairs, fast, '0.1.0') == (commits[0], 1, 1, 3, False, False)
PY
}
case_ledger_base_inferred_by_lineage() {
  local rc s="$RW/glseed-untagged" want other
  gl_need || return 1; gl_fixture || return 1
  rm -rf "$s"; cp -R "$GL_SEED" "$s"
  sgit -C "$s" tag -d v1.1.0 >/dev/null || { echo "fixture: could not delete the tag in the copy"; return 1; }
  want="$(sgit -C "$s" rev-parse 'HEAD~1')"
  python3 "$LEDGER" "$GL_PLANT" "$s" --base >"$RW/gld.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "graft-ledger.py --base with the tag gone exited $rc: $(flat "$RW/gld.out")"; return 1; }
  python3 - "$RW/gld.out" "$want" "$(sgit -C "$s" rev-parse HEAD)" "$(sgit -C "$s" rev-parse 'HEAD~2')" <<'PY' || return 1
import re, sys
out = open(sys.argv[1]).read()
want, others = sys.argv[2], sys.argv[3:]
hexes = set(re.findall(r"\b[0-9a-f]{7,40}\b", out))
if not any(want.startswith(h) for h in hexes):
    print(f"the commit content lineage finds ({want[:12]}) is not printed: {out!r}"); sys.exit(1)
if any(o.startswith(h) for h in hexes for o in others):
    print(f"another release's commit is printed as the base: {out!r}"); sys.exit(1)
if not re.search(r"\binferred\b", out, re.I):
    print(f"the base is not said to be inferred: {out!r}"); sys.exit(1)
if not any(re.search(r"\b3\b", l) and re.search(r"match", l, re.I) for l in out.splitlines()):
    print(f"the number of files that matched (3) is not printed on a line about matching: {out!r}"); sys.exit(1)
PY
  # GL-e's negative arm, held here where its input is made: a base inferred
  # while the stamped version is in the history is not called a lower bound.
  ! grep -qi "lower bound" "$RW/gld.out" \
    || { echo "a base inferred where the stamped version is in the history is called a lower bound: $(flat "$RW/gld.out")"; return 1; }
}

# GL-f: an adapter file the seed added since the base, which the plant lacks,
# gets a SEED-NEW row when the plant carries the directory it is placed in;
# an adapter whose directory the plant lacks gets no row.
case_ledger_new_adapter_file_is_seed_new() {
  local s="$RW/adseed" p="$RW/adplant" rc
  gl_need || return 1
  rm -rf "$s" "$p"; mkdir -p "$s/protocols" "$s/integrations/claude-code" "$p/.cypress" "$p/docs/graph/protocols" "$p/.claude"
  printf 'x1\n' > "$s/protocols/x.md"; printf 'route\n' > "$s/integrations/claude-code/route-hook.py"
  printf '{"name": "cypress", "version": "1.0.0"}\n' > "$s/manifest.json"
  sgit -C "$s" init -q && sgit -C "$s" add -A && sgit -C "$s" commit -q -m base && sgit -C "$s" tag v1.0.0 \
    || { echo "fixture: the adapter seed could not be committed"; return 1; }
  printf 'resume\n' > "$s/integrations/claude-code/resume-hook.py"
  printf '{"name": "cypress", "version": "1.1.0"}\n' > "$s/manifest.json"
  sgit -C "$s" add -A && sgit -C "$s" commit -q -m next || { echo "fixture: second commit failed"; return 1; }
  printf '{"seed": "cypress", "version": "1.0.0", "tools": "claude-code"}\n' > "$p/.cypress/seed.json"
  cp "$s/protocols/x.md" "$p/docs/graph/protocols/x.md"
  printf 'route\n' > "$p/.claude/route-hook.py"
  python3 "$LEDGER" "$p" "$s" >"$RW/ad.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "graft-ledger.py exited $rc: $(flat "$RW/ad.out")"; return 1; }
  grep -Eq '^  SEED-NEW +\.claude/resume-hook\.py  <- integrations/claude-code/resume-hook\.py$' "$RW/ad.out" \
    || { echo "the new adapter file .claude/resume-hook.py has no SEED-NEW row: $(flat "$RW/ad.out")"; return 1; }
  ! grep -q '\.github/hooks/\|\.prime/' "$RW/ad.out" \
    || { echo "an adapter whose directory the plant lacks got a row: $(flat "$RW/ad.out")"; return 1; }
}

case_ledger_codex_hook_provenance() {
  local s="$RW/codex-seed" p="$RW/codex-plant" b="$RW/codex-base"
  mkdir -p "$s/protocols" "$s/integrations/codex" "$s/integrations/claude-code" \
    "$b/integrations/claude-code" "$p/docs/graph" "$p/.codex" "$p/.cypress"
  printf '{"version": "2.0.0"}\n' > "$s/manifest.json"
  printf 'route core\n' > "$s/integrations/claude-code/route-hook.py"
  cp "$s/integrations/claude-code/route-hook.py" "$b/integrations/claude-code/route-hook.py"
  printf '{\n  "command": "python3 -I -B .codex/hook.py"\n}\n' > "$s/integrations/codex/hooks.json"
  printf 'personal config\n' > "$p/.codex/config.toml"
  printf '{"version": "1.0.0", "tools": "claude-code"}\n' > "$p/.cypress/seed.json"
  python3 "$LEDGER" "$p" "$s" --base-dir "$b" > "$RW/codex-ledger.out" || return 1
  if grep -Fq '.codex/' "$RW/codex-ledger.out"; then cat "$RW/codex-ledger.out"; return 1; fi
  printf '{"version": "1.0.0", "tools": "codex"}\n' > "$p/.cypress/seed.json"
  python3 "$LEDGER" "$p" "$s" --base-dir "$b" > "$RW/codex-ledger.out" || return 1
  grep -Eq '^  SEED-NEW +\.codex/route-hook\.py  <- integrations/claude-code/route-hook\.py$' "$RW/codex-ledger.out" \
    && grep -Eq '^  SEED-NEW +\.codex/hooks\.json  <- integrations/codex/hooks\.json$' "$RW/codex-ledger.out" \
    || { cat "$RW/codex-ledger.out"; return 1; }
  mkdir -p "$b/integrations/codex"
  cp "$s/integrations/codex/hooks.json" "$b/integrations/codex/hooks.json"
  sed 's/python3 -I -B/python3.14 -I -B/' "$s/integrations/codex/hooks.json" > "$p/.codex/hooks.json"
  printf 'route core\nplant edit\n' > "$p/.codex/route-hook.py"
  python3 "$LEDGER" "$p" "$s" --base-dir "$b" > "$RW/codex-ledger.out" || return 1
  grep -Eq '^  KEEP-PLANT +\.codex/route-hook\.py  <- integrations/claude-code/route-hook\.py$' "$RW/codex-ledger.out" \
    && grep -Eq '^  CURRENT +\.codex/hooks\.json  <- integrations/codex/hooks\.json$' "$RW/codex-ledger.out" \
    || { cat "$RW/codex-ledger.out"; return 1; }
}

# -- GR: the graft run driver ---------------------------------------------------
# A plant installed from this seed, then edited so a graft has mechanical work:
# a stale grill-lint.py, a graph-lint.py whose KIND_PREFIX the plant set, a
# seed protocol node deleted (the installer re-creates it), and a plant node of
# its own. It is a Git repository, so the checksum covers .git as well. The
# stage for a normal run is a SIBLING whose name extends the plant's, so a
# refusal that compared path strings by prefix would refuse it.
GR="$RW/gr"; GR_PLANT="$GR/zephyrplant"; GR_STAGE="$GR/zephyrplant-stage"
gr_need() { [ -f "$RUN" ] || { echo "tools/graft-run.py does not exist"; return 1; }; }
gr_sum() {  # a checksum of every entry under $1, .git included, symlinks not followed
  python3 - "$1" <<'PY'
import hashlib, os, sys
root, h = sys.argv[1], hashlib.sha256()
for d, dirs, files in os.walk(root, followlinks=False):
    dirs.sort()
    for n in sorted(dirs + files):
        p = os.path.join(d, n); rel = os.path.relpath(p, root)
        if os.path.islink(p):
            h.update(b"L" + rel.encode() + b"\0" + os.readlink(p).encode() + b"\0")
        elif os.path.isfile(p):
            h.update(b"F" + rel.encode() + b"\0" + open(p, "rb").read() + b"\0")
        else:
            h.update(b"D" + rel.encode() + b"\0")
print(h.hexdigest())
PY
}
gr_fixture() {
  [ -f "$GR/ready" ] && return 0
  if [ -n "$group_file" ]; then
    # Only GR tests the original plant itself. The other arms already
    # make private copies of GR_PLANT before changing anything.
    if [ "${group_file##*/}" = GR ]; then
      cp -a "$gr_base" "$GR"
    else
      mkdir -p "$GR" && touch "$GR/ready"
    fi
    return
  fi
  local p="$GR_PLANT"
  mkdir -p "$p"
  bash "$ROOT/install.sh" claude-code --project-dir "$p" >"$GR/fixture-install.log" 2>&1 \
    || { echo "fixture: install.sh into the synthetic plant failed: $(tail -3 "$GR/fixture-install.log" | tr '\n' ' ')"; return 1; }
  grep -v waves "$KG/grill-lint.py" > "$p/docs/graph/grill-lint.py"
  sed -e 's/^KIND_PREFIX = {}$/KIND_PREFIX = {"operator": "op."}/' "$KG/graph-lint.py" > "$p/docs/graph/graph-lint.py"
  grep -qx 'KIND_PREFIX = {"operator": "op."}' "$p/docs/graph/graph-lint.py" \
    || { echo "fixture: the seed's graph-lint.py no longer carries KIND_PREFIX = {}"; return 1; }
  [ -f "$p/docs/graph/protocols/brainstorm.md" ] || { echo "fixture: no docs/graph/protocols/brainstorm.md placed"; return 1; }
  rm -f "$p/docs/graph/protocols/brainstorm.md"
  mkdir -p "$p/docs/graph/nodes"
  printf -- '---\nid: subsystem.quokka-ledger\nkind: subsystem\n---\n# Quokka ledger\n' \
    > "$p/docs/graph/nodes/subsystem.quokka-ledger.md"
  # a version with no tag, so graft-ledger infers the base by lineage (GR-h)
  python3 -c 'import json,sys; f=sys.argv[1]; d=json.load(open(f)); d["version"]="0.0.0"; open(f,"w").write(json.dumps(d, indent=2)+"\n")' "$p/.cypress/seed.json"
  sgit -C "$p" init -q && sgit -C "$p" add -A && sgit -C "$p" commit -q -m plant \
    || { echo "fixture: the synthetic plant could not be committed"; return 1; }
  gr_sum "$p" > "$GR/sum.before"
  touch "$GR/ready"
}
if [ "${1:-}" = __base ]; then
  gr_fixture
  mv "$GR" "$2"
  exit 0
elif [ -n "$group_file" ]; then
  gr_base="$3"
  [ -f "$gr_base/ready" ] || fail "missing GR fixture"
  if [ "${group_file##*/}" != GR ]; then GR_PLANT="$gr_base/zephyrplant"; fi
fi
gr_run_once() {  # one run for GR-b..GR-f; stdout and stderr kept apart
  [ -f "$GR/run.rc" ] && return 0
  python3 "$RUN" "$GR_PLANT" "$ROOT" --stage "$GR_STAGE" >"$GR/run.out" 2>"$GR/run.err" && echo 0 >"$GR/run.rc" || echo $? >"$GR/run.rc"
  gr_sum "$GR_PLANT" > "$GR/sum.after"
}
gr_copy() {  # the plant copy inside the stage: the directory holding the plant's own node
  find "$GR_STAGE" -path '*/docs/graph/nodes/subsystem.quokka-ledger.md' 2>/dev/null | head -1 | sed 's#/docs/graph/nodes/subsystem.quokka-ledger.md$##'
}

case_run_refuses_stage_inside_plant() {
  local rc before
  gr_need || return 1; gr_fixture || return 1
  before="$(cat "$GR/sum.before")"
  python3 "$RUN" "$GR_PLANT" "$ROOT" --stage "$GR_PLANT/.graft-stage" >"$GR/a1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 2 ] || { echo "a stage inside the plant exited $rc, want 2: $(flat "$GR/a1.out")"; return 1; }
  grep -qi "inside" "$GR/a1.out" || { echo "the refusal does not say the stage is inside the plant: $(flat "$GR/a1.out")"; return 1; }
  [ ! -e "$GR_PLANT/.graft-stage" ] && [ "$(gr_sum "$GR_PLANT")" = "$before" ] \
    || { echo "a refused run wrote into the plant"; return 1; }
  # a stage path that reaches the plant through a symlink is inside it too
  ln -s "$GR_PLANT" "$GR/plant-link"
  python3 "$RUN" "$GR_PLANT" "$ROOT" --stage "$GR/plant-link/stage" >"$GR/a2.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 2 ] || { echo "a stage reaching the plant through a symlink exited $rc, want 2: $(flat "$GR/a2.out")"; return 1; }
  [ ! -e "$GR_PLANT/stage" ] && [ "$(gr_sum "$GR_PLANT")" = "$before" ] \
    || { echo "a refused run (symlinked stage) wrote into the plant"; return 1; }
}

case_run_leaves_plant_byte_identical() {
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  [ "$(cat "$GR/run.rc")" != 2 ] || { echo "a stage outside the plant (a sibling whose name extends the plant's) was refused: $(flat "$GR/run.err")"; return 1; }
  [ -d "$GR_STAGE" ] || { echo "the run made no stage at $GR_STAGE: $(flat "$GR/run.err")"; return 1; }
  cmp -s "$GR/sum.before" "$GR/sum.after" || { echo "the plant tree (.git included) changed during the run"; return 1; }
}

case_run_stage_holds_installed_copy_and_log() {
  local c
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  c="$(gr_copy)"
  [ -n "$c" ] || { echo "no copy of the plant (its node subsystem.quokka-ledger.md) in the stage: $(flat "$GR/run.err")"; return 1; }
  cmp -s "$c/docs/graph/protocols/brainstorm.md" "$ROOT/protocols/brainstorm.md" \
    || { echo "the installer did not run in the stage copy: docs/graph/protocols/brainstorm.md was not re-placed"; return 1; }
  grep -rlq '^\[seed\] done\.' "$GR_STAGE" 2>/dev/null \
    || { echo "no captured install log (the installer's '[seed] done.' line) in the stage"; return 1; }
}

case_run_reconciles_three_engines() {
  local c e pairs
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  c="$(gr_copy)"; [ -n "$c" ] || { echo "no copy of the plant in the stage"; return 1; }
  pairs=()
  for e in graph-lint.py spec-lint.py grill-lint.py; do pairs+=("--engine=$c/docs/graph/$e:$KG/$e"); done
  python3 "$AUDIT" "$c" "$ROOT" "${pairs[@]}" >"$GR/d.out" 2>&1 || true
  [ "$(grep -c "graph engine: current" "$GR/d.out")" -eq 3 ] \
    || { echo "the three engines in the stage are not all current: $(grep "graph engine" "$GR/d.out" | tr '\n' ' ')"; return 1; }
  grep -qx 'KIND_PREFIX = {"operator": "op."}' "$c/docs/graph/graph-lint.py" \
    || { echo "the plant's KIND_PREFIX was not preserved by the reconcile"; return 1; }
}

case_run_derives_tokens_from_plant() {
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  python3 - "$GR/run.out" <<'PY' || return 1
import re, sys
out = open(sys.argv[1]).read()
m = re.findall(r"--tokens[= ]([^\s]+)", out)
if not m:
    print(f"no --tokens list printed: {out[-600:]!r}"); sys.exit(1)
toks = {t.strip("'\"").lower() for x in m for t in x.split(",")}
miss = [w for w, alts in (("the plant's name", {"zephyrplant"}),
                          ("a node id", {"subsystem.quokka-ledger", "quokka-ledger"}),
                          ("the stamp's seed name", {"cypress"}))
        if not toks & alts]
if miss:
    print(f"the --tokens list lacks {', '.join(miss)}: {sorted(toks)}"); sys.exit(1)
PY
}

case_run_prints_gate_table() {
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  python3 - "$GR/run.out" "$ROOT/protocols/graft.md" <<'PY' || return 1
import re, sys
out = [l for l in open(sys.argv[1]).read().splitlines() if l.strip()]
gates = []
for l in open(sys.argv[2]).read().splitlines():
    m = re.match(r"\| `(graft\.gate\.[a-z-]+)` \|.*\| (hard|soft|detective|judgment) \|\s*$", l)
    if m:
        gates.append(m.groups())
if len(gates) < 10:
    print(f"fixture: only {len(gates)} gate rows parsed from protocols/graft.md"); sys.exit(1)
tail = out[-len(gates):]
if len(tail) < len(gates):
    print(f"stdout has {len(out)} lines, fewer than the {len(gates)} gate rows"); sys.exit(1)
for (gid, cls), line in zip(gates, tail):
    if not line.strip().startswith(gid + ":"):
        print(f"stdout does not end with the gate table in its order: want {gid!r}, got {line!r}"); sys.exit(1)
    rest = line.strip()[len(gid) + 1:].strip()
    if cls == "judgment":
        if not re.search(r"not run", rest, re.I) or rest.startswith("PASS"):
            print(f"judgment gate {gid} is not marked as not run by the tool: {line!r}"); sys.exit(1)
    elif not re.match(r"(PASS|BLOCK|N-A)\b", rest):
        print(f"mechanical gate {gid} carries no PASS / BLOCK / N-A: {line!r}"); sys.exit(1)
PY
}

# GR-j: graft.gate.routes names `install.sh <host> --check`, which runs each
# wired context hook (SPEC-0001 CHECK_EXECUTES_EACH_WIRED_HOOK); the rehearsal
# runs it once per host in the stamp's tools and says so in the routes row.
case_run_routes_runs_hook_check() {
  local row
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  row="$(grep -E '^graft\.gate\.routes:' "$GR/run.out" || true)"
  [ -n "$row" ] || { echo "no graft.gate.routes row in the gate table: $(tail -5 "$GR/run.out" | tr '\n' ' ')"; return 1; }
  echo "$row" | grep -Eq 'claude-code --check exit 0, [1-9][0-9]* hook\(s\) ran, 0 failed' \
    || { echo "the routes row does not report the hook check for claude-code: $row"; return 1; }
}

# X469 and X493 share two graft-run arms, each run once: every arm's plant
# carries both the retired seed protocol (X469) and the plan with an unpressed
# `expensive` §6 row (X493), so one run answers both cases. The two fixtures
# touch different gates (graft.gate.routes reads graph-lint, graft.gate.plans
# reads grill-lint), and each case asserts only its own row.
#   dup: the protocol repeats rule.toolcraft; the plant's grill-lint predates
#        the press rule (X469's duplicate arm, X493's raised arm)
#   own: a fact-key of its own; the seed's grill-lint (both cases' control)
xr_run() {  # xr_run <dup|own> -> $GR/xr-<arm>/{zephyrplant,stage,run.out,run.err,lint.out,copy}
  local d="$GR/xr-$1" p c owns
  [ -f "$d/done" ] && return 0
  case "$1" in dup) owns=rule.toolcraft ;; own) owns=toolcraft.retired-procedure ;; esac
  rm -rf "$d"; p="$d/zephyrplant"
  mkdir -p "$d" && cp -a "$GR_PLANT" "$p"
  rm -f "$p/.cypress/recreated-nodes.txt"
  printf -- '---\nid: protocol.toolcraft\ntier: 2\nkind: protocol\norigin: seed\ntitle: toolcraft, a protocol the seed folded into skill.toolcraft\nowns:\n  - %s\nrequires:\nload_when:\n  - "retired toolcraft protocol"\nest_tokens: 60\n---\n# toolcraft\n\nA seed protocol whose rules moved into skill.toolcraft.\n' \
    "$owns" > "$p/docs/graph/protocols/toolcraft.md"
  printf '# grill\n\n## 6. Decisions Made\n| Decision | Evidence | Reversibility |\n|---|---|---|\n| Ship one signed bundle | build config | expensive after go-live |\n' \
    > "$p/docs/graph/plans/grill.md"
  # X497: a crosscut with no trust: field and a trust: true one that claims no path
  printf -- '---\nid: crosscut.privacy\nkind: crosscut\n---\n# Privacy\n' > "$p/docs/graph/nodes/crosscut.privacy.md"
  printf -- '---\nid: crosscut.gate\nkind: crosscut\ntrust: true\n---\n# Gate\n' > "$p/docs/graph/nodes/crosscut.gate.md"
  if [ "$1" = dup ]; then
    python3 - "$KG/grill-lint.py" "$p/docs/graph/grill-lint.py" <<'PY'
import sys
s = open(sys.argv[1]).read(); a = "    if 6 in secs:\n        pressed"
assert s.count(a) == 1, "the seed's grill-lint press block moved"
open(sys.argv[2], "w").write(s.replace(a, "    if False:\n        pressed"))
PY
  else
    cp "$KG/grill-lint.py" "$p/docs/graph/grill-lint.py"
  fi
  sgit -C "$p" add -A && sgit -C "$p" commit -q -m "a retired seed protocol and a plan with an expensive decision" \
    || { echo "fixture: the $1 plant could not be committed"; return 1; }
  python3 "$RUN" "$p" "$ROOT" --stage "$d/stage" >"$d/run.out" 2>"$d/run.err" || true
  c="$(find "$d/stage" -path '*/docs/graph/nodes/subsystem.quokka-ledger.md' 2>/dev/null | head -1 | sed 's#/docs/graph/nodes/subsystem.quokka-ledger.md$##')"
  [ -n "$c" ] || { echo "fixture: no plant copy in the $1 stage: $(flat "$d/run.err")"; return 1; }
  echo "$c" > "$d/copy"
  ( cd "$c" && python3 docs/graph/graph-lint.py ) >"$d/lint.out" 2>&1 || true
  touch "$d/done"
}

# X469, SPEC-0001 GRAFT_RUN_TIES_LINT_ERRORS_TO_RETIRED_NODES: a plant keeps an
# origin: seed protocol the seed folded into skills/toolcraft. When its owns:
# repeats rule.toolcraft, the stage copy's graph-lint fails on the duplicate
# fact-key; the routes row stays BLOCK, names the node RETIRED and ties the one
# error to it. With a fact-key of its own the row carries no clause.
case_run_ties_lint_errors_to_retired_nodes() {
  local node=docs/graph/protocols/toolcraft.md d row n c
  gr_need || return 1; gr_fixture || return 1
  [ ! -e "$ROOT/protocols/toolcraft.md" ] && [ -f "$ROOT/skills/toolcraft/SKILL.md" ] \
    && grep -q '^  - rule.toolcraft$' "$ROOT/skills/toolcraft/SKILL.md" \
    || { echo "fixture: the seed ships protocols/toolcraft.md, or skills/toolcraft no longer owns rule.toolcraft"; return 1; }
  # the duplicate arm
  xr_run dup || return 1
  d="$GR/xr-dup"; c="$(cat "$d/copy")"
  n="$(grep -E '^[[:space:]]*✗' "$d/lint.out" | grep -cE '(^|[^A-Za-z0-9._-])protocol\.toolcraft([^A-Za-z0-9._-]|$)' || true)"
  [ "$n" -eq 1 ] || { echo "fixture: the stage copy's graph-lint has $n error line(s) naming protocol.toolcraft, want 1: $(flat "$d/lint.out")"; return 1; }
  row="$(grep -E '^graft\.gate\.routes:' "$d/run.out" || true)"
  [ -n "$row" ] || { echo "no graft.gate.routes row: $(tail -5 "$d/run.out" | tr '\n' ' ')"; return 1; }
  echo "$row" | grep -Eq '^graft\.gate\.routes:[[:space:]]*BLOCK' \
    || { echo "the routes row is not BLOCK over a graph-lint error: $row"; return 1; }
  echo "$row" | grep -Eq "[0-9]+ RETIRED entr(y|ies) \\([^)]*$node" \
    || { echo "the routes row does not name $node among the RETIRED entries: $row"; return 1; }
  echo "$row" | grep -qF '1 graph-lint error(s) name a RETIRED node (protocol.toolcraft): each clears when the steward deletes that node by name, migration (d)' \
    || { echo "the routes row carries no RETIRED_LINT_CLAUSE with protocol.toolcraft and 1: $row"; return 1; }
  [ -f "$d/zephyrplant/$node" ] && [ -f "$c/$node" ] \
    || { echo "the run deleted $node from the plant or the stage copy"; return 1; }
  # the arm without the duplicate
  xr_run own || return 1
  d="$GR/xr-own"
  grep -E '^[[:space:]]*✗' "$d/lint.out" | grep -q 'protocol\.toolcraft' \
    && { echo "fixture: graph-lint still names protocol.toolcraft without the duplicate: $(flat "$d/lint.out")"; return 1; }
  row="$(grep -E '^graft\.gate\.routes:' "$d/run.out" || true)"
  echo "$row" | grep -q 'name a RETIRED node' \
    && { echo "the routes row carries RETIRED_LINT_CLAUSE with no lint error naming the node: $row"; return 1; }
  [ -f "$d/zephyrplant/$node" ] || { echo "the run deleted $node from the plant"; return 1; }
}

# X493, SPEC-0001 GRAFT_RUN_NAMES_PLAN_DEFECTS_THE_UPGRADE_RAISES: the plant's
# engine predates the press rule and its plan has an unpressed `expensive` §6
# row. graft.gate.plans is BLOCK and names that row; the defects the plan
# already had under the plant's engine are counted, not named. Control: with
# the seed's own engine before the graft nothing is raised and the row passes.
case_run_names_plan_defects_the_upgrade_raises() {
  local row
  gr_need || return 1; gr_fixture || return 1
  xr_run dup || return 1
  row="$(grep -E '^graft\.gate\.plans:' "$GR/xr-dup/run.out" || true)"
  [ -n "$row" ] || { echo "no graft.gate.plans row in the gate table: $(tail -5 "$GR/xr-dup/run.out" | tr '\n' ' ')"; return 1; }
  echo "$row" | grep -Eq '^graft\.gate\.plans:[[:space:]]*BLOCK — 1 plan defect\(s\)' \
    || { echo "the plans row is not BLOCK with one raised defect: $row"; return 1; }
  echo "$row" | grep -qF 'grill-lint.py: §6: `Ship one signed bundle` (expensive after go-live) has no press verdict' \
    || { echo "the plans row does not name the unpressed expensive row: $row"; return 1; }
  echo "$row" | grep -Eq '[1-9][0-9]* defect\(s\) the plant.s plans already had, not gated' \
    || { echo "the plans row does not count the defects the plan already had: $row"; return 1; }
  # control: the same plan under the seed's own engine before the graft
  xr_run own || return 1
  row="$(grep -E '^graft\.gate\.plans:' "$GR/xr-own/run.out" || true)"
  echo "$row" | grep -Eq '^graft\.gate\.plans:[[:space:]]*PASS' \
    || { echo "with no defect raised by the upgrade the plans row must PASS: $row"; return 1; }
}

# X497, SPEC-0005 TRUST_MARKER_IS_SETTLED: graft-run prints the trust markers
# the copy leaves unsettled as judgment items before the gate table: the
# crosscut with no trust: field and the trust: true one that claims no path,
# each to go to the owner as a numbered decision.
case_run_lists_unsettled_trust_markers() {
  local out
  gr_need || return 1; gr_fixture || return 1
  xr_run own || return 1
  out="$GR/xr-own/run.out"
  # Uncommitted template changes add one independent migration review.
  local count=2
  if grep -q '^  Review applicability to existing records before handoff' "$out"; then count=3; fi
  grep -q "^Judgment items ($count;.*numbered decision" "$out" \
    || { echo "wrong numbered decision count for two trust items and any template review: $(flat "$out")"; return 1; }
  grep -q '^  trust: crosscut.privacy has no `trust:` field' "$out" \
    || { echo "the unset crosscut is not listed: $(flat "$out")"; return 1; }
  grep -q '^  trust: crosscut.gate is `trust: true` and claims no path' "$out" \
    || { echo "the pathless trust crosscut is not listed: $(flat "$out")"; return 1; }
  [ "$(grep -n '^Judgment items' "$out" | cut -d: -f1)" -lt "$(grep -n '^Integrity gate' "$out" | cut -d: -f1)" ] \
    || { echo "the judgment items do not come before the gate table"; return 1; }
}

case_run_exits_1_when_a_gate_blocks() {
  # the fixture deletes a seed node the install re-creates, so the gate table holds a BLOCK.
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  grep -Eq '^[[:space:]]*graft\.gate\.[a-z-]+:[[:space:]]*BLOCK' "$GR/run.out" \
    || { echo "fixture: no gate row of the run says BLOCK: $(tail -5 "$GR/run.out" | tr '\n' ' ')"; return 1; }
  [ "$(cat "$GR/run.rc")" = 1 ] \
    || { echo "a run whose gate table holds a BLOCK exited $(cat "$GR/run.rc"), want 1"; return 1; }
}

case_run_passes_inferred_base_to_audit() {
  # the fixture plant is stamped 0.0.0 (no tag), so graft-ledger infers the base.
  gr_need || return 1; gr_fixture || return 1; gr_run_once
  python3 - "$GR/run.out" <<'PY' || return 1
import re, sys
out = open(sys.argv[1]).read()
m = re.search(r"base: ([0-9a-f]{7,64}) \(inferred", out)
if not m:
    print(f"fixture: the run did not print a base inferred by content lineage: {out[:600]!r}"); sys.exit(1)
rev = m.group(1)
audit = [l for l in out.splitlines() if l.startswith("audit: --date=")]
if len(audit) != 1:
    print(f"fixture: want one `audit: --date=` line, got {len(audit)}: {out[:600]!r}"); sys.exit(1)
b = re.search(r"--base=([0-9A-Za-z._/-]+)", audit[0])
if not b or not (rev.startswith(b.group(1)) or b.group(1).startswith(rev)):
    print(f"the inferred base {rev[:12]} was not passed to graft-audit as --base: {audit[0]!r}"); sys.exit(1)
row = [l for l in out.splitlines() if l.strip().startswith("graft.gate.customization:")]
if not row or f"--base={b.group(1)}" not in row[0]:
    print(f"the customization gate row does not name --base={b.group(1)}: {row!r}"); sys.exit(1)
PY
}

# ---- round 8.0.0: three reported graft-tool defects, reproduced first -------
# GL-e: a stamp older than the seed history the checkout retains. GR-i: a stamp
# with no `tools`. GA-K1: a file the graft record kept, overwritten afterwards.

# GL-e: the seed history starts at 1.1.0; the plant is a pristine 1.0.0 install.
# Content lineage finds 1.1.0 (x.md matches only there), so ff.md, untouched by
# the plant, would read as MERGE. The base is a lower bound and says so, and a
# directory copy of 1.0.0 given as --base-dir is the real base.
case_ledger_base_predates_history() {
  local s="$RW/gleseed" p="$RW/gleplant" b="$RW/glebase" rc row got
  gl_need || return 1
  rm -rf "$s" "$p" "$b"; mkdir -p "$s/protocols" "$p/docs/graph/protocols" "$p/.cypress" "$b/protocols"
  sgit -C "$s" init -q || { echo "fixture: git init failed"; return 1; }
  printf 'ff2\n' > "$s/protocols/ff.md"; printf 'x1\n' > "$s/protocols/x.md"; printf 'c1\n' > "$s/protocols/c.md"
  printf '{"version": "1.1.0"}\n' > "$s/manifest.json"
  sgit -C "$s" add -A && sgit -C "$s" commit -q -m r110 || { echo "fixture: commit failed"; return 1; }
  printf 'ff3\n' > "$s/protocols/ff.md"; printf 'x2\n' > "$s/protocols/x.md"
  printf '{"version": "1.2.0"}\n' > "$s/manifest.json"
  sgit -C "$s" add -A && sgit -C "$s" commit -q -m r120 || { echo "fixture: commit failed"; return 1; }
  printf '{"seed": "cypress", "version": "1.0.0", "tools": "claude-code"}\n' > "$p/.cypress/seed.json"
  printf 'ff1\n' > "$p/docs/graph/protocols/ff.md"; printf 'x1\n' > "$p/docs/graph/protocols/x.md"
  printf 'c1\n' > "$p/docs/graph/protocols/c.md"
  cp "$p"/docs/graph/protocols/*.md "$b/protocols/"; printf '{"version": "1.0.0"}\n' > "$b/manifest.json"
  python3 "$LEDGER" "$p" "$s" >"$RW/gle1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "graft-ledger.py exited $rc: $(flat "$RW/gle1.out")"; return 1; }
  grep -qi "lower bound" "$RW/gle1.out" && grep -q -- "--base-dir" "$RW/gle1.out" \
    || { echo "an inferred base for a stamp no seed commit carries is not called a lower bound with --base-dir offered: $(flat "$RW/gle1.out")"; return 1; }
  python3 "$LEDGER" "$p" "$s" --base-dir "$b" >"$RW/gle2.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "graft-ledger.py --base-dir exited $rc: $(flat "$RW/gle2.out")"; return 1; }
  grep -q "^base: .*$b" "$RW/gle2.out" || { echo "--base-dir is not printed as the base: $(flat "$RW/gle2.out")"; return 1; }
  for row in "docs/graph/protocols/ff.md protocols/ff.md FAST-FORWARD" \
             "docs/graph/protocols/x.md protocols/x.md FAST-FORWARD" \
             "docs/graph/protocols/c.md protocols/c.md CURRENT"; do
    set -- $row
    got="$(gl_class_of "$RW/gle2.out" "$1" "$2")" || { echo "$got: $(flat "$RW/gle2.out")"; return 1; }
    [ "$got" = "$3" ] || { echo "$1 classed $got against --base-dir, want $3: $(flat "$RW/gle2.out")"; return 1; }
  done
}

# GR-i: a stamp with no `tools` is answered by the projections the plant
# carries: the run names the adapters it inferred and the flag that confirms
# them, writes nothing, and the confirmed run installs those adapters.
case_run_infers_adapters_for_old_stamp() {
  local p="$GR/oldstamp" st="$GR/oldstamp-stage" rc
  gr_need || return 1; gr_fixture || return 1
  rm -rf "$p" "$st" "$st-2"; cp -R "$GR_PLANT" "$p"
  python3 - "$p/.cypress/seed.json" <<'PY' || { echo "fixture: could not strip tools from the stamp"; return 1; }
import json, sys
f = sys.argv[1]; d = json.load(open(f)); d.pop("tools", None); open(f, "w").write(json.dumps(d, indent=2) + "\n")
PY
  python3 "$RUN" "$p" "$ROOT" --stage "$st" >"$GR/i1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "an unconfirmed old stamp exited $rc, want 1: $(flat "$GR/i1.out")"; return 1; }
  grep -q "claude-code" "$GR/i1.out" && grep -q -- "--tools" "$GR/i1.out" \
    || { echo "the run did not name the inferred adapter claude-code and the --tools confirmation: $(flat "$GR/i1.out")"; return 1; }
  ! grep -qi "by hand" "$GR/i1.out" || { echo "the run still refuses and sends the steward to work by hand: $(flat "$GR/i1.out")"; return 1; }
  [ ! -e "$st" ] || [ -z "$(ls -A "$st")" ] || { echo "an unconfirmed run wrote into the stage"; return 1; }
  python3 "$RUN" "$p" "$ROOT" --stage "$st-2" --tools=claude-code >"$GR/i2.out" 2>&1 && rc=0 || rc=$?
  grep -q "^install: install.sh claude-code" "$GR/i2.out" \
    || { echo "the confirmed run did not install claude-code (exit $rc): $(head -12 "$GR/i2.out" | tr '\n' ' ')"; return 1; }
}

# GA-K1: the record's newest graft entry lists a merged and a kept file. A
# later plain install put the seed's bytes back over the merged one, so its
# plant delta is gone. --record finds it, fails, and passes once it is back.
case_audit_record_kept_delta_lost() {
  local s="$RW/k1seed" p="$RW/k1plant" rc
  rm -rf "$s" "$p"; mkdir -p "$s/protocols" "$s/core/method" "$p/docs/graph/protocols" "$p/docs/graph/method"
  printf 'seed m\n' > "$s/protocols/merged.md"; printf 'seed k\n' > "$s/core/method/kept.md"
  printf 'seed o\n' > "$s/protocols/old.md"
  cp "$s/protocols/merged.md" "$p/docs/graph/protocols/merged.md"     # overwritten after the merge
  printf 'seed k\na plant rule\n' > "$p/docs/graph/method/kept.md"
  cp "$s/protocols/old.md" "$p/docs/graph/protocols/old.md"           # an older graft's entry only
  mkdir -p "$s/integrations/claude-code" "$p/.claude"
  echo '{}' > "$s/integrations/claude-code/settings.json"
  echo '{"hooks": {}}' > "$p/.claude/settings.json"
  cat > "$p/docs/graph/changelog.md" <<'MD'
# Graft — synthetic — seed 1.0.0 → 1.1.0 — 2026-01-02

## Merged (holistic re-integration; steward-ratified)
- `protocols/old.md` — kept: an old section — gained: nothing

# Graft — synthetic — seed 1.1.0 → 1.2.0 — 2026-03-04

## Merged (holistic re-integration; steward-ratified)
- `protocols/merged.md` — kept: the plant's section — gained: the seed's step

## Kept as the plant's (divergence preserved) → harvest candidates
- `./.claude/settings.json` — retained local hooks
- `method/kept.md` — the plant's version stands; raised upstream because: a rule
MD
  python3 "$AUDIT" "$p" "$s" --record "$p/docs/graph/changelog.md" >"$RW/k1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "a merged file carrying the seed's bytes exited $rc, want 1: $(flat "$RW/k1.out")"; return 1; }
  grep -E "LOST.*docs/graph/protocols/merged\.md" "$RW/k1.out" >/dev/null \
    || { echo "the lost delta of protocols/merged.md is not named LOST: $(flat "$RW/k1.out")"; return 1; }
  ! grep -E "LOST.*(kept|old)\.md" "$RW/k1.out" >/dev/null \
    || { echo "a file that still carries its delta, or one only an older entry lists, is named LOST: $(flat "$RW/k1.out")"; return 1; }
  printf 'seed m\nthe plant section\n' > "$p/docs/graph/protocols/merged.md"
  python3 "$AUDIT" "$p" "$s" --record "$p/docs/graph/changelog.md" >"$RW/k1b.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "with every delta present the re-check exited $rc, want 0: $(flat "$RW/k1b.out")"; return 1; }
}

# GA-K2..K4 share one seed and plant: protocols/old.md still carries its delta,
# protocols/merged.md was overwritten with the seed's bytes after the graft.
k_fixture() {
  local s="$RW/kseed" p="$RW/kplant"
  rm -rf "$s" "$p"; mkdir -p "$s/protocols" "$p/docs/graph/protocols"
  printf 'seed m\n' > "$s/protocols/merged.md"; printf 'seed o\n' > "$s/protocols/old.md"
  cp "$s/protocols/merged.md" "$p/docs/graph/protocols/merged.md"
  printf 'seed o\nan old plant rule\n' > "$p/docs/graph/protocols/old.md"
}

# GA-K2: an older graft wrote the template's heading; the newest graft wrote
# its heading date-first and in lower case. The newest entry is the later
# date's, whatever the heading's case or the word's position in it.
case_audit_record_date_first_heading() {
  local p="$RW/kplant" rc
  k_fixture
  cat > "$p/docs/graph/changelog.md" <<'MD'
# Graft — synthetic — seed 1.0.0 → 1.1.0 — 2026-01-02

## Merged (holistic re-integration; steward-ratified)
- `protocols/old.md` — kept: an old section — gained: nothing

# 2026-03-04 — graft: seed 1.1.0 → 1.2.0

## Merged (holistic re-integration; steward-ratified)
- `protocols/merged.md` — kept: the plant's section — gained: the seed's step
MD
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k2.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "a date-first lower-case graft heading was not read as the newest entry (exit $rc, want 1): $(flat "$RW/k2.out")"; return 1; }
  grep -E "LOST.*docs/graph/protocols/merged\.md" "$RW/k2.out" >/dev/null \
    || { echo "the newest entry's lost file is not named LOST: $(flat "$RW/k2.out")"; return 1; }
}

# GA-K3: the newest entry lists its files as bold-label bullets, the label and
# the paths on one line, not under a `## Merged` heading.
case_audit_record_bold_label_bullets() {
  local p="$RW/kplant" rc
  k_fixture
  cat > "$p/docs/graph/changelog.md" <<'MD'
## Grafted from seed 1.1.0 to 1.2.0 (2026-03-04)

- **Merged (holistic re-integration):** `docs/graph/protocols/merged.md`, `docs/graph/protocols/old.md`
- **Fast-forwarded:** `protocols/other.md`
MD
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k3.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "bold-label bullets were not read as the entry's merged files (exit $rc, want 1): $(flat "$RW/k3.out")"; return 1; }
  grep -E "LOST.*docs/graph/protocols/merged\.md" "$RW/k3.out" >/dev/null \
    && grep -E "KEPT.*docs/graph/protocols/old\.md" "$RW/k3.out" >/dev/null \
    || { echo "both paths on the label line are not each checked (merged LOST, old KEPT): $(flat "$RW/k3.out")"; return 1; }
  ! grep -q "other\.md" "$RW/k3.out" \
    || { echo "a fast-forwarded file was checked for a plant delta: $(flat "$RW/k3.out")"; return 1; }
}

# GA-K4: the newest entry carries a Merged label the audit cannot read a file
# from: zero listed files is nothing re-checked, and fails closed. An entry that
# declares its sections empty (`- none`) is a stated fact and passes.
case_audit_record_zero_files_fails_closed() {
  local p="$RW/kplant" rc
  k_fixture
  cat > "$p/docs/graph/changelog.md" <<'MD'
# Graft — synthetic — seed 1.1.0 → 1.2.0 — 2026-03-04

Merged: the two protocol files, by hand, keeping the plant's sections.
MD
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k4.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "an entry whose merged files parse to zero exited $rc, want 1: $(flat "$RW/k4.out")"; return 1; }
  grep -q "NO-PATH" "$RW/k4.out" \
    || { echo "the zero-file entry is not named NO-PATH: $(flat "$RW/k4.out")"; return 1; }
  cat > "$p/docs/graph/changelog.md" <<'MD'
# Graft — synthetic — seed 1.1.0 → 1.2.0 — 2026-03-04

## Merged (holistic re-integration; steward-ratified)
- none

## Kept as the plant's (divergence preserved) → harvest candidates
- none
MD
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k4b.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "an entry declaring no merged or kept file exited $rc, want 0: $(flat "$RW/k4b.out")"; return 1; }
}

# -- GK: a graft over a plant that edited seed machinery -----------------------
# A copy of this seed, tagged at its own version, is the base; a plant installed
# from it edits four method nodes; the seed copy then advances. The ledger reads:
#   method/vcs-posture.md          plant line                  KEEP-PLANT
#   method/engineering-posture.md  plant line (an always_loads node) KEEP-PLANT
#   method/tiers.md                plant line; seed line       MERGE, not merged
#   method/delegation.md           seed + plant line; seed line  MERGE, merged
#   method/zz-fixture.md           the seed's new node         SEED-NEW
GK="$RW/gk"; GK_SEED="$GK/seed"; GK_PLANT="$GK/plant"
gk_fixture() {
  [ -f "$GK/ready" ] && return 0
  local v m
  rm -rf "$GK"; mkdir -p "$GK_SEED" "$GK_PLANT"
  python3 - "$ROOT" "$GK_SEED" <<'PY2' || { echo "fixture: the seed copy failed"; return 1; }
import os, shutil, subprocess, sys
src, dst = sys.argv[1:3]
out = subprocess.run(["git", "-C", src, "ls-files", "-co", "--exclude-standard", "-z"],
                     capture_output=True, check=True).stdout
for rel in filter(None, out.decode().split("\0")):
    s = os.path.join(src, rel)
    if os.path.isfile(s) and not os.path.islink(s):
        d = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(d), exist_ok=True)
        shutil.copy2(s, d)
PY2
  v="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$GK_SEED/manifest.json")"
  sgit -C "$GK_SEED" init -q && sgit -C "$GK_SEED" add -A && sgit -C "$GK_SEED" commit -q -m base \
    && sgit -C "$GK_SEED" tag "v$v" || { echo "fixture: the seed copy could not be committed"; return 1; }
  bash "$GK_SEED/install.sh" claude-code --project-dir "$GK_PLANT" >"$GK/install.log" 2>&1 \
    || { echo "fixture: install.sh into the GK plant failed: $(tail -3 "$GK/install.log" | tr '\n' ' ')"; return 1; }
  m="$GK_PLANT/docs/graph/method"
  printf 'A plant rule kept here.\n' >> "$m/vcs-posture.md"
  printf 'A plant posture rule.\n' >> "$m/engineering-posture.md"
  printf 'A plant tier rule.\n' >> "$m/tiers.md"
  printf 'A seed delegation line.\nA plant delegation line.\n' >> "$m/delegation.md"
  sgit -C "$GK_PLANT" init -q && sgit -C "$GK_PLANT" add -A && sgit -C "$GK_PLANT" commit -q -m plant \
    || { echo "fixture: the GK plant could not be committed"; return 1; }
  printf 'A seed tier line.\n' >> "$GK_SEED/core/method/tiers.md"
  printf 'A seed delegation line.\n' >> "$GK_SEED/core/method/delegation.md"
  printf -- '---\nid: method.zz-fixture\nkind: method\norigin: seed\nowns:\n  - zz-fixture.rule\nload_when:\n  - "zz fixture"\nest_tokens: 20\nprevents: a test fixture only\n---\n# zz fixture\n' \
    > "$GK_SEED/core/method/zz-fixture.md"
  sgit -C "$GK_SEED" add -A && sgit -C "$GK_SEED" commit -q -m advance \
    || { echo "fixture: the seed copy's advance could not be committed"; return 1; }
  python3 "$RUN" "$GK_PLANT" "$GK_SEED" --stage "$GK/stage" >"$GK/run.out" 2>"$GK/run.err" || true
  touch "$GK/ready"
}

# X500: the install leaves each file the plant diverged on as the plant's, and
# the kept-deltas row blocks on a MERGE that does not yet carry the seed's lines.
case_run_keeps_diverged_machinery() {
  local c="$GK/stage/plant" f row
  gr_need || return 1; gk_fixture || return 1
  [ -d "$c/docs/graph" ] || { echo "no stage copy at $c: $(flat "$GK/run.err")"; return 1; }
  for f in vcs-posture engineering-posture tiers delegation; do
    cmp -s "$GK_PLANT/docs/graph/method/$f.md" "$c/docs/graph/method/$f.md" \
      || { echo "the install replaced the plant's diverged method/$f.md"; return 1; }
  done
  grep -q '^A plant posture rule\.$' "$c/.claude/agents/02-implementer.md" \
    || { echo "the composed implementer does not carry the plant's kept engineering-posture"; return 1; }
  row="$(grep -E '^graft\.gate\.kept-deltas:' "$GK/run.out" || true)"
  echo "$row" | grep -Eq '^graft\.gate\.kept-deltas: BLOCK' && echo "$row" | grep -q 'docs/graph/method/tiers\.md' \
    || { echo "the kept-deltas row does not BLOCK on the unmerged MERGE method/tiers.md: $row"; return 1; }
  ! echo "$row" | grep -Eq 'method/(delegation|vcs-posture|engineering-posture)\.md' \
    || { echo "the kept-deltas row names a merged or kept file: $row"; return 1; }
}

# X499: a node new in the seed is placed for the first time, not re-created.
case_run_recreated_excludes_seed_new() {
  local row
  gr_need || return 1; gk_fixture || return 1
  grep -Eq '^  SEED-NEW +docs/graph/method/zz-fixture\.md ' "$GK/stage/graft-run-logs/ledger.txt" \
    || { echo "fixture: the ledger has no SEED-NEW row for method/zz-fixture.md: $(flat "$GK/stage/graft-run-logs/ledger.txt")"; return 1; }
  row="$(grep -E '^graft\.gate\.recreated-nodes:' "$GK/run.out" || true)"
  [ -n "$row" ] || { echo "no recreated-nodes row: $(tail -5 "$GK/run.out" | tr '\n' ' ')"; return 1; }
  echo "$row" | grep -Eq '^graft\.gate\.recreated-nodes: PASS' && ! echo "$row" | grep -q 'zz-fixture' \
    || { echo "a SEED-NEW node is reported re-created: $row"; return 1; }
}

collect_case GA-C1 case_audit_base_identical_is_delta "a backup byte-identical to the seed at --base is DELTA; without --base it stays CUSTOMIZED"
collect_case GA-C2 case_audit_engine_signal_survives "an engine backup whose signal lines survive in the current engine is not CUSTOMIZED"
collect_case X390 case_audit_plant_agent_projection "EVERY_BACKUP_IS_CLASSIFIABLE: GA-C3: a plant-owned node's agent, skill (X391) and Copilot (X392) projection backups are classified, exit 0"
collect_case GA-C4 case_audit_skips_nested_plant_copy "backups under a nested .cypress/seed.json directory are not counted"
collect_case GA-C5 case_audit_skips_nested_seed_checkout "backups under a vendored seed checkout (manifest, installer, kernel) are not counted"
collect_case GA-codex case_audit_codex_provenance "Codex native and frozen backups map to their graph or seed sources, and only the exact composed adaptation is exempt"
collect_case GL-a case_ledger_classifies_three_ways "the ledger prints one class per seed-owned machinery file (HARVESTED, a plant deletion MERGE)"
collect_case GL-c case_ledger_base_from_tag "--base prints the stamped version's tag, from the tag"
collect_case GL-batch case_ledger_batched_history "batched lineage agrees with full trees, falls back on malformed data and keeps tie rules"
collect_case GL-d case_ledger_base_inferred_by_lineage "--base with no tag prints the lineage commit, its match count, inferred"
collect_case GR-a case_run_refuses_stage_inside_plant "a stage inside the plant is refused, exit 2, nothing written"
collect_case GR-b case_run_leaves_plant_byte_identical "the plant tree is byte-identical after a run"
collect_case GR-c case_run_stage_holds_installed_copy_and_log "the stage holds an installed copy of the plant and the install log"
collect_case GR-d case_run_reconciles_three_engines "the three engines in the stage are reconciled"
collect_case GR-e case_run_derives_tokens_from_plant "the --tokens list is derived from the plant"
collect_case GR-f case_run_prints_gate_table "stdout ends with the Phase 7 gate table"
collect_case GR-g case_run_exits_1_when_a_gate_blocks "a run whose gate table holds a BLOCK exits 1"
collect_case GR-j case_run_routes_runs_hook_check "graft.gate.routes runs install.sh <host> --check, the hook check, once per recorded host"
collect_case X469 case_run_ties_lint_errors_to_retired_nodes "GRAFT_RUN_TIES_LINT_ERRORS_TO_RETIRED_NODES: GR-k: a retired seed protocol that repeats a seed fact-key: routes BLOCK, named RETIRED, its lint error tied to it"
collect_case X493 case_run_names_plan_defects_the_upgrade_raises "GRAFT_RUN_NAMES_PLAN_DEFECTS_THE_UPGRADE_RAISES: graft.gate.plans BLOCKs on a defect only the upgraded engine raises, names it, counts the rest; PASS when nothing is raised"
collect_case X497 case_run_lists_unsettled_trust_markers "TRUST_MARKER_IS_SETTLED: graft-run lists a crosscut with no trust: field and a pathless trust: true crosscut as judgment items, before the gate table"
collect_case GR-h case_run_passes_inferred_base_to_audit "an inferred base is passed to graft-audit as --base"
collect_case GL-e case_ledger_base_predates_history "a stamp older than the retained history: the inferred base is a lower bound, --base-dir gives the real one"
collect_case GR-i case_run_infers_adapters_for_old_stamp "a stamp with no tools: adapters inferred from the projections, confirmed with --tools"
collect_case GA-K1 case_audit_record_kept_delta_lost "--record: a merged or kept file that lost its plant delta fails the graft"
collect_case GA-K2 case_audit_record_date_first_heading "--record: the newest entry is the latest-dated heading naming graft, in any case or position"
collect_case GA-K3 case_audit_record_bold_label_bullets "--record: bold-label bullets list the merged files, every path on the line checked"
collect_case GA-K4 case_audit_record_zero_files_fails_closed "--record: an entry that parses to zero files fails closed; a declared none passes"
collect_case X499 case_run_recreated_excludes_seed_new "GRAFT_RUN_RECREATED_LEAVES_OUT_SEED_NEW: graft.gate.recreated-nodes leaves out the ledger's SEED-NEW nodes, which no plant ever carried"
collect_case X500 case_run_keeps_diverged_machinery "INSTALL_KEEPS_DIVERGED_MACHINERY: a graft rehearsal leaves each KEEP-PLANT and MERGE file the plant's, composes from the kept node, and blocks on a MERGE that lacks the seed's lines"
collect_case GL-f case_ledger_new_adapter_file_is_seed_new "an adapter file the seed added, in a directory the plant carries, is SEED-NEW; an adapter directory the plant lacks gets no row"
collect_case GL-codex case_ledger_codex_hook_provenance "a configured .codex directory alone adds no ledger rows, and shared hook cores are new placements at a frozen Codex base"

case_graft_record_shapes() {
  python3 -IB "$ROOT/tests/helpers/graft_shapes.py"
}
collect_case GR-shapes case_graft_record_shapes "GRAFT_RECONCILES_RECORD_SHAPES: reviewed conversion, unchanged project decisions, incompatible forms and failing readers"

case_graft_plan_and_index() {
  python3 -IB - "$ROOT" "$TMP" <<'PY'
import json
from pathlib import Path
import runpy
import subprocess
import sys

tools = Path(sys.argv[1]) / 'tools'
plant = Path(sys.argv[2]).resolve() / 'records'
graph = plant / 'docs/graph'
backup = plant.parent / 'originals'
shapes = runpy.run_path(str(tools / 'graft-shapes.py'))

def put(rel, text):
    p = graph / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_bytes(text.encode())
    return p

def review(rc, *args):
    result = subprocess.run([sys.executable, '-IB', tools / 'graft-shapes.py', plant, '--json', *args],
                            capture_output=True, text=True)
    assert result.returncode == rc, (result.stderr, result.stdout[:1000])
    if rc != 2:
        return json.loads(result.stdout)

spec = put('specs/SPEC-0001-forms.md',
           '---\nstatus: draft\nstatus_date: 2026-03-22\n---\n# SPEC-0001\n## 0. Metadata\n- **Contract form:** kinds\n')
header = '| ID | Title | Owner | Status | Notes |\r\n|---|---|---|---|---|\r\n'
row = '| SPEC-0001 | implemented \\| forms | team |  implemented  | keep implemented |'
example = '~~~\r\n' + header + row + '\r\n~~~\r\n'
index = put('specs/index.md', example + header + row)
zero = '## 0. Metadata\r\n- Project: forms\r\n'
nine = ('## 9. Plan\r\n| 035d4 | [detail](plans/grill/leaf.md) |\r\n'
        '### Increment 2 — inline\r\n- Phase: prose\r\n- Depends on: none\r\n')
plan = put('plans/grill.md', zero + nine)
leaf = put('plans/grill/leaf.md', '### Increment 35d4 — old\n- Phase: RED, then GREEN\n- Depends on: none\n')
ledger = put('plans/spawns.jsonl', '{"role":"tester","task":"increment 35d4"}\n')
assert 'spawn_id' in subprocess.run([sys.executable, '-IB', tools / 'graft-shapes.py', plant],
                                    capture_output=True, text=True).stderr
ledger.write_text('{"spawn_id":"old","role":"tester","task":"increment 35d4"}\n')
original = {p: p.read_bytes() for p in (spec, index, plan, leaf, ledger)}
report = review(1)
assignments = runpy.run_path(str(tools / 'graft-assignments.py'))
assert report['assignments'] == assignments['summary'](plant)
notice = assignments['notice'](report['assignments'])
plain = subprocess.run([sys.executable, '-IB', tools / 'graft-shapes.py', plant], capture_output=True, text=True)
assert plain.returncode == 1 and notice and notice in plain.stdout
assert report == review(1) and report['approval']
assert all(p.read_bytes() == data for p, data in original.items())
assert {r['kind'] for r in report['records'] if r['action'] == 'migrate'} == {'plan', 'spec-index'}
assert '35d4' in next(r['reason'] for r in report['records'] if r['kind'] == 'plan')
try:
    shapes['check'](plant, plant.parent / 'shapes-before.json')
except ValueError as exc:
    assert all(s in str(exc) for s in ('graft-shapes.py', 'from 36', 'SPEC-0001 implemented -> draft'))
else:
    raise AssertionError('unreviewed migrations cleared rehearsal')
assert json.loads((plant.parent / 'shapes-before.json').read_text()) == report

opts = ['--apply', report['approval'], '--steward-ratified', '--backup-dir', backup]
for p, extra in [(index, b'  '), (leaf, b'new evidence\n'), (ledger, b'{}\n')]:
    p.write_bytes(original[p] + extra)
    review(2, *opts)
    assert not backup.exists() and p.read_bytes() == original[p] + extra
    p.write_bytes(original[p])
applied = review(0, *opts)
for p in (plan, index):
    assert (backup / p.relative_to(plant)).read_bytes() == original[p]
assert index.read_bytes() == (example + header + row.replace('  implemented  ', '  draft  ')).encode()
for label in (b'Design readiness', b'Build sheets'):
    assert plan.read_bytes().count(b'- ' + label + b': from 36\r\n') == 1
history = b'- Legacy increments: 35d4, 2\r\n'
assert plan.read_bytes().count(history) == 1
assert plan.read_bytes().endswith(nine.encode())
assert all(p.read_bytes() == original[p] for p in (spec, leaf, ledger))
assert not applied['approval'] and applied == shapes['check'](plant) == review(0)

# The first addition may be below both floors, even before 36 exists.
# Replay it on an old numeric-only graft with and without a governed row.
adopted = plan.read_bytes()
numeric = adopted.replace(history, b'')
anchor = b'### Increment 36\r\n- Phase: prose\r\n- Depends on: none\r\n'
sibling = ('### Increment 35d5\r\n- Phase: GREEN\r\n'
           '- Design: consequential — boundary\r\n- Files touched: src/parser.py\r\n'
           '- Spec contracts: none\r\n- Depends on: none\r\n').encode()

def drive(rc):
    run = subprocess.run([sys.executable, '-IB', tools / 'cycle.py', '--plan', plan, '--unit', 'u'],
                         capture_output=True, text=True, cwd=plant)
    assert run.returncode == rc, (run.stdout, run.stderr)
    return run.stdout + run.stderr

plan.write_bytes(numeric)
before, proposed = shapes['survey'](plant)[1]['docs/graph/plans/grill.md']
assert before == numeric == proposed.replace(history, b'', 1) and history in proposed
# An omitted dependency cannot grant an independent lane, even on a
# migrated plan. Give the floor tests below explicit roots.
plan.write_bytes(adopted + sibling.replace(b'- Depends on: none\r\n', b''))
assert 'dependency defects' in drive(2)
plan.write_bytes(numeric + sibling)
assert 'Legacy increments' in drive(2)
assert review(1)['approval']  # a reviewed list is required
for prefix, suffix in ((adopted, b''), (adopted, anchor), (adopted + anchor, b''), (numeric + anchor, b'')):
    plan.write_bytes(prefix + sibling + suffix)
    assert not shapes['check'](plant)['approval']
    out = drive(0)
    assert 'held: increment 35d5 — design readiness: build sheet:' in out, out
    assert 'held: increment 35d4 ' not in out
    for bad in (b'build', b'GREEN then RED'):
        plan.write_bytes(prefix + sibling.replace(b'GREEN', bad) + suffix)
        assert 'increment 35d5: invalid Phase:' in drive(2)
        report, changes = shapes['survey'](plant)
        assert not changes and any(r['action'] == 'block' and '35d5' in r['reason'] for r in report['records'])
plan.write_bytes(adopted)
assert leaf.read_bytes() == original[leaf] and review(0) == applied

# Extend only the seed hook under a ratified migration. A shared matcher,
# private command or unrelated permission cannot be widened or disclosed.
settings = plant / '.claude/settings.json'
settings.parent.mkdir()
seed_settings = json.loads((tools.parent / 'integrations/claude-code/settings.json').read_bytes())
group, = seed_settings['hooks']['PostToolUse']
original_hook = dict(group, matcher='Read|Skill')
local = {'hooks': {'PostToolUse': [original_hook]}, 'private': 'private-marker'}
settings.write_text(json.dumps(local))
hook = review(1)
assert hook['approval'] and 'private-marker' not in json.dumps(hook)
original_hook['hooks'].append({'type': 'command', 'command': 'keep-local'})
settings.write_text(json.dumps(local))
assert review(1)['approval'] is None
original_hook['hooks'].pop()
settings.write_text(json.dumps(local))
review(0, '--apply', hook['approval'], '--steward-ratified', '--backup-dir', plant.parent / 'matcher-backup')
assert json.loads(settings.read_text()) == dict(local, hooks={'PostToolUse': [group]})
assert review(0) == applied
settings.write_text(json.dumps(local).replace('python3 -S', 'python3.14 -S'))
assert review(1)['approval']
settings.unlink()
archive = put('specs/archive/specs/SPEC-0002-old.md', spec.read_text())
assert review(1)['approval'] is None
archive.unlink()

# Only the absent floor moves. A new plan's explicit floors stand.
plan.write_text(zero + '- Design readiness: from 36\r\n' + nine)
change = shapes['survey'](plant)[1]['docs/graph/plans/grill.md'][1]
assert change.replace(b'- Build sheets: from 36\r\n' + history, b'', 1) == plan.read_bytes()
leaf.write_text('### Increment 35d4 — valid\n- Phase: GREEN\n')
both = '- Design readiness: from 1\r\n- Build sheets: from 1\r\n'
plan.write_text(zero + both + nine)
assert not shapes['check'](plant)['approval']

def blocked(path, data):
    saved = path.read_bytes()
    path.write_bytes(data.encode())
    proposal, _ = shapes['survey'](plant)
    assert not proposal['approval'] and any(r['action'] == 'block' for r in proposal['records']), data
    assert path.read_bytes() == data.encode()
    path.write_bytes(saved)

blocked(leaf, '### Increment 35d4 — active\n- Phase: build\n')
blocked(plan, zero + '- Design readiness: from 0\r\n' + nine)
blocked(plan, zero + '- Build sheets: from 36\r\n' + nine)
blocked(plan, zero + '- Design readiness: from 36\r\n- Build sheets: from 35d4\r\n' + nine)
blocked(plan, zero + both + both + nine)
blocked(plan, zero + nine + '### Increment 02 — duplicate\r\n')
blocked(plan, zero + nine + '### Increment 50A — unreadable\r\n')
blocked(plan, zero + nine + '## 10. Notes\r\n### Increment 50 — misplaced\r\n')
blocked(plan, zero + nine + '| 50 | missing target |\r\n')
blocked(plan, zero + nine.replace('leaf.md)', 'leaf.md) or grill/other.md'))
blocked(plan, zero + nine.replace('leaf.md', 'missing.md'))
blocked(plan, zero + zero + nine)
blocked(index, header + row + '\r\n' + row)
blocked(index, header.replace('Owner', 'Status') + row)
blocked(index, header + row.replace('  implemented  ', ' implemented pending review '))
blocked(index, header + row.replace('SPEC-0001', 'SPEC-00010'))
blocked(index, header + row.replace('SPEC-0001', 'SPEC-0002'))
blocked(index, header + row.replace('team |', 'team | extra |'))
blocked(spec, spec.read_text().replace('status: draft', 'status: draft\nstatus: active'))
index.write_bytes(original[index])
put('specs/SPEC-0001-other.md', spec.read_text())
assert review(1)['approval'] is None
PY
}
collect_case GR-plan-index case_graft_plan_and_index "GRAFT_RECONCILES_RECORD_SHAPES: review only the status cell and forward floors, keep history and refuse ambiguity"

case_graft_ordinary_index_tables() {
  python3 -IB - "$ROOT" "$TMP" <<'PY'
from pathlib import Path
import runpy
import sys

tools = Path(sys.argv[1]) / 'tools'
plant = Path(sys.argv[2]).resolve() / 'tables'
graph = plant / 'docs/graph'
shapes = runpy.run_path(str(tools / 'graft-shapes.py'))

def put(rel, text):
    p = graph / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text)
    return p

spec = put('specs/SPEC-0001-a.md', '---\nstatus: active\nstatus_date: 2026-01-01\n---\n# SPEC-0001\n## 0. Metadata\n- **Owner:** x\n')
head = '| ID | Title | Status |\n|---|---|---|\n'
rel = 'docs/graph/specs/index.md'

def survey(text):
    put('specs/index.md', text)
    report, changes = shapes['survey'](plant)
    rows = {r['path']: r for r in report['records']}
    return rows[rel], changes.get(rel), rows

quiet = [head + row + '\n' for row in (
    '| [SPEC-0001](SPEC-0001-a.md) | A | active |', '| `SPEC-0001` | A | active |',
    '| **SPEC-0001** | A | Active |', '| SPEC-0001 | A | active (partial) |',
    '| SPEC-0001 | A | — |', '| SPEC-0002 | planned, no file yet | draft |',
    '| SPEC-0002 | planned | planned |', '| — | — | — |', '| | | |', '| TBD | later | |')]
quiet += ['| Spec | Status |\n|---|---|\n| [A](SPEC-0001-a.md) | active |\n',
          head + '| SPEC-0001 | A | active |\n\n## Supersession history\n\n' + head + '| SPEC-0001 | A | draft |\n',
          '## History\n\n' + head + '| SPEC-0001 | A | draft |\n\n## Catalog\n\n' + head + '| SPEC-0001 | A | active |\n',
          head + '| SPEC-0001 | A | active |\n\n## Reviews\n\n' + head + '| SPEC-0001 | A | draft |\n',
          '| ID | Title |\n|---|---|\n| SPEC-0001 | A |\n']
bad = []
for text in quiet:
    row, change, _ = survey(text)
    if row['action'] != 'retain' or change:
        bad.append((text.splitlines()[-1], row['action'], row['reason']))
assert not bad, bad
for cell, want in (('draft', 'active'), ('Draft', 'active'), ('**draft**', '**active**'), ('`draft`', '`active`')):
    row, change, _ = survey(head + f'| [SPEC-0001](SPEC-0001-a.md) | A | {cell} |\n')
    assert row['action'] == 'migrate' and change[1].decode().endswith(f'| A | {want} |\n'), (cell, row)
for text in (head + '| `SPEC-0001` | A | draft (partial) |\n', head + '| SPEC-0001 | A | wip |\n',
             head + '| SPEC-0002 | B | implemented |\n', head + '| SPEC-00010 | B | draft |\n',
             head + '| SPEC-0001 | A | active |\n| [SPEC-0001](SPEC-0001-a.md) | A | draft |\n'):
    row, change, _ = survey(text)
    assert row['action'] == 'block' and not change, (text, row)
# A blocked spec file is reported once, on the file. The index does not claim it is missing.
spec.write_text('---\nstatus: active\n---\n# SPEC-0001\n')
row, _, rows = survey(head + '| SPEC-0001 | A | active |\n')
assert rows['docs/graph/specs/SPEC-0001-a.md']['action'] == 'block' and row['action'] == 'retain', row
spec.unlink()
(graph / 'specs/index.md').unlink()

# A note that names an existing §9 row is not a second increment.
floors = '## 0. Metadata\n- Design readiness: from 1\n- Build sheets: from 1\n'
nine = '## 9. Plan\n### Increment 1 — a\n- Phase: RED\n'
for tail, want in (('## 15. Changelog\n### Increment 1 — retro notes\nWent well.\n', 'retain'),
                   ('## 15. Changelog\n### Increment 1 — rewrite\n- Phase: GREEN\n', 'block'),
                   ('## 10. Notes\n### Increment 50 — misplaced\n', 'block')):
    put('plans/grill.md', floors + nine + tail)
    report, _ = shapes['survey'](plant)
    row, = [r for r in report['records'] if r['kind'] == 'plan']
    assert row['action'] == want, (tail, row)

# The rehearsal names the backup the installer left beside a changed index.
run_tool = runpy.run_path(str(tools / 'graft-run.py'))
class Run:
    seed = tools.parent
verdict, why = run_tool['check_rootstock'](Run(), dict(
    audit=(0, '0 knowledge overwrite'), before={}, after={'docs/graph/index.md': ' M'}))
assert verdict == 'BLOCK' and 'no backup' not in why and 'index.md.bak-' in why, why
PY
}
collect_case GR-index-tables case_graft_ordinary_index_tables "GRAFT_RECONCILES_RECORD_SHAPES: ordinary index tables and plan notes pass, real disagreements block"

case_graft_composed_kernel() {
  set -e
  local p="$TMP/composed" ready="$ROOT/tools/graft-ready.py" old=v10.0.0
  mkdir -p "$p"
  printf '# Team rules\nKeep the change log.\n' >"$TMP/hub"
  cp "$TMP/hub" "$p/AGENTS.md"
  bash "$ROOT/install.sh" claude-code --kernel-mode compose --project-dir "$p" >"$TMP/compose.log" 2>&1
  cp "$p/CLAUDE.md" "$TMP/wanted"
  { printf '@AGENTS.md\n\n'; git -C "$ROOT" show "$old:core/AGENTS.md"; } >"$TMP/prior"
  cp "$TMP/prior" "$p/CLAUDE.md"
  python3 - "$p/.cypress/seed.json" "${old#v}" <<'PY'
import json, pathlib, sys
p = pathlib.Path(sys.argv[1])
p.write_text(json.dumps(dict(json.loads(p.read_bytes()), version=sys.argv[2])))
PY
  local run
  for run in first repeat; do
    bash "$ROOT/install.sh" claude-code --keep-diverged --project-dir "$p" >"$TMP/$run.log" 2>&1
    cmp "$TMP/hub" "$p/AGENTS.md"
    cmp "$TMP/wanted" "$p/CLAUDE.md"
    cmp "$TMP/prior" "$p"/CLAUDE.md.bak-*
    [ ! -e "$p/docs/graph/plans/adopted-instructions.md" ]
  done
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  # A previous partial graft may already have advanced the stamp.
  cp "$TMP/prior" "$p/CLAUDE.md"
  expect_rc 1 'CLAUDE.md' -- python3 "$ready" "$p" "$ROOT"
  bash "$ROOT/install.sh" claude-code --keep-diverged --project-dir "$p" >"$TMP/recover.log" 2>&1
  cmp "$TMP/wanted" "$p/CLAUDE.md"
  echo 'Local instructions belong to this team.' >>"$p/CLAUDE.md"
  cp "$p/CLAUDE.md" "$TMP/edited"
  bash "$ROOT/install.sh" claude-code --keep-diverged --project-dir "$p" >"$TMP/edited.log" 2>&1
  cmp "$TMP/edited" "$p/CLAUDE.md"
  cmp "$TMP/hub" "$p/AGENTS.md"
  [ ! -e "$p/docs/graph/plans/adopted-instructions.md" ]

  # A standing deviation covers the local rule, never an import of the
  # shared kernel itself. Reject the incompatible switch before any write.
  mkdir -p "$p/docs/graph/nodes"
  cat > "$p/docs/graph/nodes/deviation.release.md" <<'MD'
---
id: deviation.release
kind: deviation
status: standing
status_date: 2026-03-03
departs_from: kernel.body
ends_when: release freeze ends
---
Keep the team rule.
MD
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  gr_sum "$p" > "$TMP/composed.before"
  expect_rc 1 'self-import' -- bash "$ROOT/install.sh" claude-code --kernel-mode replace --keep-diverged --project-dir "$p"
  gr_sum "$p" > "$TMP/composed.after"
  cmp "$TMP/composed.before" "$TMP/composed.after"
  grep -Eq '"kernel_mode"[[:space:]]*:[[:space:]]*"compose"' "$p/.cypress/seed.json"

  # Once the local edit is reconciled, replace can retire the hub normally.
  cp "$TMP/wanted" "$p/CLAUDE.md"
  bash "$ROOT/install.sh" claude-code --kernel-mode replace --keep-diverged --project-dir "$p" >"$TMP/replace.log" 2>&1
  cmp "$TMP/hub" "$p"/AGENTS.md.bak-*
  [ -f "$p/docs/graph/plans/adopted-instructions.md" ]
  [ "$p/AGENTS.md" -ef "$p/CLAUDE.md" ]
  cmp "$ROOT/core/AGENTS.md" "$p/CLAUDE.md"
  if grep -q '"kernel_mode"' "$p/.cypress/seed.json"; then fail "replace retained the compose stamp"; fi
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  # Replay the broken layout left by older installers under a replace stamp.
  cp "$TMP/edited" "$p/CLAUDE.md"
  expect_rc 1 'self-import' -- python3 "$ready" "$p" "$ROOT"
  tail -n +3 "$TMP/edited" > "$p/CLAUDE.md"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
}
collect_case GL-compose case_graft_composed_kernel "compose mode advances pristine kernels and keeps authored instructions across repeated grafts"

case_graft_adopts_workflow() {
  set -e
  local p="$TMP/ready" g="$TMP/ready/docs/graph" ready="$ROOT/tools/graft-ready.py"
  local old=v10.0.0
  mkdir -p "$p"
  sgit -C "$p" init -q
  bash "$ROOT/install.sh" claude-code --project-dir "$p" >"$TMP/first.log" 2>&1
  grep -q 'GROW IN FULL' "$TMP/first.log"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  # A working hook can still print context with a missing or older router.
  # Check the graph and the independent Claude copy before adopting engines.
  local tool
  for tool in docs/graph/agent-lint.py .claude/agent-lint.py .claude/frontmatter.py; do
    mv "$p/$tool" "$TMP/router.saved"
    expect_rc 1 "$tool" -- python3 "$ready" "$p" "$ROOT"
    mv "$TMP/router.saved" "$p/$tool"
  done
  git -C "$ROOT" show "$old:integrations/claude-code/agent-lint.py" >"$TMP/old-router"
  echo '# Project routing note' >>"$TMP/old-router"
  cp "$TMP/old-router" "$g/agent-lint.py"
  expect_rc 1 'docs/graph/agent-lint.py' -- python3 "$ready" "$p" "$ROOT" --adopt-engines-from "$old"
  cmp "$TMP/old-router" "$g/agent-lint.py"
  cp "$p/.claude/agent-lint.py" "$g/agent-lint.py"
  # Losing an entire projection directory must fail just as losing one file does.
  local folder
  for folder in agents skills; do
    mv "$p/.claude/$folder" "$TMP/$folder.saved"
    expect_rc 1 ".claude/$folder" -- python3 "$ready" "$p" "$ROOT"
    [ ! -e "$p/.claude/$folder" ]
    mv "$TMP/$folder.saved" "$p/.claude/$folder"
  done
  # Reproduce the old behavior without depending on a release tag.
  # Keep SessionStart, Read and the matcher. Drop only the Bash observations.
  local hook="$p/.claude/compact-hook.py"
  sed 's/return shell_paths(data, cwd)/return []/' "$hook" > "$TMP/old-compact.py"
  if cmp -s "$hook" "$TMP/old-compact.py"; then
    echo "fixture: failed to remove Bash observation"
    return 1
  fi
  cp "$TMP/old-compact.py" "$hook"
  expect_rc 1 '.claude/compact-hook.py' -- python3 "$ready" "$p" "$ROOT"
  cmp "$hook" "$TMP/old-compact.py"
  cp "$ROOT/integrations/claude-code/compact-hook.py" "$hook"
  cp "$g/protocols/test-first.md" "$TMP/test-first.saved"
  rm "$g/protocols/test-first.md"
  expect_rc 1 'protocols/test-first.md' -- python3 "$ready" "$p" "$ROOT"
  cp "$TMP/test-first.saved" "$g/protocols/test-first.md"
  # A new stamp does not make a status in prose visible to the register.
  mkdir -p "$g/decisions"
  printf '# ADR-0001\n## Status\naccepted\n## Date\n2026-03-21\n' >"$g/decisions/adr-0001-legacy.md"
  expect_rc 1 'graft-shapes.py' -- python3 "$ready" "$p" "$ROOT"
  local digest
  digest="$(python3 "$ROOT/tools/graft-shapes.py" "$p" --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["approval"])')" || [ "$?" = 1 ]
  python3 "$ROOT/tools/graft-shapes.py" "$p" --apply "$digest" --steward-ratified --backup-dir "$TMP/record-backup"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  # Reproduce the gap after placement from an older plant. Keep a custom
  # layout, a project node, an execution record and the installation stamp.
  git -C "$ROOT" show "$old:templates/knowledge-graph/spec-lint.py" >"$g/spec-lint.py"
  python3 - "$g/spec-lint.py" <<'PY'
import re, sys
from pathlib import Path
p = Path(sys.argv[1])
s, n = re.subn(r"(?ms)^TEST_GLOBS = \[.*?^\]", 'TEST_GLOBS = ["checks/**/*.py"]', p.read_text())
assert n == 1
p.write_text(s)
PY
  cp "$g/spec-lint.py" "$TMP/old-reader"
  mkdir -p "$g/plans" "$g/nodes"
  echo '# Plant fact' >"$g/nodes/project.md"
  echo '{"spawn_id":"earlier"}' >"$g/plans/spawns.jsonl"
  bash "$ROOT/install.sh" claude-code --keep-diverged --project-dir "$p" >"$TMP/again.log" 2>&1
  grep -q 'Graft placement only' "$TMP/again.log"
  if grep -q 'GROW IN FULL' "$TMP/again.log"; then fail 'graft told to regrow'; fi
  cmp "$g/spec-lint.py" "$TMP/old-reader"
  expect_rc 1 'spec-lint.py' -- python3 "$ready" "$p" "$ROOT"
  # A local edit in the last engine must block the whole batch before writes.
  echo 'LOCAL = True' >>"$g/grill-lint.py"
  expect_rc 1 'local logic' -- python3 "$ready" "$p" "$ROOT" --adopt-engines-from "$old"
  cmp "$g/spec-lint.py" "$TMP/old-reader"
  grep -q '^LOCAL = True' "$g/grill-lint.py"
  cp "$KG/grill-lint.py" "$g/grill-lint.py"
  echo '# local recovery policy' >> "$hook"
  cp "$hook" "$TMP/custom-compact.py"
  expect_rc 1 '.claude/compact-hook.py' -- python3 "$ready" "$p" "$ROOT" --adopt-engines-from "$old"
  cmp "$hook" "$TMP/custom-compact.py"
  cmp "$g/spec-lint.py" "$TMP/old-reader"
  cp "$ROOT/integrations/claude-code/compact-hook.py" "$hook"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT" --adopt-engines-from "$old"
  cmp "$g"/spec-lint.py.bak-* "$TMP/old-reader"
  grep -Fxq 'TEST_GLOBS = ["checks/**/*.py"]' "$g/spec-lint.py"
  grep -Fxq '# Plant fact' "$g/nodes/project.md"
  grep -Fxq '{"spawn_id":"earlier"}' "$g/plans/spawns.jsonl"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT" --adopt-engines-from "$old"
  cmp "$g"/spec-lint.py.bak-* "$TMP/old-reader"
  echo '# stale' >>"$g/source-index.py"
  expect_rc 1 'source-index.py' -- python3 "$ready" "$p" "$ROOT"
  cp "$ROOT/tools/source-index.py" "$g/source-index.py"
  echo '# stale' >>"$p/.claude/agents/02-implementer.md"
  expect_rc 1 'workflow BLOCK' -- python3 "$ready" "$p" "$ROOT"
  return 0
}

collect_case GR-ready case_graft_adopts_workflow "GRAFT_ADOPTS_THE_INSTALLED_WORKFLOW: reconcile configured engines before handoff, refuse unknown logic, stale helpers and stale projections"

case_graft_partial_install() {
  set -e
  local p="$TMP/partial" st="$TMP/selected" lost="$TMP/unstamped" rc=0
  local view=.claude/skills/test-first/SKILL.md node=docs/graph/protocols/brainstorm.md
  mkdir "$p"
  sgit -C "$p" init -q
  bash "$ROOT/install.sh" claude-code prime-agent --project-dir "$p" >"$TMP/partial.log" 2>&1
  # Only Prime is being placed. Claude still belongs to the resulting install.
  mv "$p/$view" "$TMP/skill.saved"
  python3 "$RUN" "$p" "$ROOT" --stage "$st" --tools=prime-agent >"$st.log" 2>&1 || rc=$?
  [ "$rc" = 1 ]
  grep -q '^install: install.sh prime-agent --keep-diverged exited 0' "$st.log"
  [ ! -e "$st/partial/$view" ]
  grep -q '^graft.gate.workflow: BLOCK .*claude-code' "$st.log"
  grep -q '^graft.gate.projection-drift: BLOCK .*claude-code' "$st.log"
  grep -q 'test-first/SKILL.md' "$st/graft-run-logs/hook-check.txt"
  grep -q '^graft.gate.recreated-nodes: PASS' "$st.log"
  mv "$TMP/skill.saved" "$p/$view"

  # A clone can lose the stamp while retaining the graph and a deliberate deletion.
  mv "$p/.cypress/seed.json" "$TMP/stamp.saved"
  mv "$p/$node" "$TMP/node.saved"
  rc=0
  python3 "$RUN" "$p" "$ROOT" --stage "$lost" --tools=claude-code,prime-agent >"$lost.log" 2>&1 || rc=$?
  [ "$rc" = 1 ]
  grep -Fxq "$node" "$lost/partial/.cypress/recreated-nodes.txt"
  grep -q "^graft.gate.recreated-nodes: BLOCK .*$node" "$lost.log"
  grep -q '^graft.gate.workflow: PASS' "$lost.log"
  grep -q '^graft.gate.projection-drift: PASS' "$lost.log"
  [ ! -e "$p/$node" ] && [ ! -e "$p/.cypress/seed.json" ]
}
collect_case GR-partial case_graft_partial_install "a partial placement checks every recorded host and a missing stamp cannot hide a restored protocol"

case_graft_codex_workflow() {
  set -e
  local p="$TMP/codex-ready" ready="$ROOT/tools/graft-ready.py"
  mkdir -p "$p"
  sgit -C "$p" init -q
  bash "$ROOT/install.sh" codex --project-dir "$p" > "$TMP/codex-install.log" 2>&1 \
    || { tail -20 "$TMP/codex-install.log"; return 1; }
  python3 - "$p/.cypress/seed.json" <<'PY'
import json
import sys

stamp = json.load(open(sys.argv[1]))
assert stamp['agent_projections'] == [
    {'tool': 'codex', 'path': '.codex/agents/{name}.toml', 'verbatim': False}
], stamp
PY
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT"
  cp "$p/.codex/agents/implementer.toml" "$TMP/codex-implementer.toml"
  printf '# stale\n' >> "$p/.codex/agents/implementer.toml"
  expect_rc 1 'workflow BLOCK' -- python3 "$ready" "$p" "$ROOT"
  cp "$TMP/codex-implementer.toml" "$p/.codex/agents/implementer.toml"
  cp "$p/.codex/hooks.json" "$TMP/codex-hooks.json"
  printf '{}\n' > "$p/.codex/hooks.json"
  expect_rc 1 'Codex hooks:' -- python3 "$ready" "$p" "$ROOT"
  cp "$TMP/codex-hooks.json" "$p/.codex/hooks.json"

  # With a pre-tools stamp, recognize both generations of Codex and require
  # the owner to confirm before writing the rehearsal stage.
  printf '{"seed": "cypress"}\n' > "$p/.cypress/seed.json"
  expect_rc 1 'confirm by running again with --tools=codex' -- \
    python3 "$RUN" "$p" "$ROOT" --stage "$TMP/native-stage"
  [ ! -e "$TMP/native-stage" ]
  mv "$p/.codex/agents" "$TMP/native-agents"
  mkdir "$p/.codex/agents"
  cp "$p/docs/graph/agents/02-implementer.md" "$p/.codex/agents/02-implementer.md"
  expect_rc 1 'confirm by running again with --tools=codex' -- \
    python3 "$RUN" "$p" "$ROOT" --stage "$TMP/frozen-stage"
  [ ! -e "$TMP/frozen-stage" ]
}

collect_case GR-codex case_graft_codex_workflow "the native Codex stamp and projections support graft readiness, and both Codex rosters are recognized for a pre-tools stamp"

# ---- round 8.5.0: engines arrive by graft; the first worth baseline (SPEC-0010)
# X644 to X646 reconcile the engines v8.4.0 shipped onto a plant with its own
# test layout (tests/fixtures/spec-convert/plant and configure.py there); X647
# and X648 are two graft-run arms over the GR plant with a read-back suite.
SC="$TMP/sc"; mkdir -p "$SC"
SCFIX="$ROOT/tests/fixtures/spec-convert"
old_engine() {  # old_engine <engine file name> <dst>: the engine as v8.4.0 shipped it
  # v8.3.2 shipped the same spec-lint.py and grill-lint.py bytes, so a
  # checkout whose tags stop there reads them from it
  local rev
  for rev in v8.4.0 v8.3.2; do
    git -C "$ROOT" show "$rev:templates/knowledge-graph/$1" > "$2" 2>/dev/null && return 0
  done
  echo "harness: git show v8.4.0 (or v8.3.2):templates/knowledge-graph/$1 failed; the gate reads tags (gate.yml fetch-depth: 0)"
  return 1
}
lint_both() {  # lint_both <plant> <out>: the plant's spec-lint and grill-lint, each with its exit
  ( cd "$1" && { python3 docs/graph/spec-lint.py; echo "spec-lint exit $?"; \
                 python3 docs/graph/grill-lint.py; echo "grill-lint exit $?"; } ) >"$2" 2>&1
}

case_engine_keeps_the_plant_test_layout() {
  # X644 GRAFT_ENGINE_KEEPS_THE_PLANT_TEST_LAYOUT
  local d="$SC/x644" rc out
  mkdir -p "$d/plant/docs/graph" "$d/seed"
  old_engine spec-lint.py "$d/old.py" || return 1
  python3 "$SCFIX/configure.py" "$d/old.py" "$d/plant/docs/graph/spec-lint.py" || return 1
  python3 "$ENGINE" "$d/plant/docs/graph/spec-lint.py" "$KG/spec-lint.py" >"$d/out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "reconciling the v8.4.0 spec-lint.py exited $rc: $(flat "$d/out")"; return 1; }
  grep -qx 'TEST_GLOBS = \["tests/\*\*/\*\.py", "checks/\*\*/\*\.py", "\*\*/\*_test\.py"\]' "$d/plant/docs/graph/spec-lint.py" \
    || { echo "the plant's TEST_GLOBS was not kept: $(grep -A2 '^TEST_GLOBS' "$d/plant/docs/graph/spec-lint.py" | tr '\n' ' ')"; return 1; }
  python3 - "$d/plant/docs/graph/spec-lint.py" <<'PY' || return 1
import ast, sys
tree = ast.parse(open(sys.argv[1], encoding="utf-8").read())
skip = next((ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign)
             for t in n.targets if isinstance(t, ast.Name) and t.id == "SKIP_DIRS"), None)
want = {".git", "node_modules", ".venv", "__pycache__", "vendor"}
if not isinstance(skip, set) or not want <= skip:
    sys.exit(f"the plant's SKIP_DIRS was not kept: the reconciled engine skips {sorted(skip or [])}, want every one of {sorted(want)}")
PY
  grep -q '^FORM_RE = re.compile' "$d/plant/docs/graph/spec-lint.py" \
    || { echo "the seed's new engine logic (FORM_RE) did not arrive"; return 1; }
  out="$(python3 "$AUDIT" "$d/plant" "$d/seed" --engine="$d/plant/docs/graph/spec-lint.py:$KG/spec-lint.py" 2>&1)" || true
  grep -q "graph engine: current: $d/plant/docs/graph/spec-lint.py" <<<"$out" \
    || { echo "the audit does not read the reconciled engine as current: $(tr '\n' ' ' <<<"$out")"; return 1; }
  # a plant whose engine is the seed's own, multi-line SKIP_DIRS included, is left as it is
  mkdir -p "$d/fresh"; cp "$KG/spec-lint.py" "$d/fresh/spec-lint.py"
  python3 "$ENGINE" "$d/fresh/spec-lint.py" "$KG/spec-lint.py" >"$d/fresh.out" 2>&1 \
    && grep -q "already current" "$d/fresh.out" && cmp -s "$d/fresh/spec-lint.py" "$KG/spec-lint.py" \
    && [ -z "$(ls "$d/fresh" | grep '\.bak-')" ] \
    || { echo "reconciling the seed's own spec-lint.py rewrote it: $(flat "$d/fresh.out")"; return 1; }
}

case_grafted_engines_lint_as_a_fresh_install() {
  # X645 GRAFTED_ENGINES_LINT_AS_A_FRESH_INSTALL
  local f="$SC/x645/fresh" g="$SC/x645/grafted" e rc
  rm -rf "$SC/x645"; mkdir -p "$f"
  bash "$ROOT/install.sh" claude-code --project-dir "$f" >"$SC/x645.install" 2>&1 \
    || { echo "harness: install.sh into the fresh plant failed: $(tail -3 "$SC/x645.install" | tr '\n' ' ')"; return 1; }
  cp -R "$SCFIX/plant/." "$f/"
  cp "$ROOT/tests/fixtures/spec-forms/SPEC-0401-kinds.md" "$f/docs/graph/specs/"
  python3 "$SCFIX/configure.py" "$f/docs/graph/spec-lint.py" "$f/docs/graph/spec-lint.py" || return 1
  cp -R "$f" "$g"
  # the grafted plant carries the engines v8.4.0 shipped, configured as the plant set them
  old_engine spec-lint.py "$SC/x645.old-spec" && old_engine grill-lint.py "$g/docs/graph/grill-lint.py" || return 1
  python3 "$SCFIX/configure.py" "$SC/x645.old-spec" "$g/docs/graph/spec-lint.py" || return 1
  for e in spec-lint.py grill-lint.py; do
    python3 "$ENGINE" "$g/docs/graph/$e" "$KG/$e" >"$SC/x645.$e.out" 2>&1 && rc=0 || rc=$?
    [ "$rc" -eq 0 ] || { echo "reconciling $e exited $rc: $(flat "$SC/x645.$e.out")"; return 1; }
  done
  lint_both "$f" "$SC/x645.fresh.out"; lint_both "$g" "$SC/x645.grafted.out"
  cmp -s "$SC/x645.fresh.out" "$SC/x645.grafted.out" \
    || { echo "the grafted plant lints differently from the fresh one: $(diff "$SC/x645.fresh.out" "$SC/x645.grafted.out" | tr '\n' ' ')"; return 1; }
  grep -q '^contracts by kind: test 1, run 3, review 1, covered 1, legacy-test 4$' "$SC/x645.grafted.out" \
    && grep -q 'SUBMIT_BUTTON_LABEL_IS_SEND has kind run but the increment has no `Run:` field' "$SC/x645.grafted.out" \
    && grep -q '^  - ORDER_DISCOUNT_IS_CAPPED  (SPEC-0501-orders.md)$' "$SC/x645.grafted.out" \
    || { echo "the grafted plant does not read the kinds form, or skips no vendored test: $(flat "$SC/x645.grafted.out")"; return 1; }
}

case_new_engines_lint_existing_records_unchanged() {
  # X646 NEW_ENGINES_LINT_EXISTING_RECORDS_UNCHANGED (guard: the legacy records lint as v8.4.0 linted them)
  local d="$SC/x646" v p n=0
  rm -rf "$d"; mkdir -p "$d/old/docs/graph" "$d/new/docs/graph" "$d/specs"
  old_engine spec-lint.py "$d/old/docs/graph/spec-lint.py" && old_engine grill-lint.py "$d/old/docs/graph/grill-lint.py" || return 1
  cp "$KG/spec-lint.py" "$KG/grill-lint.py" "$d/new/docs/graph/"
  # the seed's own specs in today's form: none carries a form or Check line
  for p in "$ROOT"/docs/specs/SPEC-*.md; do
    grep -Eq '^- \*\*(Contract form|Check):\*\*' "$p" || { cp "$p" "$d/specs/"; n=$((n + 1)); }
  done
  [ "$n" -ge 9 ] || { echo "fixture: only $n legacy specs in docs/specs"; return 1; }
  for v in old new; do
    { python3 "$d/$v/docs/graph/spec-lint.py" --specs "$d/specs" --root "$ROOT"; echo "exit $?"; } >"$d/$v.specs" 2>&1
    for p in "$ROOT"/docs/plans/grill-*.md; do
      { echo "== $(basename "$p")"; python3 "$d/$v/docs/graph/grill-lint.py" --plan "$p" --specs "$d/specs" \
          --decisions "$ROOT/docs/decisions"; echo "exit $?"; } >>"$d/$v.plans" 2>&1
    done
  done
  cmp -s "$d/old.specs" "$d/new.specs" \
    || { echo "the seed's legacy specs lint differently under the new spec-lint.py: $(diff "$d/old.specs" "$d/new.specs" | head -8 | tr '\n' ' ')"; return 1; }
  cmp -s "$d/old.plans" "$d/new.plans" \
    || { echo "the seed's plans lint differently under the new grill-lint.py: $(diff "$d/old.plans" "$d/new.plans" | head -8 | tr '\n' ' ')"; return 1; }
}

wb_run() {  # wb_run <brings|present>: graft-run over a GR plant copy with a read-back suite
  local d="$GR/wb-$1" p c
  [ -f "$d/done" ] && return 0
  rm -rf "$d"; p="$d/zephyrplant"; mkdir -p "$d" && cp -a "$GR_PLANT" "$p"
  mkdir -p "$p/tests"
  cp "$ROOT/tests/fixtures/worth/python/test_readback.py" "$ROOT/tests/fixtures/worth/python/test_logic.py" "$p/tests/"
  case "$1" in
    brings) rm -f "$p/docs/graph/worth-check.py" ;;   # a plant grown before the worth check
    present) printf '# worth-check baseline: tests flagged when it was recorded.\ntests/test_readback.py::test_submit_button_label_is_send\n' \
               > "$p/docs/graph/worth-baseline.txt" ;;
  esac
  sgit -C "$p" add -A && sgit -C "$p" commit -q -m "a suite with read-back tests ($1)" \
    || { echo "fixture: the $1 plant could not be committed"; return 1; }
  gr_sum "$p" > "$d/sum.before"
  python3 "$RUN" "$p" "$ROOT" --stage "$d/stage" >"$d/run.out" 2>"$d/run.err" || true
  gr_sum "$p" > "$d/sum.after"
  c="$(find "$d/stage" -path '*/docs/graph/nodes/subsystem.quokka-ledger.md' 2>/dev/null | head -1 | sed 's#/docs/graph/nodes/subsystem.quokka-ledger.md$##')"
  [ -n "$c" ] || { echo "fixture: no plant copy in the $1 stage: $(flat "$d/run.err")"; return 1; }
  echo "$c" > "$d/copy"; touch "$d/done"
}

case_run_records_the_first_worth_baseline() {
  # X647 GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE
  local d="$GR/wb-brings" c n f
  gr_need || return 1; gr_fixture || return 1; wb_run brings || return 1
  c="$(cat "$d/copy")"
  [ -f "$c/docs/graph/worth-baseline.txt" ] \
    || { echo "the graft that brings the worth check recorded no baseline: $(flat "$d/run.out")"; return 1; }
  n="$(grep -vc '^#' "$c/docs/graph/worth-baseline.txt")" || true
  [ "$n" -ge 1 ] || { echo "fixture: the baseline holds no test"; return 1; }
  grep -Eq "^worth: baseline holds $n tests, recorded once in docs/graph/worth-baseline\.txt .*no test removed, none proposed for removal" "$d/run.out" \
    || { echo "the run does not report 'baseline holds $n tests' and that nothing is removed: $(flat "$d/run.out")"; return 1; }
  ( cd "$c" && python3 docs/graph/worth-check.py ) >"$d/check.out" 2>&1 \
    || { echo "the stage copy's worth check fails over the baseline it was given: $(flat "$d/check.out")"; return 1; }
  for f in test_readback.py test_logic.py; do
    cmp -s "$c/tests/$f" "$ROOT/tests/fixtures/worth/python/$f" || { echo "the graft changed tests/$f"; return 1; }
  done
  [ "$(cat "$d/sum.before")" = "$(cat "$d/sum.after")" ] || { echo "the run wrote into the plant"; return 1; }
  grep -q '^  worth:' "$d/run.out" && { echo "a judgment item about the worth check was raised: $(grep '^  worth:' "$d/run.out")"; return 1; }
  printf 'from app.settings import NEXT_LABEL\n\n\ndef test_next_label():\n    assert NEXT_LABEL == "Next"\n' > "$c/tests/test_next.py"
  ( cd "$c" && python3 docs/graph/worth-check.py ) >"$d/check2.out" 2>&1 && return 1 || true
  grep -q '^tests/test_next.py::test_next_label  reads back' "$d/check2.out" \
    || { echo "a new read-back test after the graft does not fail the check by name: $(flat "$d/check2.out")"; return 1; }
}

case_run_leaves_a_present_baseline() {
  # X648 GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE (a plant whose baseline is present is left alone)
  local d="$GR/wb-present" c
  gr_need || return 1; gr_fixture || return 1; wb_run present || return 1
  c="$(cat "$d/copy")"
  cmp -s "$c/docs/graph/worth-baseline.txt" "$d/zephyrplant/docs/graph/worth-baseline.txt" \
    || { echo "the graft rewrote a baseline the plant already had"; return 1; }
  grep -q '^worth: baseline holds' "$d/run.out" && { echo "the run recorded a baseline over the plant's own"; return 1; }
  grep -q '^worth: baseline present, holds 1 tests; left as it is' "$d/run.out" \
    || { echo "the run does not say the present baseline is left as it is: $(flat "$d/run.out")"; return 1; }
  grep -q '^  worth: the plant.s worth check flags 4 test(s) its baseline does not hold' "$d/run.out" \
    || { echo "the flagged tests outside the baseline are not one judgment item: $(flat "$d/run.out")"; return 1; }
  grep '^  worth:' "$d/run.out" | grep -q -e '--write-baseline' -e 'remove it' \
    && { echo "the judgment item proposes a baseline write or a removal: $(grep '^  worth:' "$d/run.out")"; return 1; }
  return 0
}

collect_case X644 case_engine_keeps_the_plant_test_layout "GRAFT_ENGINE_KEEPS_THE_PLANT_TEST_LAYOUT: the v8.4.0 spec-lint.py reconciles with its TEST_GLOBS and SKIP_DIRS kept, the new logic arrived, the audit reads it current"
collect_case X645 case_grafted_engines_lint_as_a_fresh_install "GRAFTED_ENGINES_LINT_AS_A_FRESH_INSTALL: a plant grafted from the v8.4.0 engines and a fresh install lint a kinds spec, legacy specs and a plan identically"
collect_case X646 case_new_engines_lint_existing_records_unchanged "NEW_ENGINES_LINT_EXISTING_RECORDS_UNCHANGED: the seed's legacy specs and every grill plan lint under the new engines as under v8.4.0's"
collect_case X647 case_run_records_the_first_worth_baseline "GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE: the graft that brings the worth check records the baseline once, reports its size, removes no test; a new read-back test then fails"
collect_case X648 case_run_leaves_a_present_baseline "GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE: a plant whose baseline is present keeps it byte for byte, and its new flags are one judgment item proposing nothing"
# ---- round 10.0.0: plant-owned role adaptations through a graft (SPEC-0012) ----
# A role adaptation is a plant `origin: project` method node carrying
# `format: cypress.role-adaptation/1` and `adapts: <agent id>`. Both cases build
# disposable plants under $RW and use synthetic text only. graft-run.py's stage
# is its rehearsal copy: the run writes the copy (install, engine reconcile,
# baseline) and leaves the plant itself byte-identical.
RA="$RW/ra"; mkdir -p "$RA"
RA_TASK="quokka ledger reconciliation"
ra_node() {  # ra_node <file> <id> <agent id> <marker>: a valid adaptation, and its index row
  local g; g="$(dirname "$(dirname "$1")")"
  cat > "$1" <<MD
---
id: $2
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: $3
title: a synthetic fixture adaptation of $3
owns:
  - ${2#method.}.role-delta
requires:
load_when:
  - "$RA_TASK"
est_tokens: 40
prevents: a synthetic fixture rule left out of the role
---
# A synthetic fixture adaptation

$4: reconcile the quokka ledger before every commit.
MD
  printf '| Plant role adaptation (synthetic fixture) | `%s` |\n' "$2" >> "$g/index.md"
}
ra_old_rev() {  # the seed revision before role adaptations: v9.4.0 (HEAD while the round is open)
  local rev
  for rev in v9.4.0 HEAD; do
    git -C "$ROOT" show "$rev:templates/knowledge-graph/graph-lint.py" 2>/dev/null | grep -q 'is_adaptation_candidate' \
      || { git -C "$ROOT" rev-parse -q --verify "$rev^{commit}" >/dev/null && { echo "$rev"; return 0; }; }
  done
  echo "harness: neither v9.4.0 nor HEAD carries a graph-lint.py that predates role adaptations (the gate reads tags)" >&2
  return 1
}
ra_host_text() {  # the files a host loads as a role prompt; backups are no host's input
  find "$1/.claude/agents" "$1/.claude/output-styles" "$1/.opencode/agents" -type f -name '*.md' 2>/dev/null
}

# GRAFT_PRESERVES_ROLE_ADAPTATIONS. The base is GK's seed copy at its tag; the
# plant adds two adaptations (of agent.implementer and agent.data-ml), a direct
# edit to a method node and one to the implementer's charter, and carries the
# graph engine the seed shipped before role adaptations, configured. The seed
# then advances a whole always-loaded node (method.design-posture) and drops
# agent.data-ml, which orphans the second adaptation.
case_graft_preserves_role_adaptations() {
  local d="$RA/keep" s p c v n row f rev
  gr_need || return 1; gk_fixture || return 1; rev="$(ra_old_rev)" || return 1
  rm -rf "$d"; mkdir -p "$d"; s="$d/seed"; p="$d/zephyrkeep"; mkdir -p "$p"
  v="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$GK_SEED/manifest.json")"
  sgit clone -q --branch "v$v" "$GK_SEED" "$s" 2>/dev/null && sgit -C "$s" switch -q -c advance \
    || { echo "fixture: the GK seed could not be cloned at v$v"; return 1; }
  bash "$s/install.sh" claude-code --project-dir "$p" >"$d/install.log" 2>&1 \
    || { echo "fixture: install.sh into the plant failed: $(tail -3 "$d/install.log" | tr '\n' ' ')"; return 1; }
  printf '\nA plant vcs rule kept here.\n' >> "$p/docs/graph/method/vcs-posture.md"
  printf '\nA plant charter line.\n' >> "$p/docs/graph/agents/02-implementer.md"
  # the plant's name in the adaptation's text: a token graft-audit scans backups for
  ra_node "$p/docs/graph/method/implementer-local.md" method.implementer-local agent.implementer "RA-IMPL-MARKER (zephyrkeep)"
  ra_node "$p/docs/graph/method/data-ml-local.md" method.data-ml-local agent.data-ml RA-DATA-MARKER
  git -C "$ROOT" show "$rev:templates/knowledge-graph/graph-lint.py" \
    | sed -e 's/^KIND_PREFIX = {}$/KIND_PREFIX = {"operator": "op."}/' > "$p/docs/graph/graph-lint.py"
  grep -qx 'KIND_PREFIX = {"operator": "op."}' "$p/docs/graph/graph-lint.py" \
    || { echo "fixture: the older graph-lint.py carries no KIND_PREFIX = {} to configure"; return 1; }
  grep -q 'is_adaptation_candidate' "$p/docs/graph/graph-lint.py" \
    && { echo "fixture: $rev's graph-lint.py already knows role adaptations, so it stands for no older engine"; return 1; }
  bash "$s/install.sh" claude-code --recompose-agents --project-dir "$p" >"$d/recompose.log" 2>&1 \
    || { echo "fixture: recomposing the plant failed: $(tail -3 "$d/recompose.log" | tr '\n' ' ')"; return 1; }
  sgit -C "$p" init -q && sgit -C "$p" add -A && sgit -C "$p" commit -q -m plant \
    || { echo "fixture: the plant could not be committed"; return 1; }
  printf 'A seed design line.\n' >> "$s/core/method/design-posture.md"
  sgit -C "$s" rm -q agents/07-data-ml.md && sgit -C "$s" add -A && sgit -C "$s" commit -q -m advance \
    || { echo "fixture: the seed's advance could not be committed"; return 1; }
  gr_sum "$p" > "$d/sum.before"
  python3 "$RUN" "$p" "$s" --stage "$d/stage" >"$d/run.out" 2>"$d/run.err" || true
  gr_sum "$p" > "$d/sum.after"
  [ "$(cat "$d/sum.before")" = "$(cat "$d/sum.after")" ] || { echo "the run wrote into the plant"; return 1; }
  c="$d/stage/zephyrkeep"
  [ -d "$c/docs/graph" ] || { echo "no stage copy at $c: $(flat "$d/run.err") $(tail -5 "$d/run.out" | tr '\n' ' ')"; return 1; }
  # the plant's text survives: both adaptations, the method edit, the charter edit
  for n in method/implementer-local.md method/data-ml-local.md method/vcs-posture.md agents/02-implementer.md; do
    cmp -s "$p/docs/graph/$n" "$c/docs/graph/$n" || { echo "the graft changed the plant's docs/graph/$n"; return 1; }
  done
  # the new base content reconciles: the advanced node arrives, and so does the engine body, config kept
  cmp -s "$s/core/method/design-posture.md" "$c/docs/graph/method/design-posture.md" \
    || { echo "the seed's advanced method/design-posture.md was not placed"; return 1; }
  grep -q '^# --- canonical role-adaptation candidate ---$' "$c/docs/graph/graph-lint.py" \
    && grep -q '^def check_role_adaptations' "$c/docs/graph/graph-lint.py" \
    && grep -q 'if not is_adaptation_candidate(n.meta)\]' "$c/docs/graph/graph-lint.py" \
    || { echo "the reconciled graph-lint.py lacks the candidate block, check_role_adaptations or the resolve filter"; return 1; }
  grep -qx 'KIND_PREFIX = {"operator": "op."}' "$c/docs/graph/graph-lint.py" \
    || { echo "the engine reconcile dropped the plant's KIND_PREFIX"; return 1; }
  ( cd "$c" && python3 docs/graph/graph-lint.py --plan "$RA_TASK" ) >"$d/plan.out" 2>&1 || true
  grep -q 'implementer-local\|data-ml-local' "$d/plan.out" \
    && { echo "the reconciled engine routes a role adaptation: $(flat "$d/plan.out")"; return 1; }
  # the recomposed implementer: the kept charter line, the seed's new line, the adaptation once
  f="$c/.claude/agents/02-implementer.md"
  grep -qx 'A plant charter line\.' "$f" || { echo "the recomposed implementer lost the plant's charter line"; return 1; }
  grep -qx 'A seed design line\.' "$f" || { echo "the recomposed implementer lacks the seed's new design-posture line"; return 1; }
  [ "$(grep -c '^## Plant adaptation of agent.implementer (method.implementer-local)$' "$f")" -eq 1 ] \
    && [ "$(grep -c 'RA-IMPL-MARKER' "$f")" -eq 1 ] \
    || { echo "the implementer does not carry its adaptation exactly once: $(grep -c RA-IMPL-MARKER "$f") marker(s)"; return 1; }
  [ "$(grep -l 'RA-IMPL-MARKER' $(ra_host_text "$c") | wc -l | tr -d ' ')" -eq 1 ] \
    || { echo "the implementer's adaptation reached another role: $(grep -l RA-IMPL-MARKER $(ra_host_text "$c") | tr '\n' ' ')"; return 1; }
  # the adaptation section in the replaced projection is the plant's kept node, not a buried customization
  grep -A20 'FF-overwritten plant customization' "$d/stage/graft-run-logs/audit.txt" | grep -q '\.claude/agents/02-implementer\.md' \
    && { echo "the audit reads the implementer's adaptation section as a buried customization: $(flat "$d/stage/graft-run-logs/audit.txt")"; return 1; }
  # the orphaned target is exposed by name, and it blocks the routes row
  row="$(grep -E '^graft\.gate\.routes:' "$d/run.out" || true)"
  echo "$row" | grep -Eq '^graft\.gate\.routes: BLOCK' \
    && echo "$row" | grep -q 'docs/graph/method/data-ml-local\.md orphaned target' \
    && echo "$row" | grep -q 'agent\.data-ml' \
    || { echo "the routes row does not block on the orphaned adaptation by name: $row"; return 1; }
  echo "$row" | grep -q 'implementer-local' && { echo "the routes row flags the valid adaptation: $row"; return 1; }
  # the recovery: the owner retargets the orphan, then recomposes; nothing is left to flag
  sed -i.tmp -e 's/^adapts: agent\.data-ml$/adapts: agent.reviewer/' "$c/docs/graph/method/data-ml-local.md" \
    && rm -f "$c/docs/graph/method/data-ml-local.md.tmp"
  bash "$s/install.sh" claude-code --recompose-agents --project-dir "$c" >"$d/recover.log" 2>&1 \
    || { echo "recomposing after the retarget failed: $(tail -3 "$d/recover.log" | tr '\n' ' ')"; return 1; }
  python3 "$AUDIT" "$c" "$s" --harness >"$d/harness.out" 2>&1 \
    || { echo "graft-audit --harness failed after the recovery: $(flat "$d/harness.out")"; return 1; }
  grep -q '^ADAPTATION ' "$d/harness.out" && { echo "an adaptation is still flagged after the recovery: $(flat "$d/harness.out")"; return 1; }
  [ "$(grep -c '^## Plant adaptation of agent.reviewer (method.data-ml-local)$' "$c/.claude/agents/03-reviewer.md")" -eq 1 ] \
    || { echo "the retargeted adaptation is not composed once into the reviewer"; return 1; }
  grep -q 'RA-DATA-MARKER' "$c/.claude/agents/07-data-ml.md" 2>/dev/null \
    && { echo "the retired data-ml projection still carries the retargeted text"; return 1; }
  ( cd "$c" && python3 docs/graph/agent_compose.py --role reviewer --inspect ) >"$d/inspect.out" 2>&1 \
    || { echo "agent_compose --inspect fails after the recovery: $(flat "$d/inspect.out")"; return 1; }
  return 0
}

# GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER (G1). A backup of a graph source
# (docs/graph/agents/02-implementer.md) that held a plant line is CUSTOMIZED
# whatever an adaptation says: the adaptation lives in another file, so it never
# kept the source's text. Only the exact section a derived host file generated
# for its own role and node is set aside, and only from that file.
ra_body_node() {  # ra_body_node <file> <id> <agent id> <body text>: a valid adaptation with the given body
  ra_node "$1" "$2" "$3" X >/dev/null
  python3 - "$1" "$4" <<'PY'
import sys
f, body = sys.argv[1], sys.argv[2]
t = open(f).read()
open(f, "w").write(t.split("\n# A synthetic fixture adaptation", 1)[0] + "\n# A synthetic fixture adaptation\n\n" + body + "\n")
PY
}
ga_audit() {  # ga_audit <plant> <out file>: the audit of the 20261201 backups; prints the exit code
  local rc=0
  python3 "$AUDIT" "$1" "$ROOT" --date=20261201 --tokens=widgetco >"$2" 2>&1 || rc=$?
  echo "$rc"
}
case_audit_source_loss_is_found_at_its_owner() {
  local d="$RA/g1" p="$RA/g1/plant" rc want bak f line="Require widgetco approval before release."
  gr_need || return 1
  rm -rf "$d"; mkdir -p "$p"
  bash "$ROOT/install.sh" claude-code opencode --project-dir "$p" >"$d/install.log" 2>&1 \
    || { echo "fixture: install failed: $(tail -3 "$d/install.log" | tr '\n' ' ')"; return 1; }
  bak="$p/docs/graph/agents/02-implementer.md.bak-20261201-010101"
  { cat "$p/docs/graph/agents/02-implementer.md"; printf '\n%s\n' "$line"; } > "$bak"
  want="docs/graph/agents/02-implementer.md.bak-20261201-010101"
  # 1 -> 1 -> 1: no adaptation, the same line in a valid reviewer adaptation, an unrelated sentence
  for state in none same-line unrelated; do
    rm -f "$p"/docs/graph/method/g1-*.md; sed -i.o '/g1-/d' "$p/docs/graph/index.md"; rm -f "$p/docs/graph/index.md.o"
    case "$state" in
      same-line) ra_body_node "$p/docs/graph/method/g1-delta.md" method.g1-delta agent.reviewer "$line" ;;
      unrelated) ra_body_node "$p/docs/graph/method/g1-delta.md" method.g1-delta agent.reviewer "Check the quokka ledger twice." ;;
    esac
    ( cd "$p" && python3 docs/graph/graph-lint.py ) >"$d/lint-$state.out" 2>&1 \
      || { echo "$state: graph-lint fails: $(flat "$d/lint-$state.out")"; return 1; }
    rc="$(ga_audit "$p" "$d/audit-$state.out")"
    [ "$rc" = 1 ] || { echo "$state: audit exit $rc, want 1: $(flat "$d/audit-$state.out")"; return 1; }
    grep -Fq "$want" "$d/audit-$state.out" && grep -q 'CUSTOMIZED' "$d/audit-$state.out" \
      && grep -A6 'FF-overwritten plant customization' "$d/audit-$state.out" | grep -Fq "$want" \
      || { echo "$state: the affected backup is not named a buried customization: $(flat "$d/audit-$state.out")"; return 1; }
  done
  rm -f "$bak"
  # derived files: the generated section is set aside only when it is exactly the role's own
  ra_body_node "$p/docs/graph/method/g1-delta.md" method.g1-delta agent.reviewer "$line"
  for h in claude-code opencode; do
    bash "$ROOT/install.sh" $h --recompose-agents --project-dir "$p" >>"$d/recompose.log" 2>&1 \
      || { echo "fixture: recomposing $h failed: $(tail -3 "$d/recompose.log" | tr '\n' ' ')"; return 1; }
  done
  find "$p" -name '*.bak-*' -not -path '*/.git/*' -delete
  for f in .claude/agents/03-reviewer.md .opencode/agents/reviewer.md; do
    [ -f "$p/$f" ] && grep -Fq "$line" "$p/$f" || { echo "fixture: $f does not carry the reviewer's section"; return 1; }
    rm -f "$p/$f".bak-*
    cp "$p/$f" "$p/$f.bak-20261201-010101"
    rc="$(ga_audit "$p" "$d/audit-gen.out")"
    [ "$rc" = 0 ] || { echo "$f: an unchanged generated section reads as a loss (exit $rc): $(flat "$d/audit-gen.out")"; return 1; }
    if [ "$f" = .claude/agents/03-reviewer.md ]; then
      # A competing node repeats its binding. Even a different last value
      # cannot make the first reviewer claim disappear from attribution.
      local other="$p/docs/graph/method/g1-other.md" target
      for target in agent.reviewer agent.implementer; do
        awk -v target="$target" '{sub("method.g1-delta", "method.g1-other"); print}
             /^adapts:/ {print "adapts: " target}' "$p/docs/graph/method/g1-delta.md" >"$other"
        rc="$(ga_audit "$p" "$d/audit-repeated.out")"
        [ "$rc" = 1 ] && grep -A6 'FF-overwritten plant customization' "$d/audit-repeated.out" | grep -Fq "$f.bak-20261201-010101" \
          || { echo "repeated adapts ending with $target hid the backup: $(flat "$d/audit-repeated.out")"; return 1; }
      done
      mv "$other" "$d/other.saved"
      [ "$(ga_audit "$p" "$d/audit-repaired.out")" = 0 ] || { cat "$d/audit-repaired.out"; return 1; }
    fi
    for mut in duplicate-before wrong-role edited-block counterfeit-heading text-after; do
      python3 - "$p/$f" "$p/$f.bak-20261201-010101" "$mut" "$line" <<'PY'
import re, sys
src, dst, mut, line = sys.argv[1:5]
t = open(src).read()
head = "## Plant adaptation of agent.reviewer (method.g1-delta)"
if mut == "duplicate-before":   # the instruction also written into the charter text, outside the block
    t = t.replace("\n\n" + head, "\n\n" + line + "\n\n" + head, 1)
elif mut == "wrong-role":       # another role's block carrying the instruction
    t = t.replace(head, "## Plant adaptation of agent.tester (method.g1-delta)", 1)
elif mut == "edited-block":
    t = t.replace(line, line + " Also page the owner.", 1)
elif mut == "counterfeit-heading":
    t = t.replace(head + "\n\n" + line, head + "\n\nAnything else.", 1) + "\n" + head + "\n\n" + line + "\n"
elif mut == "text-after":
    t = t.rstrip("\n") + "\n\nA widgetco gate.\n"
open(dst, "w").write(t)
PY
      rc="$(ga_audit "$p" "$d/audit-$mut.out")"
      [ "$rc" = 1 ] && grep -A6 'FF-overwritten plant customization' "$d/audit-$mut.out" | grep -Fq "$f.bak-20261201-010101" \
        || { echo "$f $mut: a detectable local change is hidden by the adaptation (exit $rc): $(flat "$d/audit-$mut.out")"; return 1; }
    done
    rm -f "$p/$f.bak-20261201-010101"
  done
  # the orchestrator's output style carries its role's section the same way
  ra_body_node "$p/docs/graph/method/g1-orch.md" method.g1-orch agent.orchestrator "Hold the widgetco release gate."
  bash "$ROOT/install.sh" claude-code --recompose-agents --project-dir "$p" >>"$d/recompose.log" 2>&1 \
    || { echo "fixture: recomposing the orchestrator failed"; return 1; }
  find "$p" -name '*.bak-*' -not -path '*/.git/*' -delete
  cp "$p/.claude/output-styles/orchestrator.md" "$p/.claude/output-styles/orchestrator.md.bak-20261201-010101"
  rc="$(ga_audit "$p" "$d/audit-style.out")"
  [ "$rc" = 0 ] || { echo "the orchestrator style's generated section reads as a loss (exit $rc): $(flat "$d/audit-style.out")"; return 1; }
  printf '\nHold the widgetco release gate.\n' >> "$p/.claude/output-styles/orchestrator.md.bak-20261201-010101"
  rc="$(ga_audit "$p" "$d/audit-style2.out")"
  [ "$rc" = 1 ] || { echo "a copy of the instruction outside the style's section is hidden (exit $rc): $(flat "$d/audit-style2.out")"; return 1; }
  return 0
}

# GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR (G2). A stamped
# disposable plant carrying one valid adaptation is rehearsed five times, each
# time with exactly one defect the running seed cannot compose. Every rehearsal
# leaves the plant byte-identical, blocks graft.gate.routes with the defect's
# class and node named, and reports honestly that the installer did not place
# anything when it stopped. The owner's repair, made in the plant, then clears
# the row in a second rehearsal into a fresh stage that still carries the
# plant's own edits and delivers the rule once to each host.
case_run_names_each_adaptation_defect_and_clears_on_repair() {
  local d="$RA/defects" p="$RA/defects/base" v c row rc n cls
  gr_need || return 1
  rm -rf "$d"; mkdir -p "$p"
  bash "$ROOT/install.sh" claude-code opencode --project-dir "$p" >"$d/install.log" 2>&1 \
    || { echo "fixture: install failed: $(tail -3 "$d/install.log" | tr '\n' ' ')"; return 1; }
  printf '\nA plant charter line.\n' >> "$p/docs/graph/agents/02-implementer.md"
  printf '\nA plant vcs rule kept here.\n' >> "$p/docs/graph/method/vcs-posture.md"
  # the owner has answered the plant block once, so a clean routes row is reachable
  sed -i.o -e 's/^  environment_class: .*/  environment_class: ephemeral-test/' -e 's/^  commit_attribution: .*/  commit_attribution: none/' \
      -e 's/^  deliverable_language: .*/  deliverable_language: en/' -e 's/^  comment_language: .*/  comment_language: en/' "$p/docs/graph/index.md"
  rm -f "$p/docs/graph/index.md.o"
  ra_node "$p/docs/graph/method/impl-local.md" method.impl-local agent.implementer RA-DEF-MARKER
  for n in claude-code opencode; do
    bash "$ROOT/install.sh" $n --recompose-agents --project-dir "$p" >>"$d/install.log" 2>&1 \
      || { echo "fixture: recomposing $n failed"; return 1; }
  done
  find "$p" -name '*.bak-*' -not -path '*/.git/*' -delete
  sgit -C "$p" init -q && sgit -C "$p" add -A && sgit -C "$p" commit -q -m plant || { echo "fixture: commit failed"; return 1; }
  while IFS='|' read -r v cls; do
    c="$d/$v"; cp -R "$p" "$c"
    case "$v" in
      orphan)      sed -i.o 's/^adapts: .*/adapts: agent.nobody/' "$c/docs/graph/method/impl-local.md" ;;
      collision)   ra_node "$c/docs/graph/method/impl-two.md" method.impl-two agent.implementer RA-DEF-TWO ;;
      edge)        python3 - "$c/docs/graph/agents/03-reviewer.md" <<'PY'
import re, sys
f = sys.argv[1]; t = open(f).read()
open(f, "w").write(re.sub(r"(?m)^always_loads:\n", "always_loads:\n  - method.impl-local\n", t, count=1))
PY
                   ;;
      format)      sed -i.o 's|^format: .*|format: cypress.role-adaptation/2|' "$c/docs/graph/method/impl-local.md" ;;
      malformed)   sed -i.o '/^adapts: /d' "$c/docs/graph/method/impl-local.md" ;;
    esac
    rm -f "$c"/docs/graph/method/*.o
    sgit -C "$c" add -A && sgit -C "$c" commit -q -m "defect $v" || { echo "fixture: $v commit failed"; return 1; }
    gr_sum "$c" > "$c.sum.before"
    rc=0; python3 "$RUN" "$c" "$ROOT" --stage "$d/stage-$v" >"$d/$v.out" 2>"$d/$v.err" || rc=$?
    gr_sum "$c" > "$c.sum.after"
    [ "$(cat "$c.sum.before")" = "$(cat "$c.sum.after")" ] || { echo "$v: the rehearsal wrote into the plant"; return 1; }
    [ "$rc" = 1 ] || { echo "$v: graft-run exit $rc, want 1: $(flat "$d/$v.err") $(tail -4 "$d/$v.out" | tr '\n' ' ')"; return 1; }
    row="$(grep -E '^graft\.gate\.routes:' "$d/$v.out" || true)"
    echo "$row" | grep -Eq '^graft\.gate\.routes: BLOCK' && echo "$row" | grep -Fq "$cls" \
      || { echo "$v: the routes row does not block on '$cls': $row"; return 1; }
    echo "$row" | grep -q 'docs/graph/' || { echo "$v: the routes row names no node: $row"; return 1; }
    grep -q '^install: .* exited [1-9]' "$d/$v.out" \
      && { echo "$row" | grep -q 'placement and recomposition did not run' \
           || { echo "$v: the installer failed but the row does not say it skipped placement: $row"; return 1; }; }
    # no row claims a check the stopped installer never let run
    grep -E '^graft\.gate\.[a-z-]+: PASS' "$d/$v.out" | grep -q 'not checked' \
      && { echo "$v: a PASS row carries 'not checked'"; return 1; }
  done <<'ROWS'
orphan|orphaned target
collision|collision
edge|broken reference
format|unsupported format
malformed|malformed
ROWS
  # the owner's repair, made in the plant itself, and a second rehearsal into a fresh stage
  c="$d/orphan"
  sed -i.o 's/^adapts: .*/adapts: agent.implementer/' "$c/docs/graph/method/impl-local.md"; rm -f "$c"/docs/graph/method/*.o
  for n in claude-code opencode; do
    bash "$ROOT/install.sh" $n --recompose-agents --project-dir "$c" >>"$d/repair.log" 2>&1 \
      || { echo "recomposing $n after the repair failed: $(tail -3 "$d/repair.log" | tr '\n' ' ')"; return 1; }
  done
  find "$c" -name '*.bak-*' -not -path '*/.git/*' -delete
  sgit -C "$c" add -A && sgit -C "$c" commit -q -m repaired || { echo "fixture: repair commit failed"; return 1; }
  gr_sum "$c" > "$c.sum.before"
  rc=0; python3 "$RUN" "$c" "$ROOT" --stage "$d/stage-repaired" >"$d/repaired.out" 2>"$d/repaired.err" || rc=$?
  gr_sum "$c" > "$c.sum.after"
  [ "$(cat "$c.sum.before")" = "$(cat "$c.sum.after")" ] || { echo "the second rehearsal wrote into the plant"; return 1; }
  row="$(grep -E '^graft\.gate\.routes:' "$d/repaired.out" || true)"
  echo "$row" | grep -Eq '^graft\.gate\.routes: PASS' && ! echo "$row" | grep -q 'role adaptation finding' \
    || { echo "the routes row does not clear after the repair: $row :: $(grep -h '✗' "$d/stage-repaired"/graft-run-logs/routes.txt | head -3 | tr '\n' ' ')"; return 1; }
  v="$(find "$d/stage-repaired" -path '*/docs/graph/method/impl-local.md' | head -1 | sed 's#/docs/graph/method/impl-local.md$##')"
  [ -n "$v" ] || { echo "no stage copy in the repaired rehearsal"; return 1; }
  for n in method/impl-local.md method/vcs-posture.md agents/02-implementer.md; do
    cmp -s "$c/docs/graph/$n" "$v/docs/graph/$n" || { echo "the repaired rehearsal changed the plant's docs/graph/$n"; return 1; }
  done
  [ "$(grep -c 'RA-DEF-MARKER' "$v/.claude/agents/02-implementer.md")" = 1 ] \
    && [ "$(grep -c 'RA-DEF-MARKER' "$v/.opencode/agents/implementer.md")" = 1 ] \
    && [ "$(grep -l 'RA-DEF-MARKER' $(ra_host_text "$v") | wc -l | tr -d ' ')" = 2 ] \
    || { echo "the rule does not reach each host once and no other file: $(grep -l RA-DEF-MARKER $(ra_host_text "$v") | tr '\n' ' ')"; return 1; }
  return 0
}

# ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED. A plant installed from the seed as
# it stood before role adaptations (v9.4.0; ra_old_rev) is committed, grafted to this seed
# (install, then the engine reconcile), given an adaptation, recomposed and
# committed again. That revision's graph engine stands for the older tooling.
# The adaptation's body holds two separate markers: a reusable FACT and an
# obsolete role OBLIGATION. A stateless reader cannot tell which unmarked prose
# is which, so the fixture never asks it to: each recovery is judged by where
# each marker is reachable afterwards, under the older engine and the corrected one.
DN_FACT="RA-DOWN-FACT"; DN_OBL="RA-DOWN-OBLIGATION"; DN_ID="method.implementer-local"
dn_node() {  # dn_node <file>: the bound adaptation carrying both markers
  ra_node "$1" "$DN_ID" agent.implementer X >/dev/null
  python3 - "$1" <<PY
import sys
f = sys.argv[1]; t = open(f).read()
t = t.split("\n# A synthetic fixture adaptation", 1)[0]
open(f, "w").write(t + "\n# A synthetic fixture adaptation\n\n$DN_FACT: the quokka ledger closes at midnight UTC.\n\n$DN_OBL: reconcile the quokka ledger before every commit.\n")
PY
}
dn_plan() {  # dn_plan <plant> <new|old> <task> <out>: --plan under the plant's engine or the v9.4.0 one
  local x="$1.engine"; rm -rf "$x"; cp -R "$1" "$x"
  [ "$2" = old ] && cp "$DN_OLD_ENGINE" "$x/docs/graph/graph-lint.py"
  ( cd "$x" && python3 docs/graph/graph-lint.py --plan "$3" ) >"$4" 2>&1 || true
  rm -rf "$x"
}
dn_show() {  # dn_show <plant> <new|old> <id> <out>: --show's exit code
  local x="$1.engine" rc=0; rm -rf "$x"; cp -R "$1" "$x"
  [ "$2" = old ] && cp "$DN_OLD_ENGINE" "$x/docs/graph/graph-lint.py"
  ( cd "$x" && python3 docs/graph/graph-lint.py --show "$3" ) >"$4" 2>&1 || rc=$?
  rm -rf "$x"; echo "$rc"
}
dn_brief() {  # dn_brief <plant> <out>: the Prime child brief of the implementer, charter included
  local rc=0 made=0   # a brief outside a Prime plant is refused; the marker directory stands in and goes again
  printf 'part\n' > "$1/part.tmp"
  [ -d "$1/.prime/agent" ] || { mkdir -p "$1/.prime/agent"; made=1; }
  ( cd "$1" && python3 docs/graph/brief.py --spawn-id "dn.${2##*/}" --task t --route r --charter --part part.tmp --role implementer ) >"$2" 2>"$2.err" || rc=$?
  rm -f "$1/part.tmp"; [ "$made" = 0 ] || rmdir "$1/.prime/agent" "$1/.prime" 2>/dev/null || true
  [ "$rc" = 0 ] || { echo "harness: brief.py exit $rc in $1: $(flat "$2.err")"; return 1; }
}
dn_verify() {  # dn_verify <plant> <label> <gone|rehomed> <engines...>: every live input and every route
  local x="$1" l="$2" mode="$3" e rc; shift 3
  # no live input carries the obsolete obligation (backups are history, not input)
  grep -rl "$DN_OBL" "$x" --exclude-dir=.git --exclude='*.bak-*' >"$RA/down/$l-left.out" 2>/dev/null \
    && { echo "$l: the obsolete obligation is still in a live input: $(flat "$RA/down/$l-left.out")"; return 1; }
  grep -l "$DN_FACT\|^## Plant adaptation of" $(ra_host_text "$x") >"$RA/down/$l-host.out" 2>/dev/null \
    && { echo "$l: a host role prompt still carries the adaptation: $(flat "$RA/down/$l-host.out")"; return 1; }
  dn_brief "$x" "$RA/down/$l-brief.out" || return 1
  grep -q "$DN_FACT\|$DN_OBL\|Plant adaptation" "$RA/down/$l-brief.out" \
    && { echo "$l: the Prime child brief still carries the adaptation"; return 1; }
  for e in "$@"; do
    dn_plan "$x" "$e" "$DN_ID" "$RA/down/$l-$e-id.out"
    grep -q "^$DN_ID " "$RA/down/$l-$e-id.out" && { echo "$l: the $e engine routes the retired id: $(flat "$RA/down/$l-$e-id.out")"; return 1; }
    dn_plan "$x" "$e" "$RA_TASK" "$RA/down/$l-$e-task.out"
    grep -q "^$DN_ID " "$RA/down/$l-$e-task.out" && { echo "$l: the $e engine routes the retired node on its trigger: $(flat "$RA/down/$l-$e-task.out")"; return 1; }
    rc="$(dn_show "$x" "$e" "$DN_ID" "$RA/down/$l-$e-show.out")"
    [ "$rc" != 0 ] && grep -q 'no node has the id' "$RA/down/$l-$e-show.out" \
      || { echo "$l: --show under $e does not report the node missing (exit $rc): $(flat "$RA/down/$l-$e-show.out")"; return 1; }
    if [ "$mode" = rehomed ]; then
      grep -q '^method.quokka-ledger ' "$RA/down/$l-$e-task.out" \
        || { echo "$l: the $e engine does not route the re-homed fact to its owner: $(flat "$RA/down/$l-$e-task.out")"; return 1; }
      rc="$(dn_show "$x" "$e" method.quokka-ledger "$RA/down/$l-$e-owner.out")"
      [ "$rc" = 0 ] && grep -q "$DN_FACT" "$RA/down/$l-$e-owner.out" \
        || { echo "$l: --show under $e does not find the fact at its owner (exit $rc)"; return 1; }
    fi
  done
}
case_role_adaptation_downgrade_is_coordinated() {
  local d="$RA/down" old="$RA/down/oldseed" p="$RA/down/plant" x n rev
  gr_need || return 1; rev="$(ra_old_rev)" || return 1
  rm -rf "$d"; mkdir -p "$old" "$p"
  git -C "$ROOT" archive "$rev" -- . ':(exclude)workspace' | tar -x -C "$old" \
    || { echo "harness: git archive $rev failed"; return 1; }
  DN_OLD_ENGINE="$d/older-engine.py"; cp "$old/templates/knowledge-graph/graph-lint.py" "$DN_OLD_ENGINE"
  grep -q 'is_adaptation_candidate' "$DN_OLD_ENGINE" \
    && { echo "fixture: $rev's graph-lint.py already knows role adaptations, so it stands for no older engine"; return 1; }
  sgit -C "$p" init -q
  bash "$old/install.sh" claude-code opencode --project-dir "$p" >"$d/old-install.log" 2>&1 \
    || { echo "fixture: the HEAD seed's install failed: $(tail -3 "$d/old-install.log" | tr '\n' ' ')"; return 1; }
  sed -i.tmp -e 's/^KIND_PREFIX = {}$/KIND_PREFIX = {"operator": "op."}/' "$p/docs/graph/graph-lint.py" && rm -f "$p/docs/graph/graph-lint.py.tmp"
  sgit -C "$p" add -A && sgit -C "$p" commit -q -m before || { echo "fixture: the plant could not be committed"; return 1; }
  cp "$p/docs/graph/graph-lint.py" "$d/before-engine.py"
  # the graft: install this seed, then reconcile the plant's engine (graft Phase 7)
  bash "$ROOT/install.sh" claude-code opencode --project-dir "$p" >"$d/install.log" 2>&1 \
    || { echo "fixture: installing this seed over the plant failed: $(tail -3 "$d/install.log" | tr '\n' ' ')"; return 1; }
  python3 "$ENGINE" "$p/docs/graph/graph-lint.py" "$KG/graph-lint.py" >"$d/engine.out" 2>&1 \
    || { echo "the engine reconcile failed: $(flat "$d/engine.out")"; return 1; }
  grep -q '^def check_role_adaptations' "$p/docs/graph/graph-lint.py" \
    && grep -qx 'KIND_PREFIX = {"operator": "op."}' "$p/docs/graph/graph-lint.py" \
    || { echo "the reconciled engine lacks check_role_adaptations or the plant's KIND_PREFIX"; return 1; }
  dn_node "$p/docs/graph/method/implementer-local.md"
  for x in claude-code opencode; do
    bash "$ROOT/install.sh" "$x" --recompose-agents --project-dir "$p" >>"$d/recompose.log" 2>&1 \
      || { echo "fixture: recomposing $x failed: $(tail -3 "$d/recompose.log" | tr '\n' ' ')"; return 1; }
  done
  grep -q "$DN_OBL" "$p/.claude/agents/02-implementer.md" && grep -q "$DN_OBL" "$p/.opencode/agents/implementer.md" \
    || { echo "fixture: the adaptation was not composed into both hosts' implementer"; return 1; }
  dn_brief "$p" "$d/before-brief.out" && grep -q "$DN_OBL" "$d/before-brief.out" \
    || { echo "fixture: the Prime child brief does not carry the adaptation"; return 1; }
  rm -f $(find "$p" -name '*.bak-*' -not -path '*/.git/*')
  sgit -C "$p" add -A && sgit -C "$p" commit -q -m after || { echo "fixture: the adapted plant could not be committed"; return 1; }
  ( cd "$p" && python3 docs/graph/graph-lint.py --plan "$RA_TASK" ) >"$d/new-plan.out" 2>&1 || true
  grep -q "$DN_ID" "$d/new-plan.out" && { echo "the current engine routes the adaptation: $(flat "$d/new-plan.out")"; return 1; }

  # the hazard: the older engine over a left-behind bound node routes it as an ordinary method
  dn_plan "$p" old "$RA_TASK" "$d/hazard.out"
  grep -Eq '^LOAD [1-9]' "$d/hazard.out" && grep -q "^$DN_ID " "$d/hazard.out" \
    || { echo "the older engine does not route the left-behind node, so the hazard is not shown: $(flat "$d/hazard.out")"; return 1; }

  # recovery 1: delete the node (file, index row, references), record it, recompose, then the older tooling
  x="$d/retire"; cp -R "$p" "$x"
  rm "$x/docs/graph/method/implementer-local.md"
  grep -v "$DN_ID" "$x/docs/graph/index.md" > "$x/index.tmp" && mv "$x/index.tmp" "$x/docs/graph/index.md"
  printf '\n## Canonize (synthetic fixture): retired the role adaptation %s\n' "$DN_ID" >> "$x/docs/graph/changelog.md"
  for n in claude-code opencode; do
    bash "$ROOT/install.sh" "$n" --recompose-agents --project-dir "$x" >>"$d/retire.log" 2>&1 \
      || { echo "recomposing $n after the retirement failed: $(tail -3 "$d/retire.log" | tr '\n' ' ')"; return 1; }
  done
  ( cd "$x" && python3 docs/graph/graph-lint.py ) >"$d/retire-lint.out" 2>&1 || { echo "graph-lint fails after the retirement: $(flat "$d/retire-lint.out")"; return 1; }
  dn_verify "$x" retire gone new old || return 1

  # recovery 2: move only the reusable fact to its owner, drop the obligation and both binding fields,
  # repair the index, recompose. Removing one field alone is a named failure, never a re-homing.
  x="$d/rehome"; cp -R "$p" "$x"
  grep -v '^adapts:' "$x/docs/graph/method/implementer-local.md" > "$x/n.tmp" && mv "$x/n.tmp" "$x/docs/graph/method/implementer-local.md"
  ( cd "$x" && python3 docs/graph/graph-lint.py ) >"$d/half.out" 2>&1 && { echo "graph-lint passes a node with format and no adapts"; return 1; }
  grep -q 'implementer-local.md: role adaptation' "$d/half.out" || { echo "the half-removed binding is not named: $(flat "$d/half.out")"; return 1; }
  # negative control: stripping both fields leaves the obligation as an ordinary method that routes under both engines
  cp -R "$p" "$d/strip"
  grep -v '^format:\|^adapts:' "$d/strip/docs/graph/method/implementer-local.md" > "$d/strip/n.tmp" \
    && mv "$d/strip/n.tmp" "$d/strip/docs/graph/method/implementer-local.md"
  for n in claude-code opencode; do
    bash "$ROOT/install.sh" "$n" --recompose-agents --project-dir "$d/strip" >>"$d/strip.log" 2>&1 || { echo "recomposing $n over the stripped node failed"; return 1; }
  done
  for n in new old; do
    dn_plan "$d/strip" "$n" "$RA_TASK" "$d/strip-$n.out"
    grep -q "^$DN_ID " "$d/strip-$n.out" \
      || { echo "negative control: the stripped node no longer routes under $n, so the control proves nothing: $(flat "$d/strip-$n.out")"; return 1; }
  done
  grep -q "$DN_OBL" "$d/strip/docs/graph/method/implementer-local.md" \
    || { echo "negative control: the obligation text is gone from the stripped node"; return 1; }
  # the real re-homing: the fact to its owner, the node and its obligation retired
  rm "$x/docs/graph/method/implementer-local.md"
  grep -v "$DN_ID" "$x/docs/graph/index.md" > "$x/index.tmp" && mv "$x/index.tmp" "$x/docs/graph/index.md"
  cat > "$x/docs/graph/method/quokka-ledger.md" <<MD
---
id: method.quokka-ledger
tier: 2
kind: method
origin: project
title: the quokka ledger
owns:
  - quokka-ledger.close-time
requires:
load_when:
  - "$RA_TASK"
est_tokens: 30
prevents: the ledger close time left unknown
---
# The quokka ledger

$DN_FACT: the quokka ledger closes at midnight UTC.
MD
  printf '| The quokka ledger (synthetic fixture) | `method.quokka-ledger` |\n' >> "$x/docs/graph/index.md"
  printf '\n## Canonize (synthetic fixture): re-homed the fact of %s to method.quokka-ledger; its obligation retired\n' "$DN_ID" >> "$x/docs/graph/changelog.md"
  ( cd "$x" && python3 docs/graph/graph-lint.py ) >"$d/rehome-lint.out" 2>&1 \
    || { echo "graph-lint fails on the re-homed graph: $(flat "$d/rehome-lint.out")"; return 1; }
  for n in claude-code opencode; do
    bash "$ROOT/install.sh" "$n" --recompose-agents --project-dir "$x" >>"$d/rehome.log" 2>&1 \
      || { echo "recomposing $n after the re-home failed: $(tail -3 "$d/rehome.log" | tr '\n' ' ')"; return 1; }
  done
  dn_verify "$x" rehome rehomed new old || return 1

  # recovery 3: restore the earlier machinery together with the graph sources and projections
  x="$d/restore"; cp -R "$p" "$x"
  sgit -C "$x" restore --source=HEAD~1 --staged --worktree -- . \
    || { echo "harness: git restore of the plant's earlier commit failed"; return 1; }
  [ -e "$x/docs/graph/method/implementer-local.md" ] && { echo "the restore left the adaptation node"; return 1; }
  [ -e "$x/docs/graph/agent_compose.py" ] && { echo "the restore left the newer composer"; return 1; }
  cmp -s "$x/docs/graph/graph-lint.py" "$d/before-engine.py" || { echo "the restore did not bring back the earlier engine"; return 1; }
  dn_verify "$x" restore gone new || return 1
  return 0
}

collect_case RA-G1 case_graft_preserves_role_adaptations "GRAFT_PRESERVES_ROLE_ADAPTATIONS: a graft rehearsal keeps the plant's adaptations and direct edits, places the advanced base and engine, composes the adaptation once, blocks on an orphaned target by name, and clears after the owner retargets and recomposes"
collect_case RA-G3 case_audit_source_loss_is_found_at_its_owner "GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER: a lost line in a graph source backup is CUSTOMIZED with no adaptation, with the same line in an adaptation and with an unrelated one; a derived file's own unchanged generated section is clean and every other change to it is found"
collect_case RA-G4 case_run_names_each_adaptation_defect_and_clears_on_repair "GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR: an orphaned target, a collision, an incoming edge, an unsupported format and a malformed binding each block graft.gate.routes by class and node, report that a stopped installer placed nothing, and leave the plant byte-identical; the owner's repair clears the row in a second rehearsal that keeps the plant's edits and delivers the rule once per host"
collect_case RA-G2 case_role_adaptation_downgrade_is_coordinated "ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED: an older engine routes a left-behind bound node; deleting it, moving only its reusable fact to its owner, or restoring machinery, graph and projections together leaves the obligation in no live input, host prompt or Prime brief, and no route names the node under either engine; stripping both fields alone leaves it routing (negative control)"

# GA-K6: the plant changelog is append-only. A graft appends its entry; an
# installer pass that replaced the whole file with that one entry lost every
# earlier one. Given the pre-graft copy, --record checks that its bytes are a
# prefix of the record and names a record that lost them TRUNCATED.
case_audit_record_truncated_changelog() {
  local p="$RW/kplant" pre="$RW/k5-pre.md" rc
  k_fixture
  cat > "$pre" <<'MD'
# Changelog

## 2026-01-02 — growth

- grew the plant's first nodes
MD
  { cat "$pre"; cat <<'MD'

# Graft — synthetic — seed 1.1.0 → 1.2.0 — 2026-03-04

## Merged (holistic re-integration; steward-ratified)
- `protocols/old.md` — kept: the plant's section — gained: the seed's step
MD
  } > "$p/docs/graph/changelog.md"
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" --before "$pre" >"$RW/k5.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "a changelog with one entry appended exited $rc, want 0: $(flat "$RW/k5.out")"; return 1; }
  ! grep -q "TRUNCATED" "$RW/k5.out" || { echo "an appended changelog was named TRUNCATED: $(flat "$RW/k5.out")"; return 1; }
  cat > "$p/docs/graph/changelog.md" <<'MD'
# Graft — synthetic — seed 1.1.0 → 1.2.0 — 2026-03-04

## Merged (holistic re-integration; steward-ratified)
- `protocols/old.md` — kept: the plant's section — gained: the seed's step
MD
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" --before "$pre" >"$RW/k5b.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "a changelog replaced by its newest entry alone exited $rc, want 1: $(flat "$RW/k5b.out")"; return 1; }
  grep -q "TRUNCATED" "$RW/k5b.out" || { echo "the replaced changelog is not named TRUNCATED: $(flat "$RW/k5b.out")"; return 1; }
}

# GT30: a runbook placed from an earlier template revision and never filled
# differs from today's template, yet it is still a scaffold. --unfilled reads
# it against every committed revision of its template; a filled leaf passes.
case_unfilled_matches_an_earlier_template_revision() {
  local s="$RW/u30seed" p="$RW/u30plant" rc
  rm -rf "$s" "$p"; mkdir -p "$s/templates/docs/runbooks" "$p/docs/graph/runbooks"
  printf '# Rollback\n\n<steps to roll back>\n' > "$s/templates/docs/runbooks/rollback.md"
  printf '# Release\n\n<steps to release>\n' > "$s/templates/docs/runbooks/release.md"
  sgit -C "$s" init -q && sgit -C "$s" add -A && sgit -C "$s" commit -q -m r1 \
    || { echo "fixture: the synthetic seed repository could not be committed"; return 1; }
  cp "$s/templates/docs/runbooks/rollback.md" "$p/docs/graph/runbooks/rollback.md"
  printf '# Release\n\nTag the build, push the tag, watch the pipeline.\n' > "$p/docs/graph/runbooks/release.md"
  printf '# Rollback\n\n<steps to roll back>\n\n<who decides>\n' > "$s/templates/docs/runbooks/rollback.md"
  sgit -C "$s" commit -q -am r2 || { echo "fixture: second seed commit failed"; return 1; }
  python3 "$AUDIT" "$p" "$s" --unfilled >"$RW/u30.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "a leaf equal to an earlier template revision exited $rc, want 1: $(flat "$RW/u30.out")"; return 1; }
  grep -q "UNFILLED docs/graph/runbooks/rollback.md" "$RW/u30.out" \
    || { echo "the leaf equal to an earlier template revision is not named UNFILLED: $(flat "$RW/u30.out")"; return 1; }
  ! grep -q "UNFILLED docs/graph/runbooks/release.md" "$RW/u30.out" \
    || { echo "a filled leaf was named UNFILLED: $(flat "$RW/u30.out")"; return 1; }
}

collect_case GA-K6 case_audit_record_truncated_changelog "--record --before: an appended changelog passes; one whose earlier entries were replaced is TRUNCATED"
collect_case GT30 case_unfilled_matches_an_earlier_template_revision "--unfilled: a leaf equal to an earlier committed template revision is UNFILLED; a filled leaf is not"

# ---- harvest 2026-12-21: graft-tool corrections ------------------------------
# GA-T1: --tokens reads only the lines a generated view's generator does not
# carry: a plant whose node id is an ordinary word (`root`) had every stale view
# flagged by the seed's own prose.
case_audit_tokens_skip_lines_the_generator_carries() {
  local s="$RW/t1seed" p="$RW/t1plant" rc
  rm -rf "$s" "$p"; mkdir -p "$s/agents" "$p/docs/graph" "$p/.claude/output-styles"
  printf 'the root node owns routing\nnew seed prose\n' > "$s/agents/00-orchestrator.md"
  printf 'the root node owns routing\nolder seed prose\n' > "$p/.claude/output-styles/orchestrator.md.bak-20260101-000000"
  python3 "$AUDIT" "$p" "$s" --date=20260101 --tokens=root >"$RW/t1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] && grep -q "'GENERATED': 1" "$RW/t1.out" \
    || { echo "a view whose only token is in its generator exited $rc: $(flat "$RW/t1.out")"; return 1; }
  printf 'deploy root on host seven\n' >> "$p/.claude/output-styles/orchestrator.md.bak-20260101-000000"
  python3 "$AUDIT" "$p" "$s" --date=20260101 --tokens=root >"$RW/t1b.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] && grep -q "'CUSTOMIZED': 1" "$RW/t1b.out" \
    || { echo "a plant line in a view is not flagged (exit $rc): $(flat "$RW/t1b.out")"; return 1; }
}

# GA-O1: a seed template carries `origin: project` for the node it scaffolds; a
# backup equal to a revision of it is not an overwrite of plant knowledge. A
# plant's own file there, or its edit of a seed template, still is.
case_audit_seed_template_backup_is_not_knowledge() {
  local s="$RW/o1seed" p="$RW/o1plant" rc t=templates/nodes/_expertise.template.md bak
  rm -rf "$s" "$p"; mkdir -p "$s/templates/nodes" "$p/docs/graph/templates/nodes"
  bak="$p/docs/graph/$t.bak-20260101-000000"
  printf -- '---\norigin: project\n---\nold template body\n' > "$s/$t"
  sgit -C "$s" init -q && sgit -C "$s" add -A && sgit -C "$s" commit -q -m r1 || return 1
  cp "$s/$t" "$bak"
  printf -- '---\norigin: project\n---\nnew template body\n' > "$s/$t"
  sgit -C "$s" commit -q -am r2 || return 1
  cp "$s/$t" "$p/docs/graph/$t"
  python3 "$AUDIT" "$p" "$s" --date=20260101 >"$RW/o1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] && ! grep -q "knowledge overwrite" "$RW/o1.out" \
    || { echo "a backup of an earlier seed template exited $rc: $(flat "$RW/o1.out")"; return 1; }
  printf 'Always page Dana before a failover.\n' >> "$bak"
  python3 "$AUDIT" "$p" "$s" --date=20260101 --tokens=acme >"$RW/o1b.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] && grep -q "knowledge overwrite" "$RW/o1b.out" \
    || { echo "a plant's line added to a seed template reads as clean (exit $rc): $(flat "$RW/o1b.out")"; return 1; }
  printf -- '---\norigin: project\n---\n# Our operator template\nNever run migrations on Friday.\n' > "$bak"
  python3 "$AUDIT" "$p" "$s" --date=20260101 --tokens=acme >"$RW/o1c.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] && grep -q "knowledge overwrite" "$RW/o1c.out" \
    || { echo "a plant's own template file reads as clean (exit $rc): $(flat "$RW/o1c.out")"; return 1; }
}

# GA-K7: a bullet of prose under Kept names no file; its first word is not a path.
case_audit_record_prose_bullet_is_not_a_path() {
  local p="$RW/kplant" rc
  k_fixture
  cat > "$p/docs/graph/changelog.md" <<'MD'
# Graft — synthetic — seed 1.1.0 → 1.2.0 — 2026-03-04

## Kept as the plant's
- `protocols/old.md` — the plant's rule stands
- Four candidates for the next round
MD
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k7.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || { echo "a prose bullet beside a kept file exited $rc: $(flat "$RW/k7.out")"; return 1; }
  grep -q "PROSE .*Four candidates" "$RW/k7.out" && ! grep -q "MISSING" "$RW/k7.out" \
    || { echo "the prose bullet is not reported as prose: $(flat "$RW/k7.out")"; return 1; }
  sed -i.bak '/protocols\/old/d' "$p/docs/graph/changelog.md"
  python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k7b.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] || { echo "an entry of prose bullets alone exited $rc, want 1: $(flat "$RW/k7b.out")"; return 1; }
}

# GL-g: a file the base had, the plant lacks and the seed changed has nothing to
# merge: it is ABSENT.
case_ledger_classes_a_lacked_file_absent() {
  local s="$RW/gabseed" p="$RW/gabplant" got
  gl_need || return 1
  rm -rf "$s" "$p"; mkdir -p "$s/protocols" "$p/docs/graph/protocols" "$p/.cypress"
  printf 'g1\n' > "$s/protocols/gone.md"; printf 'c1\n' > "$s/protocols/c.md"
  printf '{"version": "1.0.0"}\n' > "$s/manifest.json"
  sgit -C "$s" init -q && sgit -C "$s" add -A && sgit -C "$s" commit -q -m r1 && sgit -C "$s" tag v1.0.0 \
    || { echo "fixture: the synthetic seed repository could not be committed"; return 1; }
  printf 'g2\n' > "$s/protocols/gone.md"; sgit -C "$s" commit -q -am r2 || return 1
  printf '{"seed": "cypress", "version": "1.0.0", "tools": "claude-code"}\n' > "$p/.cypress/seed.json"
  printf 'c1\n' > "$p/docs/graph/protocols/c.md"
  python3 "$LEDGER" "$p" "$s" >"$RW/gab.out" 2>&1 || { echo "ledger failed: $(flat "$RW/gab.out")"; return 1; }
  grep -Eq '^  ABSENT +docs/graph/protocols/gone\.md  <- protocols/gone\.md$' "$RW/gab.out" \
    || { echo "a file the plant lacks and the seed changed is not ABSENT: $(flat "$RW/gab.out")"; return 1; }
}

# GL-k: graft-run accepts a backup equal to any earlier seed kernel, as the
# installer does when it files no ledger row for one.
case_run_accepts_any_earlier_seed_kernel() {
  local s="$RW/ekseed" p="$RW/ekplant" rev
  rm -rf "$s" "$p"; mkdir -p "$s/core" "$p"
  sgit -C "$s" init -q || return 1
  for rev in one two three; do
    printf 'kernel %s\n' "$rev" > "$s/core/AGENTS.md"
    sgit -C "$s" add -A && sgit -C "$s" commit -q -m "$rev" || return 1
  done
  printf '@AGENTS.md\n\nkernel one\n' > "$p/CLAUDE.md.bak-20260101-000000"
  printf 'the plant own rules\n' > "$p/AGENTS.md.bak-20260101-000000"
  python3 - "$RUN" "$s" "$p" >"$RW/ek.out" 2>&1 <<'PY' || { cat "$RW/ek.out"; return 1; }
import importlib.util, os, sys, types
from pathlib import Path
spec = importlib.util.spec_from_file_location("graft_run", sys.argv[1])
run_mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run_mod)
run = types.SimpleNamespace(seed=Path(sys.argv[2]), copy=Path(sys.argv[3]), env=dict(os.environ))
new = {"CLAUDE.md.bak-20260101-000000": "20260101-000000"}
verdict, why = run_mod.check_adopted(run, {"date": "20260101", "new": new, "base_rev": ""})
if verdict != "PASS":
    sys.exit(f"a backup equal to an earlier seed kernel is {verdict}: {why}")
if "seed revision" not in why:
    sys.exit(f"the matching revision is not named: {why}")
new["AGENTS.md.bak-20260101-000000"] = "20260101-000000"
verdict, why = run_mod.check_adopted(run, {"date": "20260101", "new": new, "base_rev": ""})
if verdict != "BLOCK" or "AGENTS.md.bak" not in why:
    sys.exit(f"a plant's own instructions with no row are {verdict}: {why}")
PY
}

# GR-x: a plant that carries scratch with a link back into itself is rehearsed
# with --exclude, which is named in the report; nothing else is left out.
case_run_excludes_named_scratch() {
  local p="$GR/exclplant" st="$GR/excl-stage" rc copy
  gr_need || return 1; gr_fixture || return 1
  rm -rf "$p" "$st" "$st-0" "$st-2"; cp -R "$GR_PLANT" "$p"
  mkdir -p "$p/scratch/wt"; ln -s "$p" "$p/scratch/wt/back"
  python3 "$RUN" "$p" "$ROOT" --stage "$st-0" >"$GR/x0.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 1 ] && grep -q "resolve into the plant" "$GR/x0.out" \
    || { echo "fixture: the inward link did not stop the run (exit $rc): $(flat "$GR/x0.out")"; return 1; }
  python3 "$RUN" "$p" "$ROOT" --stage "$st" --exclude docs/graph >"$GR/x1.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 2 ] && [ ! -e "$st" ] || { echo "--exclude docs/graph exited $rc, want 2 and no stage: $(flat "$GR/x1.out")"; return 1; }
  python3 "$RUN" "$p" "$ROOT" --stage "$st-2" --exclude scratch/wt >"$GR/x2.out" 2>&1 && rc=0 || rc=$?
  grep -q "^install: install.sh claude-code" "$GR/x2.out" \
    || { echo "the run did not get past the copy (exit $rc): $(head -12 "$GR/x2.out" | tr '\n' ' ')"; return 1; }
  grep -q "excluded from the stage copy.*scratch/wt" "$GR/x2.out" \
    || { echo "the report does not list the excluded path: $(head -12 "$GR/x2.out" | tr '\n' ' ')"; return 1; }
  copy="$st-2/exclplant"
  [ -d "$copy/scratch" ] && [ ! -e "$copy/scratch/wt" ] && [ -L "$p/scratch/wt/back" ] \
    || { echo "the excluded path is in the copy, or its parent or the plant's own link is gone"; return 1; }
}

# GA-K8: `- none` does not excuse a bullet the audit read no file from.
case_audit_record_none_beside_prose_fails() {
  local p="$RW/kplant" rc bullet
  k_fixture
  for bullet in 'The kernel CLAUDE.md, kept as ours' 'Four candidates for the next round'; do
    printf '# Graft — seed 1.1.0 → 1.2.0 — 2026-03-04\n\n## Merged\n- none\n\n## Kept as the plant'"'"'s\n- %s\n' \
      "$bullet" > "$p/docs/graph/changelog.md"
    python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k8.out" 2>&1 && rc=0 || rc=$?
    [ "$rc" -eq 1 ] || { echo "'- none' beside '$bullet' exited $rc, want 1: $(flat "$RW/k8.out")"; return 1; }
  done
}

# GA-K9: a bullet that names a file, or may name one, is never read as prose: a
# lost file is re-checked or the bullet is reported.
case_audit_record_named_file_is_not_prose() {
  local p="$RW/kplant" rc bullet
  k_fixture
  for bullet in 'Makefile' 'Makefile: the plant targets' 'Kept - `runbooks/deploy.md`' \
      'The deploy runbook runbooks/deploy.md' '.gitignore' 'Our CLAUDE.md rules' \
      'The Dockerfile stays ours' 'Our rules in `deploy`, unchanged' 'The plant settings.template file'; do
    printf '# Graft — seed 1.1.0 → 1.2.0 — 2026-03-04\n\n## Kept as the plant'"'"'s\n- `protocols/old.md`\n- %s\n' \
      "$bullet" > "$p/docs/graph/changelog.md"
    python3 "$AUDIT" "$p" "$RW/kseed" --record "$p/docs/graph/changelog.md" >"$RW/k9.out" 2>&1 && rc=0 || rc=$?
    [ "$rc" -eq 1 ] || { echo "the bullet '$bullet' exited $rc, want 1: $(flat "$RW/k9.out")"; return 1; }
  done
}

# GR-y: --exclude never names what the install writes or the graft reads: a
# fresh kernel in the copy would pass graft.gate.kernel over an extended one.
# The paths are compared as the filesystem resolves them.
case_run_exclude_refuses_what_the_graft_reads() {
  local p="$GR/exclg" rc x
  gr_need || return 1
  rm -rf "$p"; mkdir -p "$p/knowledge" "$p/docs" "$p/.cypress" "$p/.claude/worktrees/w" "$p/.claude/agents" \
    "$p/.github" "$p/shared/runbooks" "$p/hop" "$p/vendor/skill" "$p/.claude/skills" "$p/scratch"
  printf '{}\n' > "$p/.cypress/seed.json"; printf 'k\n' > "$p/CLAUDE.md"; printf 'k\n' > "$p/AGENTS.md"
  printf 'n\n' > "$p/knowledge/n.md"
  ln -s ../hop/graph "$p/docs/graph"; ln -s ../knowledge "$p/hop/graph"
  ln -s ../shared/runbooks "$p/knowledge/runbooks"
  ln -s ../../vendor/skill "$p/.claude/skills/x"
  python3 - "$RUN" "$p" >"$GR/y.out" 2>&1 <<'PY' || { cat "$GR/y.out"; return 1; }
import importlib.util, sys
from pathlib import Path
spec = importlib.util.spec_from_file_location("graft_run", sys.argv[1])
run_mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run_mod)
plant = Path(sys.argv[2]).resolve()
bad = ["CLAUDE.md", "AGENTS.md", ".claude", ".claude/agents", ".github", "knowledge", "hop",
       "hop/graph", "shared", "shared/runbooks", "vendor", "Scratch"]
passed = [x for x in bad if run_mod.refuse_exclude(plant, x) is None]
refused = [x for x in ["scratch", ".claude/worktrees", ".claude/worktrees/w"]
           if run_mod.refuse_exclude(plant, x) is not None]
if passed or refused:
    sys.exit(f"accepted but must be refused: {passed}; refused but must be accepted: {refused}")
PY
  python3 "$RUN" "$p" "$ROOT" --stage "$GR/y-stage" --tools=claude-code --exclude CLAUDE.md --exclude AGENTS.md \
    >"$GR/y2.out" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 2 ] && [ ! -e "$GR/y-stage" ] \
    || { echo "--exclude of the kernel exited $rc, want 2 and no stage: $(head -5 "$GR/y2.out" | tr '\n' ' ')"; return 1; }
}

# RC-a: a reviewed plant rule appended to the COMPANION block of the brief
# template passes graft-ready only when its independent list says so.
case_graft_ready_reads_a_reviewed_companion() {
  local p="$TMP/rc-plant" ready="$ROOT/tools/graft-ready.py" t list="$TMP/rc-list.md" boot
  rm -rf "$p"; mkdir -p "$p"
  bash "$ROOT/install.sh" claude-code --project-dir "$p" >"$TMP/rc-install.log" 2>&1 \
    || { tail -20 "$TMP/rc-install.log"; return 1; }
  t=templates/prompts/graph-session-bootstrap.md; boot="$p/docs/graph/$t"
  printf -- '- Reviewed rule: name the staging host before a write,\n  and quote the owner.\n' > "$list"
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT" || return 1
  expect_rc 1 'graph-session-bootstrap.md' -- python3 "$ready" "$p" "$ROOT" --reviewed-companion "$list" || return 1
  python3 - "$boot" "$list" <<'PY' || return 1
import sys
path, add = sys.argv[1], open(sys.argv[2]).read()
s = open(path).read()
end = s.index("\n```\n", s.index("```\nCOMPANION:")) + 1
open(path, "w").write(s[:end] + add + s[end:])
PY
  expect_rc 1 'graph-session-bootstrap.md' -- python3 "$ready" "$p" "$ROOT" || return 1
  expect_rc 0 'workflow PASS' -- python3 "$ready" "$p" "$ROOT" --reviewed-companion "$list" || return 1
  printf -- '- Another rule.\n' > "$TMP/rc-other.md"
  expect_rc 1 'graph-session-bootstrap.md' -- python3 "$ready" "$p" "$ROOT" --reviewed-companion "$TMP/rc-other.md" || return 1
  printf -- '- A rule.\n```\n' > "$TMP/rc-bad.md"
  expect_rc 1 'list items' -- python3 "$ready" "$p" "$ROOT" --reviewed-companion "$TMP/rc-bad.md" || return 1
  printf 'an edit outside the block\n' >> "$boot"
  expect_rc 1 'graph-session-bootstrap.md' -- python3 "$ready" "$p" "$ROOT" --reviewed-companion "$list" || return 1
}

collect_case GA-T1 case_audit_tokens_skip_lines_the_generator_carries "--tokens: a generated view is read only on lines its generator does not carry"
collect_case GA-O1 case_audit_seed_template_backup_is_not_knowledge "a backup of a placed seed template is not a knowledge overwrite"
collect_case GA-K7 case_audit_record_prose_bullet_is_not_a_path "--record: a prose bullet is reported as prose, and prose alone still fails"
collect_case GA-K8 case_audit_record_none_beside_prose_fails "--record: '- none' beside a bullet with no readable file fails"
collect_case GA-K9 case_audit_record_named_file_is_not_prose "--record: a bullet that may name a file is re-checked or reported, never read as prose"
collect_case GR-y case_run_exclude_refuses_what_the_graft_reads "graft-run --exclude refuses the kernel, the harness directories and every path the graph resolves through"
collect_case GL-g case_ledger_classes_a_lacked_file_absent "the ledger classes a file the plant lacks and the seed changed ABSENT"
collect_case GL-k case_run_accepts_any_earlier_seed_kernel "graft.gate.adopted-instructions accepts any earlier seed kernel and names its revision"
collect_case GR-x case_run_excludes_named_scratch "graft-run --exclude leaves the named path out of the stage copy and lists it"
collect_case RC-a case_graft_ready_reads_a_reviewed_companion "graft-ready --reviewed-companion: the canonical template with exactly that list appended to COMPANION"

[ "$CASE_FAILED" -eq 0 ] \
  || { echo "test-graft-tools: FAIL — failing cases (above)" >&2; exit 1; }

if [ -n "$group_file" ]; then exit 0; fi
if [ -z "${GRAFT_ONLY:-}" ]; then
  # Build the common plant once under a token, then run each group in
  # its own TMP. Check the actual calls even if a worker exited 0 early.
  self="$ROOT/tests/test-graft-tools.sh"
  printf 'GR-base\tbash %q __base %q\n' "$self" "$TMP/base" > "$TMP/setup"
  python3 "$ROOT/tests/gate_pool.py" run "$TMP/setup"
  for file in "$TMP"/groups/*; do
    printf '%s\tbash %q __group %q %q\n' "${file##*/}" "$self" "$file" "$TMP/base"
  done > "$TMP/scenarios"
  python3 "$ROOT/tests/gate_pool.py" run "$TMP/scenarios"
  for file in "$TMP"/groups/*; do
    case "$file" in *.ran) continue ;; esac
    cmp "$file" "$file.ran" || fail "incomplete graft group ${file##*/}"
  done
fi
echo "test-graft-tools: PASS"
