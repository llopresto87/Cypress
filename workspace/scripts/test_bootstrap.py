"""Disposable tests for bootstrap extraction and publication. No network."""

import errno
import gzip
import hashlib
import io
import lzma
import os
from pathlib import Path
import subprocess
import tempfile
import tarfile
import unittest
from unittest import mock
import zlib

import bootstrap


class BootstrapTests(unittest.TestCase):
    def setUp(self):
        workspace = Path(__file__).resolve().parents[1]
        build = bootstrap.safe_directory(workspace / ".build", create=True)
        temporary = tempfile.TemporaryDirectory(prefix="bootstrap-tests-", dir=build)
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()

    def archive(self, entries, tool="Rust", member_limit=100, unpack_limit=4096):
        blob = self.root / "fixture.tar"
        with tarfile.open(blob, "w") as archive:
            for name, kind, value in entries:
                member = tarfile.TarInfo(name)
                member.type = kind
                if kind in (tarfile.REGTYPE, tarfile.AREGTYPE):
                    member.mode = 0o7777
                    member.size = len(value)
                    archive.addfile(member, io.BytesIO(value))
                elif kind in (tarfile.SYMTYPE, tarfile.LNKTYPE):
                    member.linkname = value
                    archive.addfile(member)
                else:
                    archive.addfile(member)
        source = blob.read_bytes()
        artifact = bootstrap.Artifact(
            tool, "upstream", "https://example.test/fixture.tar",
            hashlib.sha256(source).hexdigest(), len(source), member_limit, unpack_limit,
        )
        return blob, artifact

    def unpack(self, entries, **kwargs):
        expected_links = kwargs.pop("expected_links", {})
        blob, artifact = self.archive(entries, **kwargs)
        destination = self.root / "unpacked"
        destination.mkdir()
        bootstrap.unpack(blob, destination, artifact, expected_links=expected_links)
        return destination

    def test_selects_rust_components_without_installer_and_strips_modes(self):
        destination = self.unpack([
            ("upstream/rustc/bin/rustc", tarfile.REGTYPE, b"compiler"),
            ("upstream/cargo/bin/cargo", tarfile.REGTYPE, b"cargo"),
            ("upstream/install.sh", tarfile.REGTYPE, b"exit 113"),
            ("upstream/rust-docs/share/doc/huge", tarfile.REGTYPE, b"unused"),
            ("upstream/LICENSE-MIT", tarfile.REGTYPE, b"notice"),
        ])
        self.assertEqual((destination / "bin/rustc").read_bytes(), b"compiler")
        self.assertEqual((destination / "bin/rustc").stat().st_mode & 0o7777, 0o755)
        self.assertEqual((destination / "share/doc/rust/LICENSE-MIT").read_bytes(), b"notice")
        self.assertFalse((destination / "install.sh").exists())
        self.assertFalse((destination / "share/doc/huge").exists())

    def test_rejects_traversal_wrong_roots_and_absolute_archive_paths(self):
        for index, name in enumerate((
            "upstream/rustc/bin/../../outside",
            "/upstream/rustc/bin/absolute",
            "different/rustc/bin/rustc",
            "upstream/rustc/bin/bad\\path",
        )):
            with self.subTest(name=name):
                blob, artifact = self.archive([(name, tarfile.REGTYPE, b"bad")])
                destination = self.root / str(index)
                destination.mkdir()
                with self.assertRaises((ValueError, tarfile.TarError)):
                    bootstrap.unpack(blob, destination, artifact)
        self.assertFalse((self.root / "outside").exists())

    def test_rejects_hardlinks_special_members_and_unrecognized_symlinks(self):
        for index, kind in enumerate((tarfile.LNKTYPE, tarfile.FIFOTYPE, tarfile.CHRTYPE, tarfile.SYMTYPE)):
            with self.subTest(kind=kind):
                blob, artifact = self.archive([("upstream/rustc/bin/thing", kind, "../../outside")])
                destination = self.root / str(index)
                destination.mkdir()
                with self.assertRaises(ValueError):
                    bootstrap.unpack(blob, destination, artifact)

    def test_framework_like_links_appear_only_after_checked_extraction(self):
        destination = self.unpack([
            ("upstream/CMake.app/Contents/Link", tarfile.SYMTYPE, "Actual"),
            ("upstream/CMake.app/Contents/Actual/run", tarfile.REGTYPE, b"ok"),
        ], tool="CMake", expected_links={("CMake.app", "Contents", "Link"): "Actual"})
        self.assertEqual((destination / "CMake.app/Contents/Link/run").read_bytes(), b"ok")

    def test_rejects_entries_through_a_link_even_if_the_link_is_expected(self):
        with self.assertRaisesRegex(ValueError, "collide"):
            self.unpack([
                ("upstream/CMake.app/Contents/Link", tarfile.SYMTYPE, "Actual"),
                ("upstream/CMake.app/Contents/Link/run", tarfile.REGTYPE, b"bad"),
            ], tool="CMake", expected_links={("CMake.app", "Contents", "Link"): "Actual"})

    def test_defense_in_depth_rejects_even_allowlisted_links_outside_stage(self):
        with self.assertRaisesRegex(ValueError, "escapes"):
            self.unpack([
                ("upstream/CMake.app/Contents/Link", tarfile.SYMTYPE, "../../../outside"),
            ], tool="CMake", expected_links={("CMake.app", "Contents", "Link"): "../../../outside"})
        self.assertFalse((self.root / "unpacked/CMake.app/Contents/Link").is_symlink())

    def test_rejects_case_alias_parents_and_duplicate_archive_files(self):
        for index, paths in enumerate((
            ("bin/Tool/a", "bin/tool/b"),
            ("bin/rustc", "bin/rustc"),
        )):
            with self.subTest(paths=paths):
                blob, artifact = self.archive([
                    ("upstream/rustc/" + path, tarfile.REGTYPE, b"bad") for path in paths
                ])
                destination = self.root / str(index)
                destination.mkdir()
                with self.assertRaisesRegex(ValueError, "collide|Duplicate"):
                    bootstrap.unpack(blob, destination, artifact)

    def test_resource_limits_apply_even_to_skipped_distribution_members(self):
        for index, limits in enumerate(((1, 100), (5, 16))):
            with self.subTest(limits=limits):
                blob, artifact = self.archive([
                    ("upstream/rustc/bin/rustc", tarfile.REGTYPE, b"ok"),
                    ("upstream/rust-docs/unused", tarfile.REGTYPE, b"x" * 20),
                ], member_limit=limits[0], unpack_limit=limits[1])
                destination = self.root / str(index)
                destination.mkdir()
                with self.assertRaisesRegex(ValueError, "limits"):
                    bootstrap.unpack(blob, destination, artifact)

    def test_corrupt_same_size_cache_fails_without_extraction_or_network(self):
        blob, artifact = self.archive([("upstream/rustc/bin/rustc", tarfile.REGTYPE, b"ok")])
        build = self.root / ".build"
        downloads = build / "downloads"
        downloads.mkdir(parents=True)
        payload = bytearray(blob.read_bytes())
        payload[-1] ^= 1
        (downloads / artifact.filename).write_bytes(payload)
        with mock.patch.object(bootstrap, "unpack") as unpack, mock.patch.object(bootstrap, "download") as download:
            with self.assertRaisesRegex(ValueError, "pinned size/SHA-256"):
                bootstrap.provision(build, build / "toolchain", artifact, True)
        unpack.assert_not_called()
        download.assert_not_called()

    def test_rejects_oversized_auxiliary_header_before_reading_its_payload(self):
        for kind in (tarfile.XHDTYPE, tarfile.GNUTYPE_LONGNAME, tarfile.GNUTYPE_LONGLINK):
            with self.subTest(kind=kind):
                header = tarfile.TarInfo("metadata")
                header.type = kind
                header.size = 64 * 1024 + 1
                blob = self.root / "control.tar"
                blob.write_bytes(header.tobuf())
                destination = self.root / str(kind)
                destination.mkdir()
                artifact = bootstrap.Artifact("Rust", "upstream", "https://example.test/control.tar", "", 0, 100, 4096)
                with self.assertRaisesRegex(ValueError, "auxiliary metadata exceeds"):
                    bootstrap.unpack(blob, destination, artifact)

    def test_rejects_chained_long_names_before_recursing_past_limit(self):
        control = tarfile.TarInfo("metadata")
        control.type = tarfile.GNUTYPE_LONGNAME
        control.size = 2
        blob = self.root / "chain.tar"
        blob.write_bytes((control.tobuf() + b"x\0".ljust(512, b"\0")) * 17)
        destination = self.root / "chain"
        destination.mkdir()
        artifact = bootstrap.Artifact("Rust", "upstream", "https://example.test/chain.tar", "", 0, 100, 32768)
        with self.assertRaisesRegex(ValueError, "Too many consecutive tar auxiliary headers"):
            bootstrap.unpack(blob, destination, artifact)

    def test_rejects_small_global_pax_before_it_can_persist_across_members(self):
        blob = self.root / "global.tar"
        with tarfile.open(blob, "w", format=tarfile.PAX_FORMAT, pax_headers={"comment": "global"}) as archive:
            archive.addfile(tarfile.TarInfo("upstream/rustc/bin/rustc"))
        destination = self.root / "global"
        destination.mkdir()
        artifact = bootstrap.Artifact("Rust", "upstream", "https://example.test/global.tar", "", 0, 100, 4096)
        with self.assertRaisesRegex(ValueError, "Global tar auxiliary metadata"):
            bootstrap.unpack(blob, destination, artifact)

    def test_rejects_local_gnu_sparse_pax_before_tarfile_can_decode_sparse_map(self):
        blob = self.root / "sparse.tar"
        with tarfile.open(blob, "w", format=tarfile.PAX_FORMAT) as archive:
            member = tarfile.TarInfo("upstream/rustc/bin/rustc")
            member.pax_headers = {"GNU.sparse.major": "1", "GNU.sparse.minor": "0"}
            body = b"999999999\n"
            member.size = len(body)
            archive.addfile(member, io.BytesIO(body))
        artifact = bootstrap.Artifact("Rust", "upstream", "https://example.test/sparse.tar", "", 0, 100, 4096)
        destination = self.root / "sparse"
        destination.mkdir()
        with mock.patch.object(tarfile.TarInfo, "_proc_gnusparse_10", side_effect=AssertionError("sparse parser must never run")):
            with self.assertRaisesRegex(ValueError, "GNU sparse PAX metadata"):
                bootstrap.unpack(blob, destination, artifact)
        self.assertFalse(list(destination.iterdir()))

    def test_xz_decoder_rejects_a_large_dictionary_without_allocating_it(self):
        # Alter the dictionary field and CRC of a small valid XZ block
        # rather than allocating the requested 512 MiB in the test encoder.
        source = bytearray(lzma.compress(b"small"))
        block_start = 12
        block_end = block_start + (source[block_start] + 1) * 4
        self.assertEqual(source[block_start + 2:block_start + 4], bytes((0x21, 1)))
        source[block_start + 4] = 34
        source[block_end - 4:block_end] = zlib.crc32(source[block_start:block_end - 4]).to_bytes(4, "little")
        with self.assertRaisesRegex(lzma.LZMAError, "Memory usage limit"):
            bootstrap.XzReader(io.BytesIO(source)).read(1)

    def test_tool_probe_bounds_time_and_combined_output(self):
        with mock.patch.object(bootstrap, "PROBE_SECONDS", 0.3):
            with self.assertRaisesRegex(ValueError, "timed out"):
                bootstrap.probe(["/bin/sh", "-c", "while :; do :; done"])
        with mock.patch.object(bootstrap, "PROBE_OUTPUT_LIMIT", 1024):
            with self.assertRaisesRegex(ValueError, "output limit"):
                bootstrap.probe(["/bin/sh", "-c", "while :; do printf '%080d' 0 >&2; done"])

    def test_decompressed_byte_limit_counts_auxiliary_payloads(self):
        blob = self.root / "control.tar.gz"
        with gzip.open(blob, "wb") as stream, tarfile.open(fileobj=stream, mode="w|") as archive:
            for index in range(160):
                member = tarfile.TarInfo(f"upstream/rustc/bin/{index:03}")
                member.pax_headers = {"comment": "x" * 64000}
                archive.addfile(member)
        artifact = bootstrap.Artifact("Rust", "upstream", "https://example.test/control.tar.gz", "", 0, 1000, 4096)
        destination = self.root / "limited"
        destination.mkdir()
        with self.assertRaisesRegex(ValueError, "decompressed byte limit"):
            bootstrap.unpack(blob, destination, artifact)

    def test_successful_download_is_cached_only_after_probe_on_its_own_inode(self):
        blob, artifact = self.archive([("upstream/rustc/bin/rustc", tarfile.REGTYPE, b"ok")])
        build = self.root / ".build"
        build.mkdir()
        destination = build / "toolchain"
        cached = build / "downloads" / artifact.filename
        snapshots = []
        original_publish = bootstrap.publish_directory

        def download(snapshot, pin):
            snapshots.append(snapshot)
            with blob.open("rb") as source:
                bootstrap.verified_copy(source, snapshot, pin)

        def probe(_, __):
            self.assertFalse(cached.exists())

        def publish(source, target):
            self.assertTrue(cached.exists())
            self.assertNotEqual(cached.stat().st_ino, snapshots[0].stat().st_ino)
            return original_publish(source, target)

        with mock.patch.object(bootstrap, "download", download), mock.patch.object(bootstrap, "verify_staged", probe), mock.patch.object(bootstrap, "publish_directory", publish):
            bootstrap.provision(build, destination, artifact, True)
        self.assertEqual(cached.read_bytes(), blob.read_bytes())
        self.assertFalse(snapshots[0].exists())

    def test_doctor_rejects_redirects_and_cmake_probe_failure(self):
        # Trusted disposable stand-ins print the expected versions. The
        # deliberately failing CMake probe tries to write a scoped sentinel.
        dev = Path(__file__).resolve().with_name("dev.sh")
        rust = self.root / "rust"
        (rust / "bin").mkdir(parents=True)
        (rust / f"lib/rustlib/{bootstrap.TARGET}").mkdir(parents=True)
        cmake = self.root / "cmake"
        cmake.mkdir()
        marker = self.root / "should-not-be-written"

        def program(path, command):
            path.write_text("#!/bin/sh\n" + command)
            path.chmod(0o755)

        program(rust / "bin/rustc", f"printf 'release: {bootstrap.RUST_VERSION}\\nhost: {bootstrap.TARGET}\\n'\n")
        program(rust / "bin/cargo", f"printf 'cargo {bootstrap.RUST_VERSION} (fixture)\\n'\n")
        program(cmake / "cmake", f"printf 'blocked' > '{marker}'\nprintf 'cmake version {bootstrap.CMAKE_VERSION}\\n'\nexit 7\n")

        def doctor(location):
            return subprocess.run(
                [dev, "--toolchain", rust, "--cmake-dir", location, "doctor"],
                capture_output=True, text=True, timeout=15,
            )

        failure = doctor(cmake)
        self.assertNotEqual(failure.returncode, 0)
        self.assertIn("Selected CMake could not run successfully", failure.stderr)
        self.assertFalse(marker.exists())
        alias = self.root / "redirect"
        alias.symlink_to(cmake, target_is_directory=True)
        self.assertIn("Refusing a redirected tool directory", doctor(alias).stderr)
        (cmake / "cmake").rename(cmake / "real")
        (cmake / "cmake").symlink_to("real")
        self.assertIn("Expected a direct executable CMake file", doctor(cmake).stderr)

    def test_partial_download_cannot_publish_archive_or_tool(self):
        _, artifact = self.archive([("upstream/rustc/bin/rustc", tarfile.REGTYPE, b"ok")])
        build = self.root / ".build"
        build.mkdir()
        process = mock.MagicMock()
        process.__enter__.return_value = process
        process.stdout = io.BytesIO(b"partial body")
        with mock.patch.object(bootstrap.subprocess, "Popen", return_value=process):
            with self.assertRaisesRegex(ValueError, "pinned size/SHA-256"):
                bootstrap.provision(build, build / "toolchain", artifact, True)
        process.kill.assert_called_once()
        self.assertFalse((build / "downloads" / artifact.filename).exists())
        self.assertFalse((build / "toolchain").exists())
        self.assertFalse(list(build.glob("bootstrap-*")))

    def test_offline_verified_fake_tool_publishes_and_existing_is_never_replaced(self):
        blob, artifact = self.archive([("upstream/rustc/bin/rustc", tarfile.REGTYPE, b"ok")])
        build = self.root / ".build"
        downloads = build / "downloads"
        downloads.mkdir(parents=True)
        (downloads / artifact.filename).write_bytes(blob.read_bytes())
        destination = build / "toolchain"
        with mock.patch.object(bootstrap, "verify_staged") as probe:
            with mock.patch.object(bootstrap, "download") as download:
                bootstrap.provision(build, destination, artifact, False)
                bootstrap.provision(build, destination, artifact, True)
        probe.assert_called_once()
        download.assert_not_called()
        self.assertEqual((destination / "bin/rustc").read_bytes(), b"ok")
        self.assertFalse(list(build.glob("bootstrap-*")))
        source = build / "test-race"
        source.mkdir()
        empty = build / "existing-empty"
        empty.mkdir()
        with self.assertRaises(OSError) as error:
            bootstrap.publish_directory(source, empty)
        self.assertEqual(error.exception.errno, errno.EEXIST)
        self.assertTrue(source.is_dir() and empty.is_dir())

    def test_rejects_symlinked_build_and_cached_archive_without_following_them(self):
        external = self.root / "external"
        external.mkdir()
        (self.root / ".build").symlink_to(external, target_is_directory=True)
        with self.assertRaises(ValueError):
            bootstrap.bootstrap(self.root, False)
        self.assertFalse(list(external.iterdir()))

        cache = self.root / "cache"
        cache.mkdir()
        (cache / bootstrap.RUST.filename).symlink_to(external / "unread")
        stage = self.root / "stage"
        stage.mkdir()
        with self.assertRaises(OSError):
            bootstrap.prepare_archive(cache, stage, bootstrap.RUST, False)
        self.assertFalse(list(stage.iterdir()))


if __name__ == "__main__":
    unittest.main()
