#!/bin/sh
# Build the drop-in Linux binary for this machine's architecture inside a
# Debian 12 container, so it links against glibc 2.36 at most.
# Usage: linux-build.sh [--online] [--publish]
#   offline (default) uses the host's cached crates; --publish copies the
#   stripped binary and its SHA-256 into workspace/bin/linux-<arch>/.
set -eu
workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
case "$(uname -m)" in
    x86_64)  arch=x86_64; platform=linux/amd64;  archive=rust-1.100.1-x86_64-unknown-linux-gnu.tar.xz;  sha=cf0d1dc00dbccc0bc63ec0bdb3da8bafe3e969cb3fbfa36dc5e6205467a50fea; cmake=cmake-4.1.3-linux-x86_64.tar.gz; cmsha=507e9c721d3a0084df30661c4731980daa18f077fdcc71f7d342a21b07b07920 ;;
    aarch64|arm64) arch=aarch64; platform=linux/arm64; archive=rust-1.100.1-aarch64-unknown-linux-gnu.tar.xz; sha=480fe52727ce7372f0b2597c24e462bb3f25d1dc534a05c3e003cf7254e69153; cmake=cmake-4.1.3-linux-aarch64.tar.gz; cmsha=06bb6c4d5d4a31b95ad419a4c8efb88364fa72077ba7a29c909e7b658760f6b3 ;;
    *) echo "Unsupported architecture $(uname -m)" >&2; exit 1 ;;
esac
net=--offline; publish=false
for arg in "$@"; do
    case "$arg" in --online) net= ;; --publish) publish=true ;; *) echo "Unknown option: $arg" >&2; exit 2 ;; esac
done
image=cypress-workspace-build-$arch
docker pull -q --platform "$platform" debian:12 >/dev/null
docker build -q --platform "$platform" -t "$image" -f "$workspace_dir/scripts/linux-build.Dockerfile" \
    --build-arg "RUST_ARCHIVE=$archive" --build-arg "RUST_SHA256=$sha" --build-arg "CMAKE_ARCHIVE=$cmake" --build-arg "CMAKE_SHA256=$cmsha" "$workspace_dir/scripts"
cargo_home=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$workspace_dir/.build/linux-$arch" "$cargo_home/registry"
docker run --rm --platform "$platform" -u "$(id -u):$(id -g)" \
    -v "$workspace_dir/..:/src:ro" \
    -v "$workspace_dir/.build/linux-$arch:/out" \
    -v "$cargo_home/registry:/cargo/registry" \
    -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/out -e CARGO_PROFILE_RELEASE_STRIP=symbols \
    "$image" sh -c "cargo build --release --locked $net --manifest-path /src/workspace/experiments/terminal-stack/Cargo.toml"
binary="$workspace_dir/.build/linux-$arch/release/cypress-workspace"
# Enforce the compatibility floor: Debian 12 ships glibc 2.36.
newest=$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1)
case "$newest" in
    GLIBC_2.[0-9]|GLIBC_2.[0-2][0-9]|GLIBC_2.3[0-6]) ;;
    *) echo "Binary needs $newest, newer than the glibc 2.36 floor." >&2; exit 1 ;;
esac
echo "Built: $binary (needs at most $newest)"
if [ "$publish" = true ]; then
    dest="$workspace_dir/bin/linux-$arch"
    mkdir -p "$dest"
    cp "$binary" "$dest/cypress-workspace"
    # FLTK links libXinerama, libXcursor and libXfixes at start even on native
    # Wayland, and a minimal Wayland desktop has none of them: ship the three
    # beside the binary (see bundle-x11-libs.sh); the launcher uses them only
    # when the host cannot resolve them.
    triplet=$(uname -m)-linux-gnu; dpkgarch=amd64; [ "$arch" = aarch64 ] && dpkgarch=arm64
    "$workspace_dir/scripts/bundle-x11-libs.sh" "$dest" "$image" "$platform" "$triplet" "$dpkgarch"
    echo "Published: $dest"
fi
