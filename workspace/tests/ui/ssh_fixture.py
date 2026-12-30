"""Private SSH client and remote program stand-ins for SPEC-0003."""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import fixtures
from driver import Session, wait_for


def executable(path, body):
    path.write_text(f"#!{sys.executable} -I\n" + body)
    path.chmod(0o700)


class SshSession(Session):
    """Record the real PTY dispatch. No command in the PTY reaches a host."""

    def __init__(self, programs=(), *, resume=True, rows=()):
        super().__init__()
        self.calls = self.root / "clients"
        self.calls.touch()
        self.remote = self.root / "orchard"
        self.remote.mkdir()
        self.fail = self.root / "fail"
        executable(self.dirs["bin"] / "ssh", r'''
import json, sys
from pathlib import Path
root = Path(__file__).resolve().parents[1]
with (root / "clients").open("a") as out:
    print(json.dumps(sys.argv[1:]), file=out)
if (root / "fail").exists():
    print("KEYREFUSED", flush=True)
    sys.exit(255)
sys.stdin.read()
''')
        if programs:
            spaces = []
            for index, program in enumerate(programs, 1):
                # Alternate lists so duplicate matches cross a list and a workspace.
                pane = dict(kind="project" if index % 2 else "bookmark",
                            destination="acorn.invalid", folder=str(self.remote),
                            program=program, session=session_id(index))
                spaces.append(dict(nodes=[{"ssh": pane}], selected=0))
            layout = dict(spaces[0], revision=1, workspaces=spaces[1:])
            folders = [dict(kind="project", destination=f"{p}.invalid",
                            folder=str(self.remote), program=p) for p in rows]
            fixtures.workspace_json(self.dirs["config"], version=9, layout=layout,
                                    ssh_folders=folders, appearance={"resume_sessions": resume})

    def _start_app(self):
        if shutil.which("ssh", path=self.env["PATH"]) != str(self.dirs["bin"] / "ssh"):
            raise AssertionError("refusing to start without the fixture SSH client")
        super()._start_app()

    def launches(self):
        return [json.loads(line) for line in self.calls.read_text().splitlines()]

    def launch(self, index, host):
        wait_for(lambda: len(self.launches()) >= index, what=f"SSH launch {index} to {host}")
        calls = self.launches()
        if len(calls) != index or calls[-1][-2] != host:
            raise AssertionError(f"expected exactly {index} launches, last to {host}: {calls}")
        return calls[-1][-1]

    def start(self, workspace=1):
        if workspace != 1:
            self.key(f"ctrl+shift+{workspace}")
        self.key("ctrl+shift+m")
        self.key("Return")


def session_id(index):
    return f"cw-{index:032x}"


# A private PATH makes absence real, even on a developer machine with all
# the programs installed. The shell's own output is separate from the trace.
STAND_IN = r'''
import json, os, sys
from pathlib import Path
name = Path(sys.argv[0]).name
with open(os.environ["TRACE"], "a") as out:
    print(json.dumps([os.getcwd(), name, *sys.argv[1:]]), file=out)
if sys.argv[1:] == ["-ls"]:
    assert os.environ["LC_ALL"] == "C"
    print(os.environ["LISTING"])
    sys.exit(int(os.environ["STATUS"]))
if name == "screen" and "-x" in sys.argv:
    assert "STY" not in os.environ
if name == os.environ["FAIL"]:
    sys.exit(1)
'''


def replay(test, session, command, expected, *, listing="", status=0, fail="", missing=""):
    """Run only synthetic commands captured above, in the remote folder fixture."""
    tools = Path(tempfile.mkdtemp(dir=session.root))
    trace = tools / "trace"
    trace.touch()
    for name in ("claude", "codex", "opencode", "prime-agent", "tmux", "screen", "shell"):
        if name != missing:
            executable(tools / name, STAND_IN)
    for name in ("awk", "sed", "grep", "cut", "tr", "wc", "head", "tail"):
        (tools / name).symlink_to("/usr/bin/" + name)
    (tools / "sh").symlink_to("/bin/sh")
    env = dict(PATH=str(tools), HOME=str(session.home), SHELL="/bin/sh",
               TRACE=str(trace), LISTING=listing, STATUS=str(status), FAIL=fail, STY="outer")
    result = subprocess.run(["/bin/sh", "-c", command], env=env, cwd=session.home,
                            capture_output=True, text=True, timeout=5,
                            input='case $- in *i*) shell ;; esac\nexit\n')
    output = result.stdout + result.stderr
    test.assertEqual(result.returncode, 0, output)
    test.assertEqual([json.loads(line) for line in trace.read_text().splitlines()],
                     [[str(session.remote), *argv] for argv in expected], output)
    if expected[-1][0] == "shell" and (missing or fail or listing):
        test.assertIn("Opening a remote shell in the saved folder.", output)
        test.assertTrue(output.replace("Opening a remote shell in the saved folder.", "").strip(),
                        "fallback did not explain the error")
