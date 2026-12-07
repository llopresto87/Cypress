"""Verify one packer output before exposing its exact Actions upload paths."""

import hashlib
import os
from pathlib import Path
import re
import stat
import sys
import tarfile

TARGET = "aarch64-apple-darwin"
ARCHIVE_ROOT = "cypress-workspace"
ARCHIVE = f"{ARCHIVE_ROOT}-{TARGET}.tar.gz"
SLOT = re.compile(rf"workspace-{TARGET}-[0-9a-f]{{20}}")
ACTIONS_PATH = re.compile(r"/[a-zA-Z0-9_./-]+")
_REQUIRED = {
    "cypress-workspace", "LICENSE", "BUILD.json", "Cargo.lock", "WORKSPACE.md",
    "DEVELOPMENT.md",
    "DEPENDENCIES.json", "NOTICE-PROVENANCE.md", "APPLICATION-SOURCE.sha256",
}


def open_regular(path):
    stream = os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb")
    if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
        stream.close()
        raise ValueError(f"Expected a regular file: {path.name}")
    return stream


def verify(releases, archive):
    if (archive.name != ARCHIVE or not SLOT.fullmatch(archive.parent.name)
            or archive.parent.parent != releases or archive.parent.resolve(strict=True) != archive.parent):
        raise ValueError("The packer did not report a canonical workspace archive")
    sidecar = archive.with_name(f"{ARCHIVE}.sha256")
    with open_regular(archive) as stream:
        checksum = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(block)
        digest = checksum.hexdigest()
        expected = f"{digest}  {ARCHIVE}\n".encode("ascii")
        with open_regular(sidecar) as record:
            if record.read(len(expected) + 1) != expected:
                raise ValueError("Archive checksum sidecar must contain exactly the expected archive and digest")
        if archive.parent.name != f"workspace-{TARGET}-{digest[:20]}":
            raise ValueError("Archive digest does not match the output directory")
        stream.seek(0)
        with tarfile.open(fileobj=stream, mode="r|gz") as packed:
            required = {f"{ARCHIVE_ROOT}/{name}" for name in _REQUIRED}
            for member in packed:
                if member.isreg() and member.size > 0:
                    required.discard(member.name)
            if required:
                raise ValueError("Package is missing required files: " + ", ".join(sorted(required)))
    return archive, sidecar


def action_outputs(files):
    # The upload action treats path inputs as globs. Limit workflow outputs
    # to literal safe runner paths and rule out newline injection.
    if not all(ACTIONS_PATH.fullmatch(str(file)) for file in files):
        raise ValueError("Unsafe path for Actions upload")
    archive, sidecar = files
    return f"archive={archive}\nchecksum={sidecar}\n"


if __name__ == "__main__":
    try:
        archive, checksum = verify(Path(sys.argv[1]), Path(sys.argv[2]))
        if os.environ.get("GITHUB_ACTIONS") == "true":
            output = action_outputs((archive, checksum))
            with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as file:
                file.write(output)
        print(f"Verified native workspace package: {archive}")
    except (OSError, ValueError, KeyError, tarfile.TarError) as error:
        sys.exit(f"Could not verify native workspace package: {error}")
