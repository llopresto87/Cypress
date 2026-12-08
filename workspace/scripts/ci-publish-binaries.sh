#!/usr/bin/env bash
# Install the binaries of a green workspace-native.yml run into workspace/bin/,
# verify each against the checksum CI published, regenerate and check the
# third-party notices, run the notices tests, smoke-test the Linux x86_64
# binary through the launcher, record the provenance in workspace/bin/BUILT-FROM.txt
# and commit the result. It never pushes and uses no network: the workflow
# downloads the artifacts and pushes the commit.
#
# Usage: ci-publish-binaries.sh [--no-commit] [--run-id ID] [--run-url URL]
#                               [--source-sha SHA] ARTIFACT_DIR
#
# ARTIFACT_DIR holds one sub-directory per artifact, named as the workflow names
# them (what actions/download-artifact writes when no name is given):
#   cypress-workspace-linux-x86_64  cypress-workspace-linux-aarch64
#   cypress-workspace-macos-x86_64  cypress-workspace-aarch64-apple-darwin
#   windows-dist
# Defaults come from GITHUB_RUN_ID, GITHUB_SERVER_URL/GITHUB_REPOSITORY and
# GITHUB_SHA. --no-commit does everything except `git commit`.
#
# Exit 0 also when nothing changed (no commit is made and BUILT-FROM.txt is left
# alone). Any checksum mismatch, missing file, tree that was not clean at the
# start, change outside workspace/bin/, notices failure or failed smoke test
# exits non-zero before anything is committed.
set -euo pipefail

die() { echo "ci-publish-binaries: $*" >&2; exit 1; }

no_commit=0
run_id=${GITHUB_RUN_ID:-local}
run_url=
source_sha=${GITHUB_SHA:-}
art=
while [ $# -gt 0 ]; do
    case $1 in
        --no-commit) no_commit=1 ;;
        --run-id) run_id=${2:?--run-id needs a value}; shift ;;
        --run-url) run_url=${2:?--run-url needs a value}; shift ;;
        --source-sha) source_sha=${2:?--source-sha needs a value}; shift ;;
        -h|--help) sed -n '2,/^set -euo/p' "$0" | sed '$d;s/^# \{0,1\}//'; exit 0 ;;
        -*) die "unknown option $1" ;;
        *) [ -z "$art" ] || die "one artifact directory only"; art=$1 ;;
    esac
    shift
done
[ -n "$art" ] || die "artifact directory required"
[ -d "$art" ] || die "not a directory: $art"
art=$(cd "$art" && pwd -P)

root=$(cd "$(dirname "$0")/../.." && pwd -P)
cd "$root"
[ -n "$source_sha" ] || source_sha=$(git rev-parse HEAD)
if [ -z "$run_url" ]; then
    if [ -n "${GITHUB_SERVER_URL:-}" ] && [ -n "${GITHUB_REPOSITORY:-}" ]; then
        run_url=$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$run_id
    else
        run_url=none
    fi
fi
case $art/ in "$root"/*) die "artifact directory must be outside the repository" ;; esac

bin=workspace/bin
dirs="linux-x86_64 linux-aarch64 macos-aarch64 macos-x86_64 windows-x86_64"

# macOS has no sha256sum; both tools print and check the same format.
if command -v sha256sum >/dev/null 2>&1; then
    sha_of() { sha256sum "$1" | cut -d' ' -f1; }
    sha_check() { sha256sum -c "$1" >/dev/null; }
else
    sha_of() { shasum -a 256 "$1" | cut -d' ' -f1; }
    sha_check() { shasum -a 256 -c "$1" >/dev/null; }
fi

# --- 0. start from a clean tree: nothing but binaries may ever be committed.
[ -z "$(git status --porcelain --untracked-files=all)" ] \
    || die "the working tree is not clean; refusing to start"

# --- 1. locate and verify every artifact in a staging area.
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

need() { [ -f "$1" ] && [ ! -L "$1" ] || die "missing artifact file: ${1#"$art"/}"; }

# verify_sums DIR FILE... : DIR/cypress-workspace*.sha256 must name every FILE
# (relative to DIR) and every listed file must match.
verify_sums() {
    local d=$1 sums=$2 f; shift 2
    need "$d/$sums"
    for f in "$@"; do
        need "$d/$f"
        grep -Eq "^[0-9a-f]{64}  \*?$f\$" "$d/$sums" || die "$sums does not list $f"
    done
    [ "$(grep -c . "$d/$sums")" -eq $# ] || die "$sums lists files besides: $*"
    (cd "$d" && sha_check "$sums") || die "checksum mismatch in ${d#"$art"/}/$sums"
}

for cpu in x86_64 aarch64; do
    d=$art/cypress-workspace-linux-$cpu
    [ -d "$d/lib" ] || die "missing artifact directory: cypress-workspace-linux-$cpu/lib"
    libs=$(cd "$d/lib" && ls | grep -E '^lib.*\.so\.' | sed 's|^|lib/|' | sort | tr '\n' ' ')
    [ "$(echo $libs | wc -w)" -eq 3 ] || die "linux-$cpu: expected three bundled libraries, found: $libs"
    verify_sums "$d" cypress-workspace.sha256 cypress-workspace $libs
    need "$d/lib/PACKAGES.txt"
    for l in $libs; do
        pkg=$(grep -F "$(basename "$l") " "$d/lib/PACKAGES.txt" | cut -d' ' -f2)
        [ -n "$pkg" ] || die "linux-$cpu: PACKAGES.txt does not name $l"
        need "$d/lib/copyright.$pkg"
    done
done

d=$art/cypress-workspace-macos-x86_64
verify_sums "$d" cypress-workspace.sha256 cypress-workspace

d=$art/windows-dist
verify_sums "$d" cypress-workspace.exe.sha256 cypress-workspace.exe

d=$art/cypress-workspace-aarch64-apple-darwin
tarball=$(find "$d" -type f -name 'cypress-workspace-aarch64-apple-darwin.tar.gz' 2>/dev/null)
[ "$(echo "$tarball" | grep -c .)" -eq 1 ] || die "expected exactly one cypress-workspace-aarch64-apple-darwin.tar.gz in the macOS arm64 artifact"
need "$tarball"
need "$tarball.sha256"
verify_sums "$(dirname "$tarball")" "$(basename "$tarball").sha256" "$(basename "$tarball")"
mkdir "$stage/arm64"
tar -xzf "$tarball" -C "$stage/arm64" cypress-workspace/cypress-workspace \
    || die "the macOS arm64 package has no cypress-workspace/cypress-workspace"
need "$stage/arm64/cypress-workspace/cypress-workspace"

# --- 2. install (binaries 0755, everything else 0644).
put() { # SRC DESTDIR [NAME]
    mkdir -p "$2"
    cp "$1" "$2/${3:-$(basename "$1")}"
}
for cpu in x86_64 aarch64; do
    d=$art/cypress-workspace-linux-$cpu dest=$bin/linux-$cpu
    rm -rf "$dest/lib"
    mkdir -p "$dest/lib"
    put "$d/cypress-workspace" "$dest"
    put "$d/cypress-workspace.sha256" "$dest"
    for f in "$d"/lib/*; do put "$f" "$dest/lib"; done
    chmod 0644 "$dest"/lib/PACKAGES.txt "$dest"/lib/copyright.* "$dest/cypress-workspace.sha256"
    chmod 0755 "$dest"/lib/*.so.*  # shared libraries keep the executable bit they are committed with
    chmod 0755 "$dest/cypress-workspace"
done
dest=$bin/macos-x86_64
put "$art/cypress-workspace-macos-x86_64/cypress-workspace" "$dest"
put "$art/cypress-workspace-macos-x86_64/cypress-workspace.sha256" "$dest"
chmod 0755 "$dest/cypress-workspace"; chmod 0644 "$dest/cypress-workspace.sha256"

dest=$bin/windows-x86_64
put "$art/windows-dist/cypress-workspace.exe" "$dest"
put "$art/windows-dist/cypress-workspace.exe.sha256" "$dest"
chmod 0755 "$dest/cypress-workspace.exe"; chmod 0644 "$dest/cypress-workspace.exe.sha256"

dest=$bin/macos-aarch64
put "$stage/arm64/cypress-workspace/cypress-workspace" "$dest"
chmod 0755 "$dest/cypress-workspace"
printf '%s  cypress-workspace\n' "$(sha_of "$dest/cypress-workspace")" > "$dest/cypress-workspace.sha256"
chmod 0644 "$dest/cypress-workspace.sha256"

# What was installed must still match the sums that sit beside it.
for dir in $dirs; do
    case $dir in
        windows-*) sums=cypress-workspace.exe.sha256 ;;
        *) sums=cypress-workspace.sha256 ;;
    esac
    (cd "$bin/$dir" && sha_check "$sums") || die "installed $dir does not match its checksum file"
done

# --- 3. notices: regenerate, then require them current; run their tests.
python3 -I workspace/scripts/notices.py
python3 -I workspace/scripts/notices.py --check || die "notices.py --check failed"
python3 -B workspace/scripts/test_notices.py || die "test_notices.py failed"

# --- 4. smoke test the Linux x86_64 binary through the launcher.
if [ "$(uname -s)-$(uname -m)" = Linux-x86_64 ]; then
    out=$(env -u DISPLAY -u WAYLAND_DISPLAY workspace/cypress-workspace --help 2>&1) \
        || die "smoke test: launcher --help failed: $out"
    case $out in *"CYPRESS Workspace"*) ;; *) die "smoke test: --help did not print 'CYPRESS Workspace'" ;; esac
    echo "smoke test passed: launcher --help prints 'CYPRESS Workspace'"
else
    echo "smoke test skipped: this host is $(uname -s)-$(uname -m), not Linux-x86_64"
fi

# --- 5. nothing but workspace/bin/ may have changed.
outside=$(git status --porcelain --untracked-files=all | sed 's/^...//' | grep -v '^workspace/bin/' || true)
[ -z "$outside" ] || die "changes outside workspace/bin/: $outside"

if [ -z "$(git status --porcelain --untracked-files=all -- "$bin")" ]; then
    echo "The installed binaries are identical to the committed ones: nothing to commit."
    exit 0
fi

# --- 6. provenance record.
{
    echo "CYPRESS Workspace committed binaries: provenance"
    echo "Written by workspace/scripts/ci-publish-binaries.sh; do not edit by hand."
    echo "source commit: $source_sha"
    echo "workflow run: $run_id"
    echo "run url: $run_url"
    echo "date (UTC): $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "SHA-256 of each binary:"
    for dir in $dirs; do
        case $dir in windows-*) f=cypress-workspace.exe ;; *) f=cypress-workspace ;; esac
        printf '%s  %s/%s\n' "$(sha_of "$bin/$dir/$f")" "$dir" "$f"
    done
} > "$bin/BUILT-FROM.txt"
chmod 0644 "$bin/BUILT-FROM.txt"

outside=$(git status --porcelain --untracked-files=all | sed 's/^...//' | grep -v '^workspace/bin/' || true)
[ -z "$outside" ] || die "changes outside workspace/bin/: $outside"
git add -A -- "$bin"
git diff --cached --stat
git status --short

if [ "$no_commit" -eq 1 ]; then
    echo "--no-commit: dry run complete; nothing was committed."
    exit 0
fi

# Last guard, on what is actually staged.
staged=$(git diff --cached --name-only)
bad=$(echo "$staged" | grep -v '^workspace/bin/' || true)
[ -z "$bad" ] || die "staged paths outside workspace/bin/: $bad"
short=$(printf '%s' "$source_sha" | cut -c1-7)
git -c user.name="${PUBLISH_COMMIT_NAME:-github-actions[bot]}" \
    -c user.email="${PUBLISH_COMMIT_EMAIL:-41898282+github-actions[bot]@users.noreply.github.com}" \
    commit -q -m "Workspace: refresh the committed binaries from CI run $run_id (source $short)"
git log -1 --stat --format='committed %h %s'
