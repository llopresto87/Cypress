"""Exercise the actual pre-tool commands. No candidate tool call is executed."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "integrations/claude-code"
CWD = "/home/team/project"


def check(command, name, args, block, cwd=CWD):
    event = dict(tool_name=name, tool_input=args, hook_event_name="PreToolUse", cwd=cwd)
    p = subprocess.run(["sh", "-c", command], cwd=plant, text=True, timeout=60,
                       input=json.dumps(event), capture_output=True,
                       env=dict(os.environ, CLAUDE_PROJECT_DIR=str(plant)))
    assert p.returncode == (2 if block else 0), (event, p.returncode, p.stderr)
    assert not p.stdout and (not block or "project" in p.stderr.lower()), (name, p.stderr)


with tempfile.TemporaryDirectory() as work:
    plant = Path(work) / "plant"
    for host in ("claude", "codex"):
        home = plant / ("." + host)
        home.mkdir(parents=True)
        config = SRC / "settings.json" if host == "claude" else ROOT / "integrations/codex/hooks.json"
        data = json.loads(config.read_text())
        groups = [g for g in data["hooks"]["PreToolUse"] if "durable-hook.py" in str(g)]
        assert len(groups) == 1, (host, groups)
        group, = groups
        command = group["hooks"][0]["command"]
        tools = ["Bash", "Write", "Edit", "NotebookEdit", "MultiEdit"] if host == "claude" else ["Bash", "apply_patch"]
        assert all(re.fullmatch(group["matcher"], name) for name in tools)
        check(command, "Bash", {"command": "touch /tmp/work"}, True)  # missing script
        shutil.copy2(SRC / "durable-hook.py", home)
        check(command, "Bash", {"command": "printf result >/tmp/only.md"}, True)
        check(command, "Bash", {"command": "cp /tmp/recover.txt ./restored.txt"}, False)
        if host == "codex":
            for action in ("Add File", "Update File", "Delete File", "Move to"):
                check(command, "apply_patch", {"command": f"*** Begin Patch\n*** {action}: /tmp/work\n*** End Patch"}, True)
            check(command, "apply_patch", {"command": "*** Begin Patch\n*** Update File: README.md\n@@\n+/tmp/run\n*** End Patch"}, False)
            continue
        for invocation in ("git status --short", "git show HEAD:README.md", "git diff --stat",
                           "git log -1 --oneline", "git ls-files -- /tmp/a"):
            check(command, "Bash", {"command": invocation}, False, "/tmp/repo")
        for path in ("/tmp", "/private/tmp", "/var/tmp", "/private/var/tmp", "/var/folders", "/private/var/folders", "/dev/shm", "/run/user"):
            assert f"Edit(/{path}/**)" in data["permissions"]["deny"]
            check(command, "Write", {"file_path": path + "/scratch/only.md"}, True)
        (plant / "alias").symlink_to("/tmp/nonexistent-target")
        check(command, "Edit", {"file_path": str(plant / "alias/note")}, True)
        check(command, "MultiEdit", {"file_path": "/home/../tmp/note"}, True)
        check(command, "NotebookEdit", {"notebook_path": "../note.ipynb"}, True, "/tmp/scratch")
        check(command, "Write", {"file_path": "./tmp/report.md", "content": "/tmp/x"}, False)
        check(command, "Edit", {}, True)
        for shell in (
            "echo hi >> '/tmp/scratch/a b'", "touch /private/tmp/only", "cd /tmp && mkdir x",
            "git diff --output=/tmp/log", "git diff --output /tmp/log", "git show HEAD >/tmp/log",
            "git -C /tmp/repo diff --output=local", "git -C /tmp/repo restore .",
            "git status --short && touch /tmp/log", "git diff --no-index /tmp/a README.md >/tmp/b",
            "tar -czf/tmp/run.tar.gz docs", "echo /tmp/out | xargs touch",
            "cat <<'TXT' >/tmp/scratch/report\nok\nTXT",
            'out=/tmp/x; printf hi >"$out"', 'tee "${TMPDIR}/log"', "cp a /var/tmp/file",
            "curl -o/tmp/work example.invalid", "mktemp -d", 'p=$(mktemp); echo "$p"',
            "bash -c 'echo ok >/tmp/x'", "printf x | tee /tmp/file", "touch /var/folders/ab/T/only",
            "python3 -c \"open('/tmp/result','w').write('v')\"", "echo x > /tmp/../tmp/file",
            "python3 - <<'PY'\nfrom pathlib import Path\nPath('/tmp/a').write_text('v')\nPY",
            "echo ok 2>&1 | cat > \"/t\"\"mp/scratch/x\"", f"touch '{plant}/alias/file'",
        ):
            check(command, "Bash", {"command": shell}, True)
        for shell in (
            "cat /tmp/only.md", "ls -la /private/tmp", "echo /tmp/only.md",
            "cat /tmp/only.md > ./tmp/saved.md", "mkdir -p tmp/scratch",
            "cp -R /tmp/job ./tmp/kept", "cat <<'TXT' > README.md\nAvoid /tmp/loss\nTXT",
            "printf hi > /home/team/tmp/work", "touch /tmpfile", "mktemp -d ./tmp/job.XXXXXX",
            "git -C /tmp/repo status --short", "git diff --no-index /tmp/a README.md",
            "git status --short", "echo '/tmp/x' > notes.md",
        ):
            check(command, "Bash", {"command": shell}, False)
print("  DURABLE_WORK_PATHS: installed command envelopes reject volatile writes and permit recovery — OK")
