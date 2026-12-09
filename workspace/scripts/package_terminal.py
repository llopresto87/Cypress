#!/usr/bin/env python3
"""Archive the optional Apple Silicon CYPRESS Workspace with provenance."""
import gzip
import hashlib
import io
import json
import os
import plistlib
import re
import shutil
import stat
from pathlib import Path
import subprocess
import sys
import tarfile

TARGET = "aarch64-apple-darwin"
BINARY = "cypress-workspace"
ARCHIVE_ROOT = "cypress-workspace"
NATIVE = Path("workspace/experiments/terminal-stack")
RUST_PATH_ATTRIBUTE = re.compile(r'#\s*\[\s*path\s*=\s*"([^"\r\n]+)"\s*\]')
RUST_INCLUDE_STR = re.compile(r'include_(?:str|bytes)!\(\s*"([^"\r\n]+)"\s*\)')


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as file:
        for chunk in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def command(*args):
    return subprocess.check_output(args, text=True).strip()


DIRECTORY = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
REGULAR = os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW


def file_identity(info):
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def copy_input(parent, name, destination, executable=False):
    """Copy one opened regular file or directory; never follow a link."""
    info = os.stat(name, dir_fd=parent, follow_symlinks=False)
    if executable and (not stat.S_ISREG(info.st_mode) or not info.st_mode & 0o111):
        raise ValueError(f"Expected a regular executable: {destination}")
    if stat.S_ISDIR(info.st_mode):
        descriptor = os.open(name, DIRECTORY, dir_fd=parent)
        try:
            destination.mkdir()
            for child in sorted(os.listdir(descriptor)):
                copy_input(descriptor, child, destination / child)
        finally:
            os.close(descriptor)
    elif stat.S_ISREG(info.st_mode):
        descriptor = os.open(name, REGULAR, dir_fd=parent)
        with os.fdopen(descriptor, "rb") as source:
            opened = os.fstat(source.fileno())
            if not stat.S_ISREG(opened.st_mode) or file_identity(info) != file_identity(opened):
                raise ValueError(f"Package input changed before it could be read: {destination}")
            with destination.open("xb") as target:
                shutil.copyfileobj(source, target)
            if file_identity(opened) != file_identity(os.fstat(source.fileno())):
                raise ValueError(f"Package input changed while being copied: {destination}")
    else:
        raise ValueError(f"Refusing a symbolic link or special package input: {destination}")


def copy_relative(root, relative, destination, executable=False):
    descriptor = os.open(root, DIRECTORY)
    try:
        for component in relative.parts[:-1]:
            child = os.open(component, DIRECTORY, dir_fd=descriptor)
            os.close(descriptor)
            descriptor = child
        destination.parent.mkdir(parents=True, exist_ok=True)
        copy_input(descriptor, relative.name, destination, executable)
    finally:
        os.close(descriptor)


def stage_application_sources(workspace, source):
    root = workspace.parent
    entries = [
        Path("LICENSE"), Path("workspace/DEVELOPMENT.md"),
        Path("workspace/scripts/bootstrap.py"),
        *(NATIVE / name for name in ("Cargo.toml", "Cargo.lock", "README.md", "src", "notices/upstream")),
        *(NATIVE / "vendor/vte" / name for name in (
            "src", "tests", "examples", "doc", "Cargo.toml", "Cargo.toml.orig",
            "README.md", "CHANGELOG.md", "CYPRESS-PATCH.md", "LICENSE-APACHE",
            "LICENSE-MIT", ".cargo_vcs_info.json",
        )),
        *(Path("workspace/src") / name for name in (
            "document_links.rs", "document_search.rs", "identifier.rs",
            "markdown_tables.rs", "plant.rs",
        )),
        # Embedded by include_str! for the cycle readiness view (SPEC-0027).
        Path("tools/cycle-export.py"), Path("tools/cycle.py"),
        Path("templates/knowledge-graph/grill-lint.py"),
        # The project logo is embedded by include_str! (the icon test) and the
        # guide's Settings screenshot is linked from the staged guide.
        Path("docs/assets/logo/cypress.svg"),
        Path("docs/assets/workspace/settings-dark.webp"),
    ]
    for relative in entries:
        copy_relative(root, relative, source / relative)
    sources = source_files(source)
    verify_rust_module_inventory(source, sources)
    return source_manifest(sources)


def verify_rust_module_inventory(source, files):
    module_roots = (NATIVE / "src", Path("workspace/src"))
    paths = {path.relative_to(source) for path in files.values()}
    for path in sorted(paths):
        if path.suffix != ".rs" or not any(path.is_relative_to(root) for root in module_roots):
            continue
        text = (source / path).read_text(encoding="utf-8")
        for reference in RUST_PATH_ATTRIBUTE.findall(text):
            relative = Path(os.path.normpath(path.parent / reference))
            if relative not in paths:
                raise ValueError(f"Package source omits Rust module {reference!r} referenced by {path}")
        for reference in RUST_INCLUDE_STR.findall(text):
            relative = Path(os.path.normpath(path.parent / reference))
            if relative not in paths:
                raise ValueError(f"Package source omits embedded file {reference!r} referenced by {path}")


def stage_inputs(workspace, stage):
    manifest = stage_application_sources(workspace, stage / "source")
    (stage / "source-before.sha256").write_bytes(manifest)
    cache = Path(".build/cargo/registry")
    for name in ("cache", "index"):
        copy_relative(workspace, cache / name, stage / "cargo/registry" / name)


def source_files(root):
    files = {}
    for entry in root.rglob("*"):
        if entry.is_symlink() or not (entry.is_file() or entry.is_dir()):
            raise ValueError(f"Unexpected staged application source: {entry}")
        if entry.is_file():
            files["application-source/" + entry.relative_to(root).as_posix()] = entry
    return files


def source_manifest(files):
    records = []
    for name, path in sorted(files.items()):
        if "\\" in name or any(
            ord(character) < 0x20
            or character in "\x7f\x85\u2028\u2029"
            or 0xd800 <= ord(character) <= 0xdfff
            for character in name
        ):
            raise ValueError(f"Unrepresentable application source name: {name!r}")
        records.append(f"{sha256(path)}  {name}\n")
    return "".join(records).encode()

def verified_sources(stage):
    sources = source_files(stage / "source")
    digest = source_manifest(sources)
    if digest != (stage / "source-before.sha256").read_bytes():
        raise ValueError("Staged application source changed during compilation")
    return sources, digest

def active_packages(metadata):
    """Use the host-filtered metadata graph, excluding development-only edges."""
    graph = metadata["resolve"]
    nodes = {node["id"]: node for node in graph["nodes"]}
    selected = set()
    pending = [graph["root"]]
    while pending:
        package = pending.pop()
        if package in selected:
            continue
        selected.add(package)
        for dependency in nodes[package]["deps"]:
            if any(edge["kind"] in (None, "build") for edge in dependency["dep_kinds"]):
                pending.append(dependency["pkg"])
    return sorted(
        (package for package in metadata["packages"] if package["id"] in selected),
        key=lambda package: (package["name"], package["version"]),
    )


def license_files(package, root):
    def is_notice(path):
        return path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"))

    candidates = {path for path in root.iterdir() if is_notice(path)}
    if package["license_file"]:
        candidates.add(root / package["license_file"])
    licenses = root / "LICENSES"
    if licenses.is_dir():
        candidates.update(licenses.iterdir())
    if package["name"] == "fltk-sys":
        # The crate carries native C/FLTK code and auxiliary libraries.
        candidates.update(path for path in (root / "cfltk").rglob("*") if is_notice(path))
        fltk = root / "cfltk/fltk"
        candidates.add(fltk / "CREDITS.txt")
        for library in ("jpeg", "zlib", "png", "libdecor", "nanosvg"):
            candidates.update((fltk / library).glob("README*"))
    return sorted(
        path for path in candidates
        if not path.is_symlink() and path.is_file() and path.resolve().is_relative_to(root)
    )


def lock_records(path):
    """Read Cargo's emitted scalar fields without a newer system Python."""
    records = []
    package = None
    for line in path.read_text().splitlines():
        if line == "[[package]]":
            package = {}
            records.append(package)
        elif line.startswith("["):
            package = None
        elif package is not None:
            key, separator, value = line.partition(" = ")
            if separator and key in ("name", "version", "source", "checksum") and value.startswith('"'):
                package[key] = json.loads(value)
    return records


def crate_snapshot(stage, registry, crate, checksum, root, prepare):
    relative = Path("cargo/registry/cache") / registry / f"{crate}.crate"
    archive = stage / "verified-registry" / relative.name
    verified = stage / "verified-registry" / crate
    if prepare:
        copy_relative(stage, relative, archive)
    if not checksum or sha256(archive) != checksum:
        raise ValueError(f"{crate} does not match the Cargo.lock archive checksum")
    if prepare:
        verified.mkdir()
        with tarfile.open(archive, "r:gz") as tar:
            for member in tar:
                parts = member.name.rstrip("/").split("/")
                if parts[0] != crate or any(part in ("", ".", "..") for part in parts):
                    raise ValueError(f"Unexpected archive path for {crate}: {member.name}")
                target = verified.joinpath(*parts[1:])
                if member.isdir():
                    target.mkdir(parents=True, exist_ok=True)
                elif member.isfile() and len(parts) > 1:
                    target.parent.mkdir(parents=True, exist_ok=True)
                    with tar.extractfile(member) as source, target.open("xb") as destination:
                        shutil.copyfileobj(source, destination)
                else:
                    raise ValueError(f"Unsupported archive entry for {crate}: {member.name}")
    expected = source_manifest(source_files(verified))
    actual_files = source_files(root)
    actual_files.pop("application-source/.cargo-ok", None)
    if source_manifest(actual_files) != expected:
        raise ValueError(f"Unpacked Cargo build input diverges from its verified archive: {crate}")
    return archive, verified


def git_blob_sha1(data):
    return hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()


def notice_path(root, relative):
    parts = relative.split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise ValueError(f"Invalid relative notice path: {relative}")
    path = root.joinpath(*parts)
    if path.resolve() != path or not path.is_file():
        raise ValueError(f"Missing regular notice input: {relative}")
    return path


def required_upstream_notices(crate, entry):
    version = entry["release_commit"]
    if entry["repository"] == "https://github.com/AccessKit/accesskit":
        return {
            "LICENSE-APACHE": ("LICENSE-APACHE", version, "license-text"),
            "LICENSE-MIT": ("LICENSE-MIT", version, "license-text"),
            "LICENSE.chromium": ("LICENSE.chromium", version, "license-text"),
            "AUTHORS": ("AUTHORS", version, "attribution"),
        }
    if entry["repository"] == "https://github.com/madsmtm/objc2":
        if crate == "objc2-encode-4.1.0":
            return {
                "LICENSE.md": ("LICENSE.md", version, "upstream-license-statement"),
                "LICENSE-MIT-historical.txt": (
                    "LICENSE.txt", "757cd841d0293341dbefd9b99d7548dec244ffde", "retained-license-text"
                ),
            }
        return {"LICENSE.txt": ("LICENSE.txt", version, "license-text")}
    raise ValueError(f"No reviewed supplemental notice policy for {crate}")


def supplemental_notices(package, crate, checksum, root, bundle, entries):
    entry = entries[crate]
    vcs = json.loads(notice_path(root, ".cargo_vcs_info.json").read_text())
    git = vcs["git"]
    if (
        entry["crate_sha256"] != checksum
        or entry["repository"] != package["repository"]
        or entry["declared_license"] != package["license"]
        or entry["release_commit"] != git["sha1"]
        or entry["path_in_vcs"] != vcs["path_in_vcs"]
        or git.get("dirty", False)
        or entry["manifest_git_blob_sha1"]
            != git_blob_sha1(notice_path(root, "Cargo.toml.orig").read_bytes())
    ):
        raise ValueError(f"Supplemental notice provenance does not match the pinned crate: {crate}")
    expected = required_upstream_notices(crate, entry)
    actual = {
        item["name"]: (item["upstream_path"], item["commit"], item["purpose"])
        for item in entry["files"]
    }
    if actual != expected or len(entry["files"]) != len(expected):
        raise ValueError(f"Supplemental notice set does not match the reviewed policy: {crate}")
    paths = {}
    provenance = []
    for item in entry["files"]:
        path = notice_path(bundle, item["file"])
        data = path.read_bytes()
        if (
            hashlib.sha256(data).hexdigest() != item["sha256"]
            or git_blob_sha1(data) != item["git_blob_sha1"]
        ):
            raise ValueError(f"Supplemental notice checksum mismatch: {path.name}")
        name = item["name"]
        archive_name = f"notices/{crate}/{name}"
        if "/" in name or name in ("", ".", "..") or archive_name in paths:
            raise ValueError(f"Invalid or duplicate supplemental notice name for {crate}: {name}")
        paths[archive_name] = path
        provenance.append({
            "archive_path": archive_name,
            "repository": entry["repository"],
            "release_commit": entry["release_commit"],
            "upstream_commit": item["commit"],
            "upstream_path": item["upstream_path"],
            "git_blob_sha1": item["git_blob_sha1"],
            "sha256": item["sha256"],
            "purpose": item["purpose"],
        })
    if not any(item["purpose"] in ("license-text", "retained-license-text") for item in provenance):
        raise ValueError(f"No supplemental license text for {crate}")
    attribution = entry.get("source_attribution", [])
    for source in attribution:
        notice_path(root, source["path"])
    return paths, provenance, attribution, entry.get("license_history")


def dependency_files(packages, stage, lock, prepare=False):
    files = {}
    manifest = []
    bundle = stage / "source/workspace/experiments/terminal-stack/notices/upstream"
    supplement = json.loads(notice_path(bundle, "PROVENANCE.json").read_text())
    if supplement["version"] != 1:
        raise ValueError("Unsupported supplemental notice schema")
    locked = {
        (record["name"], record["version"], record.get("source")): record
        for record in lock
    }
    for package in packages:
        name, version, source = package["name"], package["version"], package["source"]
        if name == BINARY and source is None:
            expected_root = stage / "source/workspace/experiments/terminal-stack/Cargo.toml"
            if Path(package["manifest_path"]) != expected_root or expected_root.is_symlink():
                raise ValueError("Unexpected application manifest location")
            continue
        crate = f"{name}-{version}"
        manifest_path = Path(package["manifest_path"])
        if manifest_path.resolve() != manifest_path or not manifest_path.is_file():
            raise ValueError(f"Unexpected manifest location for {crate}")
        root = manifest_path.parent
        registry_root = stage / "cargo/registry/src"
        expected_vte = stage / "source/workspace/experiments/terminal-stack/vendor/vte"
        if source is not None:
            if root.parent.parent != registry_root or root.name != crate:
                raise ValueError(f"Registry manifest outside staged source cache: {crate}")
        elif name != "vte" or root != expected_vte:
            raise ValueError(f"Unexpected local dependency manifest: {crate}")
        notice_package = package
        notice_root = root
        if source is not None:
            record = locked[(name, version, source)]
            checksum = record.get("checksum")
            archive, notice_root = crate_snapshot(stage, root.parent.name, crate, checksum, root, prepare)
            if package["license_file"]:
                license_path = root / package["license_file"]
                notice_package = dict(package, license_file=license_path.relative_to(root))
            source_path = f"dependency-source/{crate}.crate"
            files[source_path] = archive
        elif name == "vte":
            checksum = None
            source_path = f"dependency-source/{crate}/"
            source_roots = [
                root / name
                for name in (
                    "src", "tests", "examples", "doc", "Cargo.toml", "Cargo.toml.orig",
                    "Cargo.lock", "README.md", "LICENSE-APACHE", "LICENSE-MIT",
                    "CYPRESS-PATCH.md", "CHANGELOG.md", ".cargo_vcs_info.json",
                )
            ]
            entries = [
                entry
                for path in source_roots
                for entry in (sorted(path.rglob("*")) if path.is_dir() else [path])
            ]
            for entry in entries:
                if entry.is_symlink():
                    raise ValueError("The local VTE source contains a symlink")
                if entry.is_file():
                    files[source_path + entry.relative_to(root).as_posix()] = entry
        else:
            raise ValueError(f"Unexpected local dependency: {crate}")
        notices = []
        for license in license_files(notice_package, notice_root):
            path = f"notices/{crate}/{license.relative_to(notice_root).as_posix()}"
            files[path] = license
            notices.append(path)
        upstream = []
        attribution = []
        history = None
        if crate in supplement["crates"]:
            if source is None or notices:
                raise ValueError(f"Review supplemental notice policy for {crate}")
            added, upstream, attribution, history = supplemental_notices(
                package, crate, checksum, notice_root, bundle, supplement["crates"]
            )
            files.update(added)
            notices.extend(added)
        if not notices:
            raise ValueError(f"No license notice available for {crate}; review its pinned source")
        manifest.append({
            "name": name,
            "version": version,
            "declared_license": package["license"],
            "notices": notices,
            "source": source_path,
            "registry_checksum": checksum,
            "upstream_notices": upstream,
            "source_attribution": attribution,
            "license_history": history,
        })
    return files, manifest


def rust_library_notices(toolchain):
    documentation = toolchain / "share/doc/rust"
    notice = documentation / "COPYRIGHT-library.html"
    sources = ([notice] if notice.is_file() else []) + list((documentation / "licenses").glob("*.txt"))
    return {
        f"notices/rust-library/{source.relative_to(documentation).as_posix()}": source
        for source in sources
        if not source.is_symlink() and source.resolve().is_relative_to(documentation)
    }

def sdk_details(sdk):
    settings = sdk / "SDKSettings.json"
    system_version = sdk / "System/Library/CoreServices/SystemVersion.plist"
    metadata = json.loads(settings.read_text())
    version = plistlib.loads(system_version.read_bytes()) if system_version.is_file() else {}
    return {
        "name": sdk.name,
        "version": metadata.get("Version"),
        "build": version.get("ProductBuildVersion"),
        "settings_sha256": sha256(settings),
    }


def optional_xcode_version():
    try:
        return subprocess.check_output(
            ["/usr/bin/xcodebuild", "-version"], text=True, stderr=subprocess.DEVNULL
        ).strip()
    except (OSError, subprocess.CalledProcessError):
        return None

def snapshot_binary(stage):
    relative = Path("target/release") / BINARY
    snapshot = stage / "snapshot" / BINARY
    copy_relative(stage, relative, snapshot, executable=True)
    snapshot.chmod(0o500)
    return snapshot


def system_library(path):
    return (
        path.startswith(("/usr/lib/", "/System/Library/Frameworks/"))
        and all(part not in ("", ".", "..") for part in path.split("/")[1:])
    )


def linkage(binary):
    arch = command("/usr/bin/lipo", "-archs", binary)
    if arch != "arm64":
        raise ValueError(f"Expected an arm64 executable; found {arch}")
    headers = command("/usr/bin/otool", "-hv", binary).splitlines()
    file_types = []
    for index, line in enumerate(headers[:-1]):
        columns = line.split()
        if columns[:1] == ["magic"] and "filetype" in columns:
            values = headers[index + 1].split()
            column = columns.index("filetype")
            if len(values) > column:
                file_types.append(values[column])
    if file_types != ["EXECUTE"]:
        raise ValueError("Expected an MH_EXECUTE Mach-O file")
    lines = command("/usr/bin/otool", "-L", binary).splitlines()
    libraries = [line.strip().split(" (compatibility", 1)[0] for line in lines[1:]]
    if any(not system_library(lib) for lib in libraries):
        raise ValueError("Executable has a dynamic dependency outside macOS system locations")
    load_commands = command("/usr/bin/otool", "-l", binary).splitlines()
    platforms = []
    for index, line in enumerate(load_commands):
        if line.strip() == "cmd LC_BUILD_VERSION":
            platforms.append("\n".join(part.strip() for part in load_commands[index:index + 5]))
    if not libraries or len(platforms) != 1:
        raise ValueError("Expected one Mach-O build version and at least one dynamic library")
    platform = [line.split() for line in platforms[0].splitlines() if line.startswith("platform ")]
    if len(platform) != 1 or len(platform[0]) != 2 or platform[0][1].lower() not in ("1", "macos"):
        raise ValueError("Expected a macOS Mach-O build platform")
    return {
        "architecture": arch,
        "filetype": "MH_EXECUTE",
        "dynamic_libraries": libraries,
        "platform_commands": platforms,
    }


def json_bytes(data):
    return (json.dumps(data, indent=2, sort_keys=True) + "\n").encode()


def archive_to(output, files):
    with output.open("wb") as stream:
        with gzip.GzipFile(filename="", mode="wb", fileobj=stream, mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w", format=tarfile.PAX_FORMAT) as tar:
                for name, value in sorted(files.items()):
                    entry = tarfile.TarInfo(f"{ARCHIVE_ROOT}/{name}")
                    entry.size = value.stat().st_size if isinstance(value, Path) else len(value)
                    entry.mode = 0o755 if name == BINARY else 0o644
                    if isinstance(value, Path):
                        with value.open("rb") as file:
                            tar.addfile(entry, file)
                    else:
                        tar.addfile(entry, io.BytesIO(value))


def archive_guides():
    return {
        "WORKSPACE.md": (
            "# CYPRESS Workspace\n\n"
            "Run `./cypress-workspace` from this directory. The no-argument launch "
            "opens the registered workspace without starting a console.\n\n"
            "See the [workspace guide](application-source/workspace/experiments/terminal-stack/README.md) "
            "for operation and explicit fixture modes.\n"
        ).encode(),
        "DEVELOPMENT.md": (
            "# Development reference\n\n"
            "The staged [development guide](application-source/workspace/DEVELOPMENT.md) "
            "describes the full checkout and its build prerequisites. The archive "
            "includes build provenance and staged sources.\n"
        ).encode(),
    }


def registry_arguments(stage):
    lock = lock_records(stage / "source/workspace/experiments/terminal-stack/Cargo.lock")
    metadata = json.loads((stage / "metadata.json").read_text())
    return active_packages(metadata), stage, lock


def prepare_registry(stage):
    dependency_files(*registry_arguments(stage), prepare=True)


def tool_details(toolchain, cmake, clang, cxx, ar, linker):
    return {
        name: {"path": str(path), "sha256": sha256(path)}
        for name, path in (
            ("rustc", toolchain / "bin/rustc"),
            ("cargo", toolchain / "bin/cargo"),
            ("cmake", cmake / "cmake"),
            ("clang", clang),
            ("clang++", cxx),
            ("ar", ar),
            ("linker", linker),
        )
    }


def main():
    stage, artifacts, sdk = map(Path, sys.argv[1:4])
    tools = json.loads((stage / "tools-before.json").read_text())
    for name, tool in tools.items():
        if sha256(Path(tool["path"])) != tool["sha256"]:
            raise ValueError(f"Selected tool changed during compilation: {name}")
    binary = snapshot_binary(stage)
    source_root = stage / "source"
    staged_terminal = source_root / "workspace/experiments/terminal-stack"
    lock_path = staged_terminal / "Cargo.lock"
    files, dependencies = dependency_files(*registry_arguments(stage))
    files[BINARY] = binary
    files["LICENSE"] = source_root / "LICENSE"
    files["Cargo.lock"] = lock_path
    files.update(archive_guides())
    files["NOTICE-PROVENANCE.md"] = staged_terminal / "notices/upstream/README.md"
    files["README.txt"] = (
        "Experimental CYPRESS Workspace for Apple Silicon macOS.\n"
        f"Launch ./{BINARY} after unpacking locally.\n"
        "The binary was built and checked for system-only dynamic linkage on the build host.\n"
        "No clean-host runtime, distribution signing, notarization, or external release is represented.\n"
        "See BUILD.json and DEPENDENCIES.json for provenance and included upstream source.\n"
        "The Cargo-graph notice inventory includes pinned upstream supplements.\n"
        "Rust standard-library notices are collected from the selected toolchain when provided.\n"
        "Redistribution clearance remains unverified.\n"
    ).encode()
    application_sources, source_checksums = verified_sources(stage)
    files.update(application_sources)
    files["APPLICATION-SOURCE.sha256"] = source_checksums
    runtime_notices = rust_library_notices(Path(tools["rustc"]["path"]).parent.parent)
    files.update(runtime_notices)
    files["DEPENDENCIES.json"] = json_bytes(dependencies)
    files["BUILD.json"] = json_bytes({
        "artifact": "experimental local workspace",
        "target": TARGET,
        "rustc": command(tools["rustc"]["path"], "--version", "--verbose"),
        "cargo": command(tools["cargo"]["path"], "--version"),
        "cmake": command(tools["cmake"]["path"], "--version").splitlines()[0],
        "clang": command(tools["clang"]["path"], "--version").splitlines()[0],
        "sdk": sdk_details(sdk),
        "xcode": optional_xcode_version(),
        "cargo_lock_sha256": sha256(lock_path),
        "staged_application_source": True,
        "application_source_manifest_sha256": hashlib.sha256(source_checksums).hexdigest(),
        "tools": tools,
        "verified_registry_sources": True,
        "binary_sha256": sha256(binary),
        "linkage": linkage(binary),
        "rust_library_notices": sorted(runtime_notices),
    })
    output = stage / "output"
    output.mkdir()
    filename = f"{ARCHIVE_ROOT}-{TARGET}.tar.gz"
    packed = output / filename
    archive_to(packed, files)
    digest = sha256(packed)
    checksum_name = f"{filename}.sha256"
    checksum = f"{digest}  {filename}\n"
    (output / checksum_name).write_text(checksum)
    destination = artifacts / f"workspace-{TARGET}-{digest[:20]}"
    try:
        output.rename(destination)
    except OSError:
        if not destination.is_dir() or destination.is_symlink():
            raise
        if sha256(destination / filename) != digest or (destination / checksum_name).read_text() != checksum:
            raise
    print(f"Archive: {destination / filename}")
    print(f"SHA-256: {digest}")
    if not runtime_notices:
        print("No Rust library notices were found in this toolchain distribution.")
    print(f"Dependency sources: {len(dependencies)}; crates with notice files: {sum(bool(dep['notices']) for dep in dependencies)}")
    print(f"Crates with pinned upstream notice supplements: {sum(bool(dep['upstream_notices']) for dep in dependencies)}")


if __name__ == "__main__":
    try:
        if len(sys.argv) > 1 and sys.argv[1] == "--stage":
            stage_inputs(*map(Path, sys.argv[2:]))
        elif sys.argv[1:2] == ["--registry-before"]:
            prepare_registry(Path(sys.argv[2]))
        elif sys.argv[1:2] == ["--tools"]:
            sys.stdout.buffer.write(json_bytes(tool_details(*map(Path, sys.argv[2:]))))
        else:
            main()
    except (OSError, ValueError, KeyError, tarfile.TarError, subprocess.CalledProcessError) as error:
        sys.exit(f"Could not package CYPRESS Workspace: {error}")
