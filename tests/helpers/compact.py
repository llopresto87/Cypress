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


def shell_cases(root, fire, read):
    """Only the installed hook runs. Bash input and output are inert fixtures."""
    plan = 'docs/graph/plans/grill.md'
    brief = 'docs/graph/plans/unit/briefs/worker one.md'
    method = 'docs/graph/method/bounded-execution.md'
    rule = '.claude/rules/shell.md'
    other = 'docs/graph/plans/pattern.md'
    required = '.claude/rules/required.md'
    spec = 'docs/graph/specs/required.md'
    state = root / '.cypress/session/compact.shell.reads'
    (root / brief).parent.mkdir(parents=True, exist_ok=True)
    (root / rule).parent.mkdir(exist_ok=True)
    (root / plan).write_text(f'PRIVATE-PLAN mentions {other}\nRequired reads: `{spec}`')
    (root / brief).write_text(f'PRIVATE-BRIEF\nRead first:\n- {required}\n```\nRead: {other}\n```')
    (root / other).write_text('PRIVATE-OTHER')
    (root / spec).parent.mkdir(exist_ok=True)
    (root / spec).write_text('PRIVATE-SPEC')
    (root / required).write_text('PRIVATE-LEAD')
    (root / rule).write_text('Current shell obligation')

    def bash(command, **data):
        data.setdefault('tool_response', {'text': 'PRIVATE-OUTPUT'})
        assert not fire('PostToolUse', session_id='shell', tool_name='Bash',
                        tool_input={'command': command, 'description': 'PRIVATE-DESCRIPTION'}, **data)

    def compact():
        return fire(session_id='shell')

    def clear():
        assert not fire(session_id='shell', source='clear') and not state.exists()

    # One cat with two operands must recover the same sources as two Reads.
    for path in (plan, method):
        read(path, session_id='reference')
    bash(f'cat {plan} {method}')
    ctx = compact()
    assert ctx == fire(session_id='reference') and plan in ctx and (root / method).read_text() in ctx
    assert json.loads(state.read_text())['files'] == [method, plan]
    assert 'PRIVATE-' not in ctx + state.read_text() and 'cat ' not in state.read_text()
    assert not fire(session_id='shell', agent_id='child') and plan not in fire(session_id='another')
    legacy = json.loads(state.read_text())
    del legacy['revisions']
    state.write_text(json.dumps(legacy))
    ctx = compact()
    assert 'revision unverified' in ctx and plan in ctx
    legacy['revisions'] = {plan: 'PRIVATE-BAD-DIGEST'}
    state.write_text(json.dumps(legacy))
    ctx = compact()
    assert 'Incomplete history' in ctx and 'PRIVATE-' not in ctx and plan not in ctx
    clear()

    # A trailing command can succeed after a failed search skipped the rule.
    # Even an explicit zero for the whole event cannot prove that read.
    for separator in ('; ', '\n'):
        bash(f'grep absent {plan} && cat {rule}{separator}cat {other}',
             tool_response={'exitCode': 0, 'stderr': ''})
        assert not state.exists() and 'Current shell obligation' not in compact()
    bash(f'cat {plan}; grep -E "PRIVATE-OTHER|a; b && c" {other} && cat {rule}')
    assert json.loads(state.read_text())['files'] == [rule, other, plan]
    assert 'Current shell obligation' in compact()
    clear()

    bash(f'sed -n \'1,10p\' -- "{brief}"')
    bash(f'timeout 5 head -n 2 "{root / rule}"')
    bash('tail -5 grill.md', cwd=str((root / plan).parent))
    bash('cd docs/graph && nl -ba method/bounded-execution.md | sed -n "1,3p"')
    assert json.loads(state.read_text())['files'] == [method, plan, rule, brief]
    # The host's cwd follows a `cd`, so the event can already name its target.
    clear()
    bash('cd docs/graph && cat method/bounded-execution.md', cwd=str(root / 'docs/graph'))
    assert state.exists() and json.loads(state.read_text())['files'] == [method]
    clear()
    for path in (brief, rule, plan, method):
        read(path, session_id='shell')
    bash(f'rg -n -C 2 "{other}" {plan} && grep -iE PRIVATE-PATTERN "{brief}"')
    assert json.loads(state.read_text())['files'] == [brief, plan, method, rule]
    ctx = compact()
    assert 'PRIVATE-' not in state.read_text() + ctx
    assert required in ctx and spec in ctx and other not in ctx
    assert required not in state.read_text() and spec not in state.read_text()

    # Later instructions with the same names cannot take either reading list
    # or the slots reserved for the active records when history overflows.
    protocol = 'docs/graph/protocols/grill.md'
    reference = '.claude/skills/humanizer/humanizer/references/brief.md'
    read(protocol, session_id='shell')
    bash(f'cat {reference}')
    assert json.loads(state.read_text())['files'][:4] == [reference, protocol, brief, plan]
    ctx = compact()
    assert protocol in ctx and reference in ctx
    assert all(f'- {path} @ ' in ctx for path in (spec, required))
    assert required not in state.read_text() and spec not in state.read_text()
    (root / rule).write_text('Revised shell obligation')
    (root / plan).write_text(f'PRIVATE-EDIT\nRequired context: {other}')
    (root / brief).unlink()
    ctx = compact()
    assert 'Revised shell obligation' in ctx and 'Current shell obligation' not in ctx
    assert plan + ' (Changed' in ctx and rule + ' (Changed' in ctx and 'Unavailable or unsafe: ' + brief in ctx
    assert other in ctx and spec not in ctx and required not in ctx
    assert 'PRIVATE-' not in ctx and ctx == compact()
    # Changing a live rule into a link must never import the new target.
    (root / rule).unlink()
    (root / rule).symlink_to(root / required)
    assert 'Unavailable or unsafe: ' + rule in compact() and 'PRIVATE-' not in compact()
    (root / rule).unlink()
    (root / rule).write_text('PRIVATE-LARGE' * 100000)
    (root / brief).write_text('PRIVATE-BRIEF')
    bulk = [f'docs/graph/plans/notes-{i}.md' for i in range(38)]
    for path in bulk:
        (root / path).write_text('PRIVATE-ORDINARY')
    bash('cat ' + ' '.join(bulk))
    ctx = compact()
    assert len(json.loads(state.read_text())['files']) == 32
    assert all(p in ctx for p in (plan, brief, rule, bulk[-1], 'Incomplete history', 'revision unverified'))
    assert all(path + ' (Changed since observation:' in ctx for path in (plan, brief))
    assert protocol in ctx and reference in ctx
    assert 'PRIVATE-' not in ctx
    clear()

    link = (root / rule).with_name('pointer.md')
    link.symlink_to(root / rule)
    nested = root / 'checkout'
    nested.mkdir()
    (nested / '.git').mkdir()
    (nested / 'CLAUDE.md').write_text('Other checkout')
    for command in (f'echo cat {plan}', f'echo "{rule}" | cat', f'rg "{plan}"', f'rg -g {plan} x',
                    f'cat {plan} > {other}', f'cat <<EOF\ncat {plan}\nEOF',
                    f'cat {plan} || echo ok', f'cat $(echo {plan})', f'cat "{plan}',
                    f'sed -i 1d {plan}', f'cat {link}', 'cat checkout/CLAUDE.md',
                    'cat docs/../docs/graph/plans/grill.md', 'cat .cypress/private.md',
                    'cat docs/graph/plans/absent.md', f'cat {root.parent}/foreign.md'):
        bash(command)
    for fields in ({'agent_id': 'child'}, {'agent_type': 'worker'}, {'tool_target_is_remote': True},
                   {'tool_response': {'exitCode': 1}}, {'tool_response': {'interrupted': True}},
                   {'tool_response': {'is_error': True}}, {'tool_response': {'stderr': 'PRIVATE-ERROR'}}):
        bash(f'cat {plan}', **fields)
    assert not state.exists() and 'No usable read history' in compact()


def main(root):
    root = root.resolve()
    hooks = json.loads((root / '.claude/settings.json').read_text())['hooks']

    def fire(event='SessionStart', **data):
        data.setdefault('session_id', 'fixture')
        data.setdefault('cwd', str(root))
        data.update(hook_event_name=event)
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
        assert result.returncode == 0 and 'PRIVATE-' not in result.stderr, result.stderr
        if event == 'SessionStart' and result.stdout:
            response = json.loads(result.stdout)['hookSpecificOutput']
            assert response['hookEventName'] == event
            assert len(response['additionalContext'].encode()) <= 9500
            return response['additionalContext']
        return result.stdout

    def read(rel, **kwargs):
        assert not fire('PostToolUse', tool_name='Read', tool_input={'file_path': str(root / rel)},
                        tool_response={'text': 'PRIVATE-TOOL-BODY'}, **kwargs)

    assert 'orchestrator' in fire() and 'method.minimum-sufficient-work#5' in fire()
    assert not fire(agent_id='child') and not fire(agent_type='tester')
    for trigger in ('manual', 'auto'):
        assert 'spawn' in fire('PreCompact', trigger=trigger)
    shell_cases(root, fire, read)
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
        config['hooks']['PostToolUse'][0]['matcher'] = 'Read|Skill'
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
