#!/usr/bin/env python3
"""Do the Codex snippet paths resolve to the installed native skills?

Called by tests/test-full-install.sh for the saved snippet, which the test
compares to printed config. `EXPECT` is the absolute target path and argv[1]
is the config file.

The test is round-trip, not substring: a TOML basic string escapes a newline or
a tab, so grepping the file for the literal path asserted the absence of correct
escaping, and passed only because no fixture had ever contained one.
"""
import os
import sys
import tomllib
from pathlib import Path

with open(sys.argv[1], "rb") as file:
    doc = tomllib.load(file)

root = os.environ["EXPECT"]
prefix = root + "/.agents/skills/"
paths = {entry["path"] for entry in doc.get("skills", {}).get("config", [])}
if not paths:
    sys.exit("no skills.config entries in the snippet")
for path in sorted(paths):
    if not path.startswith(prefix):
        sys.exit(f"path does not round-trip: {path!r} does not start with {prefix!r}")
    parts = path[len(prefix):].split("/")
    if len(parts) != 2 or parts[0] in ("", ".", "..") or parts[1] != "SKILL.md":
        sys.exit(f"path does not match the native skill layout: {path!r}")
    if not Path(path).is_file():
        sys.exit(f"path does not name an installed native skill: {path!r}")
for name in ("context-router", "validate-knowledge"):
    if f"{prefix}{name}/SKILL.md" not in paths:
        sys.exit(f"missing {name} skills.config entry")
