#!/usr/bin/env bash
# Full-install contract: every adapter delivers its runtime surfaces, and the
# plant's own router, linters and hooks run in the installed tree.
# E family (SPEC-0001, ADR-0009 host tiers): E1-E3 and E5-E18 here; E4 is in test-seed-lint.sh.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if command -v sha256sum >/dev/null 2>&1; then SHA256=(sha256sum); else SHA256=(shasum -a 256); fi
. "$ROOT/tests/helpers/plant.sh"

# Every host the installer can place, named explicitly (ADR-0009); `all` names
# only the maintained hosts. Unquoted at each call: it splits into five tools.
EVERY_HOST="claude-code opencode codex github-copilot prime-agent"

need() { [[ -e "$1" ]] || { echo "MISSING after $2 install: $1" >&2; exit 1; }; }
die() { echo "$*" >&2; exit 1; }

# fresh_copy <dst> <hosts> [flags]: a copy of the suite's shared base install.
fresh_copy() { local dst="$1"; shift; plant_base "$@"; plant_copy "$dst"; }

# The slash-command roster is generated from protocols with `command: true`;
# no harness may emit the user-sovereign graft/grow/harvest.
EXPECTED_CMDS="$(grep -l '^command: true' "$ROOT"/protocols/*.md \
  | while read -r f; do b="$(basename "$f")"; echo "${b%.md}"; done | sort)"
[[ -n "$EXPECTED_CMDS" ]] || die "no command:true protocols found"

assert_cmd_roster() {  # $1=dir  $2=suffix  $3=label  $4=optional prefix
  local dir="$1" suffix="$2" label="$3" prefix="${4:-}" f base got=() s
  for f in "$dir"/"$prefix"*"$suffix"; do
    [[ -e "$f" ]] || continue
    base="${f#"$dir/$prefix"}"; got+=("${base%$suffix}")
  done
  local got_sorted; got_sorted="$(printf '%s\n' ${got[@]+"${got[@]}"} | sort)"
  [[ "$got_sorted" == "$EXPECTED_CMDS" ]] || {
    echo "$label: emitted command set != command:true roster" >&2
    diff <(printf '%s\n' "$EXPECTED_CMDS") <(printf '%s\n' "$got_sorted") >&2; exit 1; }
  for s in graft grow harvest; do
    [[ ! -e "$dir/$prefix$s$suffix" ]] || die "$label: sovereign '$s' leaked as a command"
  done
}

# SPEC-0001 §6 projection predicate: the non-underscore *.md sets equal in both
# directions, the golden corpus in both, every shared file byte-identical.
projection_parity() {
  local home="$1" proj="$2" f home_set proj_set
  local -a shared=(_routes.golden.tsv)
  [[ -f "$home/_routes.golden.tsv" && -f "$proj/_routes.golden.tsv" ]] \
    || { echo "projection_parity: _routes.golden.tsv missing from $home or $proj" >&2; return 1; }
  home_set="$(cd "$home" && ls -1 *.md 2>/dev/null | grep -v '^_' | LC_ALL=C sort || true)"
  proj_set="$(cd "$proj" && ls -1 *.md 2>/dev/null | grep -v '^_' | LC_ALL=C sort || true)"
  if [[ "$home_set" != "$proj_set" ]]; then
    echo "projection_parity: agent set differs between $home and $proj" >&2
    diff <(printf '%s\n' "$home_set") <(printf '%s\n' "$proj_set") >&2 || true
    return 1
  fi
  [[ -n "$home_set" ]] || { echo "projection_parity: no agent file in $home or $proj" >&2; return 1; }
  while IFS= read -r f; do shared+=("$f"); done <<< "$home_set"
  for f in "${shared[@]}"; do
    # a charter naming always_loads: is composed on Claude Code
    # (ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES): its charter comes first
    if [[ "$proj" == */.claude/agents ]] && grep -q '^always_loads:' "$home/$f"; then
      python3 -c 'import sys; h,p=(open(a).read() for a in sys.argv[1:3]); sys.exit(not (p.startswith(h.rstrip("\n")) and "\n## Always loaded: " in p))' \
        "$home/$f" "$proj/$f" || { echo "projection_parity: composed $f does not begin with its charter" >&2; return 1; }
      continue
    fi
    cmp -s "$home/$f" "$proj/$f" || { echo "projection_parity: $f differs between $home and $proj" >&2; return 1; }
  done
}

# E2 LEGACY_INSTALL_PRINTS_DEPRECATED: exactly one DEPRECATED line on stderr
# ($1), naming the frozen tool ($2) and ADR-0009.
assert_one_deprecated_line() {
  local err="$1" tool="$2" n line
  n="$(grep -c 'DEPRECATED' "$err" || true)"
  [[ "$n" -eq 1 ]] || { echo "LEGACY_INSTALL_PRINTS_DEPRECATED: install.sh $tool printed $n DEPRECATED line(s), expected 1:" >&2; cat "$err" >&2; exit 1; }
  line="$(grep 'DEPRECATED' "$err")"
  grep -qF -- "$tool" <<<"$line" || die "LEGACY_INSTALL_PRINTS_DEPRECATED: the DEPRECATED line does not name $tool: $line"
  grep -qi 'adr-0009' <<<"$line" || die "LEGACY_INSTALL_PRINTS_DEPRECATED: the DEPRECATED line does not name ADR-0009: $line"
}

case_claude_code() {
  local T; T="$(mktemp -d)"
  fresh_copy "$T" claude-code --copy
  python3 "$T/docs/graph/status-register.py" --root "$T/docs/graph" --summary >/dev/null \
    || die "installed status-register.py does not run in the plant"
  grep -q '"SessionStart"' "$T/.claude/settings.json" \
    || die ".claude/settings.json does not register the SessionStart status hook"
  python3 "$T/docs/graph/agnosticism-lint.py" --root "$T/docs/graph/protocols" >/dev/null \
    || die "installed agnosticism-lint.py does not run in the plant"
  local prc=0   # prose-lint findings (exit 1) are the tool working; exit 2 is not
  python3 "$T/docs/graph/prose-lint.py" --file "$T/docs/graph/skills/humanizer.md" >/dev/null 2>&1 || prc=$?
  [ "$prc" -ne 2 ] || die "installed prose-lint.py does not run in the plant"
  python3 "$T/.claude/agent-lint.py" --lint >/dev/null
  projection_parity "$ROOT/agents" "$T/.claude/agents" \
    || die "the install projection is not a faithful projection of the seed roster"
  (cd "$T" && python3 docs/graph/graph-lint.py >/dev/null) || die "the installed plant's graph does not lint clean"
  assert_cmd_roster "$T/.claude/commands" .md "claude-code commands"
  # The installed router SELECTS each entry arm: the ids of the compact `LOAD <n> ~<t>t`
  # block (SPEC-0003 §6), not the `skip` block that follows it.
  selected() {
    (cd "$T" && python3 docs/graph/graph-lint.py --plan "$1" 2>/dev/null) \
      | awk '/^LOAD [0-9]+ ~/{b=1; next} /^skip /{b=0} b && /^[a-z]+\./{print $1}'
  }
  assert_routes() {  # <task> <node-id>
    selected "$1" | grep -qx "$2" || die "routing: '$1' does not SELECT $2 (selected: $(selected "$1" | tr '\n' ' '))"
  }
  assert_routes "start a new project from nothing, the repo is empty" protocol.from-scratch
  assert_routes "just installed the seed, which protocol do I enter" protocol.initialize
  assert_routes "mkdir a new project and cd into it" protocol.from-scratch
  assert_routes "adopt this existing codebase into the graph by subsystem" protocol.grow
  local gone
  for gone in protocols/toolcraft.md skills/from-scratch-bootstrap.md; do
    [[ ! -e "$T/docs/graph/$gone" ]] || die "retired node still installed: $gone"
  done
  rm -rf "$T"
}

case_plant_facts_flags() {
  local P; P="$(mktemp -d)"
  "$ROOT/install.sh" claude-code --project-dir "$P" --copy --force \
    --environment-class staging --commit-attribution none \
    --deliverable-language en --comment-language en >/dev/null
  local k
  for k in 'environment_class: staging' 'commit_attribution: none' 'comment_language: en'; do
    grep -q "^  $k\$" "$P/docs/graph/index.md" || die "plant facts: '$k' not written"
  done
  "$ROOT/install.sh" claude-code --project-dir "$P" --copy --force --environment-class production >/dev/null 2>&1 \
    && die "plant facts: invalid environment_class accepted"
  grep -q '^  environment_class: staging$' "$P/docs/graph/index.md" || die "plant facts: a filled value was overwritten"
  # Without flags: the suite's claude-code base is a fresh install with none,
  # and its log is that run's output.
  plant_base claude-code --copy
  grep -q '^  environment_class: <' "$PLANT_BASE/docs/graph/index.md" || die "plant facts: placeholder should remain without flags"
  grep -q "plant facts still unset in docs/graph/index.md: environment_class commit_attribution deliverable_language comment_language" "$PLANT_BASE.log" \
    || { cat "$PLANT_BASE.log" >&2; die "NEXT STEP did not name every unset plant fact"; }
  rm -rf "$P"
}

case_opencode() {
  local T; T="$(mktemp -d)"
  fresh_copy "$T" opencode --copy
  # E23 OPENCODE_LEAD_PLAYS_THE_ORCHESTRATOR: the default agent is a primary file carrying the charter and its always-loaded nodes
  grep -qx 'mode: primary' "$T/.opencode/agents/orchestrator.md" || die "E23 OPENCODE_LEAD_PLAYS_THE_ORCHESTRATOR: orchestrator.md is not mode: primary"
  grep -q '^## Always loaded: ' "$T/.opencode/agents/orchestrator.md" || die "E23 OPENCODE_LEAD_PLAYS_THE_ORCHESTRATOR: orchestrator.md carries no always-loaded section"
  [[ ! -e "$T/opencode.jsonc" ]] || die "two opencode configs installed; precedence is unspecified"
  python3 - "$T/opencode.json" <<'EOF'
import json, sys
cfg = json.load(open(sys.argv[1]))
# opencode auto-loads AGENTS.md; the live schema sets additionalProperties:false.
assert "AGENTS.md" not in cfg.get("instructions", []), f"opencode double-load: {cfg.get('instructions')}"
assert cfg["$schema"] == "https://opencode.ai/config.json", f"stale $schema: {cfg['$schema']}"
for dead in ("agent", "agents", "commands", "tools", "permission"):
    assert dead not in cfg, f"{dead!r} is not placed: a deprecated version 1 field or one the projections own"
assert cfg.get("default_agent") == "orchestrator", "OPENCODE_LEAD_PLAYS_THE_ORCHESTRATOR: a new session must start in the orchestrator"
assert "subagent_depth" not in cfg, "the top-level subagent_depth is an unsupported legacy setting on OpenCode 2"
assert cfg["experimental"]["subagent_depth"] == 3, f"delegation depth capped: {cfg.get('experimental')}"
EOF
  assert_cmd_roster "$T/.opencode/commands" .md "opencode commands"
  # X920 EVERY_ROSTER_AGENT_IS_LAUNCHABLE: the architect may launch legal, and
  # every subagent file is named by some agent's subagent allow rule
  lead_allows "$T/.opencode/agents/architect.md" legal \
    || die "X920 EVERY_ROSTER_AGENT_IS_LAUNCHABLE: architect.md has no subagent allow for legal"
  local a n
  for a in "$T"/.opencode/agents/*.md; do
    n="${a##*/}"; n="${n%.md}"; [[ "$n" == orchestrator ]] && continue
    grep -qF "{action: \"subagent\", resource: \"$n\", effect: allow}" "$T"/.opencode/agents/*.md \
      || die "X920 EVERY_ROSTER_AGENT_IS_LAUNCHABLE: no agent's rules allow launching $n"
  done
  rm -rf "$T"
}

# X921 UNLAUNCHABLE_ROSTER_AGENT_FAILS_THE_ROSTER_GATE: on a copy of the seed
# roster, an agent no delegates_to names fails roster-justification --gaps,
# naming it and both fixes; `launched_by: none  # <reason>` clears it, and the
# key without a reason does not.
rj_edit() {  # $1=file  $2=old  $3=new: replace the first occurrence
  python3 -c 'import sys; p, o, n = sys.argv[1:4]; t = open(p).read(); assert o in t, o; open(p, "w").write(t.replace(o, n, 1))' "$@"
}
case_roster_launchable_lint() {
  local T out rc; T="$(mktemp -d)"
  mkdir -p "$T/tools" "$T/core"
  cp "$ROOT/tools/roster-justification.py" "$ROOT/tools/frontmatter.py" "$T/tools/"
  cp -R "$ROOT/agents" "$ROOT/protocols" "$ROOT/skills" "$T/"; cp -R "$ROOT/core/method" "$T/core/"
  python3 "$T/tools/roster-justification.py" --gaps >/dev/null 2>&1 \
    || die "X921 the clean roster copy fails roster-justification --gaps"
  rj_edit "$T/agents/01-architect.md" $'  - research-scout\n  - legal\n' $'  - research-scout\n'
  out="$(python3 "$T/tools/roster-justification.py" --gaps 2>&1)" && rc=0 || rc=$?
  [[ $rc -ne 0 ]] || die "X921 UNLAUNCHABLE_ROSTER_AGENT_FAILS_THE_ROSTER_GATE: an unlaunchable legal passed --gaps"
  grep "agents/14-legal.md: unlaunchable" <<<"$out" | grep 'architect' | grep -q 'launched_by: none' \
    || die "X921 the finding does not name legal, a launcher and both fixes: ${out:0:300}"
  rj_edit "$T/agents/14-legal.md" $'can_delegate: false\n' $'can_delegate: false\nlaunched_by: none\n'
  python3 "$T/tools/roster-justification.py" --gaps >/dev/null 2>&1 \
    && die "X921 launched_by: none with no reason cleared the finding"
  rj_edit "$T/agents/14-legal.md" $'launched_by: none\n' $'launched_by: none  # the owner launches it by hand\n'
  python3 "$T/tools/roster-justification.py" --gaps >/dev/null 2>&1 \
    || die "X921 launched_by: none with a reason did not clear the finding"
  rm -rf "$T"
}

# Codex CLI installs its native project files. Both config outputs must round
# trip a project path containing shell metacharacters and TOML escapes.
case_codex() {
  local W; W="$(cd "$(mktemp -d)" && pwd -P)"
  local T="$W/"$'a b&[c]#\'d\ne\tf' ERR="$W/err" OUT="$W/out" rel
  mkdir -p "$T"
  "$ROOT/install.sh" codex --project-dir "$T" --copy --force >/dev/null 2>"$ERR" \
    || { cat "$ERR" >&2; die "install.sh codex exited non-zero"; }
  ! grep -q 'DEPRECATED' "$ERR" || die "install.sh codex printed a DEPRECATED line"
  for rel in AGENTS.md .codex/agents/orchestrator.toml .codex/agents/implementer.toml \
      .codex/hooks.json .codex/hook.py .codex/route-hook.py .codex/status-hook.py \
      .codex/bound-hook.py \
      .agents/skills/context-router/SKILL.md .agents/skills/validate-knowledge/SKILL.md \
      docs/graph/templates/prompts/handback-payload.md; do
    need "$T/$rel" codex
  done
  [[ ! -e "$T/.codex/agents/00-orchestrator.md" && ! -e "$T/.codex/skills" ]] \
    || die "fresh Codex install placed legacy projections"
  cmp -s "$ROOT/integrations/codex/hooks.json" "$T/.codex/hooks.json" \
    || die "Codex hook config differs from the static project-relative template"
  assert_cmd_roster "$T/.agents/skills" /SKILL.md "Codex command skills" cypress-
  local S="$T/.codex/codex-config-snippet.toml"
  EXPECT="$T" python3 "$ROOT/tests/helpers/codex-path-roundtrip.py" "$S" \
    || die "Codex snippet does not carry the installed skill paths intact"
  "$ROOT/install.sh" codex --project-dir "$T" --print-config >"$OUT" 2>"$ERR" \
    || { cat "$ERR" >&2; die "codex --print-config exited non-zero"; }
  ! grep -q 'DEPRECATED' "$OUT" "$ERR" || die "codex --print-config printed a DEPRECATED line"
  cmp -s "$S" "$OUT" || die "codex --print-config stdout differs from the round-tripped config snippet"
  rm -rf "$W"
}

# The installer quotes its target everywhere, not only in the codex snippet.
case_claude_code_ampersand_path() {
  local W; W="$(cd "$(mktemp -d)" && pwd -P)"
  mkdir -p "$W/a&b-cc"
  "$ROOT/install.sh" claude-code --project-dir "$W/a&b-cc" >"$W/log" 2>&1 \
    || { cat "$W/log" >&2; die "claude-code install into a directory with '&' did not exit 0"; }
  rm -rf "$W"
}

# The base is a first install.sh github-copilot into an empty target; its
# stderr is $PLANT_BASE.err.
case_github_copilot() {
  local T; T="$(mktemp -d)"
  plant_base github-copilot --copy \
    || die "LEGACY_INSTALL_STILL_SUCCEEDS: install.sh github-copilot exited non-zero"
  plant_copy "$T"
  assert_one_deprecated_line "$PLANT_BASE.err" github-copilot
  need "$T/.github/copilot-instructions.md" github-copilot
  need "$T/.github/prompts/recover.prompt.md" github-copilot
  assert_cmd_roster "$T/.github/prompts" .prompt.md "github-copilot prompts"
  rm -rf "$T"
}

case_prime_agent() {
  local T; T="$(mktemp -d)"
  fresh_copy "$T" prime-agent --copy
  need "$T/.prime/agent/extensions/route-extension.ts" prime-agent
  need "$T/.prime/agent/APPEND_SYSTEM.md" prime-agent
  python3 - "$T/.prime/agent/settings.json" <<'EOF'
import json, sys
cfg = json.load(open(sys.argv[1]))
# resource paths resolve against .prime/agent/, so a ".prime/" prefix double-nests
for key in ("extensions", "skills", "prompts"):
    for entry in cfg.get(key, []):
        assert not entry.startswith(".prime/"), f"{key} entry {entry!r} is prefixed; use a bare name"
assert "rlmMaxDepth" not in cfg, "rlmMaxDepth in project settings is silently ignored"
EOF
  assert_cmd_roster "$T/.prime/agent/prompts" .md "prime-agent prompts"
  rm -rf "$T"
}

# A seed under a glob-metachar path lands files at the declared destinations.
# A symlink named 'seed [copy]' gives install.sh that path without copying the tree.
case_glob_metachar() {
  local SB D; SB="$(mktemp -d)"; D="$(mktemp -d)"
  ln -s "$ROOT" "$SB/seed [copy]"
  bash "$SB/seed [copy]/install.sh" codex --project-dir "$D" --copy >/dev/null 2>&1
  need "$D/docs/graph/protocols/deliver.md" "glob-metachar-seed-path"
  need "$D/docs/graph/method/tiers.md" "glob-metachar-seed-path"
  rm -rf "$D" "$SB"
}

# Without ln -s the kernel copies converge and identical re-runs make no backup.
case_no_symlink_churn() {
  local SHIM D n; SHIM="$(mktemp -d)"; D="$(mktemp -d)"
  printf '#!/bin/sh\nexit 1\n' > "$SHIM/ln"; chmod +x "$SHIM/ln"
  PATH="$SHIM:$PATH" "$ROOT/install.sh" $EVERY_HOST --project-dir "$D" --copy >/dev/null
  PATH="$SHIM:$PATH" "$ROOT/install.sh" $EVERY_HOST --project-dir "$D" --copy >/dev/null
  n="$(find "$D" -name '*.bak-*' | wc -l)"
  [[ "$n" -eq 0 ]] || die "no-symlink kernel churn: $n .bak file(s) on identical re-runs"
  cmp -s "$D/CLAUDE.md" "$D/AGENTS.md" || die "no-symlink kernels drifted apart"
  rm -rf "$D" "$SHIM"
}

# The kernel mandates docs/graph/agent-lint.py --route on every harness.
case_universal_router() {
  local tool D
  for tool in $EVERY_HOST; do
    D="$(mktemp -d)"; fresh_copy "$D" "$tool" --copy
    (cd "$D" && python3 docs/graph/agent-lint.py --lint >/dev/null) || die "$tool: --lint failed in-plant"
    (cd "$D" && python3 docs/graph/agent-lint.py --route "audit the diff against the spec" >/dev/null) \
      || die "$tool: --route failed in-plant"
    (cd "$D" && python3 docs/graph/agent-lint.py --eval >/dev/null) || die "$tool: --eval failed in-plant"
    rm -rf "$D"
  done
}

# Copilot agent tools derive from each agent's allowlist, not one superset.
case_copilot_projection_tools() {
  local D; D="$(mktemp -d)"; fresh_copy "$D" github-copilot --copy
  local A="$D/.github/agents"
  ! grep -q "editFiles" "$A/reviewer.agent.md" || die "copilot: reviewer (no Write/Edit) was granted editFiles"
  # runTasks follows Bash in each agent's own allowlist, both ways.
  python3 - "$D/docs/graph/agents" "$A" <<'PY' || die "copilot: runTasks does not follow each agent's Bash grant (see above)"
import re, sys
from pathlib import Path
home, views, bad = Path(sys.argv[1]), Path(sys.argv[2]), []
for f in sorted(home.glob("[0-9]*.md")):
    fm = re.match(r"^---\n(.*?)\n---\n", f.read_text(encoding="utf-8"), re.S).group(1)
    m = re.search(r"^tools:\s*\[([^\]]*)\]", fm, re.M)
    bash = "Bash" in {t.strip() for t in (m.group(1).split(",") if m else [])}
    view = views / (re.sub(r"^[0-9]+-", "", f.stem) + ".agent.md")
    if bash != ("runTasks" in view.read_text(encoding="utf-8")):
        bad.append(f"{view.name}: Bash={bash}")
if bad:
    sys.exit("; ".join(bad))
PY
  ! grep -q "githubRepo" "$A/implementer.agent.md" || die "copilot: implementer (no web tools) was granted githubRepo"
  grep -q "editFiles" "$A/implementer.agent.md" || die "copilot: implementer lost editFiles"
  grep -q "runCommands" "$A/ui-ux-designer.agent.md" || die "copilot: ui-ux-designer lost runCommands"
  grep -q "githubRepo" "$A/devils-advocate.agent.md" || die "copilot: devils-advocate (WebSearch) lost githubRepo"
  rm -rf "$D"
}

# The stamp carries the manifest version, and a re-install over an older one
# records installed_from: the base a graft's three-way merge needs.
case_seed_stamp() {
  local D; D="$(mktemp -d)"; fresh_copy "$D" claude-code --copy
  python3 - "$D/.cypress/seed.json" "$ROOT/manifest.json" <<'PY'
import json, sys
stamp, want = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))["version"]
assert stamp["seed"] == "cypress" and stamp["version"] == want, f"stamp {stamp} != manifest {want}"
assert "installed_from" not in stamp, "a first install has nothing to advance from"
stamp["version"] = "0.0.1-old"
open(sys.argv[1], "w").write(json.dumps(stamp, indent=2) + "\n")
PY
  "$ROOT/install.sh" claude-code --project-dir "$D" --copy --force >/dev/null
  python3 - "$D/.cypress/seed.json" <<'PY'
import json, sys
s = json.load(open(sys.argv[1]))
assert s["installed_from"] == "0.0.1-old" and s["version"] != "0.0.1-old", s
PY
  rm -rf "$D"
}

# E1 ALL_EXCLUDES_LEGACY_HOSTS: `all` installs the maintained hosts only, names
# no frozen host as deprecated, and stamps exactly those four.
caseALL_EXCLUDES_LEGACY_HOSTS() {
  local D d; D="$(mktemp -d)"; fresh_copy "$D" all --copy
  ! grep -q 'DEPRECATED' "$PLANT_BASE.log" || die "ALL_EXCLUDES_LEGACY_HOSTS: install.sh all printed a DEPRECATED line"
  for d in .claude .opencode .prime/agent .codex/agents .agents/skills; do
    [[ -d "$D/$d" ]] || die "ALL_EXCLUDES_LEGACY_HOSTS: install.sh all did not place $d/"
  done
  [[ ! -e "$D/.github" ]] || die "ALL_EXCLUDES_LEGACY_HOSTS: install.sh all placed .github/"
  python3 -c 'import json,sys; t=json.load(open(sys.argv[1]))["tools"]; sys.exit(None if t == "claude-code opencode prime-agent codex" else f"ALL_EXCLUDES_LEGACY_HOSTS: stamp tools is {t!r}")' \
    "$D/.cypress/seed.json"
  rm -rf "$D"
}

# E5 PRE_GROWTH_POINTER_LIVES_IN_THE_PLACEHOLDER_INDEX (ADR-0017): one delimited
# block in the placeholder index, a kernel naming neither pointer, and (guard) a
# re-install leaves a plant-owned index with no block byte-identical.
case_pre_growth_pointer() {
  local D name; D="$(mktemp -d)"; fresh_copy "$D" claude-code --copy
  # E5 case_pre_growth_block_in_index
  python3 - "$D/docs/graph/index.md" <<'PY'
import sys
lines = open(sys.argv[1], encoding="utf-8").read().splitlines()
opens = [i for i, l in enumerate(lines) if l == "<!-- pre-growth: grow removes this block -->"]
closes = [i for i, l in enumerate(lines) if l == "<!-- /pre-growth -->"]
if len(opens) != 1 or len(closes) != 1 or closes[0] < opens[0]:
    sys.exit(f"E5 PRE_GROWTH_POINTER_LIVES_IN_THE_PLACEHOLDER_INDEX: index.md holds {len(opens)} pre-growth opening and {len(closes)} closing line(s)")
block = "\n".join(lines[opens[0] + 1:closes[0]])
for name in ("EXPERT_SEED_INSTALL_PROMPT.md", "protocol.initialize"):
    if name not in block:
        sys.exit(f"E5: the pre-growth block does not name {name}")
PY
  # E5 case_pre_growth_kernel_names_neither
  for name in EXPERT_SEED_INSTALL_PROMPT.md protocol.initialize; do
    ! grep -qF "$name" "$D/CLAUDE.md" || die "E5 (kernel): the placed CLAUDE.md names $name"
  done
  # E5 case_pre_growth_index_is_plant_owned (guard)
  awk '/^<!-- pre-growth: grow removes this block -->$/{s=1} !s{print} /^<!-- \/pre-growth -->$/{s=0}' \
    "$D/docs/graph/index.md" > "$D/index.before"
  printf '\nA grown plant router line.\n' >> "$D/index.before"
  cp "$D/index.before" "$D/docs/graph/index.md"
  "$ROOT/install.sh" claude-code --project-dir "$D" --copy >/dev/null 2>&1 || die "E5 (re-install): the re-install failed"
  cmp -s "$D/index.before" "$D/docs/graph/index.md" \
    || die "E5 (re-install): a re-install changed a plant-owned index.md that has no pre-growth block"
  rm -rf "$D"
}

# E6 CODE_ANCHOR_TOOL_IS_PLACED (ADR-0018): the tool the session hooks call is
# placed byte-identical, and the installer writes no anchor.
case_code_anchor_tool() {
  local D; D="$(mktemp -d)"; fresh_copy "$D" all --copy
  cmp -s "$ROOT/tools/code-anchor.py" "$D/docs/graph/code-anchor.py" \
    || die "E6 CODE_ANCHOR_TOOL_IS_PLACED: docs/graph/code-anchor.py is missing or differs from tools/code-anchor.py"
  [[ ! -e "$D/.cypress/anchor.json" ]] || die "E6: install.sh wrote .cypress/anchor.json; only canonize records one"
  rm -rf "$D"
}

# E24 ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS (SPEC-0001): a full
# install places the role composer byte-identical beside frontmatter.py, it
# composes a role from the plant, and an identical re-install neither rewrites
# nor backs it up.
case_role_composer_placed() {
  local D; D="$(mktemp -d)"; fresh_copy "$D" all --copy
  cmp -s "$ROOT/tools/agent_compose.py" "$D/docs/graph/agent_compose.py" \
    || die "E24 ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS: docs/graph/agent_compose.py is missing or differs from tools/agent_compose.py"
  local out; out="$(cd "$D" && python3 docs/graph/agent_compose.py --role implementer --inspect)" \
    || die "E24: the placed composer exited non-zero inspecting a role in the plant"
  grep -q '^adaptation: none' <<<"$out" || die "E24: the placed composer does not inspect a role in the plant: ${out:0:300}"
  bash "$ROOT/install.sh" all --project-dir "$D" --copy >/dev/null 2>&1 || die "E24: the identical re-install failed"
  [[ -z "$(find "$D/docs/graph" -maxdepth 1 -name 'agent_compose.py.bak-*')" ]] \
    || die "E24: an identical re-install backed up docs/graph/agent_compose.py"
  cmp -s "$ROOT/tools/agent_compose.py" "$D/docs/graph/agent_compose.py" || die "E24: the re-install changed the composer"
  rm -rf "$D"
}

# E14 METRICS_READER_RUNS_IN_A_FRESH_PLANT (SPEC-0006): the placed session-metrics
# reader runs from the plant root with no argument but --labels, and reads the
# plant's own placed deliver node.
# Asserts SPEC-0006 METRICS_READER_RUNS_IN_A_FRESH_PLANT.
case_session_metrics_in_plant() {
  local D out rc=0; D="$(mktemp -d)"; fresh_copy "$D" all --copy
  [[ -f "$D/docs/graph/protocols/deliver.md" ]] \
    || die "E14: harness: the fresh plant has no docs/graph/protocols/deliver.md"
  out="$(cd "$D" && python3 docs/graph/session-metrics.py --labels 2>&1)" || rc=$?
  [[ "$rc" -eq 0 ]] || die "E14 METRICS_READER_RUNS_IN_A_FRESH_PLANT: python3 docs/graph/session-metrics.py --labels exited $rc in a fresh plant: ${out:0:300}"
  grep -qx 'Tier' <<<"$out" || die "E14: the placed reader printed no 'Tier' label: ${out:0:300}"
  rm -rf "$D"
}

# E15 SOURCE_INDEX_IS_PLACED (SPEC-0007): the source index and the three siblings
# it loads by path are placed byte-identical; the installer writes no plant
# config (the cache an install's build writes is INSTALL_RUNS_THE_BUILD's, X467);
# the placed tool builds in the fresh plant.
case_source_index_placed() {
  local D f out rc=0; D="$(mktemp -d)"; fresh_copy "$D" all --copy
  for f in source-index.py source_paths.py plant_walk.py source_readers.py; do
    cmp -s "$ROOT/tools/$f" "$D/docs/graph/$f" \
      || die "E15 SOURCE_INDEX_IS_PLACED: docs/graph/$f is missing or differs from tools/$f"
  done
  [[ ! -e "$D/docs/graph/source-index.json" ]] || die "E15: install.sh wrote docs/graph/source-index.json; only the plant writes its config"
  out="$(cd "$D" && python3 docs/graph/source-index.py build 2>&1)" || rc=$?
  [[ "$rc" -eq 0 ]] || die "E15: python3 docs/graph/source-index.py build exited $rc in a fresh plant: ${out:0:300}"
  rm -rf "$D"
}

# An index with no frontmatter is not "already declared": it gains the block.
case_plant_facts_index_no_fm() {
  local D out; D="$(mktemp -d)"; mkdir -p "$D/docs/graph"
  printf '<!--\ntemplate note\n-->\n\n# The router\n' > "$D/docs/graph/index.md"
  out="$("$ROOT/install.sh" claude-code --project-dir "$D" --copy --force \
          --environment-class staging --commit-attribution none \
          --deliverable-language en --comment-language en 2>&1)"
  ! grep -q "already declared" <<<"$out" || { printf '%s\n' "$out" >&2; die "an ABSENT plant fact was reported as already declared"; }
  python3 - "$D/docs/graph/index.md" <<'PY'
import re, sys
t = open(sys.argv[1]).read()
m = re.match(r"\A---\n(.*?)\n---\n", t, re.S)
assert m, "no frontmatter was created over an index that had none"
for k, v in (("environment_class", "staging"), ("commit_attribution", "none"),
             ("deliverable_language", "en"), ("comment_language", "en")):
    assert re.search(rf"^  {k}: {v}$", m.group(1), re.M), f"{k} not written: {m.group(1)!r}"
assert "# The router" in t, "the index body was lost"
PY
  rm -rf "$D"
}

# A declared value is never overwritten, and a re-run is idempotent.
case_plant_facts_declared() {
  local D out; D="$(mktemp -d)"; mkdir -p "$D/docs/graph"
  printf -- '---\ngrown: true\nplant:\n  environment_class: real-production\n  commit_attribution: none\n  deliverable_language: it\n  comment_language: it\n---\n\n# The router\n' \
    > "$D/docs/graph/index.md"
  out="$("$ROOT/install.sh" claude-code --project-dir "$D" --copy --force --environment-class staging 2>&1)"
  grep -q "already declared as real-production" <<<"$out" || { printf '%s\n' "$out" >&2; die "a declared value was not reported as declared"; }
  grep -q '^  environment_class: real-production$' "$D/docs/graph/index.md" || die "a declared plant fact was overwritten by a flag"
  "$ROOT/install.sh" claude-code --project-dir "$D" --copy --force --environment-class staging >/dev/null 2>&1
  [ "$(grep -c '^plant:' "$D/docs/graph/index.md")" = 1 ] || die "a re-run duplicated the plant: block"
  [ "$(grep -c '^---$' "$D/docs/graph/index.md")" = 2 ] || die "a re-run duplicated the frontmatter fence"
  rm -rf "$D"
}

# A block that predates one key gains it, in the template's words and in order.
case_plant_facts_partial() {
  local D idx; D="$(mktemp -d)"; mkdir -p "$D/docs/graph"
  idx="$D/docs/graph/index.md"
  printf -- '---\ngrown: false\nexample:\n  deliverable_language: fr\nplant:\n  environment_class: mixed\n  commit_attribution: none\n  # owner note\n\nother:\n  comment_language: de\n---\n\n# The router\n' > "$idx"
  cp "$idx" "$D/before"
  "$ROOT/install.sh" claude-code --project-dir "$D" --copy --force --deliverable-language en >/dev/null 2>&1
  python3 - "$idx" "$D/before" <<'PY'
from pathlib import Path
import sys
idx, before = map(Path, sys.argv[1:])
anchor = b"  commit_attribution: none\n"
expected = before.read_bytes().replace(anchor, anchor + b"  deliverable_language: en\n  comment_language: <bcp47>\n")
assert idx.read_bytes() == expected, "MISSING_PLANT_FACT_KEY_IS_ADDED_IN_ORDER: check only the plant block"
assert [p.read_bytes() for p in idx.parent.glob("index.md.bak-*")] == [before.read_bytes()], "BACKUP_BEFORE_REPLACE"
PY
  python3 "$ROOT/tools/graft-audit.py" "$D" "$ROOT" > "$D/fill" || die "plant facts fill failed the backup audit"
  grep -q "'FACTS-FILLED': 1" "$D/fill" || die "EVERY_BACKUP_IS_CLASSIFIABLE: unclassified plant fill"
  printf 'Unrelated change.\n' >> "$idx"
  if python3 "$ROOT/tools/graft-audit.py" "$D" "$ROOT" > "$D/altered"; then
    die "an unrelated edit passed as a facts fill"
  fi
  grep -q 'knowledge overwrite' "$D/altered" || die "unrelated edit was not named"
  rm -rf "$D"
}


# A plant: block the installer cannot read in full still installs: lines it does
# not recognise stay byte for byte, and an ambiguous map is left unedited.
case_plant_facts_unrecognised_lines() {
  local D idx; D="$(mktemp -d)"; mkdir -p "$D/docs/graph"
  idx="$D/docs/graph/index.md"
  printf -- '---\ngrown: true\nplant:\n  environment_class: staging\n  commit_attribution: >\n    Co-Authored-By: x\n  build-host: ci\n  notes:\n  - a\n  hosts:\n    primary: b\n  deliverable_language:\n    - Italian\n    - English\n\n---\n\n# The router\n' > "$idx"
  cp "$idx" "$D/before"
  "$ROOT/install.sh" claude-code --project-dir "$D" --copy --force \
    --commit-attribution none --deliverable-language en --comment-language en >"$D/log" 2>&1 \
    || { cat "$D/log" >&2; die "an unrecognised plant: line stopped the install"; }
  [[ -f "$D/EXPERT_SEED_INSTALL_PROMPT.md" ]] || die "the install did not finish"
  python3 - "$idx" "$D/before" <<'PY'
from pathlib import Path
import sys
idx, before = map(Path, sys.argv[1:])
anchor = b"    - English\n"
expected = before.read_bytes().replace(anchor, anchor + b"  comment_language: en\n")
assert idx.read_bytes() == expected, idx.read_bytes()
PY
  python3 "$ROOT/tools/graft-audit.py" "$D" "$ROOT" > "$D/fill" || { cat "$D/fill" >&2; die "the fill failed the backup audit"; }
  grep -q "'FACTS-FILLED': 1" "$D/fill" || die "a fill beside unrecognised lines was not classified"
  local shape
  for shape in 'plant:\n  environment_class: mixed\nplant:\n  comment_language: it\n' \
               'plant: {environment_class: mixed}\n' \
               'plant:\n  environment_class: mixed\n  environment_class: staging\n' \
               'plant:\n- mixed\n'; do
    printf -- "---\ngrown: true\n$shape---\n\n# The router\n" > "$idx"
    cp "$idx" "$D/before"
    "$ROOT/install.sh" claude-code --project-dir "$D" --copy --force --comment-language en >"$D/log" 2>&1 \
      || { cat "$D/log" >&2; die "an ambiguous plant: map stopped the install: $shape"; }
    cmp -s "$idx" "$D/before" || die "an ambiguous plant: map was edited: $shape"
    grep -q 'plant facts not written' "$D/log" || die "an ambiguous plant: map was not named: $shape"
  done
  rm -rf "$D"
}

# ---- The model map (ADR-0022): E7 to E11, SPEC-0001 ----------------------
# Each of E8 to E11 runs every arm and reports all its failed arms at once, so
# one red arm never hides the next (arm_fail, then arms_done).
ARM_FAILS=()
arm_fail() { ARM_FAILS+=("$*"); }
arms_done() {
  [[ ${#ARM_FAILS[@]} -eq 0 ]] || die "$1: ${#ARM_FAILS[@]} arm(s) failed: $(printf '[%s] ' "${ARM_FAILS[@]}")"
}

# map_edit <models.md> <op> <class> <effort> [value]: edit one row of the
# `## Map` table. op: cell (set the opencode cell), class (set the class
# cell), drop (delete the row).
map_edit() {
  python3 - "$@" <<'PY'
import re, sys
path, op, cls, eff = sys.argv[1:5]
val = sys.argv[5] if len(sys.argv) > 5 else ""
lines = open(path, encoding="utf-8").read().split("\n")
# Only the Map section belongs to OpenCode. Codex has a separate selector
# table with the same class and effort keys.
start = lines.index("## Map") + 1
end = next((i for i in range(start, len(lines)) if lines[i].startswith("## ")), len(lines))
hit = [i for i, l in enumerate(lines[start:end], start) if re.match(rf"^\|\s*{cls}\s*\|\s*{eff}\s*\|", l)]
if len(hit) != 1:
    sys.exit(f"map_edit: {len(hit)} Map rows for {cls} | {eff} in {path}")
cells = lines[hit[0]].strip().strip("|").split("|")
if op == "drop":
    del lines[hit[0]]
else:
    cells[{"cell": 3, "class": 0}[op]] = f" {val} "
    lines[hit[0]] = "|" + "|".join(cells) + "|"
open(path, "w", encoding="utf-8").write("\n".join(lines))
PY
}

# expect_projection <graph home> <projection> <model|->: the projection is the
# native OpenCode 2 file of its graph home (OPENCODE_AGENT_IS_NATIVE): native
# frontmatter (`description:`, `mode:`, `permissions:`, no `tools:` list and no
# seed-only field), a `model: <model>` line or none for `-`, then the charter's
# body unchanged.
expect_projection() {
  python3 - "$@" <<'PY'
import re, sys
home, proj, want = sys.argv[1:4]
raw = open(home, encoding="utf-8").read()
hfm = re.match(r"\A---\n.*?\n---\n", raw, re.S)
if not hfm or not re.search(r"^model:[^\n]*\n", hfm.group(0), re.M):
    sys.exit(f"{home}: no frontmatter model: line to project")
try:
    got = open(proj, encoding="utf-8").read()
except OSError as e:
    sys.exit(f"{proj}: {e}")
pfm = re.match(r"\A---\n(.*?)\n---\n", got, re.S)
if not pfm:
    sys.exit(f"{proj}: no frontmatter")
fm = pfm.group(1)
model = next((l for l in fm.split("\n") if l.startswith("model:")), None)
if (want == "-") != (model is None) or (model is not None and model != f"model: {want}"):
    sys.exit(f"{proj} != {home} with model {want!r} (projection's: {model!r})")
for need in ("description:", "mode:", "permissions:"):
    if not re.search(rf"^{need}", fm, re.M):
        sys.exit(f"{proj}: native frontmatter has no {need}")
for gone in ("tools:", "effort:", "can_delegate:", "routing_triggers:", "tier:", "owns:"):
    if re.search(rf"^{gone}", fm, re.M):
        sys.exit(f"{proj}: carries the seed-only field {gone}")
body = raw[hfm.end():].strip("\n")
if body not in got[pfm.end():]:
    sys.exit(f"{proj}: does not carry the charter body of {home}")
PY
}

# plant_agent <path> <name> <model> <effort>: a plant-authored agent node.
plant_agent() {
  printf -- '---\nname: %s\ndescription: owns the plant-only %s work\norigin: project\ntools: [Read, Grep]\nmodel: %s\neffort: %s\nrouting_triggers:\n  - "tend the %s borogove"\ncan_delegate: false\n---\n\nA plant agent.\n' \
    "$2" "$2" "$3" "$4" "$2" > "$1"
}

# tree_digest <dir>: one digest over every regular file's path and bytes.
tree_digest() {
  (cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) | sha256sum
}

# E7 MODEL_MAP_TEMPLATE_IS_PLACED (guard): the template is placed on a fresh
# install and is plant-owned from then on. Asserts SPEC-0001 MODEL_MAP_TEMPLATE_IS_PLACED.
case_model_map_placed() {
  local D; D="$(mktemp -d)"; fresh_copy "$D" claude-code --copy
  cmp -s "$ROOT/templates/docs/models.md" "$D/docs/graph/models.md" \
    || die "E7 MODEL_MAP_TEMPLATE_IS_PLACED: docs/graph/models.md is missing or differs from templates/docs/models.md"
  printf '\nA plant row note.\n' >> "$D/docs/graph/models.md"
  cp "$D/docs/graph/models.md" "$D/models.edited"
  "$ROOT/install.sh" all --project-dir "$D" --copy >/dev/null 2>&1 || die "E7: install.sh all over the plant failed"
  cmp -s "$D/models.edited" "$D/docs/graph/models.md" || die "E7: install.sh all changed the plant-owned docs/graph/models.md"
  [[ -z "$(find "$D/docs/graph" -maxdepth 1 -name 'models.md.bak-*')" ]] || die "E7: install.sh all left a backup beside docs/graph/models.md"
  rm -rf "$D"
}

# E8 OPENCODE_MODEL_FROM_MAP: a filled opencode cell becomes the projection's
# model: line; the projection is generated. Asserts SPEC-0001 OPENCODE_MODEL_FROM_MAP.
case_opencode_model_from_map() {
  local T S G; T="$(mktemp -d)"; S="$(mktemp -d)"; fresh_copy "$T" opencode --copy
  G="$T/docs/graph"
  map_edit "$G/models.md" cell authoring high '`provider-a/model-x`'
  map_edit "$G/models.md" cell investigation medium '`provider-b/model-y`'
  map_edit "$G/models.md" cell investigation low '`provider-c/model-z`'
  plant_agent "$G/agents/zz-cheap.md" zz-cheap haiku high      # S3: haiku reads investigation-low
  "$ROOT/install.sh" opencode --project-dir "$T" --copy >/dev/null 2>&1 || die "E8: install.sh opencode over the filled map failed"
  local A="$T/.opencode/agents" why
  why="$(expect_projection "$G/agents/01-architect.md" "$A/architect.md" provider-a/model-x 2>&1)" || arm_fail "opus/high: $why"
  why="$(expect_projection "$G/agents/10-research-scout.md" "$A/research-scout.md" provider-b/model-y 2>&1)" || arm_fail "sonnet/medium: $why"
  why="$(expect_projection "$G/agents/zz-cheap.md" "$A/zz-cheap.md" provider-c/model-z 2>&1)" || arm_fail "plant haiku/high: $why"
  python3 - "$T/.cypress/seed.json" <<'PY' || arm_fail "stamp: opencode's agent_projections entry is not verbatim false"
import json, sys
e = [p for p in json.load(open(sys.argv[1])).get("agent_projections", []) if p.get("tool") == "opencode"]
sys.exit(0 if len(e) == 1 and e[0].get("verbatim") is False else 1)
PY
  "$ROOT/install.sh" opencode --project-dir "$S" --symlink >/dev/null 2>&1 || die "E8: install.sh opencode --symlink failed"
  [[ -f "$S/.opencode/agents/architect.md" && ! -L "$S/.opencode/agents/architect.md" ]] \
    || arm_fail "--symlink: .opencode/agents/architect.md is a link, not a generated file"
  arms_done "E8 OPENCODE_MODEL_FROM_MAP"
  rm -rf "$T" "$S"
}

# E9 OPENCODE_NO_MAP_ROW_NO_MODEL_LINE: an unfilled, `-` or missing row, and
# `inherit`, project no model: line, and the run says how many agents run on
# their caller's model. Asserts SPEC-0001 OPENCODE_NO_MAP_ROW_NO_MODEL_LINE.
case_opencode_no_map_row() {
  local D OUT G A f name n why; D="$(mktemp -d)"; OUT="$(mktemp)"
  # The base is a fresh install.sh opencode; its stdout is $PLANT_BASE.out.
  plant_base opencode --copy || die "E9: a fresh install.sh opencode exited non-zero"
  plant_copy "$D"
  G="$D/docs/graph"; A="$D/.opencode/agents"; n=0; local bad=0
  for f in "$G"/agents/*.md; do
    name="$(basename "$f")"
    case "$name" in _*|index.md|README.md) continue ;; esac
    n=$((n + 1))
    why="$(expect_projection "$f" "$A/${name#[0-9][0-9]-}" - 2>&1)" || { bad=$((bad + 1)); [[ $bad -gt 1 ]] || arm_fail "unfilled template: $why"; }
  done
  [[ $bad -le 1 ]] || arm_fail "unfilled template: $bad of $n projections carry a model: line"
  [[ "$(grep -F 'docs/graph/models.md' "$PLANT_BASE.out" | grep -cw -- "$n")" -eq 1 ]] \
    || arm_fail "stdout has no single line naming docs/graph/models.md and the $n agents with no model: line"
  map_edit "$G/models.md" cell authoring high '`provider-a/model-x`'
  map_edit "$G/models.md" cell authoring medium '-'
  map_edit "$G/models.md" drop investigation medium
  plant_agent "$G/agents/zz-own.md" zz-own inherit high          # S3: inherit has no row
  plant_agent "$G/agents/zz-copy.md" zz-copy provider-q/model-q high   # §6: any other value is copied as is
  "$ROOT/install.sh" opencode --project-dir "$D" --copy >"$OUT" 2>/dev/null || die "E9: install.sh opencode over a partly filled map failed"
  why="$(expect_projection "$G/agents/02-implementer.md" "$A/implementer.md" - 2>&1)" || arm_fail "'-' cell: $why"
  why="$(expect_projection "$G/agents/10-research-scout.md" "$A/research-scout.md" - 2>&1)" || arm_fail "missing row: $why"
  why="$(expect_projection "$G/agents/zz-own.md" "$A/zz-own.md" - 2>&1)" || arm_fail "plant inherit: $why"
  why="$(expect_projection "$G/agents/01-architect.md" "$A/architect.md" provider-a/model-x 2>&1)" || arm_fail "filled cell: $why"
  why="$(expect_projection "$G/agents/zz-copy.md" "$A/zz-copy.md" provider-q/model-q 2>&1)" || arm_fail "copy-through: $why"
  # The count, where it differs from the total: opus/high agents take the one
  # filled cell, zz-copy carries its own value, every other agent inherits.
  local carriers=1
  for f in "$G"/agents/*.md; do
    case "$(basename "$f")" in _*|index.md|README.md) continue ;; esac
    grep -qx 'model: opus' "$f" && grep -qx 'effort: high' "$f" && carriers=$((carriers + 1))
  done
  [[ "$(grep -cF "opencode: $((n + 2 - carriers)) of $((n + 2)) agents carry no model: line" "$OUT")" -eq 1 ]] \
    || arm_fail "count: stdout has no line 'opencode: $((n + 2 - carriers)) of $((n + 2)) agents carry no model: line': $(grep -F 'opencode:' "$OUT" | head -3)"
  arms_done "E9 OPENCODE_NO_MAP_ROW_NO_MODEL_LINE"
  rm -rf "$D" "$OUT"
}

# E11 OPENCODE_CHECK_DETECTS_DRIFT and MODEL_MAP_UNREADABLE (its arm (f)):
# --check renders the projections from the graph and the map, compares them,
# and writes nothing. Asserts SPEC-0001 OPENCODE_CHECK_DETECTS_DRIFT.
# E10 OPENCODE_MAP_UNREADABLE_FAILS_CLOSED and MODEL_MAP_UNREADABLE, the closing
# arms on the same plant: after (f) its authoring-high cell is filled and
# projected, then changed, and a map row has class premium. A map that breaks
# the grammar stops `install.sh opencode` before any projection is touched.
# Asserts SPEC-0001 OPENCODE_MAP_UNREADABLE_FAILS_CLOSED.
case_opencode_check_drift() {
  local P ERR SNAP out rc before; P="$(mktemp -d)"; ERR="$(mktemp)"; SNAP="$(mktemp -d)"
  fresh_copy "$P" opencode --copy
  map_edit "$P/docs/graph/models.md" cell authoring high '`provider-a/model-x`'
  "$ROOT/install.sh" opencode --project-dir "$P" --copy >/dev/null 2>&1 || die "E11: setup re-install over the filled map failed"
  # check_run <all|opencode>: one --check run; out, ERR and rc hold its result,
  # and the plant's digest must not move.
  check_run() {
    before="$(tree_digest "$P")"
    out="$("$ROOT/install.sh" "$1" --check --project-dir "$P" 2>"$ERR")" && rc=0 || rc=$?
    out="$out $(cat "$ERR")"
    [[ "$(tree_digest "$P")" == "$before" ]] || arm_fail "$2: $1 --check wrote into the plant"
  }
  check_run opencode "(a) in sync"
  [[ $rc -eq 0 ]] || arm_fail "(a) in sync: --check exited $rc"
  { grep -q 'opencode' <<<"$out" && grep -q 'up to date' <<<"$out"; } || arm_fail "(a) in sync: output does not say the opencode projections are up to date: ${out:0:200}"
  printf '\nA hand edit.\n' >> "$P/.opencode/agents/architect.md"
  check_run opencode "(b) hand edit"
  [[ $rc -ne 0 ]] || arm_fail "(b) hand edit: --check exited 0"
  grep -q 'architect.md' <<<"$out" || arm_fail "(b) hand edit: --check does not name architect.md"
  "$ROOT/install.sh" opencode --project-dir "$P" --copy >/dev/null 2>&1 || die "E11: the restoring re-install failed"
  [[ -n "$(find "$P/.opencode/agents" -name '*.bak-*')" ]] || arm_fail "(c) setup: the restoring re-install left no backup, so the arm asserts nothing"
  check_run opencode "(c) backups excluded"
  [[ $rc -eq 0 ]] || arm_fail "(c) backups excluded: --check exited $rc after the restoring re-install"
  map_edit "$P/docs/graph/models.md" cell authoring high '`provider-a/model-w`'
  check_run opencode "(d) cell edit"
  [[ $rc -ne 0 ]] || arm_fail "(d) cell edit: --check exited 0"
  grep -q 'architect.md' <<<"$out" || arm_fail "(d) cell edit: --check does not name architect.md"
  ! grep -q 'research-scout.md' <<<"$out" || arm_fail "(d) cell edit: --check names research-scout.md, which the edit does not change"
  check_run all "(e) all --check"
  [[ $rc -ne 0 ]] || arm_fail "(e) all --check: exited 0 on stale opencode projections"
  map_edit "$P/docs/graph/models.md" class investigation low premium
  check_run opencode "(f) unreadable map"
  [[ $rc -ne 0 ]] || arm_fail "(f) unreadable map: --check exited 0"
  grep -qF 'docs/graph/models.md' "$ERR" || arm_fail "(f) unreadable map: stderr does not name docs/graph/models.md"
  # E10: the projections still hold the filled cell (projected at (c)), so a run
  # that projects before it refuses rewrites architect.md and leaves a backup.
  grep -qx 'model: provider-a/model-x' "$P/.opencode/agents/architect.md" \
    || die "E10: harness: architect.md does not carry the projected filled cell"
  cp -a "$P/.opencode/agents/." "$SNAP/"
  "$ROOT/install.sh" opencode --project-dir "$P" --copy >/dev/null 2>"$ERR" && rc=0 || rc=$?
  [[ $rc -ne 0 ]] || arm_fail "E10: install.sh opencode exited 0 over a map row whose class is premium"
  grep -qF 'docs/graph/models.md' "$ERR" || arm_fail "E10: stderr does not name docs/graph/models.md"
  diff -rq "$SNAP" "$P/.opencode/agents" >/dev/null 2>&1 || arm_fail "E10: the .opencode/agents projections changed"
  [[ "$(find "$P/.opencode/agents" -name '*.bak-*' | wc -l)" -eq "$(find "$SNAP" -name '*.bak-*' | wc -l)" ]] \
    || arm_fail "E10: a backup was made under .opencode/agents/"
  arms_done "E11 OPENCODE_CHECK_DETECTS_DRIFT, E10 OPENCODE_MAP_UNREADABLE_FAILS_CLOSED"
  rm -rf "$P" "$ERR" "$SNAP"
}

# E12 PRIME_HOOK_SCRIPTS_ARE_PLACED (SPEC-0001, ADR-0024): the Python core the
# Prime Agent extensions run is placed beside them, byte-identical, by
# place_file; the preflight covers its directory; no `.claude/` appears.
case_prime_hook_scripts_placed() {
  local T h hooks; T="$(mktemp -d)"; ARM_FAILS=()
  fresh_copy "$T" prime-agent --copy \
    || die "E12 PRIME_HOOK_SCRIPTS_ARE_PLACED: install.sh prime-agent exited non-zero"
  hooks="$T/.prime/agent/hooks"
  for h in route-hook.py status-hook.py; do
    cmp -s "$ROOT/integrations/claude-code/$h" "$hooks/$h" \
      || arm_fail "(a) .prime/agent/hooks/$h is missing or differs from integrations/claude-code/$h"
  done
  # The function text goes through a file and awk, not `source <(sed ...)`: bash 3.2
  # (macOS) cannot source a process substitution, and its parser mangles the braces
  # of a sed script inside `eval "$(...)"`.
  fn_file="$(mktemp)"
  awk '/^adapter_dirs\(\) \{/ {f=1} f {print} f && /^\}/ {exit}' "$ROOT/install.sh" > "$fn_file"
  bash -c '. "$1"; adapter_dirs prime-agent' _ "$fn_file" \
    | grep -qx '.prime/agent/hooks' || arm_fail "(b) adapter_dirs prime-agent does not name .prime/agent/hooks"
  rm -f "$fn_file"
  [[ ! -e "$T/.claude" ]] || arm_fail "(d) a prime-agent run alone created .claude/"
  if [[ -f "$hooks/route-hook.py" && ! -L "$hooks/route-hook.py" ]]; then
    printf '# an older copy of the core\n' > "$hooks/route-hook.py"
    bash "$ROOT/install.sh" prime-agent --project-dir "$T" --copy >/dev/null 2>&1 \
      || arm_fail "(c) the re-install exited non-zero"
    cmp -s "$ROOT/integrations/claude-code/route-hook.py" "$hooks/route-hook.py" \
      || arm_fail "(c) a re-install did not replace an older route-hook.py"
    compgen -G "$hooks/route-hook.py.bak-*" >/dev/null \
      || arm_fail "(c) a re-install replaced an older route-hook.py without a backup"
  else
    arm_fail "(c) no placed regular file to age, so the re-install arm cannot run"
  fi
  arms_done "E12 PRIME_HOOK_SCRIPTS_ARE_PLACED"
  rm -rf "$T"
}

# E13 REINSTALL_ENGINE_SERVES_THE_HOOKS (SPEC-0001, adr-0014, adr-0024): a plain
# re-install over a plant whose docs/graph/graph-lint.py predates `--plan-json`
# places the newer hooks (place_file) and leaves the engine alone, because the
# engine is plant-owned and upgrading it is graft's job (adr-0014). So (a) the
# engine, PROJECT CONFIG included, is byte-unchanged. The placed route-hook is
# the seed's byte for byte (the harness cmp below), so that it names the gap
# over the kept engine is X177's in tests/test-prompt-hooks.sh (SPEC-0003
# ENGINE_OLDER_THAN_HOOK_IS_NAMED), the seed's hook over the same v7.36.0
# engine. (c) After graft's engine step, tools/graft-graph-engine.py <plant
# engine> <seed engine> as graft-run step 4 calls it, the engine accepts
# --plan-json, the hook injects a route, and the plant's KINDS member and
# KIND_PREFIX survive, so a reconcile that copies the seed engine wholesale
# fails (c).
case_reinstall_engine_serves_hooks() {
  local T h old inj eng before; T="$(mktemp -d)"; ARM_FAILS=()
  before="$(mktemp)"
  fresh_copy "$T" claude-code --copy
  old="$(git -C "$ROOT" show v7.36.0:templates/knowledge-graph/graph-lint.py)" \
    || die "E13: harness: git show v7.36.0:templates/knowledge-graph/graph-lint.py failed"
  eng="$T/docs/graph/graph-lint.py"
  printf '%s\n' "$old" \
    | sed -e 's/^         "expertise", "deviation", "protocol", "skill", "agent", "method"}$/         "expertise", "deviation", "protocol", "skill", "agent", "method", "plantkind"}/' \
          -e 's/^KIND_PREFIX = {}$/KIND_PREFIX = {"plantkind": "pk"}/' > "$eng"
  { grep -q '"plantkind"}$' "$eng" && grep -qx 'KIND_PREFIX = {"plantkind": "pk"}' "$eng"; } \
    || die "E13: harness: the plant PROJECT CONFIG edit did not land in the v7.36.0 engine"
  cp "$eng" "$before"
  for h in route-hook.py status-hook.py; do printf '# an older copy of the core\n' > "$T/.claude/$h"; done
  bash "$ROOT/install.sh" claude-code --project-dir "$T" --copy >/dev/null 2>&1 \
    || die "E13: the plain re-install exited non-zero"
  cmp -s "$ROOT/integrations/claude-code/route-hook.py" "$T/.claude/route-hook.py" \
    || die "E13: harness: the re-install did not fast-forward .claude/route-hook.py"
  # (a) the plain re-install leaves the plant-owned engine and its config alone.
  cmp -s "$before" "$eng" \
    || arm_fail "(a) the plain re-install changed docs/graph/graph-lint.py; the engine is plant-owned and graft's to upgrade (adr-0014)"
  if (cd "$T" && python3 docs/graph/graph-lint.py "--plan-json=start a new project from nothing" >/dev/null 2>&1); then
    die "E13: harness: the engine left in place accepts --plan-json, so arm (c) tests nothing"
  fi
  # (c) graft's engine step, as graft-run step 4 calls it, makes the hook route.
  python3 "$ROOT/tools/graft-graph-engine.py" "$eng" "$ROOT/templates/knowledge-graph/graph-lint.py" >/dev/null 2>&1 \
    || arm_fail "(c) tools/graft-graph-engine.py refused the v7.36.0 engine"
  (cd "$T" && python3 docs/graph/graph-lint.py "--plan-json=start a new project from nothing" >/dev/null 2>&1) \
    || arm_fail "(c) after graft-graph-engine.py docs/graph/graph-lint.py still rejects --plan-json"
  inj="$(cd "$T" && printf '%s' '{"hook_event_name":"UserPromptSubmit","session_id":"e13-after","prompt":"start a new project from nothing, the repo is empty"}' \
    | python3 .claude/route-hook.py 2>/dev/null)" || arm_fail "(c) the placed route-hook exited non-zero after the engine graft"
  grep -qF 'Router suggestion' <<<"$inj" \
    || arm_fail "(c) after the engine graft the placed route-hook injects no route: ${inj:0:200}"
  python3 - "$eng" <<'PY' || arm_fail "(c) the engine graft lost the plant's PROJECT CONFIG (KINDS member plantkind, KIND_PREFIX {\"plantkind\": \"pk\"})"
import ast, sys
cfg = {}
for n in ast.parse(open(sys.argv[1], encoding="utf-8").read()).body:
    if isinstance(n, ast.Assign) and len(n.targets) == 1 and isinstance(n.targets[0], ast.Name) \
            and n.targets[0].id in ("KINDS", "KIND_PREFIX"):
        cfg[n.targets[0].id] = ast.literal_eval(n.value)
sys.exit(0 if "plantkind" in cfg.get("KINDS", ()) and cfg.get("KIND_PREFIX") == {"plantkind": "pk"} else 1)
PY
  arms_done "E13 REINSTALL_ENGINE_SERVES_THE_HOOKS"
  rm -rf "$T" "$before"
}

# E16 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER and failure NO_INTERPRETER_AT_THE_FLOOR
# (SPEC-0001; the floor's one home is SPEC-0005 §5): on a PATH whose python3 is
# below the floor, the installer runs on the python3.<n> it finds at or above
# it and writes that name into every hook command it wires, and `--check` runs
# each hook with it; a hook naming an interpreter this machine lacks fails the
# check by name. With no interpreter at the floor on PATH, the install refuses
# before the first write with one ERROR line naming the fix.
case_interpreter_floor() {
  local T bin nob floor real out rc base="/usr/bin:/bin:/usr/sbin:/sbin" f n
  floor="$(sed -n 's/^PYTHON_FLOOR="\([0-9.]*\)"$/\1/p' "$ROOT/install.sh")"
  [[ -n "$floor" ]] || die "E16: install.sh declares no PYTHON_FLOOR"
  real="$(python3 -c 'import sys; print(sys.executable)')"
  "$real" -c "import sys; sys.exit(0 if sys.version_info >= tuple(map(int, '$floor'.split('.'))) else 1)" \
    || { echo "  E16 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER: SKIPPED — the suite's python3 is below the floor $floor"; return 0; }
  T="$(mktemp -d)"; bin="$T/bin"; nob="$T/nobin"; mkdir -p "$bin" "$nob" "$T/a" "$T/b" "$T/c"
  # A python3 below the floor: it fails every probe, as an older one would.
  printf '#!/bin/sh\nexit 1\n' > "$bin/python3"; chmod +x "$bin/python3"; cp "$bin/python3" "$nob/python3"
  ln -s "$real" "$bin/python$floor"

  # (a) found: claude-code and prime-agent wired on python<floor>.
  rc=0; out="$(PATH="$bin:$base" bash "$ROOT/install.sh" claude-code prime-agent --project-dir "$T/a" 2>&1)" || rc=$?
  [[ $rc -eq 0 ]] || { arm_fail "(a) the install on python$floor exited $rc: $(tail -3 <<<"$out")"; arms_done "E16 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER"; return; }
  python3 - "$T/a/.claude/settings.json" "python$floor" "$ROOT/integrations/claude-code/settings.json" <<'PY' || arm_fail "(a) .claude/settings.json: see the line above"
import json, re, sys
want, cmds = sys.argv[2], []
actual = json.load(open(sys.argv[1], encoding="utf-8"))["hooks"]
expected = json.load(open(sys.argv[3], encoding="utf-8"))["hooks"]
for entries in expected.values():
    for group in entries:
        for hook in group["hooks"]:
            hook["command"] = hook["command"].replace("python3 ", want + " ")
for entries in actual.values():
    for e in entries:
        cmds += [h["command"] for h in e["hooks"]]
bad = [c for c in cmds if want not in c or re.search(r"(^|[\s;])python3\s", c)]
if not cmds or actual != expected or bad:
    sys.exit(f"{len(cmds)} hook command(s); not calling {want} alone: {bad}")
PY
  for f in route-extension.ts status-extension.ts; do
    grep -qxF "const PYTHON = \"python$floor\";" "$T/a/.prime/agent/extensions/$f" \
      || arm_fail "(a) .prime/agent/extensions/$f does not run its hook with python$floor"
  done
  grep -qF "python3 on this PATH" <<<"$out" \
    || arm_fail "(a) no NEXT STEP says the bare python3 the graph tools are run with is below the floor"
  rc=0; out="$(PATH="$bin:$base" bash "$ROOT/install.sh" claude-code prime-agent --check --project-dir "$T/a" 2>&1)" || rc=$?
  n="$(grep -c 'ran and printed its context' <<<"$out" || true)"
  [[ $rc -eq 0 && "$n" == "5" ]] || arm_fail "(a) --check on python$floor: exit $rc, $n hook(s) ran: $(tail -4 <<<"$out")"
  sed -i.orig "s/python$floor -S \\\\\"\\\$f/python3.99 -S \\\\\"\\\$f/" "$T/a/.claude/settings.json"; rm -f "$T/a/.claude/settings.json.orig"
  grep -qF 'python3.99' "$T/a/.claude/settings.json" || die "E16: harness: the interpreter edit did not land"
  rc=0; out="$(PATH="$bin:$base" bash "$ROOT/install.sh" claude-code --check --project-dir "$T/a" 2>&1)" || rc=$?
  [[ $rc -ne 0 ]] && grep -q 'python3\.99' <<<"$out" \
    || arm_fail "(a) --check over a hook naming an interpreter this machine lacks: exit $rc, not named: $(tail -4 <<<"$out")"

  # (c) the Copilot hook configs, a frozen host's, name it too.
  rc=0; out="$(PATH="$bin:$base" bash "$ROOT/install.sh" github-copilot --project-dir "$T/c" 2>&1)" || rc=$?
  for f in route.json status.json; do
    [[ $rc -eq 0 ]] && grep -qF "then python$floor -S \\\"\$f\\\"" "$T/c/.github/hooks/$f" \
      || arm_fail "(c) .github/hooks/$f does not run its hook with python$floor (install exit $rc)"
  done

  # (b) none at the floor: refused before the first write, one ERROR line.
  if PATH="$base" bash -c 'for n in 0 1 2 3 4 5 6 7 8 9; do command -v "python'"${floor%.*}"'.$(( '"${floor#*.}"' + n ))" && exit 0; done; exit 1' >/dev/null 2>&1; then
    echo "  E16 (b): SKIPPED — $base itself carries an interpreter at the floor"
  else
    rc=0; out="$(PATH="$nob:$base" bash "$ROOT/install.sh" claude-code --project-dir "$T/b" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || arm_fail "(b) with no Python $floor on PATH the install exited 0"
    [[ "$(grep -c '^ERROR:' <<<"$out" || true)" == "1" && "$(grep -c . <<<"$out")" == "1" ]] \
      && grep -qF "$floor" <<<"$out" \
      || arm_fail "(b) the refusal is not one ERROR line naming $floor: $out"
    [[ -z "$(ls -A "$T/b")" ]] || arm_fail "(b) the refused install wrote into the target: $(ls -A "$T/b" | tr '\n' ' ')"
  fi

  # (d) guard: on a python3 at the floor the hook configs are the seed's bytes.
  fresh_copy "$T/d" claude-code --copy
  cmp -s "$ROOT/integrations/claude-code/settings.json" "$T/d/.claude/settings.json" \
    || arm_fail "(d) with python3 at the floor, .claude/settings.json differs from the seed's"
  arms_done "E16 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER"
  rm -rf "$T"
}

# E17 STAMP_TRACKING_LINES_PRINTED (SPEC-0001): a plant that is its own Git work
# tree and ignores .cypress/seed.json is told the .gitignore lines that keep
# the record tracked and the rest of .cypress/ ignored; .gitignore is never
# edited, the lines do what they say, and a plant that tracks the record, or
# has no repository of its own, is told nothing.
case_stamp_tracking_lines() {
  local T out
  T="$(mktemp -d)"
  git -C "$T" init -q
  printf 'node_modules/\n.cypress/\n' > "$T/.gitignore"; cp "$T/.gitignore" "$T/gitignore.before"
  out="$(bash "$ROOT/install.sh" claude-code --project-dir "$T" 2>&1)" || die "E17: the install failed"
  for l in '.cypress/*' '!.cypress/seed.json' '!.cypress/coverage.json'; do
    grep -qxF "[seed]     $l" <<<"$out" || arm_fail "(a) the ignored record is not answered with the line '$l'"
  done
  cmp -s "$T/.gitignore" "$T/gitignore.before" || arm_fail "(a) the installer edited .gitignore"
  printf 'node_modules/\n.cypress/*\n!.cypress/seed.json\n!.cypress/coverage.json\n' > "$T/.gitignore"
  git -C "$T" check-ignore -q .cypress/seed.json && arm_fail "(b) with the printed lines .cypress/seed.json is still ignored"
  git -C "$T" check-ignore -q .cypress/session/x.json || arm_fail "(b) with the printed lines the rest of .cypress/ is no longer ignored"
  out="$(bash "$ROOT/install.sh" claude-code --project-dir "$T" 2>&1)" || die "E17: the re-install failed"
  ! grep -qF '!.cypress/seed.json' <<<"$out" || arm_fail "(c) a plant whose record is not ignored was told the lines again"
  rm -rf "$T"; T="$(mktemp -d)"
  printf '.cypress/\n' > "$T/.gitignore"
  out="$(bash "$ROOT/install.sh" claude-code --project-dir "$T" 2>&1)" || die "E17: the install into a plant with no repository failed"
  ! grep -qF '!.cypress/seed.json' <<<"$out" || arm_fail "(d) a plant with no repository of its own was told Git lines"
  arms_done "E17 STAMP_TRACKING_LINES_PRINTED"
  rm -rf "$T"
}

# E18 BACKUPS_LISTED_BY_DATE (SPEC-0001): a run that backs up a replaced file
# lists every installer backup in the plant by date, says how many this run
# made, and says to stage by explicit path; a run that backs up nothing prints
# no such list.
case_backups_listed() {
  local D out today
  D="$(mktemp -d)"; fresh_copy "$D" claude-code --copy
  today="$(date +%Y-%m-%d)"
  printf '\nA plant edit.\n' >> "$D/docs/graph/protocols/grill.md"
  printf '\nA plant edit.\n' >> "$D/docs/graph/method/tiers.md"
  : > "$D/CLAUDE.md.bak-20200101-000000"
  out="$(bash "$ROOT/install.sh" claude-code --project-dir "$D" 2>&1)" || die "E18: the re-install failed"
  grep -qE '^\[seed\] BACKUPS .*this run made 2 ' <<<"$out" || arm_fail "(a) the run does not say it made 2 backups: $(grep -i backup <<<"$out" | head -3)"
  grep -qxF "[seed]     $today  2" <<<"$out" || arm_fail "(a) no line lists today's 2 backups"
  grep -qxF "[seed]     2020-01-01  1" <<<"$out" || arm_fail "(a) the earlier backup's date is not listed"
  grep -qF 'stage by explicit path' <<<"$out" || arm_fail "(a) the list does not say to stage by explicit path"
  out="$(bash "$ROOT/install.sh" claude-code --project-dir "$D" 2>&1)" || die "E18: the identical re-run failed"
  ! grep -q '^\[seed\] BACKUPS' <<<"$out" || arm_fail "(b) a run that backed up nothing printed the backup list"
  arms_done "E18 BACKUPS_LISTED_BY_DATE"
  rm -rf "$D"
}

# E19 OPENCODE_AGENT_IS_NATIVE, OPENCODE_TOOL_BOUND_IS_HOST_PERMISSIONS,
# OPENCODE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES and
# OPENCODE_HOOK_CORE_AND_PLUGIN_ARE_PLACED: every graph agent is a native
# OpenCode 2 file named by its callable name, its tool bound and delegation list
# are host permission rules (last matching rule wins), its body carries the
# same always-loaded sections Claude Code's does, and the plugin and the three
# cores are placed.
case_opencode_native_agent() {
  local T E; T="$(mktemp -d)"; E="$(mktemp)"
  fresh_copy "$T" claude-code opencode --copy
  need "$T/.opencode/plugins/cypress.ts" opencode
  for c in route-hook.py status-hook.py bound-hook.py; do
    cmp -s "$ROOT/integrations/claude-code/$c" "$T/.opencode/hooks/$c" \
      || arm_fail "$c: the placed core is not byte-identical to the seed's"
  done
  python3 - "$T" "$ROOT" <<'PY' || arm_fail "native agents, tool bounds or composition"
import fnmatch, json, os, re, sys
sys.path.insert(0, os.path.join(sys.argv[2], "templates", "knowledge-graph"))
from frontmatter import parse
plant, seed = sys.argv[1:3]
table = json.load(open(os.path.join(seed, "integrations/opencode/tool-permissions.json")))
home = os.path.join(plant, "docs/graph/agents")
out = os.path.join(plant, ".opencode/agents")
bad = []
def rules_of(fm):
    return [(m.group(1), m.group(2), m.group(3)) for m in re.finditer(
        r'^  - \{action: "([^"]+)", resource: "([^"]+)", effect: (\w+)\}$', fm, re.M)]
def decide(rules, action, resource):
    verdict = "deny"
    for a, r, e in rules:
        if fnmatch.fnmatchcase(action, a) and fnmatch.fnmatchcase(resource, r):
            verdict = e
    return verdict
names = []
callable_names = [re.sub(r"^\d+-", "", x[:-3]) for x in sorted(os.listdir(home))
                  if x.endswith(".md") and not x.startswith("_") and x not in ("index.md", "README.md")]
for f in sorted(os.listdir(home)):
    if not f.endswith(".md") or f.startswith("_") or f in ("index.md", "README.md"):
        continue
    meta, body = parse(open(os.path.join(home, f), encoding="utf-8").read(), f)
    name = re.sub(r"^\d+-", "", f[:-3]); names.append(name + ".md")
    path = os.path.join(out, name + ".md")
    if not os.path.isfile(path):
        bad.append(f"{name}.md missing"); continue
    text = open(path, encoding="utf-8").read()
    m = re.match(r"\A---\n(.*?)\n---\n", text, re.S)
    if not m: bad.append(f"{name}: no frontmatter"); continue
    fm = m.group(1)
    keys = set(re.findall(r"^([a-z_]+):", fm, re.M))
    if not keys <= {"description", "mode", "model", "permissions"}:
        bad.append(f"{name}: non-native keys {sorted(keys - {'description','mode','model','permissions'})}")
    mode = re.search(r"^mode: (\w+)$", fm, re.M)
    want_mode = "primary" if meta.get("name") == "orchestrator" else "subagent"
    if not mode or mode.group(1) != want_mode: bad.append(f"{name}: mode {mode and mode.group(1)} != {want_mode}")
    rules = rules_of(fm)
    tools = set(meta.get("tools") or [])
    for tool, actions in table["tools"].items():
        for action in actions:
            if action == "subagent": continue
            got = decide(rules, action, "src/x")
            if tool in tools and got != "allow": bad.append(f"{name}: {tool} not allowed")
    for action, held in (("edit", {"Write", "Edit"}), ("shell", {"Bash"}), ("websearch", {"WebSearch"}),
                         ("webfetch", {"WebFetch"}), ("read", {"Read"}), ("glob", {"Glob"}), ("grep", {"Grep"})):
        got = decide(rules, action, "src/x")
        if (got == "allow") != bool(tools & held):
            bad.append(f"{name}: {action} is {got} with tools {sorted(tools)}")
    delegates = set(meta.get("delegates_to") or []) if "Task" in tools else set()
    for other in callable_names:
        got = decide(rules, "subagent", other)
        if (got == "allow") != (other in delegates):
            bad.append(f"{name}: subagent {other} is {got}, delegates_to says {sorted(delegates)}")
    if decide(rules, "browser", "x") != "deny" or decide(rules, "read", ".env") != "ask":
        bad.append(f"{name}: default deny or the secret guard is gone")
    for sec in (meta.get("always_loads") or []):
        i = str(sec).partition("#")[0]
        if f"## Always loaded: {i}" not in text: bad.append(f"{name}: no section for {i}")
    # one composer: the sections equal Claude Code's
    cpath = os.path.join(plant, ".claude/agents", f)
    ctext = open(cpath, encoding="utf-8").read()
    cbody = re.sub(r"\A---\n.*?\n---\n", "", ctext, count=1, flags=re.S).strip("\n")
    obody = text[m.end():].strip("\n")
    if cbody != obody: bad.append(f"{name}: body differs from the Claude Code composition")
have = sorted(x for x in os.listdir(out) if x.endswith(".md"))
if have != sorted(names): bad.append(f"agent set {have} != {sorted(names)}")
if bad: sys.exit("; ".join(bad[:6]))
PY
  # X704 SEED_CHARTER_TOOLS_ARE_IN_THE_PERMISSION_TABLE: an unknown tool name in a
  # seed charter stops the render, naming it, with every projection as it was
  printf -- '---\nname: zz-odd\ndescription: odd\norigin: seed\ntools: [Read, Teleport]\nmodel: sonnet\neffort: low\nrouting_triggers:\n  - "x"\ncan_delegate: false\n---\n\nbody\n' > "$T/docs/graph/agents/zz-odd.md"
  local before; before="$(tree_digest "$T/.opencode/agents")"
  if "$ROOT/install.sh" opencode --project-dir "$T" --copy >/dev/null 2>"$E"; then
    arm_fail "X704 an unknown tool name in a seed charter exited 0"
  else
    grep -q 'Teleport' "$E" || arm_fail "the refusal does not name the tool: $(head -c 200 "$E")"
    [[ "$(tree_digest "$T/.opencode/agents")" == "$before" ]] || arm_fail "a refused render changed .opencode/agents/"
  fi
  arms_done "E19 OPENCODE_AGENT_IS_NATIVE, OPENCODE_TOOL_BOUND_IS_HOST_PERMISSIONS, OPENCODE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES, OPENCODE_HOOK_CORE_AND_PLUGIN_ARE_PLACED"
  rm -rf "$T" "$E"
}

# E20 OPENCODE_REINSTALL_RETIRES_OLD_SHAPE, OPENCODE_CHECK_NAMES_THE_EARLIER_SHAPE
# and OPENCODE_RECOMPOSE_REWRITES_ONLY_PROJECTIONS: an opencode plant in the
# shape an earlier seed placed is named by --check, a re-install backs the old
# files up (a plant's edit among them) and leaves a plant --check passes, a
# missing plugin or core is named, and --recompose-agents repairs a stale
# composition without touching a node.
case_opencode_reinstall_old_shape() {
  local P ERR out rc; P="$(mktemp -d)"; ERR="$(mktemp)"
  fresh_copy "$P" opencode --copy
  # the earlier shape: numbered raw copies with a tools: list, the top-level depth key, no plugin
  local f n
  for f in "$P"/docs/graph/agents/[0-9][0-9]-*.md; do
    n="$(basename "$f")"; cp "$f" "$P/.opencode/agents/$n"
  done
  printf '\nA plant edit.\n' >> "$P/.opencode/agents/02-implementer.md"
  rm -rf "$P/.opencode/plugins" "$P/.opencode/hooks"
  printf '{\n  "$schema": "https://opencode.ai/config.json",\n  "subagent_depth": 3\n}\n' > "$P/opencode.json"
  out="$("$ROOT/install.sh" opencode --check --project-dir "$P" 2>"$ERR")" && rc=0 || rc=$?
  out="$out $(cat "$ERR")"
  [[ $rc -ne 0 ]] || arm_fail "(a) --check exited 0 over the earlier shape"
  grep -q '02-implementer.md' <<<"$out" || arm_fail "(a) --check does not name the old-shape agent file"
  grep -q 'earlier shape' <<<"$out" || arm_fail "(a) --check does not say opencode.json is in the earlier shape"
  # X660 OPENCODE_CHECK_NAMES_BOTH_REMEDIES_FOR_THE_EARLIER_CONFIG: a graft keeps the plant's file, so a re-install is the wrong remedy there
  grep -q 'opencode.json is in the earlier shape.*outside a graft, re-run install.sh opencode.*inside a graft.*Phase 3 (Reconcile the machinery).*graft.gate.kept-deltas' <<<"$out" \
    || arm_fail "(a) X660 OPENCODE_CHECK_NAMES_BOTH_REMEDIES_FOR_THE_EARLIER_CONFIG: the remedy does not name both the plain re-install and graft's Phase 3 merge"
  grep -q 'cypress.ts' <<<"$out" || arm_fail "(a) --check does not name the missing plugin"
  "$ROOT/install.sh" opencode --project-dir "$P" --copy >/dev/null 2>"$ERR" || arm_fail "(b) the re-install exited non-zero: $(head -c 200 "$ERR")"
  [[ ! -e "$P/.opencode/agents/02-implementer.md" ]] || arm_fail "(b) the old-shape file is still in .opencode/agents/"
  grep -q 'A plant edit.' "$P"/.opencode/agents/02-implementer.md.bak-* 2>/dev/null || arm_fail "(b) the plant's edit is in no backup"
  python3 -c 'import json,sys; c=json.load(open(sys.argv[1])); sys.exit(0 if "subagent_depth" not in c and c["experimental"]["subagent_depth"]==3 else 1)' "$P/opencode.json" \
    || arm_fail "(b) opencode.json is not in the OpenCode 2 shape"
  ls "$P"/opencode.json.bak-* >/dev/null 2>&1 || arm_fail "(b) the replaced opencode.json has no backup"
  out="$("$ROOT/install.sh" opencode --check --project-dir "$P" 2>"$ERR")" && rc=0 || rc=$?
  [[ $rc -eq 0 ]] || arm_fail "(c) --check exited $rc after the re-install: $(head -c 300 "$ERR")"
  # a missing core and a missing plugin are each named
  rm "$P/.opencode/hooks/route-hook.py"
  "$ROOT/install.sh" opencode --check --project-dir "$P" >/dev/null 2>"$ERR" && rc=0 || rc=$?
  { [[ $rc -ne 0 ]] && grep -q 'route-hook.py' "$ERR"; } || arm_fail "(d) a missing core is not named with a non-zero exit"
  "$ROOT/install.sh" opencode --project-dir "$P" --copy >/dev/null 2>&1
  rm "$P/.opencode/plugins/cypress.ts"
  "$ROOT/install.sh" opencode --check --project-dir "$P" >/dev/null 2>"$ERR" && rc=0 || rc=$?
  { [[ $rc -ne 0 ]] && grep -q 'cypress.ts' "$ERR"; } || arm_fail "(e) a missing plugin is not named with a non-zero exit"
  "$ROOT/install.sh" opencode --project-dir "$P" --copy >/dev/null 2>&1
  # an edited always-loaded node makes the composed agent stale; recompose fixes it and keeps the edit
  printf '\nA node edit.\n' >> "$P/docs/graph/method/minimum-sufficient-work.md"
  "$ROOT/install.sh" opencode --check --project-dir "$P" >/dev/null 2>"$ERR" && rc=0 || rc=$?
  { [[ $rc -ne 0 ]] && grep -q 'implementer.md' "$ERR" && grep -q 'recompose-agents' "$ERR"; } || arm_fail "(f) a stale composed agent is not named with the recompose remedy"
  local keep; keep="$(tree_digest "$P/docs")"
  "$ROOT/install.sh" opencode --recompose-agents --project-dir "$P" >/dev/null 2>"$ERR" || arm_fail "(g) --recompose-agents exited non-zero: $(head -c 200 "$ERR")"
  "$ROOT/install.sh" opencode --check --project-dir "$P" >/dev/null 2>"$ERR" && rc=0 || rc=$?
  [[ $rc -eq 0 ]] || arm_fail "(g) --check is still red after the recompose: $(head -c 200 "$ERR")"
  grep -q 'A node edit.' "$P/docs/graph/method/minimum-sufficient-work.md" || arm_fail "(g) the recompose lost the node edit"
  [[ "$(tree_digest "$P/docs")" == "$keep" ]] || arm_fail "(g) the recompose wrote under docs/"
  grep -q 'A node edit.' "$P/.opencode/agents/implementer.md" || arm_fail "(g) the recomposed agent lacks the node edit"
  arms_done "E20 OPENCODE_REINSTALL_RETIRES_OLD_SHAPE, OPENCODE_CHECK_NAMES_THE_EARLIER_SHAPE"
  rm -rf "$P" "$ERR"
}

# X700 REINSTALL_NAMES_DROPPED_HOST_SETTINGS_KEYS: a plain re-install over a
# plant that edited .claude/settings.json and opencode.json still replaces each
# with a backup, and names every key path of the plant's file the new one lacks,
# the backup that holds them, and graft as the upgrade that keeps the file.
case_reinstall_names_dropped_settings_keys() {
  local T out; T="$(mktemp -d)"
  fresh_copy "$T" claude-code opencode --copy
  python3 - "$T" <<'PY'
import json, sys
p = sys.argv[1] + "/.claude/settings.json"
d = json.load(open(p))
d["theme"] = "dark"
d["permissions"] = {"deny": ["Bash(rm:*)", "Read(.env)", "WebFetch"]}
d["hooks"]["PreToolUse"].insert(0, {"matcher": "Write", "hooks": [{"type": "command", "command": "true"}]})
json.dump(d, open(p, "w"), indent=2)
p = sys.argv[1] + "/opencode.json"
d = json.load(open(p))
d["theme"] = "tokyonight"
json.dump(d, open(p, "w"), indent=2)
PY
  out="$("$ROOT/install.sh" claude-code opencode --project-dir "$T" --copy 2>&1)" \
    || arm_fail "the re-install over edited host settings exited non-zero: ${out:0:200}"
  local line bak
  line="$(grep 'settings.json: ' <<<"$out" | grep 'not in the new file' || true)"
  [[ -n "$line" ]] || arm_fail "(a) no line names the keys .claude/settings.json lost"
  for k in 'hooks.PreToolUse[0]' 'permissions.deny[0]' 'permissions.deny[1]' 'permissions.deny[2]' 'theme'; do
    grep -Fq "$k" <<<"$line" || arm_fail "(a) the settings line does not name $k: ${line:0:300}"
  done
  ! grep -Eq 'hooks\.PreToolUse\[[1-9]' <<<"$line" || arm_fail "(a) reordered stock hooks were reported lost"
  bak="$(ls -1 "$T"/.claude/settings.json.bak-* 2>/dev/null | head -1)"
  [[ -n "$bak" ]] && grep -qF "$bak" <<<"$line" || arm_fail "(a) the settings line does not name the backup ${bak:-<none>}"
  grep -q 'upgrade by graft' <<<"$line" || arm_fail "(a) the settings line does not say edited host settings upgrade by graft"
  grep -q '"theme"' "$T/.claude/settings.json" && arm_fail "(a) the file was merged, not replaced"
  line="$(grep 'opencode.json: ' <<<"$out" | grep 'not in the new file' || true)"
  { grep -q 'theme' <<<"$line" && grep -q 'opencode.json.bak-' <<<"$line" && grep -q 'upgrade by graft' <<<"$line"; } \
    || arm_fail "(b) the opencode.json line does not name theme, its backup and graft: ${line:0:300}"
  out="$("$ROOT/install.sh" claude-code opencode --project-dir "$T" --copy 2>&1)" || arm_fail "(c) the clean re-install exited non-zero"
  ! grep -q 'not in the new file' <<<"$out" || arm_fail "(c) a re-install over unedited settings names dropped keys"
  arms_done "X700 REINSTALL_NAMES_DROPPED_HOST_SETTINGS_KEYS"
  rm -rf "$T"
}

# lead_allows <orchestrator.md> <name>: the lead's rules allow launching <name>.
lead_allows() { grep -qF "{action: \"subagent\", resource: \"$2\", effect: allow}" "$1"; }

# X701 OPENCODE_LEAD_LAUNCHES_THE_PLANTS_LINT_CLEAN_AGENTS and X702
# OPENCODE_CHECK_NAMES_A_STALE_LEAD_LIST: the lead's `subagent` allow list is the
# seed roster plus each lint-clean plant agent, printed at install; a lint-dirty
# plant agent is projected but left off with a named warning; only the lead's
# rules change; a roster that moved past the list fails --check with the remedy.
case_opencode_lead_list_from_roster() {
  local T B out rc ERR; T="$(mktemp -d)"; B="$(mktemp -d)"; ERR="$(mktemp)"
  fresh_copy "$T" opencode --copy; plant_copy "$B"
  local A="$T/docs/graph/agents" O="$T/.opencode/agents"
  plant_agent "$A/20-widget-expert.md" widget-expert sonnet low
  printf -- '---\nname: sloppy-expert\ndescription: owns the sloppy work\norigin: project\ntools: [Read]\nmodel: sonnet\nrouting_triggers:\n  - "tend the sloppy borogove"\ncan_delegate: false\n---\n\nNo effort line.\n' > "$A/21-sloppy-expert.md"
  out="$("$ROOT/install.sh" opencode --project-dir "$T" --copy 2>&1)" || arm_fail "(a) the install exited non-zero: ${out:0:300}"
  [[ -f "$O/widget-expert.md" && -f "$O/sloppy-expert.md" ]] || arm_fail "(a) a plant agent is not projected"
  lead_allows "$O/orchestrator.md" widget-expert || arm_fail "(a) X701 the lead may not launch the lint-clean plant agent widget-expert"
  lead_allows "$O/orchestrator.md" architect || arm_fail "(a) the lead lost a seed roster agent"
  lead_allows "$O/orchestrator.md" sloppy-expert && arm_fail "(a) X701 the lint-dirty sloppy-expert entered the lead's list"
  [[ "$(grep -c 'lead may also launch' <<<"$out")" -eq 1 ]] && grep 'lead may also launch' <<<"$out" | grep -q 'widget-expert' \
    || arm_fail "(a) X701 no one install line names widget-expert as added beyond the seed roster"
  grep 'sloppy-expert' <<<"$out" | grep -q 'agent lint' || arm_fail "(a) X701 no warning names sloppy-expert and the agent lint"
  cmp -s "$B/.opencode/agents/architect.md" "$O/architect.md" || arm_fail "(a) X701 an agent other than the lead changed"
  out="$("$ROOT/install.sh" opencode --check --project-dir "$T" 2>"$ERR")" && rc=0 || rc=$?
  [[ $rc -eq 0 ]] || arm_fail "(b) --check exited $rc over a list that matches the roster: $(head -c 300 "$ERR")"
  plant_agent "$A/22-gadget-expert.md" gadget-expert sonnet low
  out="$("$ROOT/install.sh" opencode --check --project-dir "$T" 2>"$ERR")" && rc=0 || rc=$?
  out="$out $(cat "$ERR")"
  [[ $rc -ne 0 ]] || arm_fail "(c) X702 --check exited 0 with gadget-expert off the lead's list"
  grep "lead's subagent list" <<<"$out" | grep 'gadget-expert' | grep -q -- '--recompose-agents' \
    || arm_fail "(c) X702 --check does not name the stale lead list, gadget-expert and --recompose-agents: ${out:0:400}"
  "$ROOT/install.sh" opencode --recompose-agents --project-dir "$T" >/dev/null 2>"$ERR" || arm_fail "(d) --recompose-agents exited non-zero"
  lead_allows "$O/orchestrator.md" gadget-expert || arm_fail "(d) the recompose did not add gadget-expert to the lead's list"
  "$ROOT/install.sh" opencode --check --project-dir "$T" >/dev/null 2>"$ERR" && rc=0 || rc=$?
  [[ $rc -eq 0 ]] || arm_fail "(d) --check exited $rc after the recompose: $(head -c 300 "$ERR")"
  arms_done "X701 OPENCODE_LEAD_LAUNCHES_THE_PLANTS_LINT_CLEAN_AGENTS, X702 OPENCODE_CHECK_NAMES_A_STALE_LEAD_LIST"
  rm -rf "$T" "$B" "$ERR"
}

# X703 OPENCODE_PLANT_AGENT_UNKNOWN_TOOL_IS_DENIED_AND_NAMED: a plant agent whose
# tools: names a tool the permission table lacks is projected with that tool
# denied, every other agent is projected, the warning names file, tool and
# remedy, and --check fails until the charter changes.
case_opencode_plant_unknown_tool() {
  local T out rc ERR; T="$(mktemp -d)"; ERR="$(mktemp)"
  fresh_copy "$T" opencode --copy
  local F="$T/docs/graph/agents/20-frob-expert.md" O="$T/.opencode/agents"
  printf -- '---\nname: frob-expert\ndescription: owns the frob work\norigin: project\ntools: [Read, Grep, FrobnicateTool]\nmodel: sonnet\neffort: low\nrouting_triggers:\n  - "tend the frob borogove"\ncan_delegate: false\n---\n\nA plant agent.\n' > "$F"
  rm -f "$O/implementer.md"
  out="$("$ROOT/install.sh" opencode --project-dir "$T" --copy 2>&1)" && rc=0 || rc=$?
  [[ $rc -eq 0 ]] || arm_fail "(a) the install exited $rc over a plant agent naming an unknown tool: $(grep -A1 ERROR <<<"$out" | head -c 300)"
  [[ -f "$O/frob-expert.md" ]] || arm_fail "(a) the plant agent is not projected"
  [[ -f "$O/implementer.md" ]] || arm_fail "(a) the rest of the roster is not projected"
  grep -qF 'resource: "*", effect: allow}' "$O/frob-expert.md" && grep -q 'action: "read", resource: "\*", effect: allow' "$O/frob-expert.md" \
    || arm_fail "(a) the agent's known tools are not allowed"
  grep -qi 'frobnicate' "$O/frob-expert.md" && arm_fail "(a) the unknown tool reached the projection"
  grep 'docs/graph/agents/20-frob-expert.md' <<<"$out" | grep 'FrobnicateTool' | grep 'denies it' | grep -q 'remove it from' \
    || arm_fail "(a) no warning names the file, the tool, the denial and the remedy: $(grep -i frob <<<"$out" | head -c 300)"
  out="$("$ROOT/install.sh" opencode --check --project-dir "$T" 2>"$ERR")" && rc=0 || rc=$?
  [[ $rc -ne 0 ]] || arm_fail "(b) --check exited 0 with an unknown tool in a plant charter"
  grep -q 'FrobnicateTool' "$ERR" || arm_fail "(b) --check does not name the tool: $(head -c 300 "$ERR")"
  sed -i.tmp 's/tools: \[Read, Grep, FrobnicateTool\]/tools: [Read, Grep]/' "$F" && rm -f "$F.tmp"
  "$ROOT/install.sh" opencode --project-dir "$T" --copy >/dev/null 2>&1 || arm_fail "(c) the install over the fixed charter exited non-zero"
  "$ROOT/install.sh" opencode --check --project-dir "$T" >/dev/null 2>"$ERR" && rc=0 || rc=$?
  [[ $rc -eq 0 ]] || arm_fail "(c) --check exited $rc after the charter was fixed: $(head -c 300 "$ERR")"
  arms_done "X703 OPENCODE_PLANT_AGENT_UNKNOWN_TOOL_IS_DENIED_AND_NAMED"
  rm -rf "$T" "$ERR"
}

SELF="$ROOT/tests/test-full-install.sh"

# E25 PRIME_READINESS_IS_CHECKED (SPEC-0001 CHECK_PRIME_DELIVERS_THE_ORCHESTRATOR_PROMPT):
# `--check` on a Prime installation runs the installed status core as the
# extension's startup does (depth 0, orchestrator role context, no session id)
# and requires its structured response to lead with the orchestrator's effective
# prompt, composed by the seed's composer over the plant. Zero adaptations and a
# valid orchestrator rule pass; an unsupported format, a missing target, a missing
# composer, a missing status extension, a malformed response and a diagnostic-only
# response each fail with a repair that never names Prime recomposition; a plant
# with no Prime installation is not failed for lacking one; the check writes nothing.
case_prime_readiness_check() {
  local T B out rc label needle want="PRIME-RDY-$$"
  T="$(mktemp -d)"; fresh_copy "$T" prime-agent --copy
  digest() { ( cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 "${SHA256[@]}"; find . -name '__pycache__' -o -name '*.bak-*' ) | "${SHA256[@]}"; }
  pcheck() { rc=0; out="$(bash "$ROOT/install.sh" "$1" --check --project-dir "$2" 2>&1)" || rc=$?; }
  local d0; d0="$(digest "$T")"
  pcheck prime-agent "$T"; [[ $rc -eq 0 ]] || die "E25 CHECK_PRIME_DELIVERS_THE_ORCHESTRATOR_PROMPT: a healthy Prime plant with no adaptation fails --check: $out"
  pcheck all "$T"; [[ $rc -eq 0 ]] || die "E25: all --check fails a Prime-only plant for lacking the other hosts: $out"
  [[ "$(digest "$T")" == "$d0" ]] || die "E25: --check wrote into the plant (bytecode, backup or ledger)"
  cat > "$T/docs/graph/method/orch-delta.md" <<MD
---
id: method.orch-delta
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.orchestrator
title: orchestrator in this plant, synthetic marker
owns:
  - orch-delta.role-delta
requires:
load_when:
  - "synthetic orchestrator delta"
est_tokens: 40
---

# orchestrator in this plant

## Requirement

Say the synthetic marker $want before closing a session.
MD
  printf -- '- method.orch-delta\n' >> "$T/docs/graph/index.md"
  pcheck prime-agent "$T"; [[ $rc -eq 0 ]] || die "E25: a valid orchestrator rule fails --check: $out"
  while IFS='|' read -r label needle; do
    B="$(mktemp -d)"; cp -a "$T/." "$B/"
    case "$label" in
      "unsupported format") sed -i.o 's|cypress.role-adaptation/1|cypress.role-adaptation/2|' "$B/docs/graph/method/orch-delta.md" ;;
      "missing target") sed -i.o 's|adapts: agent.orchestrator|adapts: agent.nobody|' "$B/docs/graph/method/orch-delta.md" ;;
      "missing composer") rm "$B/docs/graph/agent_compose.py" ;;
      "missing status extension") rm "$B/.prime/agent/extensions/status-extension.ts" ;;
      "malformed response") printf 'print("hello")\n' > "$B/.prime/agent/hooks/status-hook.py" ;;
      "diagnostic only") printf 'import json\nprint(json.dumps({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": "Role context: unavailable. synthetic"}}))\n' > "$B/.prime/agent/hooks/status-hook.py" ;;
      "faked header") printf 'import json\nprint(json.dumps({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": "CYPRESS role context: orchestrator.\\n\\nsynthetic fake"}}))\n' > "$B/.prime/agent/hooks/status-hook.py" ;;
    esac
    pcheck prime-agent "$B"
    [[ $rc -ne 0 ]] && grep -qF -- "$needle" <<<"$out" || die "E25: $label: --check (rc $rc) did not fail naming '$needle': $out"
    grep -q 'recompose-agents' <<<"$(grep -i 'prime' <<<"$out")" && die "E25: $label: a Prime finding recommends recomposition: $out"
    rm -rf "$B"
  done <<'ROWS'
unsupported format|is not supported by this tool
missing target|names no agent node
missing composer|docs/graph/agent_compose.py is missing
missing status extension|status-extension.ts is missing
malformed response|is not a hook response carrying hookSpecificOutput.additionalContext
diagnostic only|instead of the orchestrator header
faked header|differs from the orchestrator's effective prompt
ROWS
  C="$(mktemp -d)"; fresh_copy "$C" claude-code --copy
  pcheck claude-code "$C"; [[ $rc -eq 0 ]] || die "E25: a plant with no Prime installation fails --check: $out"
  rm -rf "$T" "$C"
}

# Re-invoke self to run ONE scenario (a child bash spawned by gate_pool).
if [ "${1:-}" = "__case" ]; then
  shift
  "$@"
  exit $?
fi

main() {
  local c h rc=0
  plant_cache_init
  SCN="$(mktemp)"; BTMP="$(mktemp -d)"
  trap 'rm -rf ${PLANT_CACHE_OWNED:+"$PLANT_CACHE_OWNED"} "$SCN" "$BTMP"' EXIT
  # Shared bases, built once before the pool so concurrent cases only copy them.
  for h in $EVERY_HOST all; do plant_base "$h" --copy; done
  plant_base claude-code opencode --copy   # two cases share it (E19, X700)
  for c in \
    case_claude_code case_plant_facts_flags case_opencode case_codex \
    case_claude_code_ampersand_path case_github_copilot case_prime_agent \
    case_glob_metachar case_no_symlink_churn \
    case_universal_router case_copilot_projection_tools case_seed_stamp \
    caseALL_EXCLUDES_LEGACY_HOSTS case_pre_growth_pointer case_code_anchor_tool \
    case_session_metrics_in_plant case_source_index_placed \
    case_plant_facts_index_no_fm case_plant_facts_declared case_plant_facts_partial case_plant_facts_unrecognised_lines \
    case_model_map_placed case_opencode_model_from_map case_opencode_no_map_row \
    case_opencode_check_drift case_prime_hook_scripts_placed \
    case_reinstall_engine_serves_hooks case_interpreter_floor case_stamp_tracking_lines \
    case_backups_listed case_opencode_native_agent case_opencode_reinstall_old_shape \
    case_reinstall_names_dropped_settings_keys case_opencode_lead_list_from_roster \
    case_opencode_plant_unknown_tool case_roster_launchable_lint case_role_composer_placed case_prime_readiness_check; do
    printf '%s\t%s\n' "$c" "bash \"$SELF\" __case $c" >> "$SCN"
  done
  python3 "$ROOT/tests/gate_pool.py" run "$SCN" || rc=$?

  # Serial tail: interpreter bytecode under templates/ never reaches a plant.
  # It writes a fixture into the seed, so it runs alone after the pool.
  mkdir -p "$ROOT/templates/knowledge-graph/__pycache__"
  printf 'fake bytecode\n' > "$ROOT/templates/knowledge-graph/__pycache__/zz-fixture.cpython-999.pyc"
  bash "$ROOT/install.sh" claude-code --project-dir "$BTMP" >/dev/null 2>&1 || rc=1
  rm -f "$ROOT/templates/knowledge-graph/__pycache__/zz-fixture.cpython-999.pyc"
  local found; found="$(find "$BTMP" \( -name '*.pyc' -o -name '__pycache__' \) | wc -l | tr -d ' ')"
  [[ "$found" == "0" ]] || { echo "test-full-install: FAIL: $found bytecode path(s) placed into the plant" >&2; rc=1; }

  [ "$rc" -eq 0 ] || { echo "test-full-install: FAIL" >&2; exit "$rc"; }
  printf 'full install contract: PASS\n'
}

main
