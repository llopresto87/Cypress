#!/bin/sh
# Run only the unit tests of the modules that changed (default: since origin/gui_beta),
# or of the modules named on the command line. The full suite runs once, before a push:
#   workspace/scripts/test-changed.sh              # modules changed since origin/gui_beta
#   workspace/scripts/test-changed.sh settings     # tests whose path contains "settings"
#   workspace/scripts/test-changed.sh --full       # everything (once, before pushing)
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
native="$here/experiments/terminal-stack"
cd "$native"
if [ "${1:-}" = "--full" ]; then
    exec cargo test --offline --locked
fi
if [ "$#" -gt 0 ]; then
    filters="$*"
else
    base=${TEST_BASE:-origin/gui_beta}
    filters=$(git diff --name-only "$base" -- . | sed -n 's#^workspace/experiments/terminal-stack/src/##p' \
        | sed 's#\.rs$##; s#/mod$##; s#/#::#g' | sort -u | tr '\n' ' ')
fi
if [ -z "${filters# }" ]; then
    echo "No changed source modules; nothing to test." >&2
    exit 0
fi
echo "tests matching: $filters" >&2
# shellcheck disable=SC2086
exec cargo test --offline --locked -- $filters
