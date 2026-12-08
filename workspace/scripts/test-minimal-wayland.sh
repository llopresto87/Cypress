#!/bin/sh
# Drop-in check: on a Debian 12 host that has the libraries a minimal Wayland
# desktop brings (cairo, pango, wayland, xkbcommon, dbus, libX11) but NO
# libXinerama, libXcursor or libXfixes, the committed Linux binary must start
# through the launcher. The bare binary must fail there (the negative control),
# or the check proves nothing.
# Usage: test-minimal-wayland.sh [bin-root]   (default: workspace/, the tree
# holding cypress-workspace and bin/linux-<cpu>/; CI passes the fresh build)
set -eu
workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
root=${1:-$workspace_dir}
case "$(uname -m)" in
    x86_64) arch=x86_64; platform=linux/amd64 ;;
    aarch64|arm64) arch=aarch64; platform=linux/arm64 ;;
    *) echo "Unsupported architecture $(uname -m)" >&2; exit 1 ;;
esac
[ -d "$root/bin/linux-$arch/lib" ] || { echo "No bundled lib/ in $root/bin/linux-$arch." >&2; exit 1; }
docker run --rm --platform "$platform" -v "$root:/ws:ro" debian:12 sh -c '
    set -eu
    apt-get update -qq >/dev/null
    apt-get install -y -qq --no-install-recommends \
        libcairo2 libpango-1.0-0 libpangocairo-1.0-0 libwayland-client0 libwayland-cursor0 \
        libxkbcommon0 libdbus-1-3 libx11-6 libfontconfig1 >/dev/null
    if dpkg -l | grep -E "libx(inerama|cursor|fixes)"; then echo "host unexpectedly has an X11 extension library" >&2; exit 1; fi
    bin=/ws/bin/linux-'"$arch"'/cypress-workspace
    if "$bin" --help >/dev/null 2>&1; then echo "negative control failed: the bare binary started without the libraries" >&2; exit 1; fi
    /ws/cypress-workspace --help | grep -q "CYPRESS Workspace"
    echo "ok: the launcher starts the binary on a host without libXinerama, libXcursor and libXfixes"'
