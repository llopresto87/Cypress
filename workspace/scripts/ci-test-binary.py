#!/usr/bin/env python3
"""Print the path of the unit-test executable from `cargo test --no-run
--message-format=json` read on stdin. Used by the macOS CI job to re-run each
test in its own process when the whole suite aborts."""
import json
import sys

for line in sys.stdin:
    try:
        message = json.loads(line)
    except ValueError:
        continue
    if (
        message.get("reason") == "compiler-artifact"
        and message.get("profile", {}).get("test")
        and message.get("executable")
    ):
        path = message["executable"]
print(path)
