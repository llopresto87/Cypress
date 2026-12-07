#!/bin/bash
# Manual native-workspace CI, also runnable from a local Apple Silicon checkout.
set -euo pipefail

case "$#" in
    0) online=false ;;
    1)
        case "$1" in
            --online) online=true ;;
            --help|-h) printf '%s\n' 'Usage: workspace/scripts/ci-native.sh [--online]'; exit 0 ;;
            *) printf 'Unknown option: %s\n' "$1" >&2; exit 2 ;;
        esac ;;
    *) printf '%s\n' 'Usage: workspace/scripts/ci-native.sh [--online]' >&2; exit 2 ;;
esac

if [[ $(/usr/bin/uname -s) != Darwin || $(/usr/bin/uname -m) != arm64 ]]; then
    printf '%s\n' 'Native workspace CI requires macOS arm64.' >&2
    exit 1
fi

workspace=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
build="$workspace/.build"
dev="$workspace/scripts/dev.sh"
target=aarch64-apple-darwin
base_path=/usr/bin:/bin:/usr/sbin:/sbin
# Cargo and local tool discovery must not inherit the checkout's configuration
# or the invoking account's cargo/rust flags.
cd /
run_dev() {
    /usr/bin/env -i PATH="$base_path" LC_ALL=C CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1 \
        "$dev" "$@"
}
if $online; then
    run_dev --online bootstrap
else
    run_dev bootstrap
fi
run_dev --use-local doctor

local_directory() {
    local directory=$1
    [[ ! -L "$directory" ]] || { printf 'Refusing symlink directory: %s\n' "$directory" >&2; return 1; }
    [[ -d "$directory" ]] || /bin/mkdir "$directory"
    [[ $(CDPATH= cd -- "$directory" && pwd -P) == "$directory" ]]
}
local_directory "$build"
cargo_home="$build/cargo"
local_directory "$cargo_home"
local_directory "$build/tmp"
for config in "$cargo_home/config" "$cargo_home/config.toml"; do
    if [[ -e "$config" || -L "$config" ]]; then
        printf 'Native workspace CI requires a Cargo cache with no local configuration: %s\n' "$config" >&2
        exit 1
    fi
done

if $online; then
    manifest="$workspace/experiments/terminal-stack/Cargo.toml"
    profile='(version 1) (allow default) (deny file-write* (require-all (require-not (subpath (param "cargo"))) (require-not (subpath (param "tmp"))) (require-not (literal "/dev/null"))))'
    /usr/bin/env -i PATH="$base_path" CARGO_HOME="$cargo_home" TMPDIR="$build/tmp" \
        CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse RUSTC="$build/toolchain/bin/rustc" \
        /usr/bin/sandbox-exec -D "cargo=$cargo_home" -D "tmp=$build/tmp" -p "$profile" \
        "$build/toolchain/bin/cargo" fetch --locked --target "$target" --manifest-path "$manifest"
fi

python=$(/usr/bin/xcrun --find python3)
# Bootstrap unit tests stage disposable archives and mock their downloads.
"$python" -I -B -m unittest discover -s "$workspace/scripts" -p 'test_*.py'
run_dev --use-local test

package_log=$(/usr/bin/mktemp "$build/ci-native.XXXXXXXX")
trap '/bin/rm -f -- "$package_log"' EXIT
run_dev --use-local package | /usr/bin/tee "$package_log"

archive=$(/usr/bin/sed -n 's/^Archive: //p' "$package_log")
"$python" -I -B "$workspace/scripts/verify_ci_package.py" "$build/releases" "$archive"
