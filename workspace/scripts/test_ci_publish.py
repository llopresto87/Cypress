"""Tests for ci-publish-binaries.sh against a fake artifact directory.

The script runs in a throwaway git repository that holds only the script, a
stub notices.py / test_notices.py, the real launcher and tiny stand-in files, so
nothing here builds or downloads anything.
"""

import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parent
WORKSPACE = SCRIPTS.parent
SCRIPT = SCRIPTS / "ci-publish-binaries.sh"
LAUNCHER = WORKSPACE / "cypress-workspace"

STUB_NOTICES = '''import os, sys
from pathlib import Path
bin_ = Path(__file__).resolve().parents[1] / "bin"
dirs = ["linux-x86_64", "linux-aarch64", "macos-aarch64", "macos-x86_64", "windows-x86_64"]
if os.environ.get("STUB_NOTICES_FAIL_CHECK") and "--check" in sys.argv:
    sys.exit(1)
for d in dirs:
    p = bin_ / d / "NOTICES.md"
    if "--check" in sys.argv:
        sys.exit(0 if p.is_file() else 1)
    p.write_text("stub notices\\n")
if os.environ.get("STUB_DIRTY"):
    (Path(__file__).resolve().parents[2] / "stray.txt").write_text("x")
'''


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sums(directory, names):
    return "".join(f"{sha((directory / n).read_bytes())}  {n}\n" for n in names)


@unittest.skipUnless(shutil.which("bash") and shutil.which("git"), "needs bash and git")
class PublishTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        base = Path(tmp.name).resolve()
        self.repo = base / "repo"
        self.art = base / "artifacts"
        (self.repo / "workspace/scripts").mkdir(parents=True)
        shutil.copy(SCRIPT, self.repo / "workspace/scripts/ci-publish-binaries.sh")
        (self.repo / "workspace/scripts/notices.py").write_text(STUB_NOTICES)
        (self.repo / "workspace/scripts/test_notices.py").write_text("")
        shutil.copy(LAUNCHER, self.repo / "workspace/cypress-workspace")
        for name in ("workspace/scripts/ci-publish-binaries.sh", "workspace/cypress-workspace"):
            os.chmod(self.repo / name, 0o755)
        self.git("init", "-q")
        self.make_artifacts("one")
        self.git("add", "-A")
        self.git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "seed")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, check=True,
                              capture_output=True, text=True).stdout

    def make_artifacts(self, tag):
        """Write the five artifacts; return nothing. The x86_64 'binary' prints the usage line."""
        if self.art.exists():
            shutil.rmtree(self.art)
        for cpu in ("x86_64", "aarch64"):
            d = self.art / f"cypress-workspace-linux-{cpu}"
            (d / "lib").mkdir(parents=True)
            body = f"#!/bin/sh\necho 'CYPRESS Workspace {tag} {cpu}'\n"
            (d / "cypress-workspace").write_text(body)
            libs = ["libXcursor.so.1", "libXfixes.so.3", "libXinerama.so.1"]
            pkgs = ["libxcursor1", "libxfixes3", "libxinerama1"]
            for so, pkg in zip(libs, pkgs):
                (d / "lib" / so).write_text(f"{so} {tag}\n")
                (d / "lib" / f"copyright.{pkg}").write_text("copyright\n")
            (d / "lib/PACKAGES.txt").write_text("".join(f"{s} {p} 1\n" for s, p in zip(libs, pkgs)))
            (d / "cypress-workspace.sha256").write_text(
                sums(d, ["cypress-workspace"] + [f"lib/{s}" for s in libs]))
        d = self.art / "cypress-workspace-macos-x86_64"
        d.mkdir()
        (d / "cypress-workspace").write_text(f"mac-intel {tag}\n")
        (d / "cypress-workspace.sha256").write_text(sums(d, ["cypress-workspace"]))
        d = self.art / "windows-dist"
        d.mkdir()
        (d / "cypress-workspace.exe").write_text(f"windows {tag}\n")
        (d / "cypress-workspace-tests.exe").write_text("unit tests\n")
        (d / "cypress-workspace.exe.sha256").write_text(sums(d, ["cypress-workspace.exe"]))
        d = self.art / "cypress-workspace-aarch64-apple-darwin"
        d.mkdir()
        pkg = self.art / "_pkg/cypress-workspace"
        pkg.mkdir(parents=True)
        (pkg / "cypress-workspace").write_text(f"mac-arm {tag}\n")
        (pkg / "README").write_text("package guide\n")
        name = "cypress-workspace-aarch64-apple-darwin.tar.gz"
        subprocess.run(["tar", "-czf", str(d / name), "-C", str(self.art / "_pkg"), "cypress-workspace"], check=True)
        shutil.rmtree(self.art / "_pkg")
        (d / f"{name}.sha256").write_text(f"{sha((d / name).read_bytes())}  {name}\n")

    def run_script(self, *args, env=None):
        full = dict(os.environ, DISPLAY="", WAYLAND_DISPLAY="", **(env or {}))
        return subprocess.run(
            ["bash", "workspace/scripts/ci-publish-binaries.sh", *args, str(self.art)],
            cwd=self.repo, env=full, capture_output=True, text=True)

    def test_installs_verifies_and_records_provenance_without_committing(self):
        before = self.git("rev-parse", "HEAD")
        r = self.run_script("--no-commit", "--run-id", "42", "--run-url", "https://example.invalid/r/42",
                            "--source-sha", "a" * 40)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(before, self.git("rev-parse", "HEAD"))
        b = self.repo / "workspace/bin"
        for name in ("linux-x86_64/cypress-workspace", "linux-aarch64/cypress-workspace",
                     "macos-aarch64/cypress-workspace", "macos-x86_64/cypress-workspace",
                     "windows-x86_64/cypress-workspace.exe"):
            self.assertTrue(os.access(b / name, os.X_OK), name)
        self.assertTrue(os.access(b / "linux-x86_64/lib/libXfixes.so.3", os.X_OK))
        self.assertFalse(os.access(b / "linux-x86_64/lib/PACKAGES.txt", os.X_OK))
        self.assertTrue((b / "linux-aarch64/lib/PACKAGES.txt").is_file())
        self.assertTrue((b / "linux-x86_64/lib/copyright.libxfixes3").is_file())
        self.assertFalse((b / "windows-x86_64/cypress-workspace-tests.exe").exists())
        self.assertFalse((b / "macos-aarch64/README").exists())
        self.assertEqual((b / "macos-aarch64/cypress-workspace.sha256").read_text(),
                         f"{sha((b / 'macos-aarch64/cypress-workspace').read_bytes())}  cypress-workspace\n")
        text = (b / "BUILT-FROM.txt").read_text()
        self.assertIn("source commit: " + "a" * 40, text)
        self.assertIn("workflow run: 42", text)
        self.assertIn("run url: https://example.invalid/r/42", text)
        for d, f in (("linux-x86_64", "cypress-workspace"), ("macos-aarch64", "cypress-workspace"),
                     ("windows-x86_64", "cypress-workspace.exe")):
            self.assertIn(f"{sha((b / d / f).read_bytes())}  {d}/{f}", text)
        self.assertEqual(len([l for l in text.splitlines() if l.endswith("cypress-workspace")
                              or l.endswith("cypress-workspace.exe")]), 5)
        if os.uname().sysname == "Linux" and os.uname().machine == "x86_64":
            self.assertIn("smoke test passed", r.stdout)

    def test_commit_mode_makes_one_bot_commit_then_is_idempotent(self):
        r = self.run_script("--run-id", "7", "--source-sha", "b" * 40)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.git("log", "-1", "--format=%an <%ae>|%s").strip(),
                         "github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>"
                         "|Workspace: refresh the committed binaries from CI run 7 (source bbbbbbb)")
        files = self.git("show", "--name-only", "--format=", "HEAD").split()
        self.assertTrue(files and all(f.startswith("workspace/bin/") for f in files), files)
        head = self.git("rev-parse", "HEAD")
        again = self.run_script("--run-id", "8", "--source-sha", "c" * 40)
        self.assertEqual(again.returncode, 0, again.stdout + again.stderr)
        self.assertIn("nothing to commit", again.stdout)
        self.assertEqual(head, self.git("rev-parse", "HEAD"))
        self.assertIn("workflow run: 7", (self.repo / "workspace/bin/BUILT-FROM.txt").read_text())

    def test_new_binaries_make_a_new_commit(self):
        self.assertEqual(self.run_script("--run-id", "1").returncode, 0)
        self.make_artifacts("two")
        r = self.run_script("--run-id", "2")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.git("rev-list", "--count", "HEAD").strip(), "3")
        self.assertIn("workflow run: 2", (self.repo / "workspace/bin/BUILT-FROM.txt").read_text())

    def test_checksum_mismatch_fails_and_installs_nothing(self):
        (self.art / "windows-dist/cypress-workspace.exe").write_text("tampered\n")
        r = self.run_script("--no-commit")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("checksum mismatch", r.stderr)
        self.assertFalse((self.repo / "workspace/bin").exists())

    def test_lib_tampering_in_linux_artifact_fails(self):
        (self.art / "cypress-workspace-linux-aarch64/lib/libXfixes.so.3").write_text("evil\n")
        r = self.run_script("--no-commit")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("checksum mismatch", r.stderr)

    def test_package_checksum_mismatch_fails(self):
        d = self.art / "cypress-workspace-aarch64-apple-darwin"
        (d / "cypress-workspace-aarch64-apple-darwin.tar.gz").write_bytes(b"not the package")
        r = self.run_script("--no-commit")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("checksum mismatch", r.stderr)

    def test_missing_artifact_fails(self):
        shutil.rmtree(self.art / "cypress-workspace-macos-x86_64")
        r = self.run_script("--no-commit")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("missing artifact file", r.stderr)

    def test_notices_check_failure_fails(self):
        r = self.run_script("--no-commit", env={"STUB_NOTICES_FAIL_CHECK": "1"})
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("notices.py --check failed", r.stderr)

    def test_change_outside_bin_is_refused(self):
        r = self.run_script("--run-id", "9", env={"STUB_DIRTY": "1"})
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("outside workspace/bin/", r.stderr)
        self.assertEqual(self.git("rev-list", "--count", "HEAD").strip(), "1")

    def test_dirty_tree_at_start_is_refused(self):
        (self.repo / "other.txt").write_text("x")
        r = self.run_script("--no-commit")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("not clean", r.stderr)

    def test_failed_smoke_test_blocks_the_commit(self):
        if not (os.uname().sysname == "Linux" and os.uname().machine == "x86_64"):
            self.skipTest("the smoke test runs only on Linux x86_64")
        d = self.art / "cypress-workspace-linux-x86_64"
        (d / "cypress-workspace").write_text("#!/bin/sh\necho nothing\n")
        (d / "cypress-workspace.sha256").write_text(
            sums(d, ["cypress-workspace", "lib/libXcursor.so.1", "lib/libXfixes.so.3", "lib/libXinerama.so.1"]))
        r = self.run_script("--run-id", "3")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("smoke test", r.stderr)
        self.assertEqual(self.git("rev-list", "--count", "HEAD").strip(), "1")


if __name__ == "__main__":
    unittest.main()
