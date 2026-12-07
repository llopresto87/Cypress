#!/bin/sh
# Invoked only after dev.sh validates the selected tools.
set -eu
[ "$#" -eq 10 ]
workspace_dir=$1
manifest=$2
toolchain_dir=$3
cmake_dir=$4
clang_path=$5
clangxx_path=$6
ar_path=$7
sdk_path=$8
pack_python=$9
ld_path=${10}
umask 077
build_root="$workspace_dir/.build"
registry="$build_root/cargo/registry"
for directory in "$registry" "$registry/cache" "$registry/index"; do
    [ -d "$directory" ] && [ ! -L "$directory" ] || {
        printf 'The workspace-local registry cache is unavailable: %s\n' "$directory" >&2
        exit 1
    }
done
artifact_dir="$build_root/releases"
[ ! -L "$artifact_dir" ] || { printf '%s\n' 'Refusing a symlinked artifact directory.' >&2; exit 1; }
[ -d "$artifact_dir" ] || mkdir "$artifact_dir"
[ "$(CDPATH= cd -- "$artifact_dir" && pwd -P)" = "$artifact_dir" ] || exit 1

stage=$(mktemp -d "$build_root/package.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
trap 'exit 1' HUP INT TERM
printf 'Isolated build slot: %s\n' "$stage"
mkdir "$stage/cargo" "$stage/cargo/registry" "$stage/target" "$stage/tmp"
# Stage exact source and cache inputs with descriptor-relative no-follow opens.
"$pack_python" -I -B "$workspace_dir/scripts/package_terminal.py" \
    --stage "$workspace_dir" "$stage"
"$pack_python" -I -B "$workspace_dir/scripts/package_terminal.py" \
    --tools "$toolchain_dir" "$cmake_dir" "$clang_path" "$clangxx_path" "$ar_path" "$ld_path" \
    > "$stage/tools-before.json"
manifest="$stage/source/workspace/experiments/terminal-stack/Cargo.toml"
cat > "$stage/toolchain.cmake" <<'CMAKE'
set(CMAKE_AR "$ENV{AR}" CACHE FILEPATH "Selected Apple archiver")
set(CMAKE_LINKER "$ENV{LD}" CACHE FILEPATH "Selected Apple linker")
set(CMAKE_EXE_LINKER_FLAGS_INIT "-fuse-ld=\"$ENV{LD}\"")
set(CMAKE_SHARED_LINKER_FLAGS_INIT "-fuse-ld=\"$ENV{LD}\"")
set(CMAKE_MODULE_LINKER_FLAGS_INIT "-fuse-ld=\"$ENV{LD}\"")
CMAKE
profile='(version 1) (allow default) (deny network*) (deny file-write* (require-all (require-not (subpath (param "cargo"))) (require-not (subpath (param "target"))) (require-not (subpath (param "tmp"))) (require-not (literal "/dev/null"))))'
pack_rustflags=$(printf '%s\037%s\037%s' "--remap-path-prefix=$workspace_dir=/cypress-workspace" "--remap-path-prefix=$stage=/cypress-build" "-Clink-arg=-fuse-ld=$ld_path")
pack_cargo() (
    # Cargo discovers project configuration from its invocation directory.
    # An absolute manifest and cwd / keep the developer checkout's config out.
    cd /
    /usr/bin/env -i \
        PATH="$cmake_dir:$toolchain_dir/bin:/usr/bin:/bin:/usr/sbin:/sbin" \
        CARGO_HOME="$stage/cargo" CARGO_TARGET_DIR="$stage/target" \
        CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER="$clang_path" TMPDIR="$stage/tmp" \
        CARGO_ENCODED_RUSTFLAGS="$pack_rustflags" SOURCE_DATE_EPOCH=0 \
        RUSTC="$toolchain_dir/bin/rustc" CC="$clang_path" CXX="$clangxx_path" \
        AR="$ar_path" LD="$ld_path" CMAKE_TOOLCHAIN_FILE="$stage/toolchain.cmake" SDKROOT="$sdk_path" LC_ALL=C \
        /usr/bin/sandbox-exec -D "cargo=$stage/cargo" -D "registry=$stage/cargo/registry" -D "target=$stage/target" -D "tmp=$stage/tmp" -p "$profile" \
        "$toolchain_dir/bin/cargo" "$@" --offline --locked --manifest-path "$manifest"
)
pack_cargo metadata --format-version 1 --filter-platform aarch64-apple-darwin > "$stage/metadata.json"
"$pack_python" -I -B "$workspace_dir/scripts/package_terminal.py" --registry-before "$stage"
profile="$profile"' (deny file-write* (subpath (param "registry")))'
pack_cargo build --release
"$pack_python" -I -B "$workspace_dir/scripts/package_terminal.py" \
    "$stage" "$artifact_dir" "$sdk_path"
