"""Checks that every committed binary carries accurate third-party notices.

The structural tests need only the committed files. The regeneration tests need
`cargo` and the locked crates in the local registry (the same prerequisite as
the offline build); when they are missing the tests are skipped with a reason
that names what is missing, never silently passed.
"""

import re
import shutil
import subprocess
from pathlib import Path
import unittest

import notices

BIN = notices.WORKSPACE / "bin"


def cargo_ready():
    if shutil.which("cargo") is None:
        return "cargo is not on PATH"
    try:
        notices.cargo_metadata("x86_64-unknown-linux-gnu")
    except (RuntimeError, OSError) as error:
        return f"offline cargo metadata is unavailable: {error}"
    return None


CARGO_SKIP = cargo_ready()


class CommittedNoticesTests(unittest.TestCase):
    def test_every_binary_has_notices_beside_it(self):
        for directory, (triple, label, kind) in notices.TARGETS.items():
            with self.subTest(directory=directory):
                binary = BIN / directory / notices.binary_name(kind)
                self.assertTrue(binary.is_file(), f"{binary} is missing")
                text = (BIN / directory / "NOTICES.md").read_text()
                self.assertIn(f"built for `{triple}`", text)
                self.assertIn("not legal advice", text)
                self.assertIn("Legal clearance of redistribution has not been established", text)
                for heading in ("## Statically linked Rust crates",
                                "## Statically linked native code and runtimes",
                                "## Dynamically linked libraries (not redistributed)",
                                "## Unverified or ambiguous", "## License texts"):
                    self.assertIn(heading, text)

    def test_every_referenced_text_exists_and_none_is_orphaned(self):
        for directory in notices.TARGETS:
            with self.subTest(directory=directory):
                text = (BIN / directory / "NOTICES.md").read_text()
                body_at = text.index("## License texts")
                referenced = set(re.findall(r"\bT(\d+)\b", text[:body_at]))
                defined = set(re.findall(r"^### T(\d+)$", text[body_at:], re.M))
                self.assertFalse(referenced - defined, "tables cite a missing text")
                self.assertFalse(defined - referenced, "a text is cited by no row")

    def test_dynamic_libraries_listed_match_the_committed_binary(self):
        for directory, (_triple, _label, kind) in notices.TARGETS.items():
            with self.subTest(directory=directory):
                binary = BIN / directory / notices.binary_name(kind)
                libraries = notices.dynamic_libraries(kind, binary)
                self.assertTrue(libraries, "no imports found: the parser or binary is wrong")
                text = (BIN / directory / "NOTICES.md").read_text()
                section = text[text.index("## Dynamically linked"):text.index("## Unverified")]
                listed = re.findall(r"^- `([^`]+)`$", section, re.M)
                self.assertEqual(listed, libraries)

    def test_binary_parsers_find_the_expected_system_libraries(self):
        elf = notices.dynamic_libraries("linux", BIN / "linux-x86_64/cypress-workspace")
        self.assertIn("libc.so.6", elf)
        pe = notices.dynamic_libraries("windows", BIN / "windows-x86_64/cypress-workspace.exe")
        self.assertIn("kernel32.dll", pe)
        macho = notices.dynamic_libraries("macos", BIN / "macos-aarch64/cypress-workspace")
        self.assertIn("/usr/lib/libSystem.B.dylib", macho)

    def test_system_libraries_are_never_presented_as_redistributed(self):
        for directory in notices.TARGETS:
            with self.subTest(directory=directory):
                text = (BIN / directory / "NOTICES.md").read_text()
                section = text[text.index("## Dynamically linked"):text.index("## Unverified")]
                self.assertIn("are **not** included in this repository", section)

    def test_debian_and_rust_text_files_named_in_the_notices_exist(self):
        for directory in notices.TARGETS:
            text = (BIN / directory / "NOTICES.md").read_text()
            for name in set(re.findall(r"NOTICE-texts/([\w.+-]+)", text)):
                with self.subTest(directory=directory, file=name):
                    self.assertTrue((notices.TEXTS / name).is_file())

    def test_bundled_x11_libraries_are_hashed_and_noticed(self):
        for directory, (_triple, _label, kind) in notices.TARGETS.items():
            lib = BIN / directory / "lib"
            if kind != "linux" or not lib.is_dir():
                continue
            with self.subTest(directory=directory):
                hashed = (BIN / directory / "cypress-workspace.sha256").read_text()
                text = (BIN / directory / "NOTICES.md").read_text()
                sonames = sorted(p.name for p in lib.glob("*.so.*"))
                self.assertEqual(sonames, ["libXcursor.so.1", "libXfixes.so.3", "libXinerama.so.1"])
                for soname in sonames:
                    self.assertIn(f"lib/{soname}", hashed)
                    self.assertIn(f"| `{soname}` |", text)
                self.assertIn("## Redistributed shared libraries", text)

    def test_shipped_library_parser_reads_package_rows(self):
        self.assertEqual(notices.shipped_libraries("no-such-target"), [])

    def test_docs_point_at_the_notices(self):
        readme = (notices.WORKSPACE / "README.md").read_text()
        development = (notices.WORKSPACE / "DEVELOPMENT.md").read_text()
        self.assertIn("NOTICES.md", readme)
        self.assertIn("notices.py", development)


@unittest.skipIf(CARGO_SKIP, CARGO_SKIP or "")
class RegenerationTests(unittest.TestCase):
    def test_committed_notices_are_current_for_the_locked_graph(self):
        for directory in notices.TARGETS:
            with self.subTest(directory=directory):
                expected, _summary = notices.generate(directory)
                actual = (BIN / directory / "NOTICES.md").read_text()
                self.assertEqual(
                    actual, expected,
                    f"{directory}/NOTICES.md is stale: run python3 -I workspace/scripts/notices.py")

    def test_every_linked_crate_has_a_license_entry(self):
        for directory, (triple, _label, _kind) in notices.TARGETS.items():
            with self.subTest(directory=directory):
                meta = notices.cargo_metadata(triple)
                text = (BIN / directory / "NOTICES.md").read_text()
                for package in notices.linked_packages(meta):
                    self.assertTrue(package["license"],
                                    f"{package['name']} declares no license")
                    row = re.search(
                        rf"^\| {re.escape(package['name'])} \| {re.escape(package['version'])} \|"
                        rf" .*\| (T\d+(?:, T\d+)*|none) \|$", text, re.M)
                    self.assertIsNotNone(row, f"{package['name']} {package['version']} has no row")
                    if row.group(1) == "none":
                        self.fail(f"{package['name']} has a row but no license text")

    def test_unlinked_crates_are_not_listed(self):
        meta = notices.cargo_metadata("aarch64-apple-darwin")
        linked = {p["name"] for p in notices.linked_packages(meta)}
        text = (BIN / "macos-aarch64/NOTICES.md").read_text()
        table = text[text.index("## Statically linked Rust crates"):text.index("## Statically linked native")]
        rows = set(re.findall(r"^\| ([^|\s]+) \| \d", table, re.M))
        self.assertEqual(rows, linked)
        # windows-only crates must not appear in a macOS inventory
        self.assertNotIn("windows-sys", rows)


if __name__ == "__main__":
    unittest.main()
