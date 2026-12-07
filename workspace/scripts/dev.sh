#!/bin/sh
# Workspace-local development entry point for CYPRESS Workspace and its fixtures.
# Tool downloads are explicitly opt-in through bootstrap.
set -eu

# Restore the caller's environment before launching an experiment. Build-only
# compiler and cache settings must not leak into its interactive shells.
original_path=$PATH
original_tmpdir_set=${TMPDIR+x}; original_tmpdir=${TMPDIR-}
original_cargo_home_set=${CARGO_HOME+x}; original_cargo_home=${CARGO_HOME-}
original_target_set=${CARGO_TARGET_DIR+x}; original_target=${CARGO_TARGET_DIR-}
original_rustc_set=${RUSTC+x}; original_rustc=${RUSTC-}
original_cc_set=${CC+x}; original_cc=${CC-}
original_cxx_set=${CXX+x}; original_cxx=${CXX-}
original_ar_set=${AR+x}; original_ar=${AR-}
original_sdkroot_set=${SDKROOT+x}; original_sdkroot=${SDKROOT-}

workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
# The pinned, sandboxed flow below is macOS-specific; other hosts use the
# portable entry point with the system toolchain.
[ "$(uname -s)" = Darwin ] || exec /bin/sh "$workspace_dir/scripts/dev-system.sh" "$@"
toolchain_dir=
cmake_dir=
component=workspace
online=false
plant_links=false

usage() {
    cat <<'HELP'
Usage: dev.sh [--online] bootstrap
       dev.sh (--use-local | --toolchain DIR) [--component workspace|fixture|terminal]
              [--cmake-dir DIR] [--online] [--plant-links] doctor|check|test|run|build-release|package [-- RUN_ARGS...]

--use-local       Select workspace/.build/toolchain explicitly.
--toolchain DIR   Select an existing unpacked Rust 1.100.1 toolchain explicitly.
--component       Choose the native workspace (default), the Iced fixture, or terminal (alias).
--cmake-dir DIR   Override the workspace-local CMake 4.1.3 for native builds.
--online          Permit Cargo to download locked dependencies, or permit bootstrap
                   to download missing pinned tool archives. The default is offline.
--plant-links     Compatibility option for native read-only plant features (enabled by default).
bootstrap         Install missing pinned tools under .build without replacing existing dirs.
doctor            Check the selected tools and native prerequisites without building.
check / test      Run the corresponding Cargo action with the selected lockfile.
run               Launch the selected workspace or fixture; arguments after -- go to it.
build-release     Build the selected workspace or fixture in release mode.
package           Build and archive CYPRESS Workspace offline in a fresh local slot.

On macOS this is the pinned flow (Apple Silicon checked); native builds use the
macOS sandbox to confine build writes. On any other host the script hands off to
scripts/dev-system.sh, which uses the system toolchain. The builds are
experimental. See workspace/DEVELOPMENT.md.
HELP
}

physical_tool_dir() {
    logical=$(CDPATH= cd -- "$1" && pwd -L) || return 1
    physical=$(CDPATH= cd -P -- "$1" && pwd -P) || return 1
    if [ "$logical" != "$physical" ]; then
        printf 'Refusing a redirected tool directory: %s\n' "$1" >&2
        return 1
    fi
    printf '%s\n' "$physical"
}

probe_tool() {
    "$python_path" -I "$workspace_dir/scripts/bootstrap.py" --probe "$@"
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --help|-h) usage; exit 0 ;;
        --use-local)
            [ -z "$toolchain_dir" ] || { printf '%s\n' 'Choose one toolchain selection.' >&2; exit 2; }
            toolchain_dir="$workspace_dir/.build/toolchain"; shift ;;
        --toolchain)
            [ "$#" -ge 2 ] || { printf '%s\n' '--toolchain requires a directory.' >&2; exit 2; }
            [ -z "$toolchain_dir" ] || { printf '%s\n' 'Choose one toolchain selection.' >&2; exit 2; }
            toolchain_dir=$2; shift 2 ;;
        --component)
            [ "$#" -ge 2 ] || { printf '%s\n' '--component requires workspace, fixture, or terminal.' >&2; exit 2; }
            component=$2; shift 2 ;;
        --cmake-dir)
            [ "$#" -ge 2 ] || { printf '%s\n' '--cmake-dir requires a directory.' >&2; exit 2; }
            cmake_dir=$2; shift 2 ;;
        --online) online=true; shift ;;
        --plant-links) plant_links=true; shift ;;
        bootstrap|doctor|check|test|run|build-release|package) action=$1; shift; break ;;
        *) printf 'Unknown option or action: %s\n' "$1" >&2; usage >&2; exit 2 ;;
    esac
done
[ "${action:-}" ] || { usage >&2; exit 2; }
if [ "$#" -gt 0 ]; then
    [ "$action" = run ] && [ "$1" = -- ] || { printf '%s\n' 'Only run accepts arguments after --.' >&2; exit 2; }
    shift
fi
if [ "$action" != bootstrap ] && [ -z "$toolchain_dir" ]; then
    printf '%s\n' 'Select a Rust toolchain with --use-local or --toolchain DIR.' >&2
    exit 2
fi
case "$component" in
    fixture) manifest="$workspace_dir/Cargo.toml"; target_dir_default="$workspace_dir/.build/target" ;;
    workspace|terminal) component=terminal; manifest="$workspace_dir/experiments/terminal-stack/Cargo.toml"; target_dir_default="$workspace_dir/.build/terminal-helper-target" ;;
    *) printf '%s\n' 'Component must be workspace, fixture, or terminal.' >&2; exit 2 ;;
esac
[ "$plant_links" = false ] || [ "$component" = terminal ] || { printf '%s\n' '--plant-links requires --component terminal.' >&2; exit 2; }
if [ "$action" = bootstrap ] && {
    [ "$component" != terminal ] || [ -n "$cmake_dir" ] ||
    { [ -n "$toolchain_dir" ] && [ "$toolchain_dir" != "$workspace_dir/.build/toolchain" ]; }
}; then
    printf '%s\n' 'Bootstrap uses the workspace-local Rust and CMake paths.' >&2
    exit 2
fi

if [ "$action" = package ] && { [ "$component" != terminal ] || [ "$online" = true ]; }; then
        printf '%s\n' 'Packaging requires the native workspace component and the offline default.' >&2
    exit 2
fi

os=$(uname -s)
arch=$(uname -m)
[ "$os" = Darwin ] && [ "$arch" = arm64 ] || {
    printf 'This development entry point has only been checked on macOS arm64; found %s %s.\n' "$os" "$arch" >&2
    exit 1
}
[ -x /usr/bin/xcrun ] || { printf '%s\n' 'Missing xcrun: install Apple Command Line Tools or Xcode separately.' >&2; exit 1; }
clang_path=$(/usr/bin/xcrun --find clang 2>/dev/null) || { printf '%s\n' 'Missing Apple clang. Install or select Command Line Tools/Xcode separately.' >&2; exit 1; }
clangxx_path=$(/usr/bin/xcrun --find clang++ 2>/dev/null) || { printf '%s\n' 'Missing Apple clang++. Install or select Command Line Tools/Xcode separately.' >&2; exit 1; }
ar_path=$(/usr/bin/xcrun --find ar 2>/dev/null) || { printf '%s\n' 'Missing Apple ar. Install or select Command Line Tools/Xcode separately.' >&2; exit 1; }
[ -x "$clang_path" ] && [ -x "$clangxx_path" ] && [ -x "$ar_path" ] || { printf '%s\n' 'An Apple developer tool reported by xcrun is not executable.' >&2; exit 1; }
sdk_path=$(/usr/bin/xcrun --sdk macosx --show-sdk-path 2>/dev/null) || { printf '%s\n' 'The selected Apple developer tools do not provide a macOS SDK.' >&2; exit 1; }
[ -d "$sdk_path" ] || { printf '%s\n' 'The macOS SDK path reported by xcrun is not a directory.' >&2; exit 1; }
[ -x /usr/bin/sandbox-exec ] || { printf '%s\n' 'macOS sandbox-exec is required for offline, read-only tool probes.' >&2; exit 1; }
if [ "$component" = terminal ]; then
    [ -x /usr/bin/make ] || { printf '%s\n' 'Missing /usr/bin/make, required by the tested CMake generator.' >&2; exit 1; }
fi

python_path=$(/usr/bin/xcrun --find python3 2>/dev/null) || {
    printf '%s\n' 'Workspace tool probes require Python 3 from the selected Apple developer tools.' >&2
    exit 1
}
"$python_path" -I -c 'import sys; sys.exit(sys.version_info < (3, 9))' || {
    printf '%s\n' 'Workspace tool probes require Python 3.9 or newer.' >&2
    exit 1
}

if [ "$action" = bootstrap ]; then
    if [ "$online" = true ]; then
        exec "$python_path" -I "$workspace_dir/scripts/bootstrap.py" --online
    fi
    exec "$python_path" -I "$workspace_dir/scripts/bootstrap.py"
fi
[ -d "$toolchain_dir" ] || { printf 'Toolchain directory not found: %s. Run dev.sh bootstrap for the pinned local tools.\n' "$toolchain_dir" >&2; exit 1; }
toolchain_dir=$(physical_tool_dir "$toolchain_dir") || exit 1
rustc="$toolchain_dir/bin/rustc"
cargo="$toolchain_dir/bin/cargo"
# Avoid selecting rustup proxy links, which can download a toolchain implicitly.
[ -f "$rustc" ] && [ -x "$rustc" ] && [ ! -L "$rustc" ] && \
    [ -f "$cargo" ] && [ -x "$cargo" ] && [ ! -L "$cargo" ] && \
    [ -d "$toolchain_dir/lib/rustlib/aarch64-apple-darwin" ] || {
    printf '%s\n' 'Expected an unpacked Apple Silicon Rust toolchain, not rustup proxy links.' >&2
    exit 1
}
physical_tool_dir "$toolchain_dir/bin" >/dev/null || exit 1
physical_tool_dir "$toolchain_dir/lib/rustlib/aarch64-apple-darwin" >/dev/null || exit 1
rust_info=$(probe_tool "$rustc" --version --verbose) || { printf '%s\n' 'Selected rustc could not run.' >&2; exit 1; }
rust_release=$(printf '%s\n' "$rust_info" | sed -n 's/^release: //p')
rust_host=$(printf '%s\n' "$rust_info" | sed -n 's/^host: //p')
cargo_version=$(probe_tool "$cargo" --version) || { printf '%s\n' 'Selected cargo could not run.' >&2; exit 1; }
[ "$rust_release" = 1.100.1 ] && [ "$rust_host" = aarch64-apple-darwin ] || {
    printf 'Expected Rust 1.100.1 for aarch64-apple-darwin; selected release=%s host=%s.\n' "$rust_release" "$rust_host" >&2
    exit 1
}
case "$cargo_version" in 'cargo 1.100.1 '*) ;; *) printf 'Expected Cargo 1.100.1; found %s.\n' "$cargo_version" >&2; exit 1 ;; esac

if [ "$component" = terminal ]; then
    if [ -z "$cmake_dir" ]; then
        cmake_dir="$workspace_dir/.build/extract/cmake-4.1.3-macos-universal/CMake.app/Contents/bin"
    fi
    [ -d "$cmake_dir" ] || { printf 'CMake directory not found: %s. Run dev.sh bootstrap or pass --cmake-dir.\n' "$cmake_dir" >&2; exit 1; }
    cmake_dir=$(physical_tool_dir "$cmake_dir") || exit 1
    [ -f "$cmake_dir/cmake" ] && [ -x "$cmake_dir/cmake" ] && [ ! -L "$cmake_dir/cmake" ] || {
        printf 'Expected a direct executable CMake file: %s/cmake\n' "$cmake_dir" >&2
        exit 1
    }
    cmake_info=$(probe_tool "$cmake_dir/cmake" --version) || { printf '%s\n' 'Selected CMake could not run successfully.' >&2; exit 1; }
    cmake_version=$(printf '%s\n' "$cmake_info" | /usr/bin/sed -n '1p')
    [ "$cmake_version" = 'cmake version 4.1.3' ] || { printf 'Expected CMake 4.1.3; found %s.\n' "$cmake_version" >&2; exit 1; }
    PATH="$cmake_dir:$toolchain_dir/bin:$PATH"
else
    PATH="$toolchain_dir/bin:$PATH"
fi
export PATH
CARGO_HOME=${CYPRESS_WORKSPACE_CARGO_HOME:-"$workspace_dir/.build/cargo"}
CARGO_TARGET_DIR=${CYPRESS_WORKSPACE_TARGET_DIR:-"$target_dir_default"}
TMPDIR=${CYPRESS_WORKSPACE_TMP_DIR:-"$workspace_dir/.build/tmp"}
RUSTC=$rustc
CC=$clang_path
CXX=$clangxx_path
AR=$ar_path
SDKROOT=$sdk_path
export CARGO_HOME CARGO_TARGET_DIR TMPDIR RUSTC CC CXX AR SDKROOT

component_name='Iced fixture'
if [ "$component" = terminal ]; then component_name='CYPRESS Workspace'; fi
printf 'Platform: %s %s\nRust: %s\nComponent: %s\n' "$os" "$arch" "$rust_release" "$component_name"
if [ "$action" = package ]; then
    printf 'Toolchain: %s\nRegistry cache seed: %s\n' "$toolchain_dir" "$CARGO_HOME"
else
    printf 'Toolchain: %s\nCargo cache: %s\nBuild output: %s\nTemporary files: %s\n' "$toolchain_dir" "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR"
fi
if [ "$component" = terminal ]; then printf 'CMake: %s\n' "$cmake_dir/cmake"; fi
if [ "$online" = true ]; then printf '%s\n' 'Cargo dependency network access: allowed for this invocation.'; else printf '%s\n' 'Cargo dependency network access: offline.'; fi
if [ "$action" = doctor ]; then
    printf '%s\n' 'Prerequisite checks passed. Dependency availability and actual builds were not checked.'
    exit 0
fi
if [ "$component" = terminal ]; then
    # Do not let a selected or symlinked path turn the build sandbox into
    # permission to write to a plant, a system directory, or the user's home.
    if [ "${CYPRESS_WORKSPACE_CARGO_HOME+x}${CYPRESS_WORKSPACE_TARGET_DIR+x}${CYPRESS_WORKSPACE_TMP_DIR+x}" ]; then
        printf '%s\n' 'Terminal builds currently require the default local Cargo, target and temporary directories.' >&2
        exit 1
    fi
    for directory in "$workspace_dir/.build" "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR"; do
        [ ! -L "$directory" ] || { printf 'Refusing symlinked build directory: %s\n' "$directory" >&2; exit 1; }
        [ -d "$directory" ] || mkdir "$directory"
        physical=$(CDPATH= cd -- "$directory" && pwd -P)
        [ "$physical" = "$directory" ] || { printf 'Build directory is not physically local: %s\n' "$directory" >&2; exit 1; }
    done
    if [ "$action" = package ]; then
        pack_python=$(/usr/bin/xcrun --find python3 2>/dev/null) || {
            printf '%s\n' 'The selected Apple developer tools must provide python3 for packaging.' >&2
            exit 1
        }
        ld_path=$(/usr/bin/xcrun --find ld 2>/dev/null) || { printf '%s\n' 'Missing Apple linker.' >&2; exit 1; }
        [ -x "$ld_path" ] || exit 1
        exec "$workspace_dir/scripts/package-terminal.sh" "$workspace_dir" "$manifest" "$toolchain_dir" "$cmake_dir" "$clang_path" "$clangxx_path" "$ar_path" "$sdk_path" "$pack_python" "$ld_path"
    fi
    profile='(version 1) (allow default) (deny file-write* (require-all (require-not (subpath (param "cargo"))) (require-not (subpath (param "target"))) (require-not (subpath (param "tmp"))) (require-not (literal "/dev/null"))))'
    # Offline tests still exercise the disposable Unix-domain startup handshake.
    if [ "$online" = false ]; then profile="$profile"' (deny network* (local ip) (remote ip))'; fi
    terminal_build() {
        /usr/bin/sandbox-exec -D "cargo=$CARGO_HOME" -D "target=$CARGO_TARGET_DIR" -D "tmp=$TMPDIR" -p "$profile" "$cargo" "$@"
    }
    terminal_cargo() {
        if [ "$plant_links" = true ]; then terminal_build "$@" --features plant-link-check; else terminal_build "$@"; fi
    }
    if [ "$online" = true ]; then offline_flag=; else offline_flag=--offline; fi
    case "$action" in
        check|test) terminal_cargo "$action" --locked ${offline_flag:+"$offline_flag"} --manifest-path "$manifest" ;;
        build-release) terminal_cargo build --release --locked ${offline_flag:+"$offline_flag"} --manifest-path "$manifest" ;;
        run)
            # Do not sandbox the launched program or the shells it creates.
            terminal_cargo build --locked ${offline_flag:+"$offline_flag"} --manifest-path "$manifest"
            binary="$CARGO_TARGET_DIR/debug/cypress-workspace"
            PATH=$original_path; export PATH
            if [ "$original_tmpdir_set" ]; then TMPDIR=$original_tmpdir; export TMPDIR; else unset TMPDIR; fi
            if [ "$original_cargo_home_set" ]; then CARGO_HOME=$original_cargo_home; export CARGO_HOME; else unset CARGO_HOME; fi
            if [ "$original_target_set" ]; then CARGO_TARGET_DIR=$original_target; export CARGO_TARGET_DIR; else unset CARGO_TARGET_DIR; fi
            if [ "$original_rustc_set" ]; then RUSTC=$original_rustc; export RUSTC; else unset RUSTC; fi
            if [ "$original_cc_set" ]; then CC=$original_cc; export CC; else unset CC; fi
            if [ "$original_cxx_set" ]; then CXX=$original_cxx; export CXX; else unset CXX; fi
            if [ "$original_ar_set" ]; then AR=$original_ar; export AR; else unset AR; fi
            if [ "$original_sdkroot_set" ]; then SDKROOT=$original_sdkroot; export SDKROOT; else unset SDKROOT; fi
            exec "$binary" "$@" ;;
    esac
    exit 0
fi
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR"
case "$action" in
    check|test)
        if [ "$online" = true ]; then exec "$cargo" "$action" --locked --manifest-path "$manifest"; fi
        exec "$cargo" "$action" --locked --offline --manifest-path "$manifest" ;;
    build-release)
        if [ "$online" = true ]; then exec "$cargo" build --release --locked --manifest-path "$manifest"; fi
        exec "$cargo" build --release --locked --offline --manifest-path "$manifest" ;;
    run)
        if [ "$online" = true ]; then exec "$cargo" run --locked --manifest-path "$manifest" -- "$@"; fi
        exec "$cargo" run --locked --offline --manifest-path "$manifest" -- "$@" ;;
esac
