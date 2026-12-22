#!/bin/sh
# Real input on a private Xvfb, directly or via nested labwc. The binary
# never sees the desktop display, clipboard, home or configuration.
# Usage: test-clipboard-linux.sh /absolute/path/to/binary [x11|wayland]
set -eu
binary=$(realpath "${1:?pass the path to the built cypress-workspace binary}")
test -x "$binary"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cd "$tmp"
mkdir -m 700 home config runtime labrc
# Bash turns bracketed paste on at every prompt; the multiline tail tests the
# paste question, which asks in ordinary mode, so the shell is pinned to it.
printf 'set enable-bracketed-paste off\n' > inputrc
# The question exists only while the multiline-paste warning is on (off in a
# fresh profile, SPEC-0002 §6.5 W), so the profile is saved with it on.
(umask 077 && printf '{"version": 2, "projects": [], "appearance": {"confirm_multiline_paste": true}}\n' \
    > config/workspace.json)
mode=${2:-x11}
case "$mode" in
    x11) set -- ;;
    wayland) set -- dbus-run-session -- ;;
    *) echo "Expected x11 or wayland" >&2; exit 2 ;;
esac
# Xvfb 26 sizes its RandR output 1280x1024 whatever -screen says unless -crtcs
# sizes the CRTC; Openbox publishes that output as the work area FLTK fits the
# window to, and every click point below assumes 1440x900 (checked below).
crtcs=
if Xvfb -help 2>&1 | grep -q -- -crtcs; then crtcs=' -crtcs 1@1440x900'; fi
env -i HOME="$PWD/home" SHELL=/bin/bash INPUTRC="$PWD/inputrc" PATH="$PATH" LANG=C.UTF-8 \
    LD_LIBRARY_PATH="${LD_LIBRARY_PATH-}" XDG_DATA_DIRS="${XDG_DATA_DIRS:-/usr/share}" \
    XDG_RUNTIME_DIR="$PWD/runtime" CYPRESS_WORKSPACE_CONFIG_DIR="$PWD/config" \
    xvfb-run -a -s "-screen 0 1440x900x24$crtcs -nolisten tcp" "$@" python3 - "$binary" "$mode" <<'PY'
import os
from pathlib import Path
import shutil
import subprocess as sp
import sys
import time

assert os.environ["DISPLAY"] and not os.getenv("WAYLAND_DISPLAY")
home = Path.home()
wayland = sys.argv[2] == "wayland"
outer = dict(os.environ)
if wayland:
    write, read = ["wl-copy"], ["wl-paste", "--no-newline"]
elif shutil.which("xclip"):
    write = ["xclip", "-selection", "clipboard"]
    read = [*write, "-o"]
elif shutil.which("xsel"):
    write, read = ["xsel", "-b", "-i"], ["xsel", "-b", "-o"]
else:
    raise SystemExit("Install xclip or xsel for this test")


def x(*args):
    sp.run(["xdotool", *map(str, args)], env=outer, check=True, timeout=3)
    time.sleep(0.2)


def key(chord):
    x("key", "--clearmodifiers", chord)


def click(button, x_pos, y_pos):
    x("mousemove", x_pos, y_pos, "click", button)


def put(text):
    sp.run(write, input=text.encode(),
           stderr=sp.DEVNULL, check=True, timeout=3)
    time.sleep(0.1)


def expect_copy(text):
    actual = sp.check_output(read, timeout=3)
    assert actual.decode() == text, (actual, text)


def expect_file(name):
    for _ in range(25):
        if (home / name).exists() and (home / name).read_text().strip() == name:
            return
        time.sleep(0.04)
    raise AssertionError(f"Expected shell marker {name}")


def field_action(index):
    # At the bottom edge FLTK places this menu above the pointer.
    click(3, 367, 839)
    click(1, 394, 793 + 24 * index if wayland else 768 + 21 * index)


def exercise():
    key("ctrl+shift+t")  # no selected pane
    time.sleep(0.5)
    x("type", "--delay", "20", "echo ALPINE42")
    key("Return")
    y = 171 if wayland else 164
    put("old")
    x("mousemove", 300, y, "mousedown", 1, "mousemove", 371, y, "mouseup", 1)
    click(3, 350, y)
    click(1, 370, y + 12)
    expect_copy("ALPINE42")
    put("again")
    x("mousemove", 328, y, "click", "--repeat", 2, "--delay", 70, 1)
    key("ctrl+shift+c")
    expect_copy("ALPINE42")
    put("echo pasted > pasted")
    click(3, 680, 320)
    click(1, 710, 356)
    key("Return")
    expect_file("pasted")

    for chord in ["1", "9", "period", "F6"]:
        key("ctrl+shift+" + chord)
    put("echo retained > retained")
    key("shift+Insert")
    key("Return")
    expect_file("retained")
    click(1, 1329, 56 if wayland else 49)  # quick theme toggle
    put("echo theme > theme")
    key("shift+Insert")
    key("Return")
    expect_file("theme")

    key("ctrl+shift+F11")
    x("type", "tulip")
    key("ctrl+a")
    put("old")
    field_action(1)
    expect_copy("tulip")
    put("récolte")
    field_action(2)
    key("ctrl+a")
    key("ctrl+c")
    expect_copy("récolte")
    put("before-cut")
    field_action(0)
    expect_copy("récolte")
    x("type", "more")
    field_action(4)
    key("ctrl+c")
    expect_copy("more")
    key("Escape")

    put("echo accepted > accepted\necho next")
    key("shift+Insert")
    time.sleep(0.4)
    assert not (home / "accepted").exists()
    click(1, 1383, 879)
    key("Return")
    expect_file("accepted")
    key("ctrl+c")
    put("echo denied > denied\necho next")
    key("shift+Insert")
    key("Escape")
    key("Return")
    key("ctrl+c")
    assert not (home / "denied").exists()
    print(sys.argv[2], "terminal and field clipboard, shortcut focus and multiline checks passed")


if wayland:
    os.environ.update(WLR_BACKENDS="x11", WLR_RENDERER="pixman",
                      LIBGL_ALWAYS_SOFTWARE="true")
    command = ["labwc", "-C", str(Path("labrc").resolve())]
else:
    command = ["openbox"]
wm = sp.Popen(command, stdin=sp.DEVNULL, stdout=sp.DEVNULL, stderr=sp.DEVNULL)
try:
    time.sleep(0.5)
    assert wm.poll() is None
    if wayland:
        # xdotool drives only the outer window. There is no X display in
        # Workspace or the two independent Wayland clipboard clients.
        socket = Path(os.environ["XDG_RUNTIME_DIR"]) / "wayland-0"
        assert socket.is_socket(), "labwc did not create its private Wayland socket"
        windows = sp.check_output(["xdotool", "search", "--onlyvisible", "--name", ".*"])
        host = windows.splitlines()[-1].decode()
        x("windowsize", host, 1440, 900, "windowfocus", host, "mousemove", 240, 350)
        del os.environ["DISPLAY"]
        os.environ["WAYLAND_DISPLAY"] = socket.name
    else:
        area = sp.run(["xprop", "-root", "-notype", "_NET_WORKAREA"], capture_output=True,
                      text=True, timeout=3).stdout.partition("=")[2].split(",")[:4]
        assert [n.strip() for n in area] == ["0", "0", "1440", "900"], (
            f"the private display's work area is {area}, not 0,0,1440,900: Xvfb did not "
            "size its RandR output to the screen")
    app = sp.Popen([sys.argv[1]])
    try:
        time.sleep(1)
        assert app.poll() is None
        exercise()
        assert app.poll() is None
    finally:
        app.terminate()
        app.wait(timeout=5)
finally:
    wm.terminate()
    wm.wait(timeout=5)
PY
