#!/bin/sh
# Build the Windows x86_64 binary (and the unit-test executable) on a Linux or
# macOS host with Docker, using MinGW-w64 (posix threads) inside Debian 12.
# The binary links only Windows system DLLs; the GCC runtime is static.
# Usage: windows-build.sh [--online] [--publish]
#   --publish copies the stripped binary and its SHA-256 to
#   workspace/bin/windows-x86_64/ (cypress-workspace.cmd reads that checksum).
set -eu
workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
net=--offline; publish=false
for arg in "$@"; do
    case "$arg" in --online) net= ;; --publish) publish=true ;; *) echo "Unknown option: $arg" >&2; exit 2 ;; esac
done
docker pull -q --platform linux/amd64 debian:12 >/dev/null
docker build -q --platform linux/amd64 -t cypress-cross-windows \
    -f "$workspace_dir/scripts/windows-cross.Dockerfile" "$workspace_dir/scripts" >/dev/null
cargo_home=${CARGO_HOME:-$HOME/.cargo}
out="$workspace_dir/.build/windows-cross"
mkdir -p "$out" "$cargo_home/registry"
run() {
    docker run --rm --platform linux/amd64 -u "$(id -u):$(id -g)" \
        -v "$workspace_dir/..:/src:ro" -v "$out:/out" -v "$cargo_home/registry:/cargo/registry" \
        -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/out -e CARGO_PROFILE_RELEASE_STRIP=symbols \
        cypress-cross-windows "$@"
}
manifest=/src/workspace/experiments/terminal-stack/Cargo.toml
run cargo build --release --locked $net --target x86_64-pc-windows-gnu --manifest-path "$manifest"
binary="$out/x86_64-pc-windows-gnu/release/cypress-workspace.exe"
# The unit tests, as one executable to run on a real Windows host.
# json-render-diagnostics keeps the executable records on stdout and renders the
# compiler's errors on stderr, so a failing step shows its messages in the log.
tests=$(run cargo test --release --no-run --locked $net --target x86_64-pc-windows-gnu \
    --manifest-path "$manifest" --message-format=json-render-diagnostics \
    | sed -n 's/.*"executable":"\([^"]*cypress_workspace[^"]*\.exe\)".*/\1/p' | tail -1) || true
# The shipped executable must be a GUI-subsystem program (no console window);
# the test executable must stay a console program so its output is captured.
python3 "$workspace_dir/scripts/check-pe-subsystem.py" "$binary" gui
mkdir -p "$workspace_dir/.build/windows-dist"
cp "$binary" "$workspace_dir/.build/windows-dist/cypress-workspace.exe"
if [ -n "$tests" ]; then
    cp "$out${tests#/out}" "$workspace_dir/.build/windows-dist/cypress-workspace-tests.exe"
else
    echo "The unit-test executable was not built (the test build failed above)." >&2
    exit 1
fi
python3 "$workspace_dir/scripts/check-pe-subsystem.py" "$workspace_dir/.build/windows-dist/cypress-workspace-tests.exe" console
echo "Built: $workspace_dir/.build/windows-dist"
if [ "$publish" = true ]; then
    dest="$workspace_dir/bin/windows-x86_64"
    mkdir -p "$dest"
    cp "$binary" "$dest/cypress-workspace.exe"
    (cd "$dest" && sha256sum cypress-workspace.exe > cypress-workspace.exe.sha256)
    echo "Published: $dest"
fi
