#!/bin/sh
# Black-box scenarios of SPEC-0002 on a private Xvfb (workspace/tests/ui).
# Usage: test-ui-linux.sh [--jobs 2] /absolute/path/to/cypress-workspace [scenario ...]
#   scenario: smoke, a module of workspace/tests/ui (test_keyboard,
#   planted_keyboard_oracle) or a dotted test name; none runs every test*.py.
#   --jobs 2 runs the scenarios as two halves at once, split by module (HALF2
#   below), each on its own private displays; each half's report is printed
#   under its name when it ends, and the run fails if either half fails.
# The binary never sees the desktop display, clipboard, keyboard, home or
# configuration: a desktop variable stops this script before it starts any
# process, each driver runs under env -i with HOME, XDG_* and the Workspace
# config in its own 0700 scratch directory, and every child it starts is
# stopped by its recorded PID, never by a name; a half's teardown reads only
# its own PID ledger. Every scratch is removed on every exit path.
set -eu

# Shell builtins only before this check: a refusal starts no process.
if [ -n "${WAYLAND_DISPLAY+x}" ] || [ -n "${DISPLAY+x}" ]; then
    echo "test-ui-linux: refusing to run with WAYLAND_DISPLAY or DISPLAY set;" \
        "the scenarios use only the private display the driver starts." \
        "Run it as: env -u WAYLAND_DISPLAY -u DISPLAY $0 ..." >&2
    exit 2
fi
usage="Usage: $0 [--jobs 2] /absolute/path/to/cypress-workspace [scenario ...]"
jobs=1
if [ "${1-}" = --jobs ]; then
    [ "${2-}" = 2 ] || { echo "$usage" >&2; exit 2; }
    jobs=2
    shift 2
fi
case "${1-}" in
    /*) ;;
    *) echo "$usage" >&2; exit 2 ;;
esac
binary=$1
shift
[ -f "$binary" ] && [ -x "$binary" ] || { echo "Not an executable file: $binary" >&2; exit 2; }

here=$(CDPATH= cd -- "$(dirname -- "$0")/../tests/ui" && pwd -P)
python=$(python3 -c 'import sys; print(sys.executable)')
# The committed Linux binary may need its bundled X libraries, offered by the
# launcher's rule (workspace/cypress-workspace): only when some library does not
# resolve, or unconditionally without ldd. ldd resolves in the environment the
# driver gives the binary, not this shell's.
libs=${LD_LIBRARY_PATH-}
if [ -d "$(dirname -- "$binary")/lib" ]; then
    if ! command -v ldd >/dev/null 2>&1 \
        || env -i PATH="$PATH" LD_LIBRARY_PATH="$libs" ldd "$binary" 2>/dev/null | grep -q 'not found'; then
        libs="$(dirname -- "$binary")/lib${libs:+:$libs}"
    fi
fi

# The second half's modules, a fixed list; every other module, smoke, and a
# dotted name of a module not listed run in the first. Balanced by each module's
# time run alone on one display (release build of 74551d3, 2026-12-18):
#   half 1: test_keyboard 583 s, test_relocate 29, and test_pane_bar (since)
#   half 2: test_paste 294 s, test_console_controls 173, test_chords 159,
#           test_panels_and_window 46, test_selection 19: 691 s;
#           test_osc52 about 190 s (SPEC-0002 §10 Cost)
# Re-balance from the "Ran N tests in" line of each half's report.
HALF2=" test_paste test_console_controls test_chords test_panels_and_window test_selection test_osc52 "

# The halves' scratch directories and driver PIDs, set as each starts; a PID is
# cleared once waited on, because it is no longer ours to signal.
dir1= pid1= dir2= pid2=
cleanup() {
    status=$?
    trap - EXIT INT TERM HUP
    for pid in $pid1 $pid2; do
        kill -TERM "$pid" 2>/dev/null || :
    done
    for pid in $pid1 $pid2; do
        wait "$pid" 2>/dev/null || :
    done
    for n in 1 2; do
        eval "dir=\$dir$n"
        [ -n "$dir" ] || continue
        # An interrupted half's report has not been printed yet.
        [ ! -f "$dir/report" ] || { report "$n" interrupted; cat -- "$dir/report"; }
        # The driver stops its own children; this covers a driver that was killed.
        "$python" -s "$here/driver.py" reap "$dir/pids" || status=1
        rm -rf -- "$dir"
    done
    exit "$status"
}
# report N HOW: the header a half's report is printed under.
report() {
    echo "===== half $1:$(eval "echo \$names$1") ($2) ====="
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

# drive SCRATCH SCENARIO...: one driver in the background, waited on, so a
# signal reaches cleanup at once; its PID is $!.
drive() {
    scratch=$1
    shift
    env -i HOME="$scratch" PATH="$PATH" LANG=C.UTF-8 LD_LIBRARY_PATH="$libs" \
        XDG_DATA_DIRS="${XDG_DATA_DIRS:-/usr/share}" \
        CYPRESS_UI_SCRATCH="$scratch" CYPRESS_UI_BINARY="$binary" \
        "$python" -s "$here/driver.py" run "$@" &
}

status=0
if [ "$jobs" = 1 ]; then
    dir1=$(mktemp -d)       # mode 0700
    drive "$dir1" "$@"
    pid1=$!
    wait "$pid1" || status=$?
    pid1=
    exit "$status"
fi

# --jobs 2: each scenario runs in its module's half.
[ "$#" -gt 0 ] || set -- $(cd "$here" && for f in test*.py; do echo "${f%.py}"; done)
names1= names2=
for name in "$@"; do
    case "$HALF2" in
        *" ${name%%.*} "*) names2="$names2 $name" ;;
        *) names1="$names1 $name" ;;
    esac
done
started=$(date +%s)
set -f      # the names are split on blanks, never globbed
if [ -n "$names1" ]; then
    dir1=$(mktemp -d)
    drive "$dir1" $names1 >"$dir1/report" 2>&1
    pid1=$!
fi
if [ -n "$names2" ]; then
    dir2=$(mktemp -d)
    drive "$dir2" $names2 >"$dir2/report" 2>&1
    pid2=$!
fi
set +f
# half N: wait for it, then print its report under its name.
for n in 1 2; do
    eval "dir=\$dir$n pid=\$pid$n"
    [ -n "$pid" ] || continue
    code=0
    wait "$pid" || code=$?
    eval "pid$n="
    report "$n" "exit $code"
    cat -- "$dir/report"
    rm -f -- "$dir/report"
    [ "$code" = 0 ] || status=1
done
echo "test-ui-linux: --jobs 2 wall time $(( $(date +%s) - started ))s"
exit "$status"
