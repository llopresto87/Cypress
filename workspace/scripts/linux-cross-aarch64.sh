#!/bin/sh
# Cross-compile the aarch64 Linux binary (Raspberry Pi 4 and other arm64
# machines) on an x86_64 host with Docker, and publish it with its SHA-256 to
# workspace/bin/linux-aarch64/. The result is built but cannot be executed on
# an x86_64 host; run it on an arm64 machine before relying on it.
set -eu
workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
[ "$(uname -m)" = x86_64 ] || { echo "Run this on x86_64; arm64 hosts use linux-build.sh." >&2; exit 1; }
net=--offline; [ "${1:-}" = --online ] && net=
docker pull -q --platform linux/amd64 debian:12 >/dev/null
docker build -q --platform linux/amd64 -t cypress-cross-aarch64 -f "$workspace_dir/scripts/linux-cross-aarch64.Dockerfile" "$workspace_dir/scripts" >/dev/null
cargo_home=${CARGO_HOME:-$HOME/.cargo}
out="$workspace_dir/.build/linux-aarch64-cross"
mkdir -p "$out" "$cargo_home/registry"
docker run --rm --platform linux/amd64 -u "$(id -u):$(id -g)" \
    -v "$workspace_dir/..:/src:ro" -v "$out:/out" -v "$cargo_home/registry:/cargo/registry" \
    -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/out -e CARGO_PROFILE_RELEASE_STRIP=symbols \
    cypress-cross-aarch64 sh -c "cargo build --release --locked $net --target aarch64-unknown-linux-gnu --manifest-path /src/workspace/experiments/terminal-stack/Cargo.toml"
binary="$out/aarch64-unknown-linux-gnu/release/cypress-workspace"
newest=$(docker run --rm --platform linux/amd64 -v "$binary:/bin-under-test:ro" cypress-cross-aarch64 \
    sh -c 'aarch64-linux-gnu-objdump -T /bin-under-test | grep -o "GLIBC_[0-9.]*" | sort -uV | tail -1')
case "$newest" in
    GLIBC_2.[0-9]|GLIBC_2.[0-2][0-9]|GLIBC_2.3[0-6]) ;;
    *) echo "Binary needs $newest, newer than the glibc 2.36 floor." >&2; exit 1 ;;
esac
dest="$workspace_dir/bin/linux-aarch64"
mkdir -p "$dest"
cp "$binary" "$dest/cypress-workspace"
"$workspace_dir/scripts/bundle-x11-libs.sh" "$dest" cypress-cross-aarch64 linux/amd64 aarch64-linux-gnu arm64
echo "Published: $dest (needs at most $newest)"
