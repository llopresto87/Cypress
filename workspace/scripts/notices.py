#!/usr/bin/env python3
"""Generate the third-party NOTICES.md that sits next to each committed binary.

    python3 -I workspace/scripts/notices.py            # write all five files
    python3 -I workspace/scripts/notices.py --check    # exit 1 if any is stale

Everything is derived offline and deterministically from:
  * `cargo metadata --filter-platform <triple> --locked --offline`: the Rust
    crates a binary statically links (the closure over normal dependency
    edges; build and dev dependencies are not linked) and their licenses;
  * the license files inside each crate's registry source, plus the retained
    upstream texts under experiments/terminal-stack/notices/upstream/;
  * fltk-sys's bundled C/C++ sources (FLTK, zlib, libpng, libjpeg, nanosvg,
    libdecor), read from the registry source of the locked fltk-sys version;
  * the Debian and Rust license texts committed under workspace/NOTICE-texts/;
  * the committed binary itself, for the dynamic libraries it imports.

This is an inventory with the license texts it found. It is not legal advice
and does not establish that redistribution is cleared.
"""
import hashlib
import json
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parents[1]
MANIFEST = WORKSPACE / "experiments/terminal-stack/Cargo.toml"
UPSTREAM = WORKSPACE / "experiments/terminal-stack/notices/upstream"
TEXTS = WORKSPACE / "NOTICE-texts"

# directory under bin/ -> (target triple, label, kind)
TARGETS = {
    "linux-x86_64": ("x86_64-unknown-linux-gnu", "Linux x86_64", "linux"),
    "linux-aarch64": ("aarch64-unknown-linux-gnu", "Linux aarch64", "linux"),
    "macos-aarch64": ("aarch64-apple-darwin", "macOS Apple Silicon", "macos"),
    "macos-x86_64": ("x86_64-apple-darwin", "macOS Intel", "macos"),
    "windows-x86_64": ("x86_64-pc-windows-gnu", "Windows x86_64", "windows"),
}
BINARY = {"windows": "cypress-workspace.exe"}
LICENSE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "UNLICENSE", "NOTICE", "COPYRIGHT")


def binary_name(kind):
    return BINARY.get(kind, "cypress-workspace")


# ---------------------------------------------------------------- binaries --

def _cstr(data, offset):
    end = data.index(b"\0", offset)
    return data[offset:end].decode("ascii", "replace")


def elf_needed(data):
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        raise ValueError("expected a 64-bit little-endian ELF file")
    phoff, = struct.unpack_from("<Q", data, 0x20)
    phentsize, phnum = struct.unpack_from("<HH", data, 0x36)
    loads, dynamic = [], None
    for i in range(phnum):
        p_type, _flags, p_offset, p_vaddr, _pa, p_filesz, _memsz, _align = struct.unpack_from(
            "<IIQQQQQQ", data, phoff + i * phentsize)
        if p_type == 1:
            loads.append((p_vaddr, p_offset, p_filesz))
        elif p_type == 2:
            dynamic = (p_offset, p_filesz)

    def to_file(vaddr):
        for start, offset, size in loads:
            if start <= vaddr < start + size:
                return offset + vaddr - start
        raise ValueError("dynamic table points outside the loaded segments")

    if dynamic is None:
        return []
    needed, strtab = [], None
    for pos in range(dynamic[0], dynamic[0] + dynamic[1], 16):
        tag, value = struct.unpack_from("<qQ", data, pos)
        if tag == 0:
            break
        if tag == 1:
            needed.append(value)
        elif tag == 5:
            strtab = to_file(value)
    return sorted({_cstr(data, strtab + n) for n in needed})


def pe_imports(data):
    if data[:2] != b"MZ":
        raise ValueError("expected a PE file")
    pe, = struct.unpack_from("<I", data, 0x3C)
    if data[pe:pe + 4] != b"PE\0\0":
        raise ValueError("bad PE signature")
    nsec, = struct.unpack_from("<H", data, pe + 6)
    opt_size, = struct.unpack_from("<H", data, pe + 20)
    opt = pe + 24
    if struct.unpack_from("<H", data, opt)[0] != 0x20B:
        raise ValueError("expected a PE32+ file")
    sections = []
    sec = opt + opt_size
    for i in range(nsec):
        vsize, va, rawsize, rawptr = struct.unpack_from("<IIII", data, sec + i * 40 + 8)
        sections.append((va, max(vsize, rawsize), rawptr))

    def to_file(rva):
        for va, size, raw in sections:
            if va <= rva < va + size:
                return raw + rva - va
        raise ValueError("RVA outside every section")

    def directory(index):
        return struct.unpack_from("<II", data, opt + 112 + index * 8)

    names = set()
    rva, size = directory(1)  # import table
    if rva:
        pos = to_file(rva)
        while True:
            fields = struct.unpack_from("<IIIII", data, pos)
            if fields[3] == 0:
                break
            names.add(_cstr(data, to_file(fields[3])).lower())
            pos += 20
    rva, size = directory(13)  # delay-load import table
    if rva:
        pos = to_file(rva)
        while True:
            fields = struct.unpack_from("<IIIIIIII", data, pos)
            if fields[1] == 0:
                break
            names.add(_cstr(data, to_file(fields[1])).lower())
            pos += 32
    return sorted(names)


def macho_dylibs(data):
    magic, = struct.unpack_from("<I", data, 0)
    if magic != 0xFEEDFACF:
        raise ValueError("expected a thin 64-bit little-endian Mach-O file")
    ncmds, = struct.unpack_from("<I", data, 16)
    pos, names = 32, set()
    for _ in range(ncmds):
        cmd, size = struct.unpack_from("<II", data, pos)
        if cmd in (0xC, 0x80000018, 0x8000001F, 0x20):
            offset, = struct.unpack_from("<I", data, pos + 8)
            names.add(_cstr(data, pos + offset))
        pos += size
    return sorted(names)


def dynamic_libraries(kind, path):
    data = Path(path).read_bytes()
    if kind == "linux":
        return elf_needed(data)
    if kind == "windows":
        return pe_imports(data)
    return macho_dylibs(data)


# ------------------------------------------------------------------- cargo --

def cargo_metadata(triple):
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--offline",
               "--filter-platform", triple, "--manifest-path", str(MANIFEST)]
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    if result.returncode:
        raise RuntimeError(f"cargo metadata failed for {triple}: {result.stderr.strip()[:400]}")
    return json.loads(result.stdout)


def linked_packages(meta):
    """Packages reachable from the root through normal (linked) dependency edges."""
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root = meta["resolve"]["root"]
    seen, stack = set(), [root]
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    seen.discard(root)
    return sorted((packages[i] for i in seen), key=lambda p: (p["name"], p["version"]))


def read_text(path):
    raw = Path(path).read_bytes()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = raw.decode("latin-1")
    return text.replace("\r\n", "\n").replace("\r", "\n").rstrip() + "\n"


def crate_license_files(package):
    directory = Path(package["manifest_path"]).parent
    files = sorted(f for f in directory.iterdir()
                   if f.is_file() and f.name.upper().startswith(LICENSE_PREFIXES))
    declared = package.get("license_file")
    if declared and (directory / declared).is_file() and (directory / declared) not in files:
        files.append(directory / declared)
    return files


def provenance_files():
    """Retained upstream notice files per `name-version` (see PROVENANCE.json)."""
    data = json.loads((UPSTREAM / "PROVENANCE.json").read_text())
    return {key: [UPSTREAM / f["file"] for f in record["files"]]
            for key, record in data["crates"].items()}


def sibling_texts(package, all_packages, provenance):
    """License texts of another crate from the same repository, for a crate that ships none."""
    for other in sorted(all_packages, key=lambda p: (p["name"], p["version"])):
        if other["id"] == package["id"] or other.get("repository") != package["repository"]:
            continue
        files = crate_license_files(other)
        if files:
            return f"{other['name']} {other['version']}", [(f.name, read_text(f)) for f in files]
        retained = provenance.get(f"{other['name']}-{other['version']}")
        if retained:
            return (f"{other['name']} {other['version']} (retained upstream copy)",
                    [(f"retained upstream {f.parent.name}/{f.name}", read_text(f)) for f in retained])
    return None


# ------------------------------------------------------- bundled native code --

def locked_version(meta, name):
    for p in meta["packages"]:
        if p["name"] == name:
            return p
    raise KeyError(name)


def zlib_license(directory):
    """The license block at the top of zlib.h (verbatim)."""
    header = (directory / "zlib/zlib.h").read_text()
    match = re.search(r"/\* zlib\.h.*?\*/", header, re.S)
    if not match:
        raise ValueError("zlib.h license comment not found")
    return match.group(0).replace("\r\n", "\n") + "\n"


def ijg_license(directory):
    """The 'LEGAL ISSUES' section of the IJG README (verbatim)."""
    text = (directory / "jpeg/README").read_text(errors="replace").replace("\r\n", "\n")
    start = text.index("LEGAL ISSUES")
    end = text.index("\nREFERENCES", start)
    return text[start:end].rstrip() + "\n"


def nanosvg_license(directory):
    """The license comment at the top of nanosvg.h (verbatim)."""
    header = (directory / "nanosvg/nanosvg.h").read_text().replace("\r\n", "\n")
    match = re.match(r"/\*.*?\*/", header, re.S)
    if not match:
        raise ValueError("nanosvg.h license comment not found")
    return match.group(0) + "\n"


def bundled_components(meta, kind):
    """(name, version/origin, license, [(label, text)]) for code compiled from fltk-sys."""
    fltk_sys = locked_version(meta, "fltk-sys")
    root = Path(fltk_sys["manifest_path"]).parent / "cfltk"
    fltk = root / "fltk"
    origin = f"fltk-sys {fltk_sys['version']}, cfltk/fltk"
    items = [
        ("FLTK", origin, "LGPL-2.0 with the FLTK exceptions",
         [("COPYING", read_text(fltk / "COPYING"))]),
        ("cfltk (C wrapper)", f"fltk-sys {fltk_sys['version']}, cfltk", "MIT",
         [("cfltk/LICENSE", read_text(root / "LICENSE"))]),
        ("zlib", origin + "/zlib", "Zlib",
         [("license block of zlib.h", zlib_license(fltk))]),
        ("libpng", origin + "/png", "libpng-2.0",
         [("png/LICENSE", read_text(fltk / "png/LICENSE"))]),
        ("IJG libjpeg", origin + "/jpeg", "IJG",
         [("jpeg/README, LEGAL ISSUES", ijg_license(fltk))]),
        ("nanosvg", origin + "/nanosvg", "Zlib-style (header comment)",
         [("nanosvg/nanosvg.h license comment", nanosvg_license(fltk))]),
    ]
    if kind == "linux":
        items.append(("libdecor", origin + "/libdecor (Wayland window decorations)", "MIT",
                      [("libdecor/LICENSE", read_text(fltk / "libdecor/LICENSE"))]))
    rust_std = [("Rust standard library, MIT", read_text(TEXTS / "rust-std-MIT.txt")),
                ("Rust standard library, Apache-2.0", read_text(TEXTS / "rust-std-Apache-2.0.txt"))]
    items.append(("Rust standard library and compiler runtime",
                  "the pinned Rust 1.100.1 toolchain; third-party parts are listed in "
                  "NOTICE-texts/rust-std-COPYRIGHT-library.html", "MIT OR Apache-2.0", rust_std))
    if kind == "linux":
        items.append(("GNU libstdc++ (statically linked C++ runtime)",
                      "Debian 12 gcc-12 12.2.0-14+deb12u1; full package copyright in "
                      "NOTICE-texts/gcc-12-base.copyright",
                      "GPL-3.0-or-later with the GCC Runtime Library Exception 3.1", []))
    if kind == "windows":
        items.append(("GNU libgcc, libstdc++ and winpthreads (statically linked)",
                      "Debian 12 gcc-mingw-w64 12.2.0-14+deb12u1 (posix threads); full package "
                      "copyright in NOTICE-texts/gcc-mingw-w64-base.copyright",
                      "GPL-3.0-or-later with the GCC Runtime Library Exception 3.1; winpthreads: MIT-style", []))
        items.append(("mingw-w64 C runtime and headers (statically linked)",
                      "Debian 12 mingw-w64 10.0.0-3; full package copyright in "
                      "NOTICE-texts/mingw-w64-common.copyright",
                      "ZPL-2.1, public domain and permissive parts as recorded there", []))
    return items


# ----------------------------------------------------------------- rendering --

def shipped_libraries(directory):
    """(soname, package, version, copyright text) for each library under bin/<dir>/lib."""
    lib = WORKSPACE / "bin" / directory / "lib"
    listing = lib / "PACKAGES.txt"
    if not listing.is_file():
        return []
    rows = []
    for line in listing.read_text().splitlines():
        so, pkg, version = line.split(None, 2)
        rows.append((so, pkg, version, read_text(lib / f"copyright.{pkg}")))
    return sorted(rows)


class Texts:
    """Deduplicated license texts, numbered in first-use order of a sorted walk."""

    def __init__(self):
        self.by_digest, self.order = {}, []

    def add(self, text, user):
        digest = hashlib.sha256(text.encode()).hexdigest()
        if digest not in self.by_digest:
            self.by_digest[digest] = {"text": text, "users": []}
            self.order.append(digest)
        if user not in self.by_digest[digest]["users"]:
            self.by_digest[digest]["users"].append(user)
        return self.order.index(digest) + 1


def generate(directory):
    triple, label, kind = TARGETS[directory]
    meta = cargo_metadata(triple)
    packages = linked_packages(meta)
    provenance = provenance_files()
    texts = Texts()
    crate_rows, missing = [], []
    for package in packages:
        key = f"{package['name']}-{package['version']}"
        files = crate_license_files(package)
        pieces = [(f.name, read_text(f)) for f in files]
        for extra in provenance.get(key, []):
            pieces.append((f"retained upstream {extra.parent.name}/{extra.name}", read_text(extra)))
        borrowed = None
        if not pieces and package.get("repository"):
            borrowed = sibling_texts(package, meta["packages"], provenance)
            if borrowed:
                pieces = borrowed[1]
        ids = [texts.add(text, f"{package['name']} {package['version']}") for _, text in pieces]
        if package["source"] is None:
            origin = "this repository (vendored patch)"
        else:
            origin = "crates.io"
        crate_rows.append((package["name"], package["version"], package["license"] or "(none declared)",
                           origin, ids))
        if not package["license"]:
            missing.append(f"{key}: no license declared in its manifest")
        if borrowed:
            missing.append(f"{key}: ships no license text; the texts shown are those of "
                           f"`{borrowed[0]}` from the same repository ({package['repository']}) "
                           "and have not been compared with that repository's file for this crate")
        elif not pieces:
            missing.append(f"{key}: declares `{package['license']}` but ships no license text")
    bundled = bundled_components(meta, kind)
    bundled_rows = []
    for name, origin, license_id, parts in bundled:
        ids = [texts.add(text, name) for _, text in parts]
        bundled_rows.append((name, origin, license_id, ids))
    binary = WORKSPACE / "bin" / directory / binary_name(kind)
    libs = dynamic_libraries(kind, binary)
    shipped = shipped_libraries(directory) if kind == "linux" else []
    shipped_rows = [(so, pkg, version, texts.add(copyright_text, f"{pkg} {version}"))
                    for so, pkg, version, copyright_text in shipped]

    out = []
    w = out.append
    w(f"# Third-party notices: CYPRESS Workspace, {label}\n")
    w(f"Applies to `{binary_name(kind)}` in this directory, built for `{triple}`.\n")
    w("**Status.** This is an inventory of what the binary statically links and the license "
      "texts found for it, generated by `workspace/scripts/notices.py` from the locked "
      "dependency graph and the binary's own import table. It is not legal advice, and it "
      "does not establish that redistribution is cleared; that is the owner's decision. "
      "The binary itself is covered by the repository `LICENSE`.\n")
    w("## Statically linked Rust crates\n")
    w(f"{len(crate_rows)} crates, the closure of normal dependencies for `{triple}` "
      "(build-time and test-only crates are not linked and are not listed). "
      "Numbers refer to the license texts at the end of this file.\n")
    w("| Crate | Version | Declared license | Source | Texts |")
    w("| --- | --- | --- | --- | --- |")
    for name, version, license_id, origin, ids in crate_rows:
        w(f"| {name} | {version} | {license_id} | {origin} | {', '.join(f'T{i}' for i in ids) or 'none'} |")
    w("")
    w("## Statically linked native code and runtimes\n")
    w("| Component | Origin | License | Texts |")
    w("| --- | --- | --- | --- |")
    for name, origin, license_id, ids in bundled_rows:
        w(f"| {name} | {origin} | {license_id} | {', '.join(f'T{i}' for i in ids) or 'see the file named in Origin'} |")
    w("")
    w("FLTK's license permits static linking without making the application a derivative work "
      "(exception 3 in the FLTK COPYING text below); anyone redistributing a modified FLTK "
      "must publish the changes. The FLTK sources used are those packaged in the locked "
      "`fltk-sys` crate, patched by its `cfltk/fltk.patch`.\n")
    if shipped_rows:
        w("## Redistributed shared libraries\n")
        w("Debian 12 builds of the three X11 client libraries FLTK links at start, copied "
          "unmodified from the build image into `lib/` beside the binary so that a minimal "
          "Wayland desktop without them can still start it. The launcher uses them only when "
          "the host cannot resolve a library. All three are covered by the SHA-256 file. "
          "Each is under the MIT-style licenses in the Debian copyright file shown.\n")
        w("| Library | Debian package | Version | Texts |")
        w("| --- | --- | --- | --- |")
        for so, pkg, version, number in shipped_rows:
            w(f"| `{so}` | {pkg} | {version} | T{number} |")
        w("")
    w("## Dynamically linked libraries (not redistributed)\n")
    if shipped_rows:
        w("Read from the committed binary. Apart from the three listed in the previous section, "
          "these are provided by the operating system or the user's desktop packages and are "
          "**not** included in this repository.\n")
    else:
        w("Read from the committed binary. These are provided by the operating system or "
          "the user's desktop packages and are **not** included in this repository.\n")
    for lib in libs:
        w(f"- `{lib}`")
    w("")
    w("## Unverified or ambiguous\n")
    items = list(missing)
    items.append("Legal clearance of redistribution has not been established.")
    if kind == "macos":
        items.append("The pinned `objc2*` crates carry an upstream statement of uncertainty about "
                     "Apple SDK-derived bindings (see `experiments/terminal-stack/notices/upstream/README.md`).")
    items.append("License texts were taken from the crates' packaged files and the retained "
                 "upstream copies; where a crate packages none and no retained copy exists it is listed above.")
    items.append("FLTK's own CREDITS.txt lists further contributors and bundled code; it was not "
                 "audited line by line.")
    items.append("The binary was built by CI or a container, not by this script; this inventory "
                 "was not compared against a link map, so a crate present in the graph but "
                 "optimized out is still listed.")
    for item in items:
        w(f"- {item}")
    w("")
    w("## License texts\n")
    for number, digest in enumerate(texts.order, 1):
        entry = texts.by_digest[digest]
        users = entry["users"]
        shown = ", ".join(users[:8]) + (f", and {len(users) - 8} more" if len(users) > 8 else "")
        w(f"### T{number}\n")
        w(f"Used by: {shown}\n")
        w("~~~~text")
        w(entry["text"].rstrip("\n"))
        w("~~~~\n")
    return "\n".join(out).rstrip("\n") + "\n", {
        "crates": len(crate_rows), "bundled": len(bundled_rows),
        "libs": libs, "missing": missing, "texts": len(texts.order)}


def main(argv):
    check = "--check" in argv
    bad = 0
    for directory in sorted(TARGETS):
        text, summary = generate(directory)
        path = WORKSPACE / "bin" / directory / "NOTICES.md"
        if check:
            if not path.is_file() or path.read_text() != text:
                print(f"STALE {path.relative_to(WORKSPACE.parent)}")
                bad += 1
            continue
        path.write_text(text)
        print(f"wrote {path.relative_to(WORKSPACE.parent)}: {summary['crates']} crates, "
              f"{summary['bundled']} native components, {summary['texts']} texts, "
              f"{len(summary['missing'])} flagged as unverified")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
