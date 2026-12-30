"""SPEC-0003 §§5, 6, 10. Only a recording SSH client and a disposable POSIX shell."""
import shutil
import subprocess
import time
import unittest

import fixtures
from driver import Session, wait_for


OPTIONS = """
BatchMode=yes PreferredAuthentications=publickey PubkeyAuthentication=yes
PasswordAuthentication=no KbdInteractiveAuthentication=no ConnectionAttempts=1
ConnectTimeout=15 StrictHostKeyChecking=yes VerifyHostKeyDNS=no UpdateHostKeys=no
ForwardAgent=no ForwardX11=no ClearAllForwardings=yes PermitLocalCommand=no
ControlPath=none EscapeChar=none
""".split()


class SshCommand(unittest.TestCase):
    def test_ssh_command_confines_target(self):
        for destination in ("dev.test@build-box", "build-box", "build-box:2222", "-oProxyCommand=x"):
            with self.subTest(destination=destination):
                session = Session()
                client = fixtures._script(session.dirs["bin"] / "ssh", r"""
printf '%s\0' "$@" >> "$HOME/argv"
test -t 0 && test -t 1 && : > "$HOME/pty"
: > "$HOME/recorded"
""")
                self.assertEqual(shutil.which("ssh", path=session._base_env()["PATH"]), str(client))
                # POSIX cd -P must resolve the link before the .. component.
                home = session.home
                child = home / "physical" / "child"
                child.mkdir(parents=True)
                link = home / "link"
                link.symlink_to(child)
                name = "team's $HOME $(>escaped); # café"
                folder = child.parent / name
                folder.mkdir()
                (home / name).mkdir()  # a successful but wrong logical cd
                target = dict(kind="bookmark", destination=destination, program="shell",
                              folder=str(link / ".." / name), session="cw-" + "ab" * 16)
                fixtures.workspace_json(session.dirs["config"], version=9,
                                        layout=dict(revision=1, nodes=[{"ssh": target}], selected=0))
                with session:
                    argv = home / "argv"
                    self.assertFalse(argv.exists(), "restore must not connect")
                    session.key("ctrl+shift+m")
                    session.key("Return")  # Start console is the first enabled entry
                    if destination in ("build-box:2222", "-oProxyCommand=x"):
                        time.sleep(0.5)
                        self.assertFalse(argv.exists(), "invalid saved destination reached SSH")
                        self.assertFalse(session.prompts(), "invalid SSH pane became local")
                        continue
                    wait_for((home / "recorded").exists, what="Start console to invoke fake ssh")
                    self.assertTrue((home / "pty").exists(), "SSH did not inherit the terminal")
                    self.assertFalse(session.prompts(), "a local shell also opened")
                    args = argv.read_bytes().decode().split("\0")
                    self.assertEqual(args[-1], "")
                    self.assertEqual(args[-4:-2], ["--", "build-box"])
                    flags = args[:-4]
                    expected = ["-tt"] + ["-o" + option for option in OPTIONS]
                    if "@" in destination:
                        expected.append("-ldev.test")
                    # Permit both "-o Key=value" and "-oKey=value". Extra flags,
                    # duplicate overrides, port choices or command words must fail.
                    words = iter(flags)
                    actual = [flag + next(words, "") if flag in ("-o", "-l") else flag
                              for flag in words]
                    self.assertCountEqual(actual, expected)
                    self.check_remote(args[-2], home, folder)

    def check_remote(self, command, home, folder):
        # Execute exactly the single argument that would reach the remote login
        # shell. Supply no real harness or multiplexer, even on a developer host.
        tools = home / "tools"
        tools.mkdir()
        (tools / "sh").symlink_to("/bin/sh")
        for program in ("tmux", "screen", "claude", "codex", "opencode", "prime-agent"):
            fixtures._script(tools / program, ': > "$HOME/unwanted"\nexit 1\n')
        env = dict(HOME=str(home), PATH=str(tools), SHELL="/bin/sh", LANG="C.UTF-8")
        for exists in (True, False):
            with self.subTest(folder_exists=exists):
                if not exists:
                    folder.rmdir()
                marker = home / "started"
                result = subprocess.run(
                    ["/bin/sh", "-c", command], cwd=home, env=env, text=True,
                    input='case $- in *i*) pwd -P > "$HOME/started" ;; esac\nexit\n',
                    capture_output=True, timeout=5)
                self.assertFalse((home / "escaped").exists(), "folder command substitution ran")
                self.assertFalse((home / "unwanted").exists(), "Shell launched another program")
                if exists:
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertTrue(marker.exists(), "no interactive shell started")
                    self.assertEqual(marker.read_text(), str(folder) + "\n")
                    marker.unlink()
                else:
                    self.assertNotEqual(result.returncode, 0, "missing folder reported success")
                    self.assertFalse(marker.exists(), "failed cd started a shell elsewhere")
