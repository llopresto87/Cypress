#!/bin/sh
# Black-box scenarios of SPEC-0002 on a private Xvfb (workspace/tests/ui).
# Usage: test-ui-linux.sh /absolute/path/to/cypress-workspace [scenario ...]
#   scenario: smoke, a module of workspace/tests/ui (test_keyboard,
#   planted_keyboard_oracle) or a dotted test name; none runs every test*.py.
# The binary never sees the desktop display, clipboard, keyboard, home or
# configuration: a desktop variable stops this script before it starts any
# process, the driver runs under env -i with HOME, XDG_* and the Workspace
# config in a 0700 scratch directory, and every child it starts is stopped by
# its recorded PID, never by a name. The scratch is removed on every exit path.
set -eu

# Shell builtins only before this check: a refusal starts no process.
if [ -n "${WAYLAND_DISPLAY+x}" ] || [ -n "${DISPLAY+x}" ]; then
    echo "test-ui-linux: refusing to run with WAYLAND_DISPLAY or DISPLAY set;" \
        "the scenarios use only the private display the driver starts." \
        "Run it as: env -u WAYLAND_DISPLAY -u DISPLAY $0 ..." >&2
    exit 2
fi
case "${1-}" in
    /*) ;;
    *) echo "Usage: $0 /absolute/path/to/cypress-workspace [scenario ...]" >&2; exit 2 ;;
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

tmp=$(mktemp -d)        # mode 0700
child=
cleanup() {
    status=$?
    trap - EXIT INT TERM HUP
    if [ -n "$child" ]; then
        kill -TERM "$child" 2>/dev/null || :
        wait "$child" 2>/dev/null || :
    fi
    # The driver stops its own children; this covers a driver that was killed.
    "$python" -s "$here/driver.py" reap "$tmp/pids" || status=1
    rm -rf -- "$tmp"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

# In the background and waited on, so a signal reaches cleanup at once.
env -i HOME="$tmp" PATH="$PATH" LANG=C.UTF-8 LD_LIBRARY_PATH="$libs" \
    XDG_DATA_DIRS="${XDG_DATA_DIRS:-/usr/share}" \
    CYPRESS_UI_SCRATCH="$tmp" CYPRESS_UI_BINARY="$binary" \
    "$python" -s "$here/driver.py" run "$@" &
child=$!
status=0
wait "$child" || status=$?
child=          # reaped: its PID is no longer ours to signal
exit "$status"
