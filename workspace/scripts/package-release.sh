#!/bin/sh
# Package the committed CYPRESS Workspace binaries as release assets.
#
# Usage: package-release.sh [--no-appimage] [--out DIR] [--appimagetool PATH]
#                           [--runtime-x86_64 FILE] [--runtime-aarch64 FILE]
#        package-release.sh --table DIR
#
# Reads the version from workspace/experiments/terminal-stack/Cargo.toml, checks
# every platform's binary in workspace/bin/<os>-<arch>/ against its .sha256 and
# writes into DIR (default: workspace/.build/release-assets):
#   cypress-workspace-<version>-<os>-<arch>.zip      all five platforms
#   CYPRESS-Workspace-<version>-<arch>.AppImage      both Linux arches
#   SHA256SUMS                                       one line per asset
# A zip holds one top-level folder: the platform's launcher (workspace/
# cypress-workspace or .cmd, unmodified) next to bin/<os>-<arch>/ (binary,
# .sha256, NOTICES.md, lib/ on Linux), a README.txt and, on Linux, the desktop
# entry and icon. The launcher finds bin/<os>-<arch>/ exactly as in the repo.
#
# The AppImages need appimagetool (give --appimagetool or have it on PATH); an
# aarch64 image is built on any host with ARCH=aarch64. appimagetool fetches its
# runtime from the network unless --runtime-<arch> FILE is given; the release
# workflow passes both, pinned. --no-appimage skips them (no tool needed).
# --table DIR prints the Markdown rows of the release's Downloads table for the
# assets in DIR (file, platform, size, sha256).
set -eu

die() { echo "package-release: $*" >&2; exit 1; }

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
root=$(CDPATH= cd -- "$here/../.." && pwd -P)
ws=$root/workspace

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d ' ' -f 1
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | cut -d ' ' -f 1
    else die "neither sha256sum nor shasum is available"; fi
}
sha_check() { # run inside the directory holding the checksum file $1
    if command -v sha256sum >/dev/null 2>&1; then sha256sum -c "$1" >/dev/null
    else shasum -a 256 -c "$1" >/dev/null; fi
}
size_of() { wc -c < "$1" | tr -d ' '; }

platform_label() { # asset file name -> human platform
    case $1 in
        *linux-x86_64.zip) echo "Linux x86_64 (zip)" ;;
        *linux-aarch64.zip) echo "Linux aarch64 (zip)" ;;
        *macos-aarch64.zip) echo "macOS Apple Silicon (zip)" ;;
        *macos-x86_64.zip) echo "macOS Intel (zip)" ;;
        *windows-x86_64.zip) echo "Windows x86_64 (zip)" ;;
        *x86_64.AppImage) echo "Linux x86_64 (AppImage)" ;;
        *aarch64.AppImage) echo "Linux aarch64 (AppImage)" ;;
        *) echo "-" ;;
    esac
}

print_table() {
    dir=$1
    [ -d "$dir" ] || die "--table: $dir is not a directory"
    echo "| File | Platform | Size | SHA-256 |"
    echo "| --- | --- | --- | --- |"
    for f in "$dir"/*.zip "$dir"/*.AppImage; do
        [ -f "$f" ] || continue
        name=$(basename "$f")
        bytes=$(size_of "$f")
        mib=$(awk -v b="$bytes" 'BEGIN { printf "%.1f MiB", b / 1048576 }')
        echo "| \`$name\` | $(platform_label "$name") | $mib | \`$(sha256_of "$f")\` |"
    done
}

appimage=1
out=$ws/.build/release-assets
tool=
rt_x86_64=
rt_aarch64=
while [ $# -gt 0 ]; do
    case $1 in
        --no-appimage) appimage=0 ;;
        --out) out=${2:?--out needs a value}; shift ;;
        --appimagetool) tool=${2:?--appimagetool needs a value}; shift ;;
        --runtime-x86_64) rt_x86_64=${2:?--runtime-x86_64 needs a value}; shift ;;
        --runtime-aarch64) rt_aarch64=${2:?--runtime-aarch64 needs a value}; shift ;;
        --table) print_table "${2:?--table needs a directory}"; exit 0 ;;
        -h|--help) sed -n '2,/^set -eu/p' "$0" | sed '$d;s/^# \{0,1\}//'; exit 0 ;;
        *) die "unknown argument $1" ;;
    esac
    shift
done

version=$(sed -n '/^\[package\]/,/^\[/{s/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p;}' \
    "$ws/experiments/terminal-stack/Cargo.toml" | head -n 1)
[ -n "$version" ] || die "no version in experiments/terminal-stack/Cargo.toml"
command -v zip >/dev/null 2>&1 || die "zip is required"

platforms="linux-x86_64 linux-aarch64 macos-aarch64 macos-x86_64 windows-x86_64"

# Verify every binary (and, on Linux, the bundled libraries) before packing.
for p in $platforms; do
    d=$ws/bin/$p
    case $p in windows-*) exe=cypress-workspace.exe ;; *) exe=cypress-workspace ;; esac
    [ -f "$d/$exe" ] || die "missing $d/$exe"
    [ -f "$d/$exe.sha256" ] || die "missing $d/$exe.sha256"
    [ -f "$d/NOTICES.md" ] || die "missing $d/NOTICES.md"
    case $p in linux-*) [ -d "$d/lib" ] || die "missing $d/lib" ;; esac
    (cd "$d" && sha_check "$exe.sha256") || die "checksum mismatch in $d"
done

rm -rf "$out"
mkdir -p "$out"
out=$(CDPATH= cd -- "$out" && pwd -P)
stage=$out/.stage
mkdir -p "$stage"

readme() { # $1 platform, $2 run instruction
    cat <<EOF
CYPRESS Workspace $version ($1)

$2

The launcher checks the binary's SHA-256 against bin/$1/ before it starts it.
Licences of the bundled third-party code: bin/$1/NOTICES.md.
Source and documentation: https://github.com/llopresto87/Cypress (workspace/README.md).
EOF
}

for p in $platforms; do
    top=cypress-workspace-$version-$p
    dir=$stage/$top
    mkdir -p "$dir/bin"
    cp -R "$ws/bin/$p" "$dir/bin/$p"
    find "$dir" -name .DS_Store -exec rm -f {} +
    case $p in
        windows-*)
            cp "$ws/cypress-workspace.cmd" "$dir/cypress-workspace.cmd"
            readme "$p" "Run: double-click bin\\windows-x86_64\\cypress-workspace.exe (no console window),
or run cypress-workspace.cmd from a prompt (it passes arguments through)." > "$dir/README.txt"
            ;;
        macos-*)
            cp "$ws/cypress-workspace" "$dir/cypress-workspace"
            chmod 755 "$dir/cypress-workspace" "$dir/bin/$p/cypress-workspace"
            readme "$p" "Run: ./cypress-workspace   (from Terminal, in this folder).
If macOS says the app is from an unidentified developer, clear the download
mark once: xattr -dr com.apple.quarantine ." > "$dir/README.txt"
            ;;
        linux-*)
            cp "$ws/cypress-workspace" "$dir/cypress-workspace"
            chmod 755 "$dir/cypress-workspace" "$dir/bin/$p/cypress-workspace"
            cp "$ws/packaging/linux/cypress-workspace.desktop" "$dir/cypress-workspace.desktop"
            cp "$root/docs/assets/logo/cypress.svg" "$dir/cypress-workspace.svg"
            readme "$p" "Run: ./cypress-workspace
To add it to the desktop menu, copy cypress-workspace.svg to
~/.local/share/icons/hicolor/scalable/apps/ and cypress-workspace.desktop to
~/.local/share/applications/ with Exec= set to the full path of ./cypress-workspace.
bin/$p/lib/ holds X11 libraries used only when the host lacks them." > "$dir/README.txt"
            ;;
    esac
    # zip keeps the Unix mode bits (the executable bit survives unzip on macOS/Linux).
    (cd "$stage" && zip -qr "$out/$top.zip" "$top")
done

# AppImage: AppDir with AppRun, usr/bin/cypress-workspace and usr/lib/ for the
# bundled libraries, desktop entry and icon at the root.
make_icon() { # $1 AppDir
    svg=$root/docs/assets/logo/cypress.svg
    if command -v rsvg-convert >/dev/null 2>&1 &&
       rsvg-convert -w 256 -h 256 -o "$1/cypress-workspace.png" "$svg" 2>/dev/null; then
        :
    elif command -v inkscape >/dev/null 2>&1 &&
         inkscape "$svg" -w 256 -h 256 -o "$1/cypress-workspace.png" >/dev/null 2>&1; then
        :
    elif command -v convert >/dev/null 2>&1 &&
         convert -background none -resize 256x256 "$svg" "$1/cypress-workspace.png" 2>/dev/null; then
        :
    else
        rm -f "$1/cypress-workspace.png"
        cp "$svg" "$1/cypress-workspace.svg"
    fi
    if [ -f "$1/cypress-workspace.png" ]; then
        cp "$1/cypress-workspace.png" "$1/.DirIcon"
    else
        cp "$svg" "$1/.DirIcon"
    fi
}

if [ "$appimage" = 1 ]; then
    [ -n "$tool" ] || tool=$(command -v appimagetool 2>/dev/null || true)
    [ -n "$tool" ] && [ -x "$tool" ] || die "appimagetool not found (pass --appimagetool PATH, or --no-appimage)"
    for arch in x86_64 aarch64; do
        app=$stage/CYPRESS-Workspace-$arch.AppDir
        mkdir -p "$app/usr/bin" "$app/usr/lib"
        cp "$ws/bin/linux-$arch/cypress-workspace" "$app/usr/bin/cypress-workspace"
        chmod 755 "$app/usr/bin/cypress-workspace"
        cp -R "$ws/bin/linux-$arch/lib/." "$app/usr/lib/"
        mkdir -p "$app/usr/share/doc/cypress-workspace"
        cp "$ws/bin/linux-$arch/NOTICES.md" "$app/usr/share/doc/cypress-workspace/NOTICES.md"
        cp "$ws/packaging/linux/cypress-workspace.desktop" "$app/cypress-workspace.desktop"
        make_icon "$app"
        cat > "$app/AppRun" <<'APPRUN'
#!/bin/sh
# Same library rule as workspace/cypress-workspace: the bundled X11 libraries
# are offered only when the host cannot resolve some library of the binary
# (LD_LIBRARY_PATH outranks the system paths, so a host that has them keeps
# its own); without ldd they are offered unconditionally.
set -eu
here=${APPDIR:-$(CDPATH= cd -- "$(dirname -- "$(readlink -f -- "$0")")" && pwd -P)}
bin=$here/usr/bin/cypress-workspace
lib=$here/usr/lib
if [ -d "$lib" ]; then
    if ! command -v ldd >/dev/null 2>&1 || ldd "$bin" 2>/dev/null | grep -q 'not found'; then
        LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        export LD_LIBRARY_PATH
    fi
fi
exec "$bin" "$@"
APPRUN
        chmod 755 "$app/AppRun"
        eval "rt=\$rt_$arch"
        set -- --no-appstream
        [ -z "$rt" ] || set -- "$@" --runtime-file "$rt"
        ARCH=$arch APPIMAGE_EXTRACT_AND_RUN=1 "$tool" "$@" "$app" "$out/CYPRESS-Workspace-$version-$arch.AppImage" >&2 ||
            die "appimagetool failed for $arch"
        [ -s "$out/CYPRESS-Workspace-$version-$arch.AppImage" ] || die "no AppImage written for $arch"
    done
fi

rm -rf "$stage"
(
    cd "$out"
    : > SHA256SUMS
    for f in *.zip *.AppImage; do
        [ -f "$f" ] || continue
        printf '%s  %s\n' "$(sha256_of "$f")" "$f" >> SHA256SUMS
    done
)
echo "package-release: version $version, assets in $out" >&2
ls -l "$out" >&2
