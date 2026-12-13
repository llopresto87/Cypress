#!/usr/bin/env bash
# No credentials, models, global config or trust grants. Run in a new plant.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
P="$W/plant & tools"
git init -q "$P"
install_cx() { bash "$ROOT/install.sh" codex --project-dir "$P" "$@" >"$W/log" 2>&1 || { cat "$W/log" >&2; return 1; }; }
install_cx --copy
install_cx --check
cd "$P"
python3 - "$ROOT" <<'PY'
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

root = Path.cwd()
graph = root / "docs/graph"
roles = {re.search(r"^name: (.*)$", p.read_text(), re.M)[1] for p in (graph / "agents").glob("*.md")
         if p.name[0] != "_" and p.stem not in ("README", "index")}
assert {p.stem for p in Path(".codex/agents").glob("*.toml")} == roles
for name in roles:
    agent = tomllib.loads(Path(f".codex/agents/{name}.toml").read_text())
    assert set(agent) == {"name", "description", "developer_instructions"} and agent["name"] == name
    body = subprocess.check_output([sys.executable, "-IB", "docs/graph/agent_compose.py",
                                    "--role", name, "--text"], text=True)
    assert agent["developer_instructions"].strip() == body.strip(), name
commands = {p.stem for p in (Path(sys.argv[1]) / "protocols").glob("*.md")
            if "command: true" in p.read_text().split("---", 2)[1].splitlines()}
assert commands and commands.isdisjoint({"graft", "grow", "harvest"})
assert {p.name.removeprefix("cypress-") for p in Path(".agents/skills").glob("cypress-*")} == commands
for command in commands:
    text = Path(f".agents/skills/cypress-{command}/SKILL.md").read_text()
    assert f"docs/graph/protocols/{command}.md" in text
hooks = json.loads(Path(".codex/hooks.json").read_text())["hooks"]
assert {"SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PreCompact"} <= set(hooks)
def invoke(event, expected=0, **kwargs):
    entry = hooks[event][0]["hooks"][0]
    argv = ["sh", "-c", entry["command"]]
    result = subprocess.run(argv, cwd=graph, text=True, timeout=20, capture_output=True,
                            input=json.dumps(dict(hook_event_name=event, cwd=str(graph),
                                                  session_id="codex-fixture", **kwargs)))
    assert result.returncode == expected, (event, result.returncode, result.stderr)
    return result.stdout if not expected else result.stderr

context = json.loads(invoke("SessionStart", source="startup"))["hookSpecificOutput"]["additionalContext"]
assert "CYPRESS role context: orchestrator" in context and "Status register:" in context
assert len(context) <= hooks["SessionStart"][0]["hooks"][0]["additionalContextLimit"]
assert "additionalContext" in invoke("UserPromptSubmit", prompt="Design a regression test for test-first evidence")
assert "BLOCKED" in invoke("PreToolUse", 2, tool_name="Bash", tool_input={"command": "npm install"})
assert not invoke("PreToolUse", tool_name="Bash", tool_input={"command": "timeout 30 npm install"})
# Python exits 2 for a missing script, which the host can read as a refusal.
script = root / ".codex/hook.py"
parked = script.rename(script.with_suffix(".missing"))
try:
    assert not invoke("UserPromptSubmit", prompt="Check this change")
finally:
    parked.rename(script)
PY
python3 "$ROOT/tests/helpers/codex-hooks.py" "$P"
printf 'test a boundary\n' > "$W/part"
rc=0
python3 docs/graph/brief.py --role tester --spawn-id s.0 --task t --route r --charter --part "$W/part" >"$W/out" 2>"$W/err" || rc=$?
[[ $rc -eq 2 && ! -s "$W/out" ]] && grep -q 'Codex' "$W/err" || exit 1
cp .codex/agents/tester.toml "$W/original"
cat > docs/graph/method/codex-example.md <<'END'
---
id: method.codex-example
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.tester
---

CYPRESS-TEST-ADAPTATION: Include the explicit-zero case.
END
if install_cx --check 2>"$W/drift"; then exit 1; fi
grep -q 'tester.toml' "$W/drift"
install_cx --recompose-agents
install_cx --check
python3 - <<'PY'
from pathlib import Path
import tomllib
for path in Path(".codex/agents").glob("*.toml"):
    body = tomllib.loads(path.read_text())["developer_instructions"]
    assert body.count("CYPRESS-TEST-ADAPTATION") == int(path.stem == "tester")
PY
cp .codex/agents/tester.toml "$W/adapted"
sed 's,adaptation/1,adaptation/99,' docs/graph/method/codex-example.md > "$W/invalid"
cp "$W/invalid" docs/graph/method/codex-example.md
if install_cx --recompose-agents 2>"$W/error"; then exit 1; fi
cmp "$W/adapted" .codex/agents/tester.toml
rm docs/graph/method/codex-example.md
install_cx --recompose-agents
cmp "$W/original" .codex/agents/tester.toml
printf '\nSTALE\n' >> .agents/skills/context-router/SKILL.md
if install_cx --check 2>"$W/drift"; then exit 1; fi
grep -q 'context-router' "$W/drift"
install_cx --recompose-agents
install_cx --check
rm .codex/bound-hook.py
if install_cx --check 2>"$W/drift"; then exit 1; fi
grep -q 'bound-hook.py' "$W/drift"
# Two active views cause duplicate skill registration. Only retire matching
# stamped legacy content. Preserve the user's hooks, unrelated skills and config.
mkdir -p .codex/skills/test-first .codex/skills/mine
legacy=.codex/skills/test-first/SKILL.md
printf 'local customization\n' > "$legacy"
printf 'mine\n' > .codex/skills/mine/SKILL.md
printf '# mine\n' > .codex/config.toml
if install_cx --copy 2>"$W/error"; then exit 1; fi
grep -q 'Duplicate Codex skill' "$W/error"
grep -q 'local customization' "$legacy"
cp docs/graph/skills/test-first.md "$legacy"
printf '%s\n' '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"echo mine"}]}]}}' > .codex/hooks.json
install_cx --copy
[[ ! -e "$legacy" ]]
cmp "$legacy".bak-* docs/graph/skills/test-first.md
grep -q 'mine' .codex/skills/mine/SKILL.md
grep -q 'mine' .codex/config.toml
grep -q 'echo mine' .codex/hooks.json
install_cx --check
cp .codex/hooks.json "$W/hooks"
install_cx --copy
cmp .codex/hooks.json "$W/hooks"
printf '{' > .codex/hooks.json
if install_cx --copy 2>"$W/error"; then exit 1; fi
grep -q 'Review project Codex hooks' "$W/error"
echo 'Codex native role, skill, command, hook, drift, adaptation and retirement checks passed.'

# Compose mode carries the seed process separately, keeping both the plant
# hub and Claude Code's native import. All three profiles can coexist.
H="$W/hub"
mkdir "$H"
printf '%s\n' '# Project conventions' > "$H/AGENTS.md"
cp "$H/AGENTS.md" "$W/hub-before"
bash "$ROOT/install.sh" claude-code opencode codex --copy --project-dir "$H" --kernel-mode compose >"$W/log"
cmp "$W/hub-before" "$H/AGENTS.md"
grep -q '@AGENTS.md' "$H/CLAUDE.md"
for view in .codex/cypress-kernel.md .opencode/hooks/cypress-kernel.md; do
    cmp "$ROOT/core/AGENTS.md" "$H/$view"
done
cp "$H/CLAUDE.md" "$W/claude-before"
cp "$H/.claude/settings.json" "$W/settings-before"
cp "$H/.claude/output-styles/orchestrator.md" "$W/style-before"
bash "$ROOT/install.sh" codex opencode --recompose-agents --project-dir "$H" >"$W/log"
cmp "$W/claude-before" "$H/CLAUDE.md"
cmp "$W/settings-before" "$H/.claude/settings.json"
cmp "$W/style-before" "$H/.claude/output-styles/orchestrator.md"
bash "$ROOT/install.sh" all --check --project-dir "$H" >"$W/log"
echo 'Codex and OpenCode recomposition preserved Claude Code settings, style and hub import.'

# A non-default interpreter goes through place_state, which uses descriptor 3.
# It must not consume --print-config's stdout.
mkdir "$W/bin" "$W/floor"
ln -s "$(command -v python3)" "$W/bin/python3.14"
printf '%s\n' '#!/bin/sh' 'exit 1' > "$W/bin/python3"
chmod +x "$W/bin/python3"
PATH="$W/bin:$PATH" bash "$ROOT/install.sh" codex --copy --project-dir "$W/floor" --print-config >"$W/printed" 2>"$W/log"
cmp "$W/floor/.codex/codex-config-snippet.toml" "$W/printed"
grep -q 'python3.14 -I' "$W/floor/.codex/hooks.json"
echo 'Codex config output survived alternate hook interpreter placement.'
