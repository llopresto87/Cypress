#!/bin/sh
# Portable development entry point (Linux and other non-macOS Unix hosts).
# dev.sh hands off here when the host is not macOS. It uses the system Rust,
# CMake and C/C++ toolchain; the pinned, sandboxed macOS flow does not apply.
# Dependency downloads are opt-in through --online.
set -eu

workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
component=workspace
online=false

usage() {
    cat <<'HELP'
Usage: dev.sh [--component workspace|fixture|terminal] [--online]
              doctor|check|test|run|build-release [-- RUN_ARGS...]

Portable mode (this host is not macOS): uses cargo, cmake and a C/C++
compiler from PATH. --use-local, --toolchain, --cmake-dir, bootstrap and
package belong to the pinned macOS flow and are not available here.
The build is not sandboxed. Cargo writes to the user's CARGO_HOME and to
workspace/.build/ for build output.
HELP
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --help|-h) usage; exit 0 ;;
        --component)
            [ "$#" -ge 2 ] || { printf '%s\n' '--component requires workspace, fixture, or terminal.' >&2; exit 2; }
            component=$2; shift 2 ;;
        --online) online=true; shift ;;
        --plant-links) shift ;;
        --use-local|--toolchain|--cmake-dir)
            printf '%s is part of the pinned macOS flow; portable mode uses the system tools.\n' "$1" >&2; exit 2 ;;
        bootstrap|package)
            printf '%s is only available in the pinned macOS flow.\n' "$1" >&2; exit 2 ;;
        doctor|check|test|run|build-release) action=$1; shift; break ;;
        *) printf 'Unknown option or action: %s\n' "$1" >&2; usage >&2; exit 2 ;;
    esac
done
[ "${action:-}" ] || { usage >&2; exit 2; }
if [ "$#" -gt 0 ]; then
    [ "$action" = run ] && [ "$1" = -- ] || { printf '%s\n' 'Only run accepts arguments after --.' >&2; exit 2; }
    shift
fi
case "$component" in
    fixture) manifest="$workspace_dir/Cargo.toml"; CARGO_TARGET_DIR="$workspace_dir/.build/target" ;;
    workspace|terminal) component=terminal; manifest="$workspace_dir/experiments/terminal-stack/Cargo.toml"; CARGO_TARGET_DIR="$workspace_dir/.build/terminal-helper-target" ;;
    *) printf '%s\n' 'Component must be workspace, fixture, or terminal.' >&2; exit 2 ;;
esac
export CARGO_TARGET_DIR

need() { command -v "$1" >/dev/null 2>&1 || { printf 'Missing %s on PATH.\n' "$1" >&2; exit 1; }; }
need cargo; need rustc
if [ "$component" = terminal ]; then
    need cmake; need make
    command -v c++ >/dev/null 2>&1 || command -v g++ >/dev/null 2>&1 || command -v clang++ >/dev/null 2>&1 \
        || { printf '%s\n' 'Missing a C++ compiler (c++, g++ or clang++).' >&2; exit 1; }
fi
printf 'Platform: %s %s\nRust: %s\nComponent: %s\nBuild output: %s\n' \
    "$(uname -s)" "$(uname -m)" "$(rustc --version)" "$component" "$CARGO_TARGET_DIR"
if [ "$online" = true ]; then net=; printf '%s\n' 'Cargo dependency network access: allowed for this invocation.'
else net=--offline; printf '%s\n' 'Cargo dependency network access: offline.'; fi

case "$action" in
    doctor) printf '%s\n' 'Prerequisite checks passed. Dependency availability and actual builds were not checked.' ;;
    check|test) exec cargo "$action" --locked ${net:+"$net"} --manifest-path "$manifest" ;;
    build-release) exec cargo build --release --locked ${net:+"$net"} --manifest-path "$manifest" ;;
    run) exec cargo run --locked ${net:+"$net"} --manifest-path "$manifest" -- "$@" ;;
esac
