"""Provision the pinned native build tools under the workspace's .build directory."""

import argparse
import ctypes
from contextlib import contextmanager
from dataclasses import dataclass
import fcntl
import gzip
import hashlib
import lzma
import os
from pathlib import Path
import selectors
import shutil
import signal
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import unicodedata


MIB = 1024 * 1024
RUST_VERSION = "1.100.1"
CMAKE_VERSION = "4.1.3"
TARGET = "aarch64-apple-darwin"
CMAKE_ROOT = f"cmake-{CMAKE_VERSION}-macos-universal"
CMAKE_APP = Path("CMake.app")
CMAKE_BIN = CMAKE_APP / "Contents/bin"
RUST_COMPONENTS = frozenset(("rustc", f"rust-std-{TARGET}", "cargo", "rustfmt-preview", "clippy-preview"))
RUST_ROOT_NOTICES = frozenset(("COPYRIGHT", "LICENSE-APACHE", "LICENSE-MIT"))
CMAKE_REQUIREMENT = 'anchor apple generic and certificate leaf[subject.OU] = "W38PE5Y733" and identifier "org.cmake.cmake"'
ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
XZ_MEMORY_LIMIT = 160 * MIB
PROBE_SECONDS = 15
PROBE_OUTPUT_LIMIT = 64 * 1024


@dataclass(frozen=True)
class Artifact:
    tool: str
    root: str
    url: str
    sha256: str
    size: int
    max_members: int
    max_unpacked: int

    @property
    def filename(self):
        return self.url.rsplit("/", 1)[-1]


RUST = Artifact(
    "Rust",
    f"rust-{RUST_VERSION}-{TARGET}",
    f"https://static.rust-lang.org/dist/2026-11-27/rust-{RUST_VERSION}-{TARGET}.tar.xz",
    "d3ef86b9c27587497485824d8d485146c6759041c6f343e81f962213b3ea6752",
    156751084,
    80_000,
    2048 * MIB,
)
CMAKE = Artifact(
    "CMake",
    CMAKE_ROOT,
    f"https://github.com/Kitware/CMake/releases/download/v{CMAKE_VERSION}/{CMAKE_ROOT}.tar.gz",
    "c49928ef376f563214902d0a9b5de619febc7d3cef9a42b8ce8e208911d3e50b",
    81205391,
    12_000,
    320 * MIB,
)


def has_entry(path):
    try:
        path.lstat()
        return True
    except FileNotFoundError:
        return False


def safe_directory(path, *, create=False):
    if create:
        path.mkdir(mode=0o700, exist_ok=True)
    metadata = path.lstat()
    if not stat.S_ISDIR(metadata.st_mode) or path.resolve(strict=True) != path:
        raise ValueError(f"Expected a physical local directory: {path}")
    if metadata.st_uid != os.getuid() or metadata.st_mode & 0o022:
        raise ValueError(f"Directory is not owned by this user or allows other writers: {path}")
    return path


def open_archive(path):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    if not stat.S_ISREG(os.fstat(fd).st_mode):
        os.close(fd)
        raise ValueError(f"Expected a regular cached archive: {path}")
    return os.fdopen(fd, "rb")


def verified_copy(source, destination, artifact):
    digest = hashlib.sha256()
    size = 0
    with destination.open("xb") as output:
        while chunk := source.read(MIB):
            size += len(chunk)
            if size > artifact.size:
                raise ValueError(f"{artifact.tool} archive exceeds its pinned size")
            output.write(chunk)
            digest.update(chunk)
    if size != artifact.size or digest.hexdigest() != artifact.sha256:
        raise ValueError(f"{artifact.tool} archive failed pinned size/SHA-256 verification")
    destination.chmod(0o400)


def download(destination, artifact):
    with subprocess.Popen(
        [
            "/usr/bin/curl", "-q", "--fail", "--silent", "--show-error", "--location",
            "--proto", "=https", "--proto-redir", "=https", "--max-redirs", "5",
            "--connect-timeout", "15", "--max-time", "900", artifact.url,
        ],
        stdout=subprocess.PIPE,
        env=ENV,
    ) as process:
        try:
            verified_copy(process.stdout, destination, artifact)
        except BaseException:
            process.kill()
            raise
        if process.wait():
            raise ValueError(f"Could not download the pinned {artifact.tool} archive")


def prepare_archive(cache, stage, artifact, online):
    target = cache / artifact.filename
    legacy = cache / ("rust.tar.xz" if artifact.tool == "Rust" else "cmake.tar.gz")
    snapshot = stage / artifact.filename
    for cached in (target, legacy):
        if has_entry(cached):
            with open_archive(cached) as source:
                verified_copy(source, snapshot, artifact)
            return snapshot, False
    if not online:
        raise ValueError(
            f"Missing {target}. Supply the pinned archive there or run dev.sh --online bootstrap."
        )
    print(f"Downloading pinned {artifact.tool} archive", flush=True)
    download(snapshot, artifact)
    return snapshot, True


def archive_path(value):
    parts = tuple(value.split("/"))
    if (
        len(value) > 1024 or len(parts) > 40 or "\\" in value
        or any(ord(char) < 32 or ord(char) == 127 for char in value)
        or any(part in ("", ".", "..") or len(part.encode("utf-8")) > 255 for part in parts)
    ):
        raise ValueError(f"Unsafe archive path: {value!r}")
    return parts


def destination_parts(parts, artifact):
    if parts[0] != artifact.root:
        raise ValueError(f"Archive member is outside {artifact.root}: {'/'.join(parts)}")
    if len(parts) == 1:
        return ()
    if artifact.tool == "CMake":
        if parts[1] != "CMake.app":
            raise ValueError(f"Unexpected CMake release path: {'/'.join(parts)}")
        return parts[1:]
    if len(parts) == 2 and parts[1] in RUST_ROOT_NOTICES:
        return ("share", "doc", "rust", parts[1])
    if len(parts) >= 3 and parts[1] in RUST_COMPONENTS:
        if parts[2:] == ("manifest.in",):
            return None
        if parts[2] not in ("bin", "etc", "lib", "libexec", "share"):
            raise ValueError(f"Unexpected Rust component path: {'/'.join(parts)}")
        return parts[2:]
    return None


def cmake_links():
    expected = {("CMake.app", "Contents", "bin", "cmake-gui"): "../MacOS/CMake"}
    for library in ("QtWidgets", "QtPrintSupport", "QtGui", "QtCore"):
        parent = ("CMake.app", "Contents", "Frameworks", library + ".framework")
        expected[parent + (library,)] = "Versions/Current/" + library
        expected[parent + ("Resources",)] = "Versions/Current/Resources"
        expected[parent + ("Versions", "Current")] = "5"
    return expected


def canonical_name(parts):
    return tuple(unicodedata.normalize("NFC", part).casefold() for part in parts)


class LimitedArchiveStream:
    def __init__(self, source, limit):
        self.source = source
        self.remaining = limit

    def read(self, size):
        if size < 0:
            size = self.remaining + 1
        data = self.source.read(min(size, self.remaining + 1))
        if len(data) > self.remaining:
            raise ValueError("Archive exceeds the decompressed byte limit")
        self.remaining -= len(data)
        return data


class PaxMetadataGuard:
    def __init__(self, stream):
        self.stream = stream
        self.check_metadata = True

    def read(self, size):
        data = self.stream.read(size)
        if self.check_metadata:
            self.check_metadata = False
            # PAX keywords follow the record length and its ASCII space.
            # Reject the entire sparse namespace before tarfile sees it.
            if b" GNU.sparse." in data:
                raise ValueError("GNU sparse PAX metadata is unsupported")
        return data

    def __getattr__(self, name):
        return getattr(self.stream, name)


class BoundedTarInfo(tarfile.TarInfo):
    @classmethod
    def frombuf(cls, buffer, encoding, errors):
        info = super().frombuf(buffer, encoding, errors)
        if info.type == tarfile.XGLTYPE:
            raise ValueError("Global tar auxiliary metadata is unsupported")
        if info.type == tarfile.GNUTYPE_SPARSE:
            raise ValueError("Sparse archive members are unsupported")
        if info.type in (
            tarfile.XHDTYPE, tarfile.SOLARIS_XHDTYPE,
            tarfile.GNUTYPE_LONGNAME, tarfile.GNUTYPE_LONGLINK,
        ) and not 0 <= info.size <= 64 * 1024:
            raise ValueError("Tar auxiliary metadata exceeds its size limit")
        return info

    def _proc_pax(self, archive):
        # The stdlib first reads the already size-checked local control
        # record and only then parses its fields. A streaming tar cannot seek
        # back, so inspect its first read in place.
        stream = archive.fileobj
        archive.fileobj = PaxMetadataGuard(stream)
        try:
            return super()._proc_pax(archive)
        finally:
            archive.fileobj = stream

    @classmethod
    def fromtarfile(cls, archive):
        # A run of auxiliary headers is processed recursively before a member
        # is reported to the public iterator.
        depth = getattr(archive, "_workspace_header_depth", 0)
        if depth >= 16:
            raise ValueError("Too many consecutive tar auxiliary headers")
        archive._workspace_header_depth = depth + 1
        try:
            return super().fromtarfile(archive)
        finally:
            archive._workspace_header_depth = depth


class XzReader:
    def __init__(self, source):
        self.source = source
        self.decoder = lzma.LZMADecompressor(format=lzma.FORMAT_XZ, memlimit=XZ_MEMORY_LIMIT)

    def read(self, size):
        output = bytearray()
        while len(output) < size and not self.decoder.eof:
            data = b""
            if self.decoder.needs_input:
                data = self.source.read(64 * 1024)
                if not data:
                    raise EOFError("Truncated XZ archive stream")
            output.extend(self.decoder.decompress(data, max_length=size - len(output)))
        return bytes(output)


@contextmanager
def open_payload(blob, artifact):
    with blob.open("rb") as source:
        if artifact.filename.endswith(".tar.xz"):
            yield XzReader(source)
        elif artifact.filename.endswith(".tar.gz"):
            with gzip.GzipFile(fileobj=source, mode="rb") as stream:
                yield stream
        else:
            yield source


def unpack(blob, destination, artifact, *, expected_links=None):
    if expected_links is None:
        expected_links = cmake_links() if artifact.tool == "CMake" else {}
    names = set()
    targets = {}
    links = {}
    total = 0

    def add(parts, kind):
        normalized = canonical_name(parts)
        previous = targets.get(normalized)
        if previous is not None:
            if previous == (parts, "directory") and kind == "directory":
                return False
            raise ValueError(f"Archive destinations collide: {'/'.join(parts)}")
        targets[normalized] = (parts, kind)
        return True

    # Include entry headers, block padding and control records in this cap,
    # even when tarfile skips them and never reports them as ordinary entries.
    stream_limit = artifact.max_unpacked + artifact.max_members * 1024 + 8 * MIB
    with open_payload(blob, artifact) as payload, tarfile.open(
        fileobj=LimitedArchiveStream(payload, stream_limit),
        mode="r|",
        tarinfo=BoundedTarInfo,
    ) as archive:
        index = 0
        while (member := archive.next()) is not None:
            # Regular payload reads don't need tarfile's retained member index.
            # Do not keep each file's PAX dictionaries in memory.
            archive.members.clear()
            index += 1
            total += member.size
            if (index > artifact.max_members or total > artifact.max_unpacked
                    or member.size > 512 * MIB or member.size < 0):
                raise ValueError(f"{artifact.tool} archive exceeds extraction limits")
            parts = archive_path(member.name)
            if parts in names:
                raise ValueError(f"Duplicate archive member: {member.name}")
            names.add(parts)
            if member.type not in (tarfile.DIRTYPE, tarfile.REGTYPE, tarfile.AREGTYPE, tarfile.SYMTYPE):
                raise ValueError(f"Unsupported archive member type: {member.name}")
            if member.sparse is not None or (not member.isreg() and member.size):
                raise ValueError(f"Unexpected archive payload: {member.name}")
            selected = destination_parts(parts, artifact)
            if member.issym() and expected_links.get(selected) != member.linkname:
                raise ValueError(f"Unexpected symbolic link: {member.name}")
            if selected is None:
                continue
            if not selected:
                if not member.isdir():
                    raise ValueError(f"Archive root must be a directory: {member.name}")
                continue
            for depth in range(1, len(selected)):
                parent = selected[:depth]
                if add(parent, "directory"):
                    destination.joinpath(*parent).mkdir()
            path = destination.joinpath(*selected)
            if member.isdir():
                if add(selected, "directory"):
                    path.mkdir()
            elif member.issym():
                add(selected, "link")
                links[selected] = member.linkname
            else:
                add(selected, "file")
                with path.open("xb") as output:
                    shutil.copyfileobj(archive.extractfile(member), output, MIB)
                if path.stat().st_size != member.size:
                    raise ValueError(f"Truncated archive member: {member.name}")
                path.chmod(0o755 if member.mode & 0o111 else 0o644)
    if links.keys() != expected_links.keys():
        raise ValueError("Incomplete CMake framework link layout")
    for parts, link in links.items():
        target = Path(os.path.normpath(destination.joinpath(*parts[:-1], link)))
        if not target.is_relative_to(destination):
            raise ValueError(f"Archive link escapes the staged tool: {'/'.join(parts)}")
    # Links are never present while filesystem paths from the archive are written.
    for parts, link in links.items():
        destination.joinpath(*parts).symlink_to(link)
    for parts in links:
        resolved = destination.joinpath(*parts).resolve(strict=True)
        if not resolved.is_relative_to(destination):
            raise ValueError(f"Archive link escapes the staged tool: {'/'.join(parts)}")


def probe(argv):
    policy = "(version 1) (allow default) (deny network*) (deny file-write*) (deny process-fork)"
    deadline = time.monotonic() + PROBE_SECONDS
    output = bytearray()
    with subprocess.Popen(
        ["/usr/bin/sandbox-exec", "-p", policy, *argv],
        env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True,
    ) as process:
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(process.stdout, selectors.EVENT_READ)
                while True:
                    remaining = deadline - time.monotonic()
                    if remaining <= 0 or not selector.select(remaining):
                        raise ValueError(f"Local tool probe timed out: {argv[0]}")
                    chunk = os.read(process.stdout.fileno(), 8192)
                    if not chunk:
                        break
                    if len(output) + len(chunk) > PROBE_OUTPUT_LIMIT:
                        raise ValueError(f"Local tool probe exceeded its output limit: {argv[0]}")
                    output.extend(chunk)
            try:
                status = process.wait(timeout=max(0, deadline - time.monotonic()))
            except subprocess.TimeoutExpired as error:
                raise ValueError(f"Local tool probe timed out: {argv[0]}") from error
        except BaseException:
            # The unreaped leader's PID still identifies this private group.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise
        report = output.decode("utf-8", errors="replace")
        if status:
            raise ValueError(f"Local tool probe exited {status}: {argv[0]}\n{report}")
        return report


def verify_staged(path, artifact):
    if artifact.tool == "Rust":
        rust = probe([path / "bin/rustc", "--version", "--verbose"])
        cargo = probe([path / "bin/cargo", "--version"])
        if (f"release: {RUST_VERSION}" not in rust.splitlines()
                or f"host: {TARGET}" not in rust.splitlines()
                or not cargo.startswith(f"cargo {RUST_VERSION} ")
                or not (path / f"lib/rustlib/{TARGET}/lib").is_dir()):
            raise ValueError("Staged Rust release or target does not match the pinned toolchain")
    else:
        probe(["/usr/bin/codesign", "--verify", "--deep", "--strict", "-R=" + CMAKE_REQUIREMENT, path / CMAKE_APP])
        version = probe([path / CMAKE_BIN / "cmake", "--version"]).splitlines()
        if not version or version[0] != f"cmake version {CMAKE_VERSION}":
            raise ValueError("Staged CMake release does not match the pinned toolchain")


def publish_directory(source, destination):
    """Use Darwin's exclusive same-filesystem rename, including when a target is empty."""
    source_fd = os.open(safe_directory(source.parent), os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        destination_fd = os.open(safe_directory(destination.parent), os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            rename = ctypes.CDLL(None, use_errno=True).renameatx_np
            rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
            rename.restype = ctypes.c_int
            rename_excl = 0x00000004
            if rename(source_fd, os.fsencode(source.name), destination_fd, os.fsencode(destination.name), rename_excl):
                error = ctypes.get_errno()
                raise OSError(error, os.strerror(error), str(destination))
        finally:
            os.close(destination_fd)
    finally:
        os.close(source_fd)


def provision(build, destination, artifact, online):
    if has_entry(destination):
        safe_directory(destination)
        print(f"Preserving existing {artifact.tool} directory at {destination} (not verified by bootstrap).")
        return
    cache = safe_directory(build / "downloads", create=True)
    with tempfile.TemporaryDirectory(prefix="bootstrap-", dir=build) as temp:
        stage = Path(temp)
        archive, downloaded = prepare_archive(cache, stage, artifact, online)
        extracted = stage / "tool"
        extracted.mkdir()
        unpack(archive, extracted, artifact)
        verify_staged(extracted, artifact)
        if downloaded:
            # The public cache must never share the inode read by extraction.
            cache_copy = stage / "verified-cache-copy"
            with open_archive(archive) as source:
                verified_copy(source, cache_copy, artifact)
            os.link(cache_copy, cache / artifact.filename, follow_symlinks=False)
        publish_directory(extracted, destination)
        print(f"Installed verified {artifact.tool} at {destination}")


def bootstrap(workspace, online):
    build = safe_directory(workspace / ".build", create=True)
    descriptor = os.open(build / "bootstrap.lock", os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_RDWR, 0o600)
    with os.fdopen(descriptor, "rb") as lock:
        info = os.fstat(lock.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
            raise ValueError("Workspace bootstrap lock must be a private regular file")
        with_lock = fcntl.LOCK_EX | fcntl.LOCK_NB
        try:
            fcntl.flock(lock, with_lock)
        except BlockingIOError as error:
            raise ValueError("Another workspace toolchain bootstrap is running") from error
        extract = safe_directory(build / "extract", create=True)
        provision(build, build / "toolchain", RUST, online)
        provision(build, extract / CMAKE_ROOT, CMAKE, online)


def main():
    if sys.argv[1:2] == ["--probe"]:
        if len(sys.argv) < 3 or not Path(sys.argv[2]).is_absolute():
            print("Tool probe requires an absolute executable path", file=sys.stderr)
            return 2
        try:
            sys.stdout.write(probe(sys.argv[2:]))
        except (OSError, ValueError) as error:
            print(error, file=sys.stderr)
            return 1
        return 0
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--online", action="store_true")
    args = parser.parse_args()
    try:
        if sys.platform != "darwin" or os.uname().machine != "arm64":
            raise ValueError("Bootstrap supports native macOS arm64")
        workspace = safe_directory(Path(__file__).resolve().parents[1])
        bootstrap(workspace, args.online)
    except (OSError, ValueError, EOFError, lzma.LZMAError, tarfile.TarError, subprocess.TimeoutExpired) as error:
        print(f"Workspace bootstrap: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
