#!/bin/sh
# Cross-compile (check|build|test-build) the workspace for x86_64-pc-windows-gnu
# in a local container. Usage: windows-cross.sh check|build
set -eu
workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
action=${1:-check}
cargo_home=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$workspace_dir/.build/windows-cross" "$cargo_home/registry"
docker run --rm --platform linux/amd64 -u "$(id -u):$(id -g)" \
    -v "$workspace_dir/..:/src:ro" -v "$workspace_dir/.build/windows-cross:/out" \
    -v "$cargo_home/registry:/cargo/registry" -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/out \
    cypress-cross-windows cargo "$action" ${EXTRA:-} --locked --offline --target x86_64-pc-windows-gnu \
    --manifest-path /src/workspace/experiments/terminal-stack/Cargo.toml
