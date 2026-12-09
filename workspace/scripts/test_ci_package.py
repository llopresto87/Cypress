"""Regression tests for the CI archive and exact artifact handoff."""

import hashlib
from pathlib import Path
import posixpath
import re
import tempfile
import tarfile
import unittest

import verify_ci_package as package
from package_terminal import (
    archive_guides, archive_to, source_files, source_manifest,
    stage_application_sources, verify_rust_module_inventory,
)


class ArchiveTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.releases = Path(directory.name).resolve()
        staging = self.releases / package.ARCHIVE
        archive_to(staging, {name: b"x" for name in package._REQUIRED})
        self.digest = hashlib.sha256(staging.read_bytes()).hexdigest()
        slot = self.releases / f"workspace-{package.TARGET}-{self.digest[:20]}"
        slot.mkdir()
        self.archive = staging.rename(slot / package.ARCHIVE)
        self.sidecar = slot / f"{package.ARCHIVE}.sha256"
        self.record = f"{self.digest}  {package.ARCHIVE}\n"

    def test_only_exact_archive_and_sidecar_pass(self):
        self.sidecar.write_text(self.record)
        self.assertEqual(package.verify(self.releases, self.archive), (self.archive, self.sidecar))
        with tarfile.open(self.archive) as packed:
            executable = packed.getmember("cypress-workspace/cypress-workspace")
            self.assertEqual(executable.mode, 0o755)
        self.archive.write_bytes(self.archive.read_bytes() + b"mismatch")
        with self.assertRaisesRegex(ValueError, "digest"):
            package.verify(self.releases, self.archive)

    def test_sidecar_cannot_substitute_another_file_or_add_extra_entries(self):
        for record in (
            f"{self.digest}  different.tar.gz\n",
            f"{self.digest}  ../{package.ARCHIVE}\n",
            self.record * 2,
        ):
            with self.subTest(record=record):
                self.sidecar.write_text(record)
                with self.assertRaisesRegex(ValueError, "sidecar"):
                    package.verify(self.releases, self.archive)

    def test_workspace_guides_link_to_members_at_their_staged_paths(self):
        repository = Path(__file__).resolve().parents[2]
        native = "workspace/experiments/terminal-stack"
        guides = archive_guides()
        staged = {
            f"application-source/{relative}": repository / relative
            for relative in (
                "workspace/DEVELOPMENT.md",
                "workspace/scripts/bootstrap.py",
                f"{native}/README.md",
                f"{native}/vendor/vte/CYPRESS-PATCH.md",
                f"{native}/notices/upstream/README.md",
                "docs/assets/workspace/settings-dark.webp",
            )
        }
        packed_guides = self.releases / "guides.tar.gz"
        archive_to(packed_guides, {**guides, **staged})
        with tarfile.open(packed_guides) as archive:
            for guide in [*guides, *staged]:
                if not guide.endswith(".md"):
                    continue
                member = f"{package.ARCHIVE_ROOT}/{guide}"
                markdown = archive.extractfile(member).read().decode()
                for target in re.findall(r"\]\(([^)]+)\)", markdown):
                    if "://" in target or target.startswith("#"):
                        continue
                    relative = target.split("#", 1)[0]
                    destination = posixpath.normpath(
                        posixpath.join(posixpath.dirname(member), relative)
                    )
                    self.assertTrue(archive.getmember(destination).isfile())

    def test_application_source_manifest_rejects_line_and_escape_delimiters(self):
        source = self.releases / "source"
        source.mkdir()
        for delimiter in ("\n", "\r", "\\", "\u2028"):
            with self.subTest(delimiter=delimiter):
                path = source / f"bad{delimiter}name.rs"
                path.write_bytes(b"synthetic source")
                try:
                    with self.assertRaisesRegex(ValueError, "Unrepresentable application source name"):
                        source_manifest(source_files(source))
                finally:
                    path.unlink()
        good = source / "ordinary file.rs"
        good.write_bytes(b"synthetic source")
        self.assertIn(b"  application-source/ordinary file.rs\n", source_manifest(source_files(source)))

    def test_application_source_manifest_covers_native_shared_modules(self):
        repository = Path(__file__).resolve().parents[2]
        source = self.releases / "source"
        manifest = stage_application_sources(repository / "workspace", source)
        relative = "workspace/src/markdown_tables.rs"
        staged_module = source / relative
        self.assertEqual(staged_module.read_bytes(), (repository / relative).read_bytes())
        self.assertIn(f"  application-source/{relative}\n".encode(), manifest)
        staged_module.unlink()
        with self.assertRaisesRegex(ValueError, "omits Rust module.*markdown_tables.rs"):
            verify_rust_module_inventory(source, source_files(source))

    def test_application_source_manifest_covers_embedded_seed_tools(self):
        repository = Path(__file__).resolve().parents[2]
        source = self.releases / "source"
        manifest = stage_application_sources(repository / "workspace", source)
        for relative in ("tools/cycle-export.py", "tools/cycle.py",
                         "templates/knowledge-graph/grill-lint.py"):
            self.assertEqual((source / relative).read_bytes(), (repository / relative).read_bytes())
            self.assertIn(f"  application-source/{relative}\n".encode(), manifest)
        (source / "tools/cycle.py").unlink()
        with self.assertRaisesRegex(ValueError, "omits embedded file.*cycle.py"):
            verify_rust_module_inventory(source, source_files(source))

    def test_artifact_paths_are_literal_and_consumed_without_a_glob(self):
        self.sidecar.write_text(self.record)
        output = package.action_outputs(package.verify(self.releases, self.archive))
        self.assertEqual(output, f"archive={self.archive}\nchecksum={self.sidecar}\n")
        for marker in ("*", "[a]", "line\narchive=elsewhere"):
            with self.subTest(marker=marker), self.assertRaisesRegex(ValueError, "Unsafe"):
                package.action_outputs((self.releases / marker, self.sidecar))
        workflow = Path(__file__).resolve().parents[2] / ".github/workflows/workspace-native.yml"
        text = workflow.read_text()
        self.assertIn("id: package\n", text)
        paths = re.search(r"^ {10}path: \|\n((?: {12}[^\n]*\n)+)", text, re.MULTILINE)
        self.assertIsNotNone(paths)
        self.assertEqual(
            [line.strip() for line in paths.group(1).splitlines()],
            ["${{ steps.package.outputs.archive }}", "${{ steps.package.outputs.checksum }}"],
        )


if __name__ == "__main__":
    unittest.main()
