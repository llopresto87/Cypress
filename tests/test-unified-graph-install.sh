#!/usr/bin/env bash
# Unified graph install: every knowledge artifact lands under one docs/graph/
# root, and the harness projections are projections of the plant's graph.
# Each case_* runs in its own process (bash "$SELF" __case case_x) under the
# gate's shared pool; the EXIT trap cleans that process's temp dirs.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SELF="$ROOT/tests/test-unified-graph-install.sh"
# Every host the installer can place, frozen ones included (ADR-0009); `all`
# names only the maintained hosts. Unquoted at each call: it word-splits.
EVERY_HOST="claude-code opencode codex github-copilot prime-agent"

_CLEAN=()
_cleanup() { [ ${#_CLEAN[@]} -eq 0 ] || rm -rf "${_CLEAN[@]}"; }
trap _cleanup EXIT

# One codex install, then four arms over the same target. (1) The
# machinery-only graph lays down every required artifact, keeps a
# target-owned README, and lints clean out of the box. (2) A
# `<name>.unfilled.md` marker stops the add-if-missing pass re-creating the
# blank leaf. (3) A plant-authored agent or skill reaches every harness, or it
# is unspawnable. (4) Only nodes are placed in a roster home: a note or an
# index page is not a roster entry. Arms (2) to (4) are read after one install
# per host, so each host's pass had its chance to break them.
case_required() {
  local TARGET; TARGET="$(mktemp -d)"; _CLEAN+=("$TARGET")
  mkdir -p "$TARGET/docs/graph"
  cp "$ROOT/tests/fixtures/target-owned-README.md" "$TARGET/docs/graph/README.md"
  "$ROOT/install.sh" codex --project-dir "$TARGET" --copy --force >/dev/null

  grep -qx 'target-owned graph readme' "$TARGET/docs/graph/README.md"
  [[ -f "$TARGET/EXPERT_SEED_INSTALL_PROMPT.md" ]]
  local g=docs/graph path
  for path in $g/README.md $g/index.md $g/_schema.md $g/graph-lint.py \
      $g/agnosticism-lint.py $g/prose-lint.py $g/status-register.py $g/nodes \
      $g/libraries/index.md $g/sources/index.md $g/plans/grill.md $g/specs/index.md \
      $g/decisions/README.md $g/runbooks/verification.md $g/product/README.md \
      $g/architecture/README.md $g/api/README.md $g/data/README.md \
      $g/evaluations/README.md $g/prompts/README.md $g/best-practices/README.md \
      $g/tools/index.md $g/changelog.md $g/protocols/grow.md $g/protocols/recover.md \
      $g/skills/context-router.md $g/agents/00-orchestrator.md $g/method/tiers.md \
      $g/method/delegation.md $g/nodes/_expertise.template.md \
      $g/templates/prompts/graph-session-bootstrap.md $g/templates/spec.template.md; do
    [[ -e "$TARGET/$path" ]] || { echo "missing unified graph artifact: $path" >&2; exit 1; }
  done
  [[ ! -e "$TARGET/.codex/protocols" ]]   # protocols are graph-only, no tool-dir copy
  python3 "$TARGET/docs/graph/graph-lint.py" >/dev/null

  # (2) the marker, (3) a plant-authored agent and skill, (4) a note under the
  # agent home and an index page beside the skills.
  mv "$TARGET/docs/graph/runbooks/rollback.md" "$TARGET/docs/graph/runbooks/rollback.unfilled.md"
  printf -- '---\nname: plant-authored\ndescription: an agent this plant commissioned for itself\n---\n# plant-authored\n' \
    > "$TARGET/docs/graph/agents/90-plant-authored.md"
  printf -- '---\nname: plant-authored-skill\ndescription: a procedure this plant authored for itself\n---\n# plant-authored-skill\n' \
    > "$TARGET/docs/graph/skills/plant-authored-skill.md"
  mkdir -p "$TARGET/docs/graph/agents/notes"
  printf 'working notes\n'  > "$TARGET/docs/graph/agents/notes/todo.md"
  printf '# skills index\n' > "$TARGET/docs/graph/skills/index.md"
  for tool in $EVERY_HOST; do
    "$ROOT/install.sh" "$tool" --project-dir "$TARGET" --copy --force >/dev/null 2>&1
  done

  if [[ -e "$TARGET/docs/graph/runbooks/rollback.md" ]]; then
    echo "install re-created runbooks/rollback.md despite the .unfilled.md marker" >&2; exit 1
  fi
  echo "  .unfilled.md marker suppresses scaffold re-creation — OK"
  for projected in \
    .claude/agents/90-plant-authored.md \
    .opencode/agents/plant-authored.md \
    .codex/agents/plant-authored.toml \
    .prime/agent/agents/90-plant-authored.md \
    .github/agents/plant-authored.agent.md \
    .claude/skills/plant-authored-skill/SKILL.md \
    .opencode/skills/plant-authored-skill/SKILL.md \
    .agents/skills/plant-authored-skill/SKILL.md \
    .prime/agent/skills/plant-authored-skill/SKILL.md \
    .claude/agents/00-orchestrator.md \
    .opencode/skills/context-router/SKILL.md ; do
    [[ -e "$TARGET/$projected" ]] || { echo "node not projected: $projected" >&2; exit 1; }
  done
  echo "  plant-authored agents and skills reach every harness projection — OK"
  [[ -z "$(find "$TARGET/.claude" "$TARGET/.codex" "$TARGET/.github" -name 'todo*' 2>/dev/null)" ]] || {
    echo "a note under the agent home was projected as a spawnable agent" >&2; exit 1; }
  [[ ! -e "$TARGET/.claude/skills/index/SKILL.md" && ! -e "$TARGET/.agents/skills/index/SKILL.md" ]] || {
    echo "an index page beside the skills was projected as a skill" >&2; exit 1; }
  [[ ! -e "$TARGET/.github/instructions/index-skill.instructions.md" ]] || {
    echo "an index page was projected as a copilot skill instruction" >&2; exit 1; }
  echo "  only nodes are projected — notes and index pages are not roster entries — OK"
}

# Under --symlink the graph home is a tree of symlinks; the roster must still project.
case_symlink() {
  local SYM; SYM="$(mktemp -d)"; _CLEAN+=("$SYM")
  "$ROOT/install.sh" claude-code codex --project-dir "$SYM" --symlink --force >/dev/null 2>&1
  printf -- '---\nname: symlink-mode\ndescription: a plant agent installed under the symlink link mode\n---\n# symlink-mode\n' \
    > "$SYM/docs/graph/agents/92-symlink-mode.md"
  "$ROOT/install.sh" claude-code codex --project-dir "$SYM" --symlink --force >/dev/null 2>&1
  sym_agents=$(ls "$SYM/.claude/agents"/*.md 2>/dev/null | wc -l | tr -d ' ')
  [[ "$sym_agents" -gt 1 ]] || {
    echo "--symlink projected $sym_agents agent file(s) — an empty roster" >&2; exit 1; }
  [[ -e "$SYM/.claude/agents/92-symlink-mode.md" ]] || {
    echo "--symlink did not project the plant-authored agent" >&2; exit 1; }
  [[ -e "$SYM/.claude/skills/context-router/SKILL.md" ]] || {
    echo "--symlink did not project skills" >&2; exit 1; }
  [[ -f "$SYM/.codex/agents/symlink-mode.toml" && ! -L "$SYM/.codex/agents/symlink-mode.toml" ]] || {
    echo "--symlink did not generate the plant-authored Codex agent" >&2; exit 1; }
  [[ ! -L "$SYM/.agents/skills/context-router/SKILL.md" && -f "$SYM/.agents/skills/context-router/SKILL.md" ]] || {
    echo "--symlink did not materialize the ordinary Codex skill for native discovery" >&2; exit 1; }
  [[ -f "$SYM/.agents/skills/cypress-recover/SKILL.md" && ! -L "$SYM/.agents/skills/cypress-recover/SKILL.md" ]] || {
    echo "--symlink did not generate the Codex command skill" >&2; exit 1; }
  echo "  --symlink projects the roster, plant-authored nodes included — OK"
}

# --check regenerates from the plant's graph, not the seed's. (That only nodes
# are placed in a roster home is case_required's arm (4).)
case_check() {
  local CHK; CHK="$(mktemp -d)"; _CLEAN+=("$CHK")
  local out rc=0 agent skill
  "$ROOT/install.sh" codex github-copilot --project-dir "$CHK" --copy --force >/dev/null 2>&1
  "$ROOT/install.sh" all --project-dir "$CHK" --check >/dev/null 2>&1 || {
    echo "--check reported STALE on a freshly installed target" >&2; exit 1; }
  agent="$CHK/docs/graph/agents/93-plant-own.md"
  skill="$CHK/docs/graph/skills/local-workflow.md"
  printf -- '---\nname: plant-own\ndescription: an agent this plant commissioned for itself\n---\n# plant-own\n\nUse the synthetic ledger.\n' > "$agent"
  printf -- '---\nname: local-workflow\ndescription: the project workflow\n---\n# local-workflow\n' > "$skill"
  out="$("$ROOT/install.sh" codex --project-dir "$CHK" --check 2>&1)" || rc=$?
  if [[ $rc -eq 0 ]] || ! grep -qF 'plant-own.toml' <<<"$out" || ! grep -qF 'local-workflow/SKILL.md' <<<"$out"; then
    echo "Codex --check did not name both missing projections: $out" >&2; exit 1
  fi
  "$ROOT/install.sh" codex --project-dir "$CHK" --recompose-agents >/dev/null 2>&1 || {
    echo "Codex --recompose-agents failed to project the plant's new nodes" >&2; exit 1; }
  python3 - "$CHK/.codex/agents/plant-own.toml" <<'PY'
import sys
import tomllib

with open(sys.argv[1], "rb") as file:
    agent = tomllib.load(file)
if agent["name"] != "plant-own" or "Use the synthetic ledger." not in agent["developer_instructions"]:
    sys.exit("Codex did not compose the plant's charter into its native agent")
PY
  cmp -s "$skill" "$CHK/.agents/skills/local-workflow/SKILL.md" || {
    echo "Codex did not project the plant's native skill from the graph" >&2; exit 1; }
  "$ROOT/install.sh" codex --project-dir "$CHK" --check >/dev/null 2>&1 || {
    echo "Codex --check is still stale after recomposition" >&2; exit 1; }
  "$ROOT/install.sh" github-copilot --project-dir "$CHK" --copy --force >/dev/null 2>&1
  [[ -e "$CHK/.github/agents/plant-own.agent.md" ]] || {
    echo "the copilot view did not gain the plant-authored agent" >&2; exit 1; }
  "$ROOT/install.sh" github-copilot --project-dir "$CHK" --check >/dev/null 2>&1 || {
    echo "--check reports STALE for ever once the plant authors an agent" >&2; exit 1; }
  echo "  --check and recomposition follow the plant's own graph agents and skills — OK"
}

if [ "${1:-}" = "__case" ]; then "$2"; exit $?; fi

SCN="$(mktemp)"
for c in case_required case_symlink case_check; do
  printf '%s\t%s\n' "$c" "bash \"$SELF\" __case $c" >> "$SCN"
done
rc=0
python3 "$ROOT/tests/gate_pool.py" run "$SCN" || rc=$?
rm -f "$SCN"
[ "$rc" -eq 0 ] || { echo "test-unified-graph-install: FAIL" >&2; exit "$rc"; }
printf 'unified graph install: PASS\n'
