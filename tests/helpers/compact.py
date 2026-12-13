"""Run the installed Claude commands on synthetic events. Never read a transcript."""
import concurrent.futures
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

SEED = Path(__file__).resolve().parents[2]


def main(root):
    root = root.resolve()
    hooks = json.loads((root / '.claude/settings.json').read_text())['hooks']

    def fire(event='SessionStart', **data):
        data.setdefault('session_id', 'fixture')
        data.update(hook_event_name=event, cwd=str(root))
        if event == 'SessionStart':
            data.setdefault('source', 'compact')
        value = data.get('source') or data.get('tool_name') or data.get('load_reason') or data.get('trigger') or ''
        commands = [h['command'] for e in hooks.get(event, [])
                    if re.fullmatch(e.get('matcher', '.*'), value)
                    for h in e['hooks'] if 'compact-hook.py' in h['command']]
        assert len(commands) == 1, (event, commands)
        result = subprocess.run(['sh', '-c', commands[0]], cwd=root, input=json.dumps(data),
                                capture_output=True, text=True, timeout=15,
                                env=dict(os.environ, CLAUDE_PROJECT_DIR=str(root)))
        assert result.returncode == 0, result.stderr
        if event == 'SessionStart' and result.stdout:
            response = json.loads(result.stdout)['hookSpecificOutput']
            assert response['hookEventName'] == event
            assert len(response['additionalContext']) <= 10000
            return response['additionalContext']
        return result.stdout

    def read(rel, **kwargs):
        assert not fire('PostToolUse', tool_name='Read', tool_input={'file_path': str(root / rel)},
                        tool_response={'text': 'PRIVATE-TOOL-BODY'}, **kwargs)

    assert 'orchestrator' in fire() and 'method.minimum-sufficient-work#5' in fire()
    assert not fire(agent_id='child') and not fire(agent_type='tester')
    for trigger in ('manual', 'auto'):
        assert 'spawn' in fire('PreCompact', trigger=trigger)
    rules = root / '.claude/rules'
    rules.mkdir(exist_ok=True)
    rule = rules / 'local.md'
    rule.write_text('Project obligation A')
    assert not fire('InstructionsLoaded', load_reason='path_glob_match', memory_type='Project',
                    file_path=str(rule))
    read('docs/graph/protocols/verify.md')
    read('docs/graph/protocols/verify.md')
    read('docs/graph/protocols/deliver.md', agent_id='child')
    read('docs/graph/protocols/recover.md', session_id='different')
    ctx = fire()
    assert ctx.count('Project obligation A') == 1 and ctx.count('protocols/verify.md') == 1, ctx[:900]
    assert 'protocols/deliver.md' not in ctx and 'protocols/recover.md' not in ctx
    assert 'Project obligation A' not in fire(session_id='different')
    rule.write_text('Project obligation B')
    second = fire()
    assert 'Project obligation B' in second and 'Project obligation A' not in second
    assert 'protocols/verify.md' in second
    assert 'PRIVATE-TOOL-BODY' not in str([f.read_bytes() for f in (root/'.cypress/session').iterdir() if f.is_file()])
    rule.write_text('TOO-LARGE' * 2000)
    ctx = fire()
    assert 'TOO-LARGE' not in ctx and '.claude/rules/local.md' in ctx
    rule.unlink()
    secret = root.parent / 'foreign.md'
    secret.write_text('PRIVATE-FOREIGN')
    rule.symlink_to(secret)
    read(secret)
    assert 'PRIVATE-FOREIGN' not in fire()
    rule.unlink()
    assert 'local.md' in fire()
    assert not fire(source='clear')
    assert 'protocols/verify.md' not in fire()
    files = [f'docs/plans/compact-{n}.md' for n in range(8)]
    (root/'docs/plans').mkdir(exist_ok=True)
    for rel in files:
        (root/rel).write_text('UNTRUSTED-DATA')
    with concurrent.futures.ThreadPoolExecutor(4) as executor:
        list(executor.map(read, files))
    ctx = fire()
    assert all(f in ctx for f in files) and 'UNTRUSTED-DATA' not in ctx
    assert 'docs/plans/' not in fire(session_id='../invalid')
    assert not fire(source='clear')
    nested = root/'pkg/CLAUDE.md'
    nested.parent.mkdir(exist_ok=True)
    nested.write_text('Scoped obligation')
    fire('InstructionsLoaded', load_reason='nested_traversal', memory_type='Project', file_path=str(nested))
    fire('PostToolUse', tool_name='Skill', tool_input={'skill': 'test-first'})
    ctx = fire()
    assert 'Scoped obligation' in ctx and '.claude/skills/test-first/SKILL.md' in ctx
    state = root/'.cypress/session/compact.fixture.reads'
    assert state.stat().st_mode & 0o777 == 0o600
    for i in range(33):
        name = f'docs/plans/extra-{i}.md'
        (root/name).write_text('UNTRUSTED-DATA')
        read(name)
    ctx = fire()
    assert 'Incomplete history' in ctx and 'Scoped obligation' in ctx and 'extra-32.md' in ctx
    assert len(json.loads(state.read_text())['files']) == 32
    state.write_text('{bad')
    assert 'Incomplete history' in fire()
    read('docs/graph/protocols/verify.md')
    os.utime(state, (1, 1))
    assert 'protocols/verify.md' not in fire()
    assert not fire(source='clear')
    state.symlink_to(secret)
    read('docs/graph/protocols/verify.md')
    assert 'PRIVATE-FOREIGN' not in fire() and secret.read_text() == 'PRIVATE-FOREIGN'
    state.unlink()
    graph = root/'docs/graph'
    adapt = graph/'method/local-lead.md'
    adapt.write_text("""---
id: method.local-lead
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.orchestrator
title: Local lead
owns:
  - local-lead.check
requires:
load_when:
  - "lead audit"
est_tokens: 40
prevents: losing the local rule
---
# Local lead

LEAD-OBLIGATION
""")
    ctx = fire()
    assert ctx.count('LEAD-OBLIGATION') == 1 and 'stale' in ctx, ctx[:900]
    adapt.write_text(adapt.read_text().replace('adaptation/1', 'adaptation/9'))
    ctx = fire()
    assert 'LEAD-OBLIGATION' not in ctx and '--inspect' in ctx
    adapt.unlink()
    settings = root/'.claude/settings.json'
    original = settings.read_bytes()
    try:
        config = json.loads(original)
        del config['hooks']['PostToolUse']
        settings.write_text(json.dumps(config))
        result = subprocess.run(['bash', str(SEED/'install.sh'), 'claude-code', '--check',
                                 '--project-dir', str(root)], capture_output=True, text=True, timeout=60)
        assert result.returncode and 'PostToolUse .claude/compact-hook.py failed' in result.stderr
    finally:
        settings.write_bytes(original)
    print('CLAUDE_COMPACT_RECOVERS_CURRENT_RULES passed in', root.name)


if __name__ == '__main__':
    if len(sys.argv) > 1:
        main(Path(sys.argv[1]))  # only disposable fixture copies
    else:
        with tempfile.TemporaryDirectory() as d:
            plant = Path(d) / 'fixture'
            plant.mkdir()
            subprocess.run(['bash', str(SEED/'install.sh'), 'claude-code', '--project-dir', str(plant)],
                           stdout=subprocess.DEVNULL, check=True)
            main(plant)
