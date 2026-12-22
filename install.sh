#!/usr/bin/env bash
# install.sh — CYPRESS installer
#
# Usage:
#   install.sh <tool> [--project-dir PATH] [--symlink|--copy] [--force]
#                     [--print-config]
#                     [--environment-class ephemeral-test|staging|real-production|mixed]
#                     [--commit-attribution none|<trailer>] [--deliverable-language <bcp47>]
#                     [--comment-language <bcp47>] [--legal-corpus yes|no]
#                     [--legal-jurisdiction <iso-3166-1-alpha-2>]
#                     [--expertise propose|<corpus-id>[,<corpus-id>...]]
#                     [--kernel-mode replace|compose]
#
# <tool> is one of:
#   claude-code        — Drop CLAUDE.md + .claude/ into the project.
#   opencode           — OpenCode 2 only. Drop AGENTS.md + .opencode/ + opencode.json.
#                         (one config file; the host auto-discovers
#                          .opencode/{agents,commands,skills,plugins}/ by convention;
#                          each agent is rendered in the host's native form, its
#                          model from docs/graph/models.md; the hook cores and the
#                          plugin envelope go under .opencode/hooks/ and plugins/)
#   codex              — AGENTS.md, native .codex/agents/*.toml, project hooks
#                         and .agents/skills/. Trust is owner-controlled.
#   github-copilot     — DEPRECATED (frozen, ADR-0009). Generate .github/ from
#                         sources (transformed; not symlinked).
#   prime-agent        — Drop AGENTS.md + .prime/agent/ (skills, prompts, agents,
#                         the hook core and its two extensions, settings).
#   all                — Run claude-code, opencode, prime-agent and codex.
#                         Name github-copilot as well for the frozen adapter.
#
# Hosts sit in three support tiers (docs/decisions/adr-0009-host-support-tiers.md;
# opencode's row superseded by adr-0033: first-class, OpenCode 2 only):
# first-class claude-code, opencode, prime-agent, codex; supported none; frozen
# github-copilot. A frozen host still installs when named and prints a
# DEPRECATED notice on stderr.
#
# Options:
#   --project-dir PATH   Target project directory (default: $PWD).
#   --symlink            Symlink files into the project (opt-in; edits to a
#                         placed file write back into the seed).
#   --copy               Copy files into the project (default; keeps the seed
#                         isolated from project edits).
#   --force              Replace differing target files without the per-file
#                        backup warning. The backup itself is always made.
#   --environment-class, --commit-attribution, --deliverable-language,
#   --comment-language   The four plant facts (docs/graph/_schema.md §"The
#                        plant: block"), the owner's explicit choices. Each fills
#                        its placeholder in docs/graph/index.md; a value the plant
#                        already declares is never overwritten. Unset facts are
#                        named as a NEXT STEP.
#   --legal-corpus yes|no  Whether this plant carries the seed's legal-corpus/,
#                        placed WHOLE under docs/graph/legal/corpus/. It is a
#                        reference wiki, not a reading list: `yes` brings every
#                        page, `no` brings none, and there is no third option —
#                        an agent that can only refuse without a corpus must not
#                        also be given a pre-filtered one. Which instruments bear
#                        on this project is an INSTRUCTION to agent.legal,
#                        recorded in docs/graph/legal/index.md and revised as the
#                        project evolves — never an import filter. Unset is named
#                        as a NEXT STEP and nothing is placed.
#   --legal-jurisdiction <cc>  Which national law this plant is established
#                        under, as a two-letter country code. The corpus's EU
#                        and international layers are jurisdiction-neutral and
#                        always come with it; its NATIONAL layer is only as wide
#                        as what has been ingested (today: Italy). Naming a code
#                        the corpus does not carry is not an error — it records
#                        the gap so a research-scout ingest can close it, because
#                        another country's statute is retrieved, never assumed
#                        from a neighbouring one.
#   --expertise propose  Print the library-corpus/, skill-corpus/ and
#                        tool-corpus/ pages this project's manifests match
#                        (tools/corpus-match.py, run from the seed), one line
#                        per page with the manifest entry that matched. Writes
#                        nothing and installs nothing.
#   --expertise <id>[,<id>...]  Place exactly these corpus pages, each id the
#                        page's seed path without `.md` (for example
#                        library-corpus/npm/rxjs): library pages at
#                        docs/graph/libraries/<name>.md and tool pages at
#                        docs/graph/tools/<name>.md under a provenance line, a
#                        skill page, stack-keyed (skill-corpus/<key>/<name>)
#                        or generic (skill-corpus/<name>), as the node
#                        docs/graph/skills/<name>.md with `origin:
#                        corpus@<seed version>`. The list is recorded in
#                        .cypress/seed.json (`expertise`); every later install
#                        refreshes the recorded pages nobody edited and names
#                        each page it leaves alone for graft Phase 4.
#   --kernel-mode compose  Keep the plant's own AGENTS.md as its instruction
#                        hub: it is never written, CLAUDE.md imports it on its
#                        first line and then carries the seed kernel. The cost:
#                        a host that reads only AGENTS.md (opencode, Prime
#                        Agent, Codex, Copilot) never sees the seed kernel.
#                        Recorded in .cypress/seed.json (`kernel_mode`) and kept
#                        by every later install; `--kernel-mode replace`, the
#                        default, returns to one shared kernel body, filing the
#                        hub's rules for migration.
#   --prompt-cache-ttl 1h  With `claude-code`: write `"promptCacheTtl": "1h"`
#                        into .claude/settings.json, so the lead session's
#                        prompt cache lives an hour (Claude Code v2.1.242 or
#                        later; integrations/claude-code/README.md says when it
#                        pays). Recorded in .cypress/seed.json
#                        (`prompt_cache_ttl`) and kept by every later install;
#                        `--prompt-cache-ttl default` removes it. Without it the
#                        install writes no cache setting.
#   --keep-diverged      For a graft's apply: leave as the plant's each
#                        seed-owned file the plant edited that
#                        tools/graft-ledger.py classes KEEP-PLANT or MERGE
#                        (a file the plant deleted is placed again). Needs
#                        the ledger's base; without one the run stops before
#                        writing anything.
#   --recompose-agents   With claude-code, opencode and/or codex, rewrite only
#                        their agent and skill projections (and Claude style)
#                        from the graph on disk. No graph changes.
#   --print-config       For codex, also print optional skill TOML on stdout.
#   --check              Verify the generated views are in sync; write
#                         nothing; exit non-zero if stale (CI drift gate). It
#                         checks Claude Code and Codex projections, the
#                         `github-copilot` .github/ views, and the
#                         `opencode` agent projections of a plant whose record
#                         carries opencode, model: lines included. It runs
#                         each wired context hook once, on the interpreter
#                         the hook names, and names each agent
#                         or skill in a harness directory with no graph home
#                         (RETIRED, ORPHAN), and each origin: seed protocol or
#                         method node whose seed file is gone (RETIRED),
#                         deleting nothing. It names each
#                         recorded expertise page that is missing or stale.
#   -h, --help           Show this help.
#
# The last step runs the placed docs/graph/source-index.py build and prints its report (advice).
#
# Python: every placed script and every wired hook runs on the seed's Python floor
# (PYTHON_FLOOR below). The installer runs on `python3` when it is at the floor,
# else on the first python3.<n> at or above it on PATH, and writes that name
# into each hook command; with none on PATH it refuses before writing anything.
#
# The seed system's source files are not modified. The installer
# copies them by default so project edits never write back into the
# seed; --symlink instead links to them (edits then propagate both
# ways). To uninstall, delete the dropped files and directories from
# the project.

set -euo pipefail

SEED_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$PWD"
LINK_MODE="copy"   # copy by default; --symlink opts into live seed links
FORCE=0
PRINT_CONFIG=0
CHECK=0
TOOLS=()
# D2 state (see place_file and place_graph_machinery below): TRACK_RECREATION
# is armed only while place_graph_machinery is placing seed-owned graph nodes;
# PRIOR_INSTALL is snapshotted once, before this run writes anything, from the
# one reliable signal that a plant carried the seed before this run —
# .cypress/seed.json already on disk. Together they tell "this destination did
# not exist" apart from "this plant never had it" (silence — a fresh install)
# vs. "this plant had it and lost it" (worth naming).
TRACK_RECREATION=0
PRIOR_INSTALL=0
RECREATED_NODES=()
# --keep-diverged: KEPT_PATHS holds "<CLASS> <path>" lines, one per file the
# plant edited that graft-ledger classes KEEP-PLANT or MERGE; place_file leaves
# each as it is (keep_diverged_paths).
KEEP_DIVERGED=0
KEPT_PATHS=""
# Every backup this run made (place_file, place_kernel's sibling, the retired
# Copilot hooks), for the closing list report_backups prints (SPEC-0001
# BACKUPS_LISTED_BY_DATE).
BACKUPS_MADE=()

# --- helpers ---------------------------------------------------------

die() { printf "ERROR: %s\n" "$*" >&2; exit 1; }
log() { printf "[seed] %s\n" "$*"; }
warn() { printf "[seed] WARNING: %s\n" "$*" >&2; }
# deprecated TOOL — the one notice a frozen host's install carries. On stderr,
# like warn, so `codex --print-config` keeps a stdout a user can paste.
deprecated() {
    printf "[seed] DEPRECATED: %s is a frozen host (docs/decisions/adr-0009-host-support-tiers.md). It still installs and gets no new features.\n" "$1" >&2
}

# --- the Python floor --------------------------------------------------------
# Every script this installer places and every hook it wires runs on one
# declared minimum Python. The value's one home is SPEC-0005 §5 "Compatibility";
# this is the copy the installer resolves interpreters by, and
# tests/test-tool-help.sh holds the two equal and runs every shipped script on
# an interpreter at the floor.
#
# The floor is above what some systems ship as `python3` (stock macOS has 3.9),
# so the name `python3` alone proves nothing. resolve_python takes `python3`
# when it is at the floor, else the first `python3.<n>` on PATH at or above it,
# and the installer runs its own embedded Python on that interpreter
# (run_python) and writes its NAME into every hook command it wires
# (place_hook), so a session's hooks run where the install ran. A bare command
# name, never an absolute path: the hook configs are shared with the team, and
# a path from one machine is wrong on the next. With none on PATH the install
# refuses before the first write (SPEC-0001 NO_INTERPRETER_AT_THE_FLOOR).
PYTHON_FLOOR="3.14"
PYTHON=""
# -S skips the site import (~40% of interpreter start-up): the seed's Python is
# standard-library only, and an install starts it a few dozen times.
run_python() { "$PYTHON" -S "$@"; }
resolve_python() {
    local major="${PYTHON_FLOOR%%.*}" minor="${PYTHON_FLOOR#*.}" n=0 cand
    local cands="python3"
    while [[ $n -lt 10 ]]; do cands+=" python$major.$((minor + n))"; n=$((n + 1)); done
    for cand in $cands; do
        command -v "$cand" >/dev/null 2>&1 || continue
        "$cand" -S -c "import sys; sys.exit(0 if sys.version_info >= ($major, $minor) else 1)" \
            >/dev/null 2>&1 || continue
        PYTHON="$cand"
        return 0
    done
    die "no Python $PYTHON_FLOOR or newer on PATH (as python3 or python$PYTHON_FLOOR); install one, put it on PATH and re-run. Nothing has been written."
}

# One scratch directory for the whole run, reclaimed on every exit path.
# Generated content is built HERE and then placed, so a destination is never
# a half-written file: generation either completes and replaces, or fails and
# leaves the previous body untouched.
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
# stage NAME — print a scratch path for generated content named NAME.
stage() { mkdir -p "$STAGE/$(dirname "$1")"; printf '%s\n' "$STAGE/$1"; }

# log_registration_notice AGENT_DIR
# When a host sees an agent file written mid-session is host-dependent. Claude
# Code uses a file added to an agent directory it already watches for the next
# delegation, but not the first file in a directory that is new in that
# session, and a first install creates that directory; other hosts are not
# recorded. So the session that ran this installer may not spawn the roster by
# name: the "installed but not spawnable" trap that stalls a first growth. One
# home for the rule: core/method/delegation-bounds.md, fact
# delegation.harness-registration; this is only its install-time notice.
log_registration_notice() {
    local agent_dir="$1"
    log ""
    log "NEXT STEP — placed, but the session that ran this installer may not"
    log "  spawn the roster in $agent_dir by name yet: whether a host sees an"
    log "  agent directory written mid-session is host-dependent, and a first"
    log "  install creates it. On a first install, before running grow/graft or"
    log "  dispatching a specialist by name, start a NEW agent session rooted at:"
    log "    $PROJECT_DIR"
    log "  (the plant — never the seed directory). The preflight that checks"
    log "  registration, and the role-emulation fallback when a restart is"
    log "  impossible, are in docs/graph/method/delegation-bounds.md"
    log "  (delegation.harness-registration)."
}

# stamp_field STAMP KEY — read one scalar string field out of an existing stamp.
#
# Through a JSON parser, not a regex. This used to be a `sed` capture, and the
# JSON parser further down was only ever a validity ORACLE — it asked whether
# the file parsed and then read every value with the regex anyway. Three shapes
# defeated that, all of them silent, all verified: a zero-byte stamp (the exact
# outcome of the interrupted truncate-in-place write that `place_state` exists
# to prevent), a stamp of garbage, and a stamp that is VALID JSON with a wrong
# type (`"tools": ["claude-code"]`, `"legal_corpus": true`). In each case the
# regex returned empty, empty read as "never set", and a recorded `yes` became
# `undecided` over a corpus still on disk.
#
# A missing stamp is silence and returns empty. A stamp that EXISTS and cannot
# be read is refused by preflight_state_record() before any byte is written, so
# this function is only ever reached with a stamp it can read.
stamp_field() {
    # Not through a link. A symlinked stamp's referent is a file outside the
    # target that this plant does not own; `place_state` replaces the link
    # OBJECT by rename, so the referent is never written — but reading it would
    # let an outside file decide what this plant's record says.
    [[ -f "$1" && ! -L "$1" ]] || return 0
    STAMP_PATH="$1" STAMP_KEY="$2" run_python - <<'PYEOF' 2>/dev/null || true
import json, os, sys
try:
    with open(os.environ["STAMP_PATH"], encoding="utf-8") as fh:
        data = json.load(fh)
except Exception:
    sys.exit(0)
if not isinstance(data, dict):
    sys.exit(0)
value = data.get(os.environ["STAMP_KEY"])
if isinstance(value, str):
    sys.stdout.write(value)
PYEOF
}

# preflight_state_record — refuse an unreadable record BEFORE the first write.
#
# An unreadable record is not a fresh plant. The previous guard ran inside
# write_seed_stamp, i.e. after the entire install, and said "Nothing has been
# written" while a complete adapter sat on disk; and it keyed the refusal on
# whether certain key NAMES survived in the raw bytes, so corruption that
# destroyed the names took the "records no owner decisions" path and reset them.
# Here the question is only: does a stamp exist, and can every field this
# installer will read be read? If not, nothing happens at all.
preflight_state_record() {
    local stamp="$PROJECT_DIR/.cypress/seed.json"
    # A link is not this plant's record: `place_state` replaces the link object
    # by rename and the referent outside the target is left alone, which is the
    # contract test-install-placement.sh's M2 pins. Judging its content here
    # would refuse an install because of a file the plant does not own.
    [[ -f "$stamp" && ! -L "$stamp" ]] || return 0
    local problem
    problem="$(STAMP_PATH="$stamp" run_python - <<'PYEOF'
import json, os
path = os.environ["STAMP_PATH"]
try:
    with open(path, encoding="utf-8") as fh:
        raw = fh.read()
except OSError as exc:
    print(f"cannot be read ({exc.strerror})")
    raise SystemExit(0)
except UnicodeDecodeError as exc:
    print(f"is not UTF-8 text (byte {exc.start}: {exc.reason})")
    raise SystemExit(0)
if not raw.strip():
    print("is empty — the shape an interrupted write leaves behind")
    raise SystemExit(0)
try:
    data = json.loads(raw)
except ValueError as exc:
    print(f"is not valid JSON ({exc})")
    raise SystemExit(0)
if not isinstance(data, dict):
    # Readable JSON that is not one object records no decision this installer
    # can read, so it is not refused here: write_seed_stamp moves it aside to a
    # backup and writes a stamp of the keys this run states (SPEC-0001
    # STAMP_NOT_AN_OBJECT). Only a stamp that cannot be parsed at all, or whose
    # owned keys have the wrong type, is refused.
    raise SystemExit(0)
for key in ("seed", "version", "tools", "legal_corpus", "legal_jurisdiction",
            "installed_at", "installed_from", "kernel_mode", "prompt_cache_ttl"):
    if key in data and not isinstance(data[key], str):
        print(f"records {key!r} as a JSON {type(data[key]).__name__}, "
              f"not a string")
        raise SystemExit(0)
PYEOF
)"
    [[ -z "$problem" ]] && return 0
    die "refusing to install: .cypress/seed.json $problem.

  This file is the plant's record of decisions its owner made — which adapters
  are installed, whether the legal corpus is carried, under which jurisdiction.
  Re-deriving those from this run would overwrite what it records with this
  run's defaults, and a record that cannot be read is not a record that says
  nothing.

  Repair the file, or delete it and re-state the decisions with their flags
  (--legal-corpus, --legal-jurisdiction). Nothing has been written."
}

# link_count PATH — how many names point at this inode, portably.
#
# `stat -c %h` is GNU; macOS ships BSD stat, where the spelling is `stat -f %l`,
# and this ran with `|| echo 1` — so on the platform the CI matrix declares, the
# hardlink guard below silently answered "not a hardlink" for every file. The
# guard exists because `cat >` and `>>` write the INODE: a note hardlinked to a
# file outside the target had the migration ledger appended into that outside
# file, at exit 0, and `-L` is false for a hardlink.
link_count() {
    stat -c %h "$1" 2>/dev/null || stat -f %l "$1" 2>/dev/null || echo 1
}

# ensure_dir PATH
# `mkdir -p` for a destination directory, with this tool's own error instead of
# the shell's. preflight_destinations() refuses the common shapes before any
# write, but it works from a hand-written list of directories per adapter, and a
# list like that is incomplete by construction: it missed `.github/hooks` on the
# release that introduced it, and it does not enumerate the per-skill
# leaves under `.claude/skills/`. So the preflight is the early warning, and
# this is the floor underneath it — whatever the list forgets still fails with a
# named path and a reason rather than a raw `mkdir: Not a directory` from three
# frames deep inside place_tree.
ensure_dir() {
    local d="$1"
    if [[ -d "$d" ]]; then
        # Existing is not the same as usable. Returning here on existence alone
        # let a read-only SUBDIRECTORY through — preflight only checks that
        # PROJECT_DIR itself is writable — and the install then died several
        # placements later on a raw `cp: Permission denied`, leaving a target
        # with a kernel and half a graph. The point of this helper is that a
        # blocked destination is this tool's error, at any depth.
        [[ -w "$d" ]] || die "cannot write into $d: the directory exists but is
  not writable. Fix its permissions and re-run. (Nothing further was written.)"
        return 0
    fi
    mkdir -p "$d" 2>/dev/null && return 0
    if [[ -e "$d" || -L "$d" ]]; then
        die "cannot create $d: a non-directory already exists there.
  Remove or rename it and re-run. (The install stopped here; what was written
  before this point is listed above.)"
    fi
    die "cannot create $d (permission denied, or a parent is not a directory)."
}

# place_file SOURCE DEST
# THE canonical destination writer. Every byte this installer puts into a
# target passes through here, so the safety properties are properties of the
# installer rather than of whichever call site remembered them:
#   - an already-correct destination is left alone (no churn, no backup)
#   - a divergent destination is backed up to a timestamped sibling FIRST
#   - the backup is taken with `mv`, which moves the LINK OBJECT: a
#     destination symlinked at a file outside the target is replaced, never
#     followed
#   - --symlink is honoured uniformly
#
# CONTAINMENT, and the scope of that third bullet. "An install cannot modify
# anything outside PROJECT_DIR" is a property of the WHOLE installer, and the
# `mv` argument above establishes it for `place_file` alone. It was stated here
# as if it covered everything, and three writers reached the filesystem past it
# — each found by review, each reproduced before it was closed, each now pinned
# by M10 in tests/test-install-placement.sh. Every write site was then swept,
# and this is the complete account of why each is contained:
#   place_file             `mv` moves the link object                (bullet 3)
#   place_generated        calls place_file
#   place_tree             calls place_file
#   place_state            writes a temp file, then `mv -f` over the dest
#   place_if_missing       returns early on `-e` OR `-L`; never replaces
#   place_kernel           `rm -f "$other"` runs before the `cp` fallback, so
#                          there is no link left to follow
#   record_instruction_migration   moves a symlink at the note path aside as a
#                          `.bak-` first; `! -e` alone was FALSE for a dangling
#                          link and `cat >` followed it                [M10 (1)]
#   preflight_destinations refuses a destination directory whose symlink
#                          resolves outside the target; `( -e || -L ) && ! -d`
#                          waved a symlink-to-a-directory through      [M10 (2)]
#   fill_plant_facts       refuses to write the plant facts through an
#                          index.md symlink leaving the target; it rewrites in
#                          place, being the one destination not reached through
#                          place_file, and write_text() follows a link [M10 (4)]
#   the generated-view python blocks   write to a staged temp path, never to a
#                          destination
# A link that stays INSIDE the target keeps working throughout: the rule is
# about leaving the target, not about links. Adding a writer means adding a row
# here and a case to M10, or the claim above quietly stops being true again.
# Until 7.16.0 seventeen destinations reached the filesystem directly through
# `cp`, `cat >`, `sed >` and Python `open(..., "w")` — 86 files in an
# `install.sh all`. Each one silently destroyed plant edits, left no backup
# for graft-audit to classify, wrote through destination symlinks, and ignored
# --symlink. The second path is removed rather than guarded; place_generated
# below is how generated content reaches this same writer.
# bak_path DEST — a backup path that cannot collide with an existing one.
#
# `${dest}.bak-$(date +%Y%m%d-%H%M%S)` is unique only to the SECOND, and `mv`
# clobbers. Two replacements of one destination inside one second therefore left
# ONE backup holding the second body, with the first silently destroyed —
# verified: BODY-ONE unrecoverable, exit 0, no warning, against a contract whose
# only stated exception is .cypress/seed.json. M7 never replaces a destination
# twice inside a second, so the suite stayed green.
#
# The suffix stays all-digits because tools/graft-audit.py parses
# `\.bak-(\d{8})-\d+$`; a `-2` suffix would make every backup unclassifiable.
# Local time throughout, matching place_file and place_kernel: the note writers
# used `date -u`, so one install could stamp two different dates and
# graft-audit's single `--date` would audit only one of them.
bak_path() {
    local dest="$1" base cand n
    base="${dest}.bak-$(date +%Y%m%d-%H%M%S)"
    if [[ ! -e "$base" && ! -L "$base" ]]; then
        printf '%s' "$base"
        return 0
    fi
    n=1
    while [[ $n -lt 100 ]]; do
        cand="$(printf '%s%02d' "$base" "$n")"
        if [[ ! -e "$cand" && ! -L "$cand" ]]; then
            printf '%s' "$cand"
            return 0
        fi
        n=$((n + 1))
    done
    die "cannot find a free backup name for $dest after 100 attempts"
}

# kept_class <dest>: print the --keep-diverged class (KEEP-PLANT or MERGE) of
# a destination this run leaves as the plant's, and succeed; fail otherwise.
kept_class() {
    [[ -n "$KEPT_PATHS" ]] || return 1
    local line rel="${1#"$PROJECT_DIR"/}"
    while IFS= read -r line; do
        if [[ "${line#* }" == "$rel" ]]; then
            printf '%s' "${line%% *}"
            return 0
        fi
    done <<<"$KEPT_PATHS"
    return 1
}

place_file() {
    local src="$1" dest="$2"
    [[ -e "$src" ]] || die "missing source: $src"
    local kept
    if kept="$(kept_class "$dest")"; then
        log "  kept the plant's ${dest#"$PROJECT_DIR"/} ($kept, --keep-diverged)"
        return 0
    fi
    # ${dest%/*} is dirname without a subshell: this runs once per placed file
    if [[ "$dest" == */* ]]; then ensure_dir "${dest%/*}"; else ensure_dir .; fi
    # Captured BEFORE the backup branch below can move dest out of the way —
    # this is the one bit place_graph_machinery needs afterward to tell a
    # RE-creation (dest was absent) from an in-place fast-forward (dest was
    # present). See the tracking block after the write, and D2 in CHANGELOG.
    local pre_existing=0
    [[ -e "$dest" || -L "$dest" ]] && pre_existing=1
    if [[ -e "$dest" || -L "$dest" ]]; then
        # an already-correct destination needs no backup and no rewrite:
        # backing up byte-identical files buries the graft-audit signal
        # under hundreds of no-op .bak entries on every re-run
        case "$LINK_MODE" in
            copy)    [[ -f "$dest" && ! -L "$dest" ]] && cmp -s "$src" "$dest" && return 0 ;;
            symlink) [[ -L "$dest" && "$(readlink "$dest")" == "$src" ]] && return 0 ;;
        esac
        # --force suppresses the per-file WARNING below, never the backup:
        # graft Phase 7's safety net is this backup, and the customization
        # audit reads it. Destroying a replaced file leaves a graft with
        # nothing to audit and no way back. (Nothing here ever prompted; the
        # help text said "without prompting" for a prompt that never existed,
        # which is how "--force means no backup" became folklore and then got
        # implemented that way in place_kernel's sibling branch.)
        local bak; bak="$(bak_path "$dest")"
        mv "$dest" "$bak"
        BACKUPS_MADE+=("$bak")
        [[ $FORCE -eq 1 ]] || warn "backed up existing $dest -> $bak"
    fi
    case "$LINK_MODE" in
        symlink) ln -s "$src" "$dest" ;;
        copy)    cp "$src" "$dest" ;;
        *)       die "unknown link mode: $LINK_MODE" ;;
    esac
    # D2 — SILENT RESTORE. A seed-owned graph node (protocol/skill/agent/
    # method) that did not exist and gets placed here is either this plant's
    # first install (PRIOR_INSTALL=0 — stay quiet) or a plant that already
    # carried the seed and was MISSING this node (PRIOR_INSTALL=1 — worth
    # naming, because the plant cannot otherwise tell "fast-forward re-created
    # this" from "this was always here"). TRACK_RECREATION is armed only by
    # place_graph_machinery, so an ordinary first-time placement elsewhere
    # (settings.json, a hook, a new adapter's own tree) is never swept in.
    if [[ "$TRACK_RECREATION" -eq 1 && "$pre_existing" -eq 0 && "$PRIOR_INSTALL" -eq 1 ]]; then
        RECREATED_NODES+=("${dest#"$PROJECT_DIR"/}")
    fi
}

# place_state SOURCE DEST
# The installer's OWN derived state — `.cypress/seed.json`. It carries a fresh
# `installed_at` on every run, so it is never byte-identical to what it
# replaces, and routing it through place_file's backup policy would leave one
# `.bak` sibling per install for ever: precisely the churn that "buries the
# graft-audit signal under hundreds of no-op .bak entries". It also has no
# recovery value, because the next stamp is DERIVED from this one plus the
# run's flags rather than authored by hand. So it is replaced without a
# backup — the one recorded exception to M7 — but still atomically and still
# safely: the content is staged, copied to a sibling of the destination, and
# renamed onto it. rename(2) replaces the destination NAME, so a destination
# symlinked outside the target is replaced rather than written through.
#
# SOURCE is opened on descriptor 3 before anything else runs, and copied from
# there. Callers hand it a process substitution (`<(...)`), and bash 3.2, the
# system bash on macOS, closes that descriptor once the function runs its
# first external command: when ensure_dir had to `mkdir` the destination's
# directory, `cp /dev/fd/63` failed with "Bad file descriptor" and the install
# died (reproduced under 3.2.57; bash 5 keeps it open).
place_state() {
    local src="$1" dest="$2" tmp
    exec 3<"$src"
    ensure_dir "${dest%/*}"
    tmp="$(mktemp "${dest%/*}/.${dest##*/}.XXXXXX")"
    cp /dev/stdin "$tmp" <&3
    exec 3<&-
    mv -f "$tmp" "$dest"
}

# place_if_missing SOURCE DEST
# The add-if-missing class: scaffold leaves and the graph engines, which the
# plant OWNS once placed (graft-graph-engine.py reconciles them), so a re-run
# must never touch an existing one. `-e` alone was not enough: it is false for
# a DANGLING symlink, and `cp` then writes through the link and creates a file
# OUTSIDE the target. Testing -L as well keeps the whole class inside
# PROJECT_DIR. These destinations stay real files under --symlink by design —
# a plant-owned file must not be a link into the seed.
place_if_missing() {
    local src="$1" dest="$2"
    [[ -e "$dest" || -L "$dest" ]] && return 0
    ensure_dir "${dest%/*}"
    cp "$src" "$dest"
}

# place_generated SOURCE DEST
# place_file's contract for content GENERATED per target — slash commands, the
# transformed Copilot views, the Codex snippet, the seed stamp. Such content
# has no seed original, so the destination is a real file in BOTH link modes:
# a link would have to point at this run's scratch directory. That is the one
# recorded exception to M9 (every placed file is a link under --symlink), and
# it is the reason the exception exists rather than an oversight.
place_generated() {
    local src="$1" dest="$2" saved="$LINK_MODE"
    LINK_MODE="copy"
    place_file "$src" "$dest"
    LINK_MODE="$saved"
}

# place_hook SOURCE DEST
# A file that wires a hook: the Claude Code settings, the Copilot hook configs,
# the Prime Agent extensions. The seed spells their interpreter `python3`; when
# this run resolved another name (resolve_python), the file is rendered with
# that name in each hook command (render_hook_python) and placed as generated
# content, a real file in both link modes, because its bytes are this run's and
# not the seed's. When the name is `python3` the seed file is placed as it is.
place_hook() {
    local src="$1" dest="$2" staged
    if [[ "$PYTHON" == python3 ]]; then
        place_file "$src" "$dest"
        return
    fi
    staged="$STAGE/hooks/${dest#"$PROJECT_DIR"/}"
    place_state <(render_hook_python "$src") "$staged"
    place_generated "$staged" "$dest"
}

# place_claude_settings: the Claude Code settings through place_hook, unless the
# owner opted into --prompt-cache-ttl 1h: then the settings, rendered as
# place_hook would, gain `"promptCacheTtl": "1h"` as their first key and are
# placed as generated content, a real file in both link modes.
place_claude_settings() {
    local src="$SEED_ROOT/integrations/claude-code/settings.json"
    local dest="$PROJECT_DIR/.claude/settings.json" staged
    if [[ "$PROMPT_CACHE_TTL" != 1h ]]; then
        place_hook "$src" "$dest"
        return
    fi
    staged="$STAGE/hooks/.claude/settings.json"
    if [[ "$PYTHON" == python3 ]]; then
        place_state <(add_prompt_cache_ttl < "$src") "$staged"
    else
        place_state <(render_hook_python "$src" | add_prompt_cache_ttl) "$staged"
    fi
    place_generated "$staged" "$dest"
}

# name_dropped_settings_keys DEST BEFORE: REINSTALL_NAMES_DROPPED_HOST_SETTINGS_KEYS.
# A host settings file the plant edited (.claude/settings.json, opencode.json)
# is replaced with a backup like any placed file; the owner decided on
# 2026-11-11 that the re-install keeps that behaviour and names what it drops.
# When this run backed DEST up (the backup list grew past BEFORE and its last
# entry is DEST's), each key path of the backed-up JSON that the new file lacks
# (`theme`, `permissions.deny[2]`) is named in one warning with the backup and
# the upgrade that keeps an edited file: graft. A file that is not JSON, or
# lost no key, adds nothing to the backup line place_file printed.
name_dropped_settings_keys() {
    local dest="$1" before="$2" bak keys
    [[ ${#BACKUPS_MADE[@]} -gt $before ]] || return 0
    bak="${BACKUPS_MADE[${#BACKUPS_MADE[@]}-1]}"
    [[ "$bak" == "$dest".bak-* ]] || return 0
    keys="$(run_python -B - "$bak" "$dest" <<'PYEOF'
import json, sys
try:
    old, new = (json.load(open(p, encoding="utf-8")) for p in sys.argv[1:3])
except (OSError, ValueError):
    sys.exit(0)
out = []
def walk(a, b, path):
    if isinstance(a, dict):
        for k, v in a.items():
            p = f"{path}.{k}" if path else str(k)
            if isinstance(b, dict) and k in b:
                walk(v, b[k], p)
            else:
                out.append(p)
    elif isinstance(a, list):
        # New seed rules can take the old positions of local rules. Match whole
        # entries in permission and hook arrays, report only the old path.
        if isinstance(b, list) and path.startswith(("permissions.", "hooks.")):
            remaining = list(b)
            for i, v in enumerate(a):
                if v in remaining:
                    remaining.remove(v)
                else:
                    out.append(f"{path}[{i}]")
            return
        for i, v in enumerate(a):
            p = f"{path}[{i}]"
            if isinstance(b, list) and i < len(b):
                walk(v, b[i], p)
            else:
                out.append(p)
walk(old, new, "")
print(", ".join(out))
PYEOF
)" || return 0
    [[ -n "$keys" ]] || return 0
    warn "${dest#"$PROJECT_DIR"/}: the re-install replaced the plant's edited file, and these keys from it are not in the new file: $keys. The plant's file is kept as $bak. Edited host settings upgrade by graft, which keeps the edited file (protocols/graft.md)."
}

# add_prompt_cache_ttl: stdin settings JSON with `"promptCacheTtl": "1h"`
# inserted after its opening brace, every other byte kept.
add_prompt_cache_ttl() {
    run_python -c 'import sys
t = sys.stdin.read()
if not t.startswith("{\n"):
    sys.exit("ERROR: the Claude Code settings do not open with a brace line")
sys.stdout.write("{\n  \"promptCacheTtl\": \"1h\",\n" + t[2:])'
}

# render_hook_python SOURCE: print SOURCE with this run's interpreter in place
# of `python3` where a hook is run: in a JSON hook config, the interpreter word
# of each "command" line; in a Prime Agent extension, its PYTHON constant. It
# refuses a source with no such place, so a renamed seed file fails here rather
# than wiring a hook on the wrong interpreter.
render_hook_python() {
    HOOK_PYTHON="$PYTHON" run_python - "$1" <<'PYEOF'
import os, re, sys
src, want = sys.argv[1], os.environ["HOOK_PYTHON"]
text = open(src, encoding="utf-8").read()
if src.endswith(".ts"):
    new, n = re.subn(r'^const PYTHON = "python3";$', f'const PYTHON = "{want}";', text, flags=re.M)
else:
    lines, n = text.split("\n"), 0
    for i, line in enumerate(lines):
        if '"command":' in line:
            lines[i], k = re.subn(r"(?<![\w.-])python3(?= )", want, line)
            n += k
    new = "\n".join(lines)
if not n:
    sys.exit(f"ERROR: {src} names no hook interpreter to set")
sys.stdout.write(new)
PYEOF
}

# record_instruction_migration KERNEL_PATH BACKUP_PATH
# The seed kernel OWNS the repo-root instruction file, so a project that already
# had one has it overwritten. That is correct — the kernel is seed-owned, and a
# plant running two sets of always-loaded instructions has no coherent identity.
# What was NOT correct is what happened next: nothing. The file survived as a
# `.bak` and the team's rules stopped being in force, with no record that they
# ever existed. A backup is recovery evidence, not operational preservation.
#
# So the content becomes WORK, addressed to the one agent that owns the graph.
# This installer does not parse it: reading somebody's instructions and deciding
# what they meant is exactly the judgement `docs-librarian` exists for, and a
# shell script guessing at it would be the "overwrite existing instructions
# without semantic migration" failure wearing an automation costume. The task is
# written down, durably, where the growth flow will find it.
record_instruction_migration() {
    local kernel="$1" backup="$2"
    [[ -n "$backup" && -f "$backup" ]] || return 0
    local dir="$PROJECT_DIR/docs/graph/plans"
    ensure_dir "$dir"
    local note="$dir/adopted-instructions.md"
    local rel_bak="${backup#"$PROJECT_DIR"/}"
    # `! -e` alone is FALSE for a dangling symlink, so the write branch was
    # taken and `cat >` FOLLOWED the link — writing outside PROJECT_DIR and
    # falsifying this file's own invariant at the top: "an install cannot
    # modify anything outside PROJECT_DIR". Reproduced, not theorised. A
    # symlink here is a destination to replace, exactly as `place_file` treats
    # one: move the LINK OBJECT aside, never write through it.
    # A HARDLINK is the same escape wearing different clothes: `cat >` and `>>`
    # both write the inode, so a note hardlinked to a file outside the target
    # had the migration ledger appended into that outside file, exit 0. `-L` is
    # false for it. Moving it aside is the same answer the symlink gets.
    if [[ -e "$note" && ! -L "$note" ]] && [[ "$(link_count "$note")" -gt 1 ]]; then
        local hard_bak; hard_bak="$(bak_path "$note")"
        mv "$note" "$hard_bak"
        warn "  docs/graph/plans/adopted-instructions.md was a hard link to a file"
        warn "    outside the target; moved it to $(basename "$hard_bak") rather than"
        warn "    appending the migration ledger through it"
    fi
    if [[ -L "$note" ]]; then
        local link_bak; link_bak="$(bak_path "$note")"
        mv "$note" "$link_bak"
        warn "  a symlink stood at docs/graph/plans/adopted-instructions.md;"
        warn "    moved it to $(basename "$link_bak") rather than writing through it"
    fi
    if [[ ! -e "$note" ]]; then
        cat > "$note" <<'HEADER'
# Adopted instructions — awaiting migration into the graph

This project had its own root instruction file before CYPRESS was installed.
The seed kernel owns that path, so the previous body was replaced and preserved
as a timestamped backup. Its CONTENT has not been migrated: it is on disk and
out of force until someone puts it where the graph can route to it.

**Owner: `docs-librarian`.** For each entry below, read the backup and place
each instruction in the node that owns that kind of fact, then strike the row:

| The instruction is | Its home |
|---|---|
| a project fact (stack, layout, deployment, domain) | `docs/graph/nodes/` |
| a behavioural rule (how work is done here) | the owning `method/` node, or a deviation record |
| a workflow rule (branching, review, release) | `docs/graph/runbooks/` |
| a host requirement (a tool must be run a certain way) | the harness projection, and `method/delegation.md` if it bears on dispatch |
| obsolete | struck, with a line saying why |
| a duplicate of something the seed already says | struck, naming what it duplicates |
| in conflict with the seed | an open question for the owner — never silently resolved |

Nothing here is migrated automatically. An instruction someone wrote on purpose
deserves a reader, and guessing at its intent is how a project quietly loses the
rule it cared about most.

## Entries

HEADER
    fi
    # The row says when the replacement HAPPENED, never when the row was
    # written. `sweep_orphaned_instruction_backups` re-files backups taken on
    # runs long past, and stamping those with this run's date puts a false claim
    # in front of the librarian by exactly the mechanism that function's own
    # guard exists to stop — while the true value sits in the filename the guard
    # already matched. Evidence that carries its own timestamp is read, not
    # re-dated; a live replacement's backup was made seconds ago, so the two
    # agree there and only the re-filed rows change.
    local when="${rel_bak##*.bak-}"
    if [[ "$when" =~ ^([0-9]{4})([0-9]{2})([0-9]{2})-[0-9]{6}$ ]]; then
        when="${BASH_REMATCH[1]}-${BASH_REMATCH[2]}-${BASH_REMATCH[3]}"
    else
        when="$(date -u +%Y-%m-%d)"
    fi
    if ! grep -qF "$rel_bak" "$note" 2>/dev/null; then
        printf -- '- [ ] `%s` — replaced %s on %s; not yet migrated.\n' \
               "$rel_bak" "$(basename "$kernel")" "$when" >> "$note"
    fi
    warn "  its content is NOT migrated. Recorded as work for docs-librarian in:"
    warn "    docs/graph/plans/adopted-instructions.md"
}

# earlier_seed_kernel FILE
# Succeeds when FILE holds, byte for byte, `core/AGENTS.md` as it stood at a
# commit of the seed checkout this installer runs from. The callers ask only
# after the body differed from the CURRENT kernel, so a success means an
# earlier seed kernel: a body the seed wrote and the plant never edited.
# Replacing it is a fast-forward, not a migration, and filing it for
# docs-librarian put work in front of the librarian that was always empty.
# The history is read once per run. A shallow checkout holds fewer revisions
# and so matches fewer bodies; that errs toward filing, never toward a lost
# instruction. With no history (the seed root is not itself a Git work tree,
# or `git` is not on PATH) nothing matches, as before 7.32.0, and the log says
# so once per run. The work-tree test compares the top level with the seed
# root, so a seed copy nested inside some other repository does not read that
# repository's history.
SEED_KERNEL_HISTORY=""   # "", then "git" or "none" once read
SEED_KERNEL_BLOBS=""     # one blob id per line, every revision of core/AGENTS.md
earlier_seed_kernel() {
    local f="$1" top blob
    if [[ -z "$SEED_KERNEL_HISTORY" ]]; then
        SEED_KERNEL_HISTORY="none"
        if command -v git >/dev/null 2>&1 \
            && top="$(git -C "$SEED_ROOT" rev-parse --show-toplevel 2>/dev/null)" \
            && [[ "$(cd "$top" && pwd -P)" == "$(cd "$SEED_ROOT" && pwd -P)" ]]; then
            SEED_KERNEL_HISTORY="git"
            SEED_KERNEL_BLOBS="$(git -C "$SEED_ROOT" log --format='%H:core/AGENTS.md' -- core/AGENTS.md 2>/dev/null \
                | git -C "$SEED_ROOT" cat-file --batch-check='%(objectname)' 2>/dev/null \
                | grep -E '^[0-9a-f]{40,64}$')" || true
        else
            log "kernel: the seed checkout's history is unavailable (not a Git work tree, or no git on PATH); comparing with the current seed kernel only"
        fi
    fi
    [[ "$SEED_KERNEL_HISTORY" == "git" && -n "$SEED_KERNEL_BLOBS" ]] || return 1
    blob="$(git -C "$SEED_ROOT" hash-object --stdin < "$f" 2>/dev/null)" || return 1
    grep -qxF -- "$blob" <<<"$SEED_KERNEL_BLOBS"
}

# seed_kernel_body FILE
# Succeeds when FILE carries nothing the plant wrote: the current seed kernel,
# an earlier one, or either of them under compose mode's one import line
# (COMPOSE_IMPORT and a blank line, place_composed_kernel). Replacing such a body
# is a fast-forward; filing it for docs-librarian would put a body the seed
# wrote in front of the librarian as if a person had.
COMPOSE_IMPORT="@AGENTS.md"
seed_kernel_body() {
    local f="$1" k="$SEED_ROOT/core/AGENTS.md"
    cmp -s "$k" "$f" && return 0
    earlier_seed_kernel "$f" && return 0
    # Never discard a plant instruction on line two as a compose separator.
    cmp -s <(printf '%s\n\n' "$COMPOSE_IMPORT") <(head -n 2 "$f") || return 1
    cmp -s "$k" <(tail -n +3 "$f") || earlier_seed_kernel <(tail -n +3 "$f")
}

# sweep_orphaned_instruction_backups
# A kernel backup with no ledger entry is a project's own instructions, on
# disk, with nothing anywhere saying they exist. It happened once for a real
# reason — the note write failed after the kernel was already replaced, and the
# next run saw a kernel that matched the seed and therefore no deviation to
# report. The preflight now prevents that particular sequence; this catches the
# general case, because "the record was never written" has more causes than the
# one that was found, and the cost of missing it is permanent.
sweep_orphaned_instruction_backups() {
    [[ $PRIOR_INSTALL -eq 1 ]] || return 0
    local f
    for f in "$PROJECT_DIR"/CLAUDE.md.bak-* "$PROJECT_DIR"/AGENTS.md.bak-* \
             "$PROJECT_DIR"/.github/copilot-instructions.md.bak-*; do
        [[ -f "$f" ]] || continue
        # Only backups THIS installer made: the suffix is `.bak-YYYYMMDD-HHMMSS`.
        # An unanchored glob swept up anything a person happened to name
        # `CLAUDE.md.bak-notes-from-monday` and filed their scratch note as
        # replaced kernel body — a false claim put in front of the librarian as
        # if it were real work.
        [[ "$f" =~ \.bak-[0-9]{8}-[0-9]{6}$ ]] || continue
        # A backup of a body the seed wrote (its kernel, an earlier one, or
        # compose mode's import of the hub before either) carries nothing the
        # plant wrote.
        seed_kernel_body "$f" && continue
        local kernel="${f%%.bak-*}"
        record_instruction_migration "$kernel" "$f"
    done
}

# --- the two kernel modes ----------------------------------------------------
# replace (the default): the seed kernel OWNS the repo-root instruction files.
#   place_kernel below keeps ONE kernel body; a body the plant wrote there is
#   backed up and filed for migration (record_instruction_migration).
# compose (`--kernel-mode compose`, the owner's opt-in, recorded in the stamp's
#   `kernel_mode`): the plant's own AGENTS.md is an instruction hub that stays
#   canonical. The installer never writes it; CLAUDE.md is generated as Claude
#   Code's import of the hub (COMPOSE_IMPORT) and then the seed kernel, so a
#   Claude Code session reads the team's rules first and the seed's process
#   layer after them, with nothing copied. The cost, stated on every run: a
#   host that reads only AGENTS.md never sees the seed kernel through it.
#   Codex and OpenCode have separate parent hook delivery.
#   preflight_kernel_mode refuses a hub that cannot be composed before the
#   first write (SPEC-0001 HUB_NOT_COMPOSABLE).
KERNEL_MODE=""
HUB_COST_TOLD=0
place_composed_kernel() {
    local dest="$1" staged filed=0
    case "${dest##*/}" in
        CLAUDE.md)
            staged="$(stage kernel/CLAUDE.md)"
            place_state <(printf '%s\n\n' "$COMPOSE_IMPORT"; cat "$SEED_ROOT/core/AGENTS.md") "$staged"
            # A CLAUDE.md the plant wrote is migration work, as in replace mode;
            # a body the seed wrote (either mode's, any version) is not.
            if [[ -f "$dest" && ! -L "$dest" ]] && ! cmp -s "$staged" "$dest" \
               && ! seed_kernel_body "$dest"; then
                filed=1
            fi
            place_generated "$staged" "$dest"
            [[ $filed -eq 1 ]] && record_instruction_migration "$dest" \
                "$(ls -1dt "$dest".bak-* 2>/dev/null | head -1)"
            log "kernel: CLAUDE.md imports the instruction hub AGENTS.md, then carries the seed kernel (compose mode)"
            ;;
        *)
            log "kernel: AGENTS.md is the plant's instruction hub and is left as it is (compose mode)"
            ;;
    esac
    if [[ $HUB_COST_TOLD -eq 0 ]]; then
        HUB_COST_TOLD=1
        log "  compose mode's cost: a host that reads only AGENTS.md never sees the seed kernel."
        log "  Claude Code imports the hub. Codex and OpenCode need their parent hooks active."
    fi
}

# place_kernel DEST
# Place the bootstrap kernel at DEST, where DEST is a repo-root kernel file:
# CLAUDE.md (read by Claude Code) or AGENTS.md (read by Prime Agent, opencode,
# and Codex; AGENTS.md wins over CLAUDE.md within a directory). To let ONE plant
# run Claude Code and Prime Agent INTERCHANGEABLY off byte-identical project
# instructions, the two kernel files are collapsed to a single source of truth:
# the first one placed is a real file (a seed copy by default, or a seed symlink
# under --symlink), and the second becomes a PROJECT-LOCAL relative symlink to
# the first. The link is between the two project files, never to the seed, so
# copy-mode isolation from the seed is preserved. Editing the kernel then updates
# both harnesses at once — no drift. On a platform without symlinks the second
# file degrades to an independent copy (identical at install; may drift on edit).
place_kernel() {
    local dest="$1" name sibling seed_kernel
    if [[ "$KERNEL_MODE" == compose ]]; then
        place_composed_kernel "$dest"
        return
    fi
    name="${dest##*/}"
    seed_kernel="$SEED_ROOT/core/AGENTS.md"
    case "$name" in
        CLAUDE.md) sibling="$PROJECT_DIR/AGENTS.md" ;;
        AGENTS.md) sibling="$PROJECT_DIR/CLAUDE.md" ;;
        *)         place_file "$seed_kernel" "$dest"; return ;;
    esac

    # ONE real file holds the kernel; the other is a PROJECT-LOCAL relative
    # symlink to it, so Claude Code (CLAUDE.md) and Prime Agent / opencode /
    # Codex (AGENTS.md) run off byte-identical instructions. The real file's
    # BODY is ALWAYS brought to the current seed kernel: a graft that merely
    # re-points the symlink and leaves a STALE kernel body is the exact bug this
    # guards against (it also left no .bak, so graft-audit could not see it).
    # A stale body is fast-forwarded WITH a per-file .bak; a pristine body is
    # left untouched (idempotent, no backup churn).
    # Which of the two files HOLDS the kernel. Under --copy that is whichever
    # is a plain regular file; under --symlink it is whichever is a link to the
    # SEED kernel (the sibling is a link to it, not to the seed).
    #
    # Testing only for a regular file was a silent disaster in symlink mode:
    # neither name is ever `-f && ! -L` there, so BOTH tests failed and the
    # `else` made each adapter claim its OWN destination as the real file. Five
    # adapters therefore flipped the pair back and forth within a single
    # `install.sh all`, and every re-run produced two more backups than the last
    # — 1, then 3, then 5, for ever — while the CONTENT stayed byte-identical,
    # so nothing but `ls -la` could see it happening.
    local realfile
    if [[ -L "$dest" && "$(readlink "$dest")" == "$seed_kernel" ]]; then
        realfile="$dest"
    elif [[ -L "$sibling" && "$(readlink "$sibling")" == "$seed_kernel" ]]; then
        realfile="$sibling"
    elif [[ -f "$dest" && ! -L "$dest" ]]; then
        realfile="$dest"
    elif [[ -f "$sibling" && ! -L "$sibling" ]]; then
        realfile="$sibling"
    else
        realfile="$dest"
    fi

    # A kernel --keep-diverged keeps is the plant's: place_file leaves it with
    # no backup, so there is no overwrite to announce and the body is not the
    # seed's. Saying either would be false, and the backup lookup below would
    # find no .bak-* and stop the run under `set -e`.
    if kept_class "$realfile" >/dev/null; then
        log "kernel: kept the plant's kernel $(basename "$realfile") (--keep-diverged)"
    else
        # 1) Fast-forward the canonical real file to the current seed kernel.
        # The PLACEMENT is place_file's job — it already owns the identical-check
        # per link mode, the timestamped backup, and link-object replacement. Doing
        # it here by hand is what left the kernel a COPY under --symlink (so a seed
        # kernel change never reached the plant, though the flag promised it would)
        # while every sibling file was correctly linked.
        # What is NOT place_file's job is what the kernel MEANS: it is the one
        # artifact loaded on EVERY session, so a plant that recorded a deliberate
        # deviation has it only here, and the fast-forward discards it. The
        # overwrite still happens — a stale kernel is the worse failure, and the
        # seed owns the kernel — but it is announced in the kernel's own terms,
        # with the backup named as the recovery path.
        # `deviated` asks one question: is the plant about to lose a kernel body it
        # does not have anywhere else? A plain file that differs is the obvious
        # case. A kernel file symlinked at some OTHER file is the same loss wearing
        # a different shape — and it used to slip through, because the test required
        # `! -L`. The two links this installer makes on purpose (to the seed kernel,
        # or to the sibling) are not deviations and are excluded by name.
        local deviated=0
        if [[ -f "$realfile" && ! -L "$realfile" ]]; then
            cmp -s "$seed_kernel" "$realfile" || deviated=1
        elif [[ -L "$realfile" ]]; then
            local _points; _points="$(readlink "$realfile")"
            if [[ "$_points" != "$seed_kernel" && "$_points" != "$(basename "$sibling")" ]]; then
                cmp -s "$seed_kernel" "$realfile" 2>/dev/null || deviated=1
            fi
        fi
        # A body that differs only by being an EARLIER seed kernel, or compose
        # mode's body (a plant leaving compose mode), carries nothing the plant
        # wrote: it is fast-forwarded with its backup, and not filed.
        local earlier=0
        if [[ $deviated -eq 1 ]] && seed_kernel_body "$realfile"; then
            deviated=0; earlier=1
        fi
        place_file "$seed_kernel" "$realfile"
        # This announcement deliberately IGNORES --force, and it is the one place
        # that should. --force silences backup CHATTER ("backed up existing X"),
        # which is noise a steward re-installing on purpose already expects. This is
        # not that: it says a deviation the plant deliberately recorded on the one
        # file loaded by every session is GONE from the new body. A flag meaning
        # "yes, overwrite, stop asking" must not also mean "and don't mention what
        # you destroyed" — the louder the re-install, the more this line is needed.
        # Pinned by tests/test-install-placement.sh M4, which asserts the notice
        # survives --force and names the deviation.
        if [[ $deviated -eq 1 ]]; then
            local _bak; _bak="$(ls -1dt "$realfile".bak-* 2>/dev/null | head -1 || true)"
            warn "kernel: $(basename "$realfile") differed from the seed kernel and was OVERWRITTEN"
            warn "  previous body: $_bak"
            warn "  any recorded deviation on the kernel body is NOT in the new body."
            record_instruction_migration "$realfile" "$_bak"
        elif [[ $earlier -eq 1 ]]; then
            log "kernel: $(basename "$realfile") held a body the seed wrote (an earlier seed kernel, or compose mode's); fast-forwarded, previous body in $(ls -1dt "$realfile".bak-* 2>/dev/null | head -1 || true)"
        fi
        log "kernel: $(basename "$realfile") is current with the seed kernel"
    fi

    # 2) Point the OTHER kernel file at the real file via a project-local symlink.
    local other
    if [[ "$realfile" == "$dest" ]]; then other="$sibling"; else other="$dest"; fi
    if [[ -L "$other" && "$(readlink "$other")" == "$(basename "$realfile")" ]]; then
        log "kernel: $(basename "$other") -> $(basename "$realfile") (shared kernel — interchangeable Claude Code / Prime Agent)"
        return
    fi
    # A plant may carry both files as real, diverged bodies; --keep-diverged
    # keeps the second one too (SPEC-0001 KEPT_KERNEL_PAIR_STAYS_TWO_FILES).
    if [[ ! -L "$other" ]] && kept_class "$other" >/dev/null; then
        log "kernel: kept the plant's kernel $(basename "$other") (--keep-diverged)"
        return
    fi
    # --force suppresses the PROMPT, never the backup — the same contract
    # place_file states and graft Phase 7's safety net depends on. This branch
    # used to read `$FORCE -ne 1`, so the one flag a steward reaches for when
    # re-installing over a customized plant was also the flag that destroyed
    # the body it was about to replace, with nothing left for graft-audit to
    # classify. The `mv` (not `cp`) also means a destination symlinked outside
    # the target has its LINK OBJECT moved aside, never its referent rewritten.
    if [[ -e "$other" || -L "$other" ]] && ! cmp -s "$seed_kernel" "$other"; then
        local bak2; bak2="$(bak_path "$other")"
        mv "$other" "$bak2"
        BACKUPS_MADE+=("$bak2")
        [[ $FORCE -eq 1 ]] || warn "backed up existing $other -> $bak2"
        # The SIBLING kernel file carries a body too, and when a project had
        # both CLAUDE.md and AGENTS.md with different content, only the first
        # was recorded as migration work. The second survived as a .bak and
        # vanished from the ledger — the precise failure this feature exists to
        # prevent, for exactly one of the two files.
        if seed_kernel_body "$bak2"; then
            log "kernel: $(basename "$other") held a body the seed wrote (an earlier seed kernel, or compose mode's); fast-forwarded, previous body in $bak2"
        else
            record_instruction_migration "$other" "$bak2"
        fi
    fi
    rm -f "$other"
    if ln -s "$(basename "$realfile")" "$other" 2>/dev/null; then
        log "kernel: $(basename "$other") -> $(basename "$realfile") (shared kernel — interchangeable Claude Code / Prime Agent)"
    else
        cp "$seed_kernel" "$other"
        warn "symlink unavailable; placing $(basename "$other") as an independent kernel copy (may drift on edit)"
    fi
}
# place_tree SRC_DIR DEST_DIR [PATTERN]
# Mirrors every file matching PATTERN (default *) from SRC_DIR into
# DEST_DIR by calling place_file for each.
place_tree() {
    local src="$1" dest="$2" pattern="${3:-*}"
    [[ -d "$src" ]] || die "missing source dir: $src"
    ensure_dir "$dest"
    local f
    # `-type l` is not optional. Under --symlink the graph home is a tree of
    # SYMLINKS into the seed, and a projection taken FROM the graph therefore
    # reads symlinks. A bare `-type f` matches none of them, so every adapter
    # that projects the roster silently placed an EMPTY roster — the exact
    # "present in the graph, absent from the roster the session enumerates"
    # failure the projection change exists to prevent, moved into the other
    # link mode. Python bytecode is never seed content. It is gitignored here, so it is
    # invisible to any check that reads the tree through Git, but it sits on
    # disk the moment someone runs a linter before installing — and the default
    # `*` pattern shipped it into the plant, where it landed as a tracked file
    # in a directory the plant's own .gitignore only covers going forward. A
    # plant then carried one installer's interpreter version as data.
    while IFS= read -r -d '' f; do
        local rel="${f#"$src"/}"   # quoted: an unquoted $src is a glob pattern
        place_file "$f" "$dest/$rel"
    done < <(find "$src" \( -type f -o -type l \) -name "$pattern" \
                  -not -name '*.pyc' -not -path '*/__pycache__/*' -print0)
}

# project_agents DEST_DIR
# project_skills DEST_DIR
# The harness projections of the graph's roster and skill set. `docs/graph/`
# is the ONE home of both (place_graph_machinery fast-forwards the seed's own
# nodes into it); a tool directory is a projection the harness reads because it
# spawns agents and loads skills from fixed locations. So the projection is
# taken FROM THE GRAPH, never from the seed: a plant that authored an agent or
# a skill of its own has it in the graph, and sourcing the projection from the
# seed instead silently leaves every plant-authored node unspawnable on every
# harness — present in the graph, absent from the roster the session enumerates.
# The graph home is established first (each adapter calls place_docs_skeleton
# before projecting), so these read a tree that already carries the current seed
# plus whatever the plant authored.
# Both project the home's TOP LEVEL only, and skip the files that are not
# nodes. A harness reads its roster by listing a directory, so anything placed
# there becomes a spawnable entry: recursing would turn a plant's scratch note
# at `agents/notes/todo.md` into a phantom agent, and an `index.md` beside the
# nodes into a phantom skill. `_`-prefixed files are the graph's own
# conventions (templates, the routing corpus) and are handled explicitly or
# not at all.
# project_agents takes an optional RENDERED_DIR: a host whose agents carry a
# per-plant line (opencode, render_opencode_agents) or a composition (Claude
# Code, render_claude_agents) places each agent rendered there through
# place_generated, so the projection is a real file in both link modes. An
# agent with no rendering is its graph home, placed as is.
project_agents() {
    local dest="$1" rendered="${2:-}" home="$PROJECT_DIR/docs/graph/agents" f name
    for f in "$home"/*.md; do
        [[ -f "$f" ]] || continue           # -f follows a symlinked home
        name="${f##*/}"
        case "$name" in _*|index.md|README.md) continue ;; esac
        if [[ -n "$rendered" && -f "$rendered/$name" ]]; then
            place_generated "$rendered/$name" "$dest/$name"
        else
            place_file "$f" "$dest/$name"
        fi
    done
    # the golden routing corpus rides with the roster (not a *.md, so the loop
    # skips it) so agent-lint.py --eval can score the roster on EVERY harness
    [[ -f "$home/_routes.golden.tsv" ]] && \
        place_file "$home/_routes.golden.tsv" "$dest/_routes.golden.tsv"
}
project_skills() {
    local dest="$1" home="$PROJECT_DIR/docs/graph/skills" f name
    for f in "$home"/*.md; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"; name="${name%.md}"
        case "$name" in _*|index|README) continue ;; esac
        # Codex CLI 0.174 skips a symlinked SKILL.md, including links
        # inside the same repository. Leave companion and other hosts'
        # link policies intact.
        if [[ "${2:-}" == codex ]]; then
            place_generated "$f" "$dest/$name/SKILL.md"
        else
            place_file "$f" "$dest/$name/SKILL.md"
        fi
        # A corpus skill's companion folder (docs/graph/skills/<name>/, placed
        # by --expertise) rides one level down, so the node's relative links
        # (<name>/references/...) resolve from the projection as from the graph.
        if [[ -d "$home/$name" && ! -L "$home/$name" ]]; then
            place_tree "$home/$name" "$dest/$name/$name"
        fi
    done
}

# render_opencode_agents DEST_DIR
# The opencode projection of the roster (SPEC-0001
# OPENCODE_AGENT_IS_NATIVE, ADR-0022, ADR-0033). OpenCode 2 reads an agent from
# its own fields and drops a file whose frontmatter it cannot read, so each
# graph agent is TRANSFORMED, not copied: a file named by the agent's callable
# name (the filename is the host's id, so `02-implementer.md` becomes
# `implementer.md`), carrying `description`, `mode: subagent` (the orchestrator
# is `primary`: the session plays it, and no other agent may launch it),
# `model:` from the plant's model map, and `permissions:`, then the charter's
# body and, as render_claude_agents composes them, each always-loaded node
# (tools/agent_compose.py, one composer for both hosts). The tool bound is
# host permissions: integrations/opencode/tool-permissions.json maps each tool
# name a charter lists to a host action, deny-all first; a name it does not
# carry stops the run in a seed charter and, in a plant's, is denied and named
# with its remedy. `delegates_to` is a deny-all `subagent` rule followed by
# one allow per listed agent; the lead's list also allows each plant agent that
# passes the agent lint. The model comes from docs/graph/models.md:
# `opus` reads the authoring row of the agent's effort, `sonnet` the
# investigation row, `haiku` the investigation-low row; a cell may end in
# `#<variant>`, which is how the plant's map expresses the effort on a model
# that has one. Where the map names no model (a `-` or placeholder cell, a
# missing row, no effort, no map, or `inherit`), the line is left out and the
# agent runs on its caller's model. The map is read once, before the first
# agent is rendered, so a map that breaks the grammar stops the run here,
# naming the file and the line, with every projection as it was
# (MODEL_MAP_UNREADABLE). Renders into DEST_DIR under $STAGE, for the placer or
# --check to compare, and prints three lines: "<agents with no model: line>
# <agents>", the plant agents added to the lead's list, and the number of tool
# names in plant charters the table lacks.
render_opencode_agents() {
    run_python -B - "$PROJECT_DIR/docs/graph" "$1" "$SEED_ROOT/tools" \
        "$SEED_ROOT/integrations/opencode/tool-permissions.json" \
        "$SEED_ROOT/integrations/claude-code/agent-lint.py" <<'PYEOF'
import contextlib, importlib.util, io, json, os, re, sys
from pathlib import Path
graph, dest, tools, table_path, lint_path = sys.argv[1:6]
sys.path.insert(0, tools)
from agent_compose import ComposeError, adaptation_parts, load_adaptations, node_bodies, sections
from frontmatter import parse, scalar, FrontmatterError

MAP = "docs/graph/models.md"
HEADER = ["Class", "Effort", "Prime Agent", "opencode"]
CLASSES, EFFORTS = ("authoring", "investigation"), ("low", "medium", "high")
FILLED = re.compile(r"`([^\s`<>]*/[^\s`<>]*)`")
UNFILLED = re.compile(r"`<[^`]*>`|<[^>]*>|-")


def refuse(why, n=None, line=None):
    where = f"{MAP}:{n}" if n else MAP
    shown = f": {line.strip()}" if line else ""
    sys.stderr.write(f"ERROR: {where}: {why}{shown}\n"
                     f"  Fix the map (SPEC-0001 §6) and re-run. The opencode "
                     f"projections are unchanged.\n")
    sys.exit(1)


def split_row(line):
    return [c.strip() for c in line.strip()[1:-1].split("|")] \
        if line.strip().endswith("|") else None


# (class, effort) -> the opencode selector; an unfilled cell and a missing row
# both read as absent. A plant that declined the map has none.
cells = {}
path = os.path.join(graph, "models.md")
root = os.path.realpath(os.path.dirname(os.path.dirname(graph)))
if os.path.islink(path) and os.path.commonpath(
        [root, os.path.realpath(path)]) != root:
    # The installer's rule for a link: inside the target it is the plant's
    # business; leaving it, it is refused (docs/graph/index.md has the same).
    sys.stderr.write(f"ERROR: {MAP} is a symlink leaving the target "
                     f"({os.readlink(path)}); refusing to read the model map "
                     f"through it. Replace the link with a real file, or point "
                     f"it inside the project, then re-run.\n")
    sys.exit(1)
if os.path.isfile(path):
    try:
        lines = open(path, encoding="utf-8").read().split("\n")
    except UnicodeDecodeError:
        refuse("is not UTF-8")
    start = next((i for i, l in enumerate(lines) if l.rstrip() == "## Map"), None)
    if start is None:
        refuse("has no `## Map` heading")
    i = start + 1
    while i < len(lines) and not lines[i].startswith("|"):
        if re.match(r"#{1,2} ", lines[i]):
            break
        i += 1
    if i >= len(lines) or not lines[i].startswith("|"):
        refuse("has no table under `## Map`")
    if split_row(lines[i]) != HEADER:
        refuse("the Map header is not | Class | Effort | Prime Agent | opencode |",
               i + 1, lines[i])
    sep = split_row(lines[i + 1]) if i + 1 < len(lines) else None
    if not sep or len(sep) != 4 or not all(re.fullmatch(r":?-+:?", c) for c in sep):
        refuse("the Map header has no |---| separator row under it", i + 2,
               lines[i + 1] if i + 1 < len(lines) else "")
    for n in range(i + 2, len(lines)):
        line = lines[n]
        if not line.startswith("|"):
            break
        row = split_row(line)
        if not row or len(row) != 4:
            refuse("a Map row needs four cells", n + 1, line)
        cls, effort, _prime, cell = row
        if cls not in CLASSES:
            refuse(f"class {cls!r} is not one of {', '.join(CLASSES)}", n + 1, line)
        if effort not in EFFORTS:
            refuse(f"effort {effort!r} is not one of {', '.join(EFFORTS)}", n + 1, line)
        if (cls, effort) in cells:
            refuse(f"the row {cls} | {effort} repeats an earlier one", n + 1, line)
        filled = FILLED.fullmatch(cell)
        if not filled and not UNFILLED.fullmatch(cell):
            refuse("the opencode cell is not `<provider>/<model>`, a placeholder "
                   "or -", n + 1, line)
        cells[(cls, effort)] = filled.group(1) if filled else None


TABLE = json.load(open(table_path, encoding="utf-8"))
home_nodes = node_bodies(graph)
try:
    adapted = load_adaptations(graph)
except ComposeError as e:
    sys.stderr.write(f"ERROR: {e}\n  Fix the named node and re-run; the opencode projections are unchanged.\n")
    sys.exit(1)
agents_dir = os.path.join(graph, "agents")
names = sorted(n for n in os.listdir(agents_dir)
               if n.endswith(".md") and not n.startswith(("_", "."))
               and n not in ("index.md", "README.md")
               and os.path.isfile(os.path.join(agents_dir, n)))
os.makedirs(dest, exist_ok=True)


def fail(msg):
    sys.stderr.write(f"ERROR: {msg}\n  Fix the charter and re-run; the opencode "
                     f"projections are unchanged.\n")
    sys.exit(1)


def warn(msg):
    sys.stderr.write(f"[seed] WARNING: {msg}\n")


charters = {}
for name in names:
    path = os.path.join(agents_dir, name)
    try:
        charters[name] = parse(open(path, encoding="utf-8").read(), path)
    except (FrontmatterError, UnicodeDecodeError) as e:
        fail(f"docs/graph/agents/{name}: {e}")


def callable_of(name):
    return re.sub(r"^\d+-", "", name[:-3])


# The lead's launch list (OPENCODE_LEAD_LAUNCHES_THE_PLANTS_LINT_CLEAN_AGENTS):
# the owner decided on 2026-11-11 that it is generated from the plant's roster.
# The lead's own delegates_to stays as its charter writes it; each plant agent
# (origin other than seed) that passes the agent lint (agent-lint.py --lint, the
# errors it attributes to that file) is added; one that fails is left off with a
# named warning. No other agent's rules change.
plant = [n for n in names if str(charters[n][0].get("origin", "")).strip() != "seed"
         and charters[n][0].get("name") != "orchestrator"]
dirty = {}
if plant:
    try:
        spec = importlib.util.spec_from_file_location("cypress_agent_lint", lint_path)
        lint = importlib.util.module_from_spec(spec)
        sys.modules[spec.name] = lint            # its dataclass resolves its module by name
        spec.loader.exec_module(lint)
        roster = [lint.Agent(Path(agents_dir, n), *charters[n]) for n in names]
        errs = io.StringIO()
        with contextlib.redirect_stderr(errs), contextlib.redirect_stdout(io.StringIO()):
            lint.cmd_lint(roster)
        found = [l[len("  ✗ "):] for l in errs.getvalue().split("\n")
                 if l.startswith("  ✗ ")]
        for a in roster:
            if a.path.name in plant:
                mine = [e for e in found if e.startswith(a.ident + ":")]
                if mine:
                    dirty[a.path.name] = mine[0]
    except Exception as e:                       # the lint could not run: no plant agent is clean
        for n in plant:
            dirty[n] = f"the agent lint could not run ({type(e).__name__}: {e})"
lead_meta = next((m for m, _b in charters.values() if m.get("name") == "orchestrator"), {})
seed_list = [str(d) for d in (lead_meta.get("delegates_to") or [])]
added = sorted(c for c in (callable_of(n) for n in plant if n not in dirty)
               if c not in seed_list)
for n in plant:
    if n in dirty:
        warn(f"docs/graph/agents/{n}: left off the lead's subagent list, because it "
             f"fails the agent lint (agent-lint.py --lint): {dirty[n]}. Fix the "
             f"charter and re-run install.sh opencode")
unknown = []


def rule(r):
    return '- {action: "%s", resource: "%s", effect: %s}' % (r["action"], r["resource"], r["effect"])


def permissions(name, meta):
    """The host rules for one charter: deny all, then one allow per mapped
    action, the default secret guard restored after `read`, and the delegation
    allowlist. The last matching rule wins, so the broad rule is first."""
    tools_list = meta.get("tools") or []
    if not isinstance(tools_list, list):
        fail(f"docs/graph/agents/{name}: tools: is not a list")
    rules = list(TABLE["start"])
    seen = set()
    for t in tools_list:
        if t not in TABLE["tools"]:
            # OPENCODE_PLANT_AGENT_UNKNOWN_TOOL_IS_DENIED_AND_NAMED: the owner
            # decided on 2026-11-11 that a plant's charter is installed with the
            # tool denied (the deny-all rule covers it) and named; a seed
            # charter still stops the run (SEED_CHARTER_TOOLS_ARE_IN_THE_PERMISSION_TABLE).
            if str(meta.get("origin", "")).strip() == "seed":
                fail(f"docs/graph/agents/{name}: the tool {t!r} is not in "
                     f"integrations/opencode/tool-permissions.json, so its host action is unknown")
            unknown.append((name, t))
            warn(f"docs/graph/agents/{name}: the tool {t!r} is not in the seed's opencode "
                 f"permission table (integrations/opencode/tool-permissions.json), so opencode "
                 f"denies it to this agent; the agent and the rest of the roster are installed. "
                 f"Remedy: remove it from the charter's tools: line, or the seed adds it to the "
                 f"table; install.sh opencode --check fails until then")
            continue
        for action in TABLE["tools"][t]:
            if action in seen:
                continue
            seen.add(action)
            if action == "subagent":
                continue
            rules.append({"action": action, "resource": "*", "effect": "allow"})
            if action == "read":
                rules.extend(TABLE["after_read"])
    if tools_list:
        rules.extend(TABLE["with_any_tool"])
    if "subagent" in seen:
        rules.append(TABLE["launch_none"])
        for target in meta.get("delegates_to") or []:
            rules.append({"action": "subagent", "resource": str(target), "effect": "allow"})
        if meta.get("name") == "orchestrator":
            for target in added:
                rules.append({"action": "subagent", "resource": target, "effect": "allow"})
    return rules


projected, inherits = {}, 0
for name in names:
    meta, body = charters[name]
    callable_name = callable_of(name)
    if callable_name in projected:
        fail(f"docs/graph/agents/{name} and docs/graph/agents/{projected[callable_name]} "
             f"are both callable as {callable_name!r}")
    projected[callable_name] = name
    alias = meta.get("model")
    effort = meta.get("effort")
    model = None
    if isinstance(alias, str):
        row = {"opus": ("authoring", effort), "sonnet": ("investigation", effort),
               "haiku": ("investigation", "low")}.get(alias)
        model = cells.get(row) if row else None
        if alias not in ("opus", "sonnet", "haiku", "inherit"):
            model = alias          # a value outside the aliases is copied as is
    inherits += not model
    description = " ".join(str(meta.get("description") or "").split())
    head = ["---", "description: " + json.dumps(description, ensure_ascii=False),
            "mode: " + ("primary" if meta.get("name") == "orchestrator" else "subagent")]
    if model:
        head.append("model: " + model)
    head.append("permissions:")
    head.extend("  " + rule(r) for r in permissions(name, meta))
    head.append("---")
    try:
        parts = [body.strip("\n")] + sections(meta, name, home_nodes) + adaptation_parts(meta, adapted)
    except ComposeError as e:
        fail(str(e))
    target = os.path.join(dest, callable_name + ".md")
    with open(target, "w", encoding="utf-8") as fh:
        fh.write("\n".join(head) + "\n\n" + "\n\n".join(parts) + "\n")
print(inherits, len(names))
print(" ".join(added))
print(len(unknown))
PYEOF
}

# render_claude_agents DEST_DIR
# The Claude Code projection of the roster (SPEC-0001
# ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES). A charter whose frontmatter
# names `always_loads:` is rendered into DEST_DIR as the charter followed, in
# that order, by each named node's body under "## Always loaded: <id>", its
# frontmatter stripped, so the role's system prompt carries those nodes and is
# the same bytes on every spawn (a cache-friendly prefix). The nodes stay the
# only home: the composed file is generated, and --check compares it with a
# fresh composition (check_claude_projections). A charter that names none is
# not rendered, and project_agents places it as it is. The orchestrator's
# composition is also rendered as _output-style-orchestrator.md, which
# place_orchestrator_style places as the project output style: the main
# session is no subagent, and an output style with keep-coding-instructions
# adds to Claude Code's own prompt where an `agent` setting would replace it
# (MAIN_SESSION_PLAYS_THE_ORCHESTRATOR). An id with no node in
# docs/graph/{method,skills,protocols}/ stops the run before the first agent is
# placed, naming the charter and the id.
render_claude_agents() {
    run_python -B - "$PROJECT_DIR/docs/graph" "$1" "$SEED_ROOT/tools" <<'PYEOF'
import os, sys
graph, dest, tools = sys.argv[1:4]
sys.path.insert(0, tools)
from agent_compose import ComposeError, adaptation_parts, load_adaptations, node_bodies, sections
from frontmatter import parse, FrontmatterError

home = node_bodies(graph)
try:
    adapted = load_adaptations(graph)
except ComposeError as e:
    sys.stderr.write(f"ERROR: {e}\n  Fix the named node and re-run; the Claude Code agents are unchanged.\n")
    sys.exit(1)

agents = os.path.join(graph, "agents")
STYLE = "_output-style-orchestrator.md"   # placed as .claude/output-styles/orchestrator.md
# A placed style is refreshed even when the orchestrator now composes nothing
# (an adaptation retired from a charter with no always_loads), so it cannot keep
# the retired text.
PLACED_STYLE = os.path.join(os.path.dirname(os.path.dirname(graph)), ".claude", "output-styles", "orchestrator.md")
out = {}
for name in sorted(os.listdir(agents)) if os.path.isdir(agents) else []:
    f = os.path.join(agents, name)
    if not name.endswith(".md") or name.startswith("_") or name in ("index.md", "README.md") \
            or not os.path.isfile(f):
        continue
    text = open(f, encoding="utf-8").read()
    try:
        meta, body = parse(text, f)
    except FrontmatterError:
        continue
    try:
        parts = [text.rstrip("\n")] + sections(meta, name, home) + adaptation_parts(meta, adapted)
    except ComposeError as e:
        sys.stderr.write(f"ERROR: {e} Fix the charter and re-run; the Claude Code agents are unchanged.\n")
        sys.exit(1)
    orchestrator = meta.get("name") == "orchestrator"
    if len(parts) == 1 and not (orchestrator and os.path.isfile(PLACED_STYLE)):
        continue
    if len(parts) > 1:
        out[name] = "\n\n".join(parts) + "\n"
    if orchestrator:
        # The main session is no subagent: it plays the orchestrator through
        # the project output style, which keeps Claude Code's own prompt.
        parts[0] = ("---\nname: orchestrator\ndescription: The session plays the CYPRESS "
                    "orchestrator (generated from docs/graph/agents/" + name + ").\n"
                    "keep-coding-instructions: true\n---\n\n" + body.strip("\n"))
        out[STYLE] = "\n\n".join(parts) + "\n"
os.makedirs(dest, exist_ok=True)
for name, text in out.items():
    with open(os.path.join(dest, name), "w", encoding="utf-8") as fh:
        fh.write(text)
PYEOF
}

# place_orchestrator_style RENDERED_DIR: the orchestrator's composition as
# .claude/output-styles/orchestrator.md, which settings.json selects.
place_orchestrator_style() {
    [[ -f "$1/_output-style-orchestrator.md" ]] && \
        place_generated "$1/_output-style-orchestrator.md" "$PROJECT_DIR/.claude/output-styles/orchestrator.md"
    return 0
}

# annotate_stale GRAPH NAME... — each stale projection name, followed by
# "(adaptation <node path>)" when its role has a bound role adaptation, from the
# seed's composer (the same binding the render used). A charter file name
# (04-tester.md), a callable name (tester.md) and the orchestrator output style
# all resolve to their charter. Prints the names space-separated.
annotate_stale() {
    run_python -B - "$SEED_ROOT/tools" "$@" <<'PY' 2>/dev/null || { shift; printf '%s' "$*"; }
import os, sys
sys.path.insert(0, sys.argv[1])
from agent_compose import _charters, load_adaptations
graph, names = sys.argv[2], sys.argv[3:]
found = load_adaptations(graph)
out = []
for n in names:
    stem = "orchestrator" if n.endswith("output-styles/orchestrator.md") else n[:-3] if n.endswith(".md") else n
    rec = next((found.get(m.get("id")) for f, _t, m, _b in _charters(graph)
                if f == n or m.get("name") == stem), None)
    out.append(f"{n} (adaptation {rec['path']})" if rec else n)
print(" ".join(out), end="")
PY
}

# check_claude_projections: --check for the Claude Code agents
# (ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES). Composes what an install would
# place and compares each agent with .claude/agents/: a composed one with its
# composition, any other with its charter. Writes nothing into the target.
# Returns 1 when one is stale.
check_claude_projections() {
    local dest="$PROJECT_DIR/.claude/agents" home="$PROJECT_DIR/docs/graph/agents"
    local rendered f name want stale=() rc=0
    if [[ -d "$dest" && -d "$home" ]]; then
        rendered="$(stage claude-check/agents)"
        render_claude_agents "$rendered" || exit 1
        for f in "$home"/*.md; do
            [[ -f "$f" ]] || continue
            name="${f##*/}"
            case "$name" in _*|index.md|README.md) continue ;; esac
            want="$f"; [[ -f "$rendered/$name" ]] && want="$rendered/$name"
            cmp -s "$want" "$dest/$name" || stale+=("$name")
        done
        [[ -f "$rendered/_output-style-orchestrator.md" ]] \
            && ! cmp -s "$rendered/_output-style-orchestrator.md" "$PROJECT_DIR/.claude/output-styles/orchestrator.md" \
            && stale+=(".claude/output-styles/orchestrator.md")
        if [[ ${#stale[@]} -eq 0 ]]; then
            log "claude-code agents up to date."
        else
            warn "claude-code agents are STALE: $(annotate_stale "$PROJECT_DIR/docs/graph" "${stale[@]}"). Their sources are the charter, the always_loads nodes and any role adaptation (python3 docs/graph/agent_compose.py --role <name> --inspect lists them). Recompose them from the nodes on disk: install.sh claude-code --recompose-agents (it writes .claude/agents/ and .claude/output-styles/orchestrator.md only); a session already running keeps the prompt it loaded, so start a new session to use the recomposed files"
            rc=1
        fi
    fi
    if [[ -d "$dest" ]]; then
        # DELIVERY_LINT: a rule that must reach a role is in that role's loaded prompt
        if out="$(run_python "$SEED_ROOT/tools/delivery_rules.py" "$dest" 2>&1)"; then
            log "claude-code agents carry every must-reach rule."
        else
            warn "$out"; rc=1
        fi
    fi
    check_claude_skill_projections || rc=1
    return $rc
}

# check_claude_skill_projections: the skills half of check_claude_projections
# (CHECK_FLAGS_A_DRIFTED_SKILL_PROJECTION). .claude/skills/<name>/SKILL.md is the
# projection of docs/graph/skills/<name>.md, project_skills' rule; one that
# differs from its node or is missing is stale. A skill directory with no graph
# home is the ORPHAN flag's business (check_harness_homes). Writes nothing.
# The remedy re-projects from the nodes and never writes one.
check_claude_skill_projections() {
    local dest="$PROJECT_DIR/.claude/skills" home="$PROJECT_DIR/docs/graph/skills" f name stale=()
    [[ -d "$dest" && -d "$home" ]] || return 0
    for f in "$home"/*.md; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"; name="${name%.md}"
        case "$name" in _*|index|README) continue ;; esac
        cmp -s "$f" "$dest/$name/SKILL.md" || stale+=("$name/SKILL.md")
    done
    if [[ ${#stale[@]} -eq 0 ]]; then
        log "claude-code skills up to date."
        return 0
    fi
    warn "claude-code skills are STALE: ${stale[*]}. Re-project them from the nodes on disk: install.sh claude-code --recompose-agents (it writes .claude/agents/, .claude/output-styles/orchestrator.md and .claude/skills/ only; no node under docs/graph/ is touched)"
    return 1
}

# log_lead_list REPORT: the second line of render_opencode_agents' report names
# the plant agents the lead may launch beyond the seed roster; one line says so
# (OPENCODE_LEAD_LAUNCHES_THE_PLANTS_LINT_CLEAN_AGENTS).
log_lead_list() {
    local added; added="$(sed -n 2p <<<"$1")"
    [[ -z "$added" ]] || log "opencode: the lead may also launch the plant's lint-clean agents beyond the seed roster: ${added// /, }"
}

# project_opencode_agents RENDERED_DIR: place each rendered opencode agent as
# .opencode/agents/<callable name>.md (OPENCODE_AGENT_IS_NATIVE) and the routing
# corpus beside them. An earlier seed projected the graph home's own file name
# (`02-implementer.md`), which OpenCode 2 reads as the id `02-implementer` and
# which carries a `tools:` list it drops silently; each such file is retired to
# a timestamped backup beside itself first, so a re-install leaves a roster the
# host loads and loses none of a plant's edits (OPENCODE_REINSTALL_RETIRES_OLD_SHAPE).
project_opencode_agents() {
    local rendered="$1" dest="$PROJECT_DIR/.opencode/agents" home="$PROJECT_DIR/docs/graph/agents"
    local f name stem bak
    ensure_dir "$dest"
    for f in "$home"/*.md; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"
        case "$name" in _*|index.md|README.md) continue ;; esac
        stem="${name%.md}"
        [[ -f "$rendered/${stem#[0-9][0-9]-}.md" && "$stem" != "${stem#[0-9][0-9]-}" ]] || continue
        [[ -e "$dest/$name" || -L "$dest/$name" ]] || continue
        bak="$(bak_path "$dest/$name")"
        mv "$dest/$name" "$bak" || die "could not retire $dest/$name"
        BACKUPS_MADE+=("$bak")
        log "  retired .opencode/agents/$name (the earlier shape OpenCode 2 does not load) -> $(basename "$bak")"
    done
    for f in "$rendered"/*.md; do
        [[ -f "$f" ]] || continue
        place_generated "$f" "$dest/${f##*/}"
    done
    [[ -f "$home/_routes.golden.tsv" ]] && \
        place_file "$home/_routes.golden.tsv" "$dest/_routes.golden.tsv"
    return 0
}

# check_opencode_projections: --check for the opencode projections
# (OPENCODE_CHECK_DETECTS_DRIFT). Renders what an install would place and
# compares it, name by name, with .opencode/agents/, backups excluded: a
# projection that differs, is missing, or has no graph home is stale. The
# routing corpus rides with the roster, so it is expected too. Writes nothing
# into the target; a map the renderer refuses exits as the install does, before
# any comparison. Returns 1 when a projection is stale, when the lead's launch
# list differs from the roster (OPENCODE_CHECK_NAMES_A_STALE_LEAD_LIST), or when
# a plant charter names a tool the permission table lacks
# (OPENCODE_PLANT_AGENT_UNKNOWN_TOOL_IS_DENIED_AND_NAMED; the renderer named each).
check_opencode_projections() {
    local dest="$PROJECT_DIR/.opencode/agents" home="$PROJECT_DIR/docs/graph/agents"
    local rendered f name stale=() report lead_rc=0
    rendered="$(stage opencode-check/agents)"
    report="$(render_opencode_agents "$rendered")" || exit 1
    check_opencode_lead_list "$rendered" || lead_rc=1
    if [[ "$(sed -n 3p <<<"$report")" != 0 ]]; then
        warn "opencode: $(sed -n 3p <<<"$report") tool name(s) in the plant's charters are not in the seed's opencode permission table and are denied (each is named above). Remove each from its charter's tools: line, or the seed adds it to the table; then re-run install.sh opencode"
        lead_rc=1
    fi
    for f in "$rendered"/*.md "$home/_routes.golden.tsv"; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"
        cmp -s "$f" "$dest/$name" || stale+=("$name")
    done
    for f in "$dest"/*; do
        [[ -e "$f" || -L "$f" ]] || continue
        name="${f##*/}"
        case "$name" in *.bak-*) continue ;; esac
        [[ -f "$rendered/$name" ]] && continue
        [[ "$name" == _routes.golden.tsv && -f "$home/$name" ]] && continue
        stale+=("$name")
    done
    local rc=$lead_rc out
    if [[ -d "$dest" ]]; then
        # DELIVERY_LINT (OPENCODE_CHECK_HOLDS_THE_MUST_REACH_RULES): the same
        # table as claude-code, each role found by its callable name
        if out="$(run_python "$SEED_ROOT/tools/delivery_rules.py" "$dest" 2>&1)"; then
            log "opencode agents carry every must-reach rule."
        else
            warn "$out"; rc=1
        fi
    fi
    check_opencode_skill_projections || rc=1
    check_opencode_config_shape || rc=1
    if [[ ${#stale[@]} -eq 0 ]]; then
        log "opencode projections up to date."
        return $rc
    fi
    warn "opencode projections are STALE: $(annotate_stale "$PROJECT_DIR/docs/graph" "${stale[@]}"). Their sources are the charter, the always_loads nodes and any role adaptation (python3 docs/graph/agent_compose.py --role <name> --inspect lists them). Recompose them from the nodes on disk: install.sh opencode --recompose-agents (it writes .opencode/agents/ and .opencode/skills/ only; a file in the earlier shape is moved to a backup beside it); a session already running keeps the prompt it loaded, so start a new session to use the recomposed files"
    return 1
}

# lead_launch_list FILE: the agents an opencode agent file's rules allow it to
# launch, one per line, sorted.
lead_launch_list() {
    [[ -f "$1" ]] || return 0
    sed -n 's/^  - {action: "subagent", resource: "\([^"*]*\)", effect: allow}$/\1/p' "$1" | LC_ALL=C sort
}

# check_opencode_lead_list RENDERED_DIR: OPENCODE_CHECK_NAMES_A_STALE_LEAD_LIST.
# The lead (the `primary` agent) launches the seed roster plus each lint-clean
# plant agent, a list generated at projection time; a roster that changed since
# leaves the placed list behind. Names what the roster adds and what the list
# still names, with the remedy. Writes nothing; returns 1 when they differ.
check_opencode_lead_list() {
    local lead want have adds drops
    lead="$(grep -lx 'mode: primary' "$1"/*.md 2>/dev/null | head -1 || true)"
    [[ -n "$lead" ]] || return 0
    want="$(lead_launch_list "$lead")"
    have="$(lead_launch_list "$PROJECT_DIR/.opencode/agents/${lead##*/}")"
    [[ "$want" == "$have" ]] && return 0
    adds="$(comm -23 <(printf '%s\n' "$want") <(printf '%s\n' "$have") | sed '/^$/d' | tr '\n' ' ')"
    drops="$(comm -13 <(printf '%s\n' "$want") <(printf '%s\n' "$have") | sed '/^$/d' | tr '\n' ' ')"
    warn "the lead's subagent list in .opencode/agents/${lead##*/} is stale against the roster:${adds:+ the roster adds ${adds% }}${adds:+${drops:+;}}${drops:+ the list still names ${drops% }}. Regenerate it from the roster: install.sh opencode --recompose-agents"
    return 1
}

# check_opencode_skill_projections: the skills half of --check for opencode
# (OPENCODE_CHECK_DETECTS_DRIFT). .opencode/skills/<name>/SKILL.md is the
# projection of docs/graph/skills/<name>.md, project_skills' rule; one that
# differs from its node or is missing is stale. Writes nothing.
check_opencode_skill_projections() {
    local dest="$PROJECT_DIR/.opencode/skills" home="$PROJECT_DIR/docs/graph/skills" f name stale=()
    [[ -d "$dest" && -d "$home" ]] || return 0
    for f in "$home"/*.md; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"; name="${name%.md}"
        case "$name" in _*|index|README) continue ;; esac
        cmp -s "$f" "$dest/$name/SKILL.md" || stale+=("$name/SKILL.md")
    done
    [[ ${#stale[@]} -eq 0 ]] && return 0
    warn "opencode skills are STALE: ${stale[*]}. Re-project them from the nodes on disk: install.sh opencode --recompose-agents (it writes .opencode/agents/ and .opencode/skills/ only; no node under docs/graph/ is touched)"
    return 1
}

# check_opencode_config_shape: a placed opencode.json that still carries a key
# OpenCode 2 reports as an unsupported legacy setting (the top-level
# `subagent_depth` an earlier seed shipped) is in the earlier shape; the host
# omits it with a warning, which would silently cap delegation at one level.
# Writes nothing.
check_opencode_config_shape() {
    local cfg="$PROJECT_DIR/opencode.json"
    [[ -f "$cfg" ]] || return 0
    if run_python -B -c 'import json, sys; sys.exit(0 if "subagent_depth" in json.load(open(sys.argv[1])) else 1)' "$cfg" 2>/dev/null; then
        warn "opencode.json is in the earlier shape: its top-level subagent_depth is an unsupported legacy setting on OpenCode 2, which omits it. The remedy depends on how the plant is upgraded: outside a graft, re-run install.sh opencode (it replaces the file and keeps the old one as a backup); inside a graft, which keeps the plant's file, merge the seed's integrations/opencode/opencode.json into it in Phase 3 (Reconcile the machinery), and graft.gate.kept-deltas names the lines it still lacks"
        return 1
    fi
    return 0
}

# place_docs_skeleton: install every knowledge artifact beneath the one
# docs/graph/ root. Plant-authored content is preserved: scaffold files
# and template leaves are added only when missing. The seed-owned
# machinery subtrees (protocols/skills/agents/method/templates) are
# fast-forwarded to the current seed — identical files untouched,
# changed files backed up for graft-audit to inspect (--force suppresses
# the per-file warning, never the backup).
place_docs_skeleton() {
    place_graph_scaffold
    place_graph_machinery
    [[ "${LEGAL_CORPUS:-}" == "yes" ]] && place_legal_corpus
    place_expertise
    local src="$SEED_ROOT/templates/docs" dest="$PROJECT_DIR/docs/graph" f rel
    log "populating missing unified-graph leaves in docs/graph/"
    while IFS= read -r -d '' f; do
        rel="${f#"$src"/}"         # quoted: an unquoted $src is a glob pattern
        # A `<name>.unfilled.md` beside the target is the plant's recorded
        # verdict (graft-audit --unfilled --rename): it looked at this scaffold
        # and declined it. Honour the marker — re-creating the blank leaf would
        # re-shadow the authored one a cold agent needs (D-SCAFFOLD).
        if [[ -e "$dest/${rel%.md}.unfilled.md" ]]; then
            continue
        fi
        place_if_missing "$f" "$dest/$rel"
    done < <(find "$src" -type f -print0)
}

# place_companion SRC_DIR DEST_DIR NODE_FILE
# place_tree for a skill's companion folder, less the files the node lists
# under `seed_only:` (paths relative to the folder): data the seed keeps for
# its own tools, which no plant session reads. The list is read from the
# node's frontmatter, one `  - path` item per line, as tools/frontmatter.py
# reads it.
place_companion() {
    local src="$1" dest="$2" node="$3" f rel
    local -a skip=()
    while IFS= read -r rel; do
        [[ -n "$rel" ]] && skip+=("$rel")
    done < <(awk 'NR==1 && $0=="---" {fm=1; next}
                  fm && $0=="---" {exit}
                  fm && /^[A-Za-z_]+:/ {key=$1; next}
                  fm && key=="seed_only:" && /^  - / {sub(/^  - /, ""); print}' "$node")
    ensure_dir "$dest"
    while IFS= read -r -d '' f; do
        rel="${f#"$src"/}"
        [[ ${#skip[@]} -gt 0 ]] && [[ " ${skip[*]} " == *" $rel "* ]] && continue
        place_file "$f" "$dest/$rel"
    done < <(find "$src" \( -type f -o -type l \) -not -name '*.pyc' \
                  -not -name '.DS_Store' -not -path '*/__pycache__/*' -print0)
}

# place_graph_machinery: the seed's method surface — protocols, skills
# (flattened <name>.md), agents, method/posture nodes, and the Tier-3
# template artifacts — lives INSIDE the graph as seed-owned routable
# nodes (kind protocol/skill/agent/method, origin: seed). This is the
# single home; any tool-dir copies are harness projections of it.
place_graph_machinery() {
    local g="$PROJECT_DIR/docs/graph"
    log "installing the method surface into docs/graph/ (protocols, skills, agents, method, templates)"
    # D2: every place_file below (place_tree calls through to it too) is now
    # tracked for RE-creation — see place_file. These are exactly the
    # seed-owned nodes fast-forwarded on EVERY install, regardless of adapter,
    # so a re-appearance here after PRIOR_INSTALL is meaningful, never noise.
    TRACK_RECREATION=1
    place_tree "$SEED_ROOT/protocols"   "$g/protocols" "*.md"
    place_tree "$SEED_ROOT/core/method" "$g/method"    "*.md"
    place_tree "$SEED_ROOT/agents"      "$g/agents"    "*.md"
    # the golden routing corpus rides with the roster so the kernel-
    # mandated router can run --eval (a graft exit gate) on EVERY harness,
    # not only where .claude/agents/ exists
    place_file "$SEED_ROOT/agents/_routes.golden.tsv" "$g/agents/_routes.golden.tsv"
    local d name
    for d in "$SEED_ROOT/skills"/*/; do
        name="${d%/}"; name="${name##*/}"
        place_file "${d%/}/SKILL.md" "$g/skills/$name.md"
        # A skill's companion folder (skills/<name>/<name>/) lands beside its
        # node as docs/graph/skills/<name>/, so the node's relative links
        # (<name>/references/...) resolve in the seed, the graph and every
        # projection alike (project_skills carries it one level down).
        if [[ -d "${d%/}/$name" ]]; then
            place_companion "${d%/}/$name" "$g/skills/$name" "${d%/}/SKILL.md"
        fi
    done
    place_tree "$SEED_ROOT/templates" "$g/templates"
    TRACK_RECREATION=0
}

# corpus_pages DIR [NAME_GLOB] — count corpus pages in DIR.
#
# `-type f -o -type l`, never `-type f` alone, and place_tree learned this first:
# "under --symlink the graph home is a tree of SYMLINKS into the seed, so a bare
# `-type f` matches none of them". The completeness check below repeated the
# mistake on its own terms, and the result was that `--legal-corpus yes
# --symlink` ALWAYS died with "placed partially (0 of 16 pages)" while all
# sixteen pages sat there, correct, as links. The check written to prevent a
# partial corpus was the only thing preventing a whole one.
# Backups are excluded because they are not pages — counting them is what let a
# shortfall hide behind `.bak-*` siblings.
corpus_pages() {
    local dir="$1" glob="${2:-*}"
    [[ -d "$dir" ]] || { printf '0\n'; return 0; }
    find "$dir" \( -type f -o -type l \) -name "$glob" -not -name '*.bak-*' \
        | wc -l | tr -d ' '
}

# place_legal_corpus: the seed's legal-corpus/, placed WHOLE under the plant's
# docs/graph/legal/corpus/ on the owner's explicit `--legal-corpus yes`.
#
# Whole, and the word is load-bearing. `agent.legal` runs without WebSearch or
# WebFetch, and its shell runs only the routing and lookup tools: this corpus
# plus the plant's own legal leaf is the ONLY law it can reach, and its charter
# turns a corpus gap into a refusal rather than a reconstructed citation. That
# design is what makes a PARTIAL corpus worse than
# none — a missing page reads to the analyst exactly like an instrument that
# does not exist, so a well-meaning import filter silently converts "nobody
# copied this" into "this does not apply", which is the one answer the refusal
# rule exists to prevent. Relevance is expressed downstream, as an instruction
# in docs/graph/legal/index.md that the owner revises as the project evolves.
#
# Until 7.11.0 nothing placed it at all: the corpus lived in the seed, the
# analyst read only the plant, and every plant's legal/ held one empty scaffold.
place_legal_corpus() {
    local src="$SEED_ROOT/legal-corpus" dest="$PROJECT_DIR/docs/graph/legal/corpus"
    [[ -d "$src" ]] || die "missing legal-corpus/ in the seed: $src"
    log "installing legal-corpus/ WHOLE into docs/graph/legal/corpus/"
    place_tree "$src" "$dest"
    local want have
    want="$(corpus_pages "$src")"
    have="$(corpus_pages "$dest")"
    # A partial corpus is the failure mode this whole feature exists to avoid,
    # so it is checked rather than assumed — and the check counts CORPUS PAGES.
    # `find -type f` counted the `.bak-*` siblings a re-install leaves behind,
    # so every backup raised `have` by one and masked a real shortfall; with
    # four backups present, twelve pages of a sixteen-page corpus satisfied it.
    # A SHORTFALL is the failure; a surplus is not. `-eq` treated both the same
    # and the message said "placed partially" for either, so a plant that did
    # exactly what the notice below tells it to do — run a research-scout ingest
    # and land its own national statute under this directory — got
    # "placed partially (17 of 16 pages)" and could never install again. The
    # installer bricked a plant for following its own printed instruction.
    #
    # `-lt` is the die: a missing page is indistinguishable from an instrument
    # that does not apply, which is what this whole feature exists to prevent.
    # A surplus is the plant's own ingest, it is named rather than counted
    # silently, and it is NOT a reason to refuse — the seed does not own that
    # directory exclusively once a plant has reasoned from it.
    if [[ "$have" -lt "$want" ]]; then
        die "legal corpus placed partially ($have of $want pages) — a subset makes a\
 missing page indistinguishable from an instrument that does not apply"
    fi
    if [[ "$have" -gt "$want" ]]; then
        # NAME them. `agent.legal` runs without WebSearch or WebFetch, its shell
        # runs only the routing and lookup tools, and it reads this directory as
        # the only law it can reach, so a stray note dropped here is
        # announced as "a plant ingest" and then read as an INSTRUMENT. Saying
        # how many is not enough; the owner has to be able to see which.
        log "  docs/graph/legal/corpus/ carries $((have - want)) page(s) beyond the"
        log "  $want the seed ships — a plant ingest, left in place:"
        while IFS= read -r _extra; do
            [[ -n "$_extra" ]] && log "    ${_extra#"$dest/"}"
        done < <(comm -13 \
                   <(cd "$src" && find . -name '*.md' | sort) \
                   <(cd "$dest" && find . -name '*.md' -not -name '*.bak-*' | sort) \
                 | sed "s|^\./|$dest/|")
        log "  agent.legal reads this directory as law — check that each is an"
        log "  instrument and not a note."
    fi
    local _instruments
    _instruments="$(cd "$dest" && find . -name '*.md' -not -name 'README.md' \
                      -not -name '_schema.md' -not -name 'index.md' | wc -l | tr -d ' ')"
    log "  docs/graph/legal/corpus/  ($want files, of which $_instruments are instruments —"
    log "  the rest are README/_schema/index scaffolding. The whole corpus; scope it in"
    log "  legal/index.md, never by deleting pages)"

    # The corpus travels with its CHECKER. A plant received
    # legal-corpus/_schema.md — the contract a corpus page must satisfy — and no
    # instrument to check anything against it, while seven other linters did
    # travel. agent.legal reads this directory as the only law it can reach and
    # runs without WebSearch or WebFetch, its shell running only the routing and
    # lookup tools, so a plant that ingests its own national
    # statute had the contract, the reader, and no way to tell a malformed entry
    # from a good one. An entry missing `verified` still LOOKS like an entry, so
    # the refusal that discipline depends on never fires.
    #
    # Conditional on purpose: it ships when the corpus does, and only then. A
    # plant with `--legal-corpus no` has nothing for it to lint.
    place_file "$SEED_ROOT/tests/legal-lint.py" "$PROJECT_DIR/docs/graph/legal-lint.py"
    log "  docs/graph/legal-lint.py  (the corpus travels with its checker)"

    # The EU and international layers are jurisdiction-neutral. The national
    # layer is only as wide as what has been ingested, and the gap is a fact
    # worth stating loudly: an analyst that cannot see a national instrument
    # cannot tell it was never ingested from its not existing, and the nearest
    # neighbour's statute is not a substitute for it.
    local have; have="$(corpus_jurisdictions | tr '\n' ' ')"
    if [[ -z "${LEGAL_JURISDICTION:-}" ]]; then
        log "  national layer carried: ${have:-none} — no --legal-jurisdiction given, so"
        log "  nothing says which of these (if any) is this plant's. Name it."
    elif corpus_jurisdictions | grep -qx "$LEGAL_JURISDICTION"; then
        log "  national layer: '$LEGAL_JURISDICTION' is carried by the corpus"
    else
        log ""
        log "  NATIONAL LAYER MISSING for '$LEGAL_JURISDICTION' — the corpus carries ${have:-none}."
        log "  The EU and international pages still apply; the national statutes of"
        log "  '$LEGAL_JURISDICTION' are NOT in the corpus and must not be inferred from a"
        log "  neighbouring jurisdiction's. Record them in docs/graph/legal/index.md"
        log "  under 'Not in the corpus at all' and run a research-scout ingest"
        log "  (protocols/ingest-library.md flow, legal-corpus/_schema.md contract);"
        log "  agent.legal correctly refuses on them until it lands."
    fi
}

# --- selective placement of corpus knowledge (SPEC-0001 §6) ------------------
#
# The owner confirms a list of corpus pages (`--expertise <ids>`, usually after
# reading `--expertise propose`); this arm places exactly those, records each
# with the SHA-256 of the bytes it wrote in the stamp's `expertise` key, and on
# every later install re-applies the record: a page whose bytes still equal the
# recorded hash is refreshed from the running seed, a page the plant changed or
# authored is left and named for graft Phase 4. Modelled on the legal corpus,
# but selective: the legal corpus is placed whole, this arm places a list, and
# it never writes under docs/graph/legal/.
#
# expertise_py MODE [ID] is the arm's one home of the rules, so the plan, the
# check and the bytes cannot disagree:
#   plan    validate the listed ids and the recorded ones, then print one line
#           per page: ERR, PLACE (with new|refresh|same|recreate), EDITED,
#           OWNED or WITHDRAWN, and an ENTRY line per id of the new record
#   check   the --check lines for each recorded page; exits 1 when one is
#           missing, stale or withdrawn
#   render  print the bytes the installer places for ID
# It prints and never writes: the placement goes through place_state (staging
# into $STAGE) and place_generated (into the target), so SINGLE_WRITER holds
# without a new exception. It reads the stamp only when the stamp is a regular
# file, for the reason stamp_field gives.
EXPERTISE_PLAN=()
EXPERTISE_DONE=0
expertise_py() {
    SEED_ROOT="$SEED_ROOT" PROJECT_DIR="$PROJECT_DIR" SEED_VERSION="${SEED_VERSION:-}" \
    EXPERTISE_LIST="${EXPERTISE:-}" run_python -B - "$@" <<'PYEOF'
import hashlib, json, os, re, sys
from pathlib import Path

seed, target = Path(os.environ["SEED_ROOT"]), Path(os.environ["PROJECT_DIR"])
version = os.environ["SEED_VERSION"]
mode = sys.argv[1]
HOMES = {"library-corpus": "libraries", "tool-corpus": "tools", "skill-corpus": "skills"}
ID = re.compile(r"^(library-corpus|skill-corpus|tool-corpus)/([A-Za-z0-9][A-Za-z0-9._-]*)/([A-Za-z0-9][A-Za-z0-9._-]*)$")
# A generic procedure has no stack key: skill-corpus/<name>, the same groups
# with an empty key, so every reader below takes either form alike.
FLAT_SKILL = re.compile(r"^(skill-corpus)/()([A-Za-z0-9][A-Za-z0-9._-]*)$")


def parse_id(cid):
    return ID.match(cid) or FLAT_SKILL.match(cid)


HEX = re.compile(r"^[0-9a-f]{64}$")
FRONTMATTER = re.compile(r"^---\n(.*?\n)---(?:\n|$)", re.S)


class Refused(Exception):
    pass


def dest(cid):
    m = parse_id(cid)
    return f"docs/graph/{HOMES[m.group(1)]}/{m.group(3)}.md"


def source(cid):
    return seed / f"{cid}.md"


def render(cid):
    raw = source(cid).read_bytes()
    if not cid.startswith("skill-corpus/"):
        return f"<!-- origin: corpus@{version} id: {cid} -->\n".encode("utf-8") + raw
    text = raw.decode("utf-8")
    m = FRONTMATTER.match(text)
    if not m:
        raise Refused(f"{cid}: the seed's page carries no node frontmatter, so it cannot be placed as a skill node")
    fm, line = m.group(1), f"origin: corpus@{version}"
    if re.search(r"^origin:.*$", fm, re.M):
        new = re.sub(r"^origin:.*$", line, fm, count=1, flags=re.M)
    else:
        new = fm + line + "\n"
    return ("---\n" + new + text[len("---\n") + len(fm):]).encode("utf-8")


def digest(data):
    return hashlib.sha256(data).hexdigest()


COMPANION_PATH = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*(/[A-Za-z0-9][A-Za-z0-9._-]*)*$")


def seed_only(cid):
    """The `seed_only:` list of a skill page's frontmatter: companion files the
    seed keeps and never places (skill-corpus/README.md, "Companion folder")."""
    m = FRONTMATTER.match(source(cid).read_text(encoding="utf-8", errors="replace"))
    out, inside = [], False
    for line in (m.group(1) if m else "").splitlines():
        if re.match(r"^seed_only\s*:", line):
            inside = True
            continue
        if inside:
            item = re.match(r"^\s+-\s+(.+?)\s*$", line)
            if not item:
                break
            out.append(item.group(1).strip("'\""))
    return out


def companion(cid):
    """(path inside the folder, seed file) of each file a skill page's companion
    folder places, sorted. The folder is the directory beside the page with
    the page's own name; its `seed_only:` files, bytecode and links are left
    out. [] when there is none."""
    if not cid.startswith("skill-corpus/"):
        return []
    d = seed / cid
    if d.is_symlink() or not d.is_dir():
        return []
    skip = set(seed_only(cid))
    out = []
    for f in sorted(d.rglob("*")):
        r = f.relative_to(d).as_posix()
        if f.is_symlink() or not f.is_file() or r in skip or f.name == ".DS_Store" \
                or f.suffix == ".pyc" or "__pycache__" in r.split("/"):
            continue
        out.append((r, f))
    return out


def units(cid):
    """(placed path, renderer) of everything an id places: its page first, then
    each companion file in the folder named after the page, beside it."""
    page = dest(cid)
    out = [(page, lambda: render(cid))]
    for r, f in companion(cid):
        out.append((f"{page[:-3]}/{r}", (lambda f=f: f.read_bytes())))
    return out


def render_unit(cid, rel):
    for path, make in units(cid):
        if path == rel:
            return make()
    raise Refused(f"{cid}: places nothing at {rel}")


def on_disk(rel):
    """The bytes at the placed path, or None when it is absent, a link or not
    a regular file: a link is never read through."""
    p = target / rel
    if p.is_symlink() or not p.is_file():
        return None
    return p.read_bytes()


def present(rel):
    p = target / rel
    return p.exists() or p.is_symlink()


def why_not(cid):
    """Why a listed id cannot be placed, or None."""
    if cid.startswith("/") or ".." in cid.split("/"):
        return f"{cid}: holds '..' or starts with '/'; an id is a seed path such as library-corpus/<key>/<name>"
    if not parse_id(cid):
        return (f"{cid}: names no page under library-corpus/, skill-corpus/ or tool-corpus/ "
                f"(an id is <corpus>/<key>/<name>, or skill-corpus/<name> for a generic procedure, "
                f"without .md; the legal and agent corpora are not placed this way)")
    if not source(cid).is_file():
        return f"{cid}: the seed carries no {cid}.md"
    name = parse_id(cid).group(3)
    if cid.startswith("skill-corpus/"):
        if not FRONTMATTER.match(source(cid).read_text(encoding="utf-8", errors="replace")):
            return f"{cid}: the page carries no node frontmatter, so it cannot be placed as a skill node"
        if (seed / "skills" / name / "SKILL.md").is_file():
            return f"{cid}: places at {dest(cid)}, a seed-owned skill node"
        for r, _ in companion(cid):
            if not COMPANION_PATH.match(r):
                return f"{cid}: its companion folder holds {r!r}, a path outside the plain alphabet the record allows"
    if (seed / "templates" / "docs" / dest(cid)[len("docs/graph/"):]).is_file():
        return f"{cid}: places at {dest(cid)}, a scaffold leaf the seed places"
    return None


def recorded_entries():
    """The stamp's `expertise` entries, validated; [] when there is none."""
    stamp = target / ".cypress" / "seed.json"
    if stamp.is_symlink() or not stamp.is_file():
        return []
    try:
        data = json.loads(stamp.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return []          # preflight_state_record owns an unreadable stamp
    if not isinstance(data, dict) or "expertise" not in data:
        return []
    record = data["expertise"]
    if not isinstance(record, list):
        raise Refused(f".cypress/seed.json records 'expertise' as a JSON {type(record).__name__}, not a list")
    out, seen = [], set()
    for e in record:
        ok = (isinstance(e, dict) and all(isinstance(e.get(k), str) for k in ("id", "path", "sha256"))
              and parse_id(e["id"]) and ".." not in e["id"].split("/")
              and e["path"] == dest(e["id"]) and HEX.match(e["sha256"]) and e["id"] not in seen)
        if not ok:
            raise Refused(f".cypress/seed.json holds an expertise entry that is not "
                          f"{{id, path, sha256}} with the path its id places at, or repeats an id: {json.dumps(e)}")
        files = e.get("files", [])
        folder = e["path"][:-3] + "/"
        if not isinstance(files, list) or not all(
                isinstance(x, dict) and isinstance(x.get("path"), str) and isinstance(x.get("sha256"), str)
                and x["path"].startswith(folder) and COMPANION_PATH.match(x["path"][len(folder):])
                and HEX.match(x["sha256"]) for x in files):
            raise Refused(f".cypress/seed.json holds an expertise entry whose 'files' is not a list of "
                          f"{{path, sha256}} under {folder}: {json.dumps(e)}")
        seen.add(e["id"])
        out.append(e)
    return out


def plan():
    recorded = {e["id"]: e for e in recorded_entries()}
    listed = []
    if os.environ.get("EXPERTISE_LIST"):
        for cid in os.environ["EXPERTISE_LIST"].split(","):
            if cid not in listed:
                listed.append(cid)
    errs = [why_not(c) if c else "an empty id in the list (two commas, or a trailing one)" for c in listed]
    errs = [e for e in errs if e]
    good = [c for c in listed if c and not why_not(c)]
    by_dest = {}
    for c in good:
        by_dest.setdefault(dest(c), []).append(c)
    for d, ids in sorted(by_dest.items()):
        if len(ids) > 1:
            errs += [f"{c}: places at {d}, as {', '.join(x for x in ids if x != c)} does; list one of them" for c in ids]
    owner = dict((dest(r), r) for r in recorded)
    for c in good:
        r = owner.get(dest(c))
        if r and r != c:
            errs.append(f"{c}: places at {dest(c)}, which the recorded id {r} already owns (.cypress/seed.json expertise)")
    if errs:
        for e in errs:
            print("ERR\t" + e)
        return
    entries = {}
    for cid in sorted(set(recorded) | set(good)):
        rel, rec = dest(cid), recorded.get(cid)
        if not source(cid).is_file():
            print(f"WITHDRAWN\t{cid}\t{rel}")
            entries[cid] = rec
            continue
        if rec is None and present(rel):
            print(f"OWNED\t{cid}\t{rel}")
            continue
        recorded_sha = {rel: rec["sha256"]} if rec else {}
        for x in (rec or {}).get("files", []):
            recorded_sha[x["path"]] = x["sha256"]
        kept = {}
        placed = set()
        for path, make in units(cid):
            placed.add(path)
            part = "page" if path == rel else "companion"
            new, disk, was = make(), on_disk(path), recorded_sha.get(path)
            if was is None:
                if present(path):
                    print(f"OWNED\t{cid}\t{path}")
                    continue
                how = "new"
            elif not present(path):
                how = "recreate"
            elif disk is None or digest(disk) != was:
                print(f"EDITED\t{cid}\t{path}")
                kept[path] = was
                continue
            else:
                how = "same" if disk == new else "refresh"
            print(f"PLACE\t{cid}\t{path}\t{digest(new)}\t{how}\t{part}")
            kept[path] = digest(new)
        for path, was in sorted(recorded_sha.items()):
            if path not in placed:
                print(f"WITHDRAWN\t{cid}\t{path}")
                kept[path] = was
        entries[cid] = {"id": cid, "path": rel, "sha256": kept[rel],
                        "files": [{"path": k, "sha256": v} for k, v in sorted(kept.items()) if k != rel]}
    for cid in sorted(entries):
        e = entries[cid]
        files = ";".join(f"{x['path']}={x['sha256']}" for x in e.get("files", []))
        print(f"ENTRY\t{e['id']}\t{e['path']}\t{e['sha256']}\t{files}")


def check():
    try:
        record = recorded_entries()
    except Refused as exc:
        print(f"[seed] WARNING: --check: the expertise record cannot be read: {exc}", file=sys.stderr)
        return 1
    if not record:
        return 0
    bad = edited = 0
    for e in sorted(record, key=lambda x: x["id"]):
        cid, rel = e["id"], e["path"]
        if not source(cid).is_file():
            print(f"[seed] WARNING: --check: expertise id {cid} is recorded but the running seed no longer "
                  f"carries it; {rel} and its record entry are left as they are, and graft Phase 4 decides "
                  f"whether the plant keeps the page", file=sys.stderr)
            bad = 1
        else:
            current = dict(units(cid))
            for path, was in [(rel, e["sha256"])] + [(x["path"], x["sha256"]) for x in e.get("files", [])]:
                if path not in current:
                    print(f"[seed] WARNING: --check: expertise file {path} ({cid}) is recorded but the running "
                          f"seed no longer places it; left as it is", file=sys.stderr)
                    bad = 1
                elif not present(path):
                    print(f"[seed] WARNING: --check: expertise page {path} ({cid}) is missing; re-run install.sh "
                          f"to place it again", file=sys.stderr)
                    bad = 1
                elif on_disk(path) is None or digest(on_disk(path)) != was:
                    print(f"[seed] --check: expertise page {path} ({cid}) was edited by the plant; left for graft "
                          f"Phase 4 to merge the corpus's newer layer into it")
                    edited += 1
                elif digest(current[path]()) != was:
                    print(f"[seed] WARNING: --check: expertise page {path} ({cid}) is stale: the running seed would "
                          f"place newer bytes; re-run install.sh to refresh it", file=sys.stderr)
                    bad = 1
            recorded = {rel} | {x["path"] for x in e.get("files", [])}
            for path in sorted(set(current) - recorded):
                if not present(path):
                    print(f"[seed] WARNING: --check: expertise file {path} ({cid}) is missing; re-run install.sh "
                          f"to place it", file=sys.stderr)
                    bad = 1
    if not bad and not edited:
        print(f"[seed] --check: the expertise pages are up to date ({len(record)} recorded).")
    elif not bad:
        print(f"[seed] --check: no recorded expertise page is missing or stale; the {edited} "
              f"plant-edited one(s) above wait for graft Phase 4.")
    return bad


try:
    if mode == "plan":
        plan()
    elif mode == "check":
        sys.exit(check())
    elif mode == "render":
        cid = sys.argv[2]
        sys.stdout.buffer.write(render_unit(cid, sys.argv[3]) if len(sys.argv) > 3 else render(cid))
except Refused as exc:
    print("ERR\t" + str(exc))
    if mode != "plan":
        sys.exit(1)
PYEOF
}

# preflight_expertise: the arm's plan, computed before the first write so a bad
# list refuses with the target unchanged (UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING),
# and so does a listed id whose destination a different recorded id owns. It
# runs on every install that writes, because a silent one re-applies the record.
preflight_expertise() {
    local out line errs=() kind rest
    out="$(expertise_py plan 2>&1)" || die "the --expertise plan could not be computed:
$out
Nothing has been written."
    while IFS= read -r line; do
        [[ -n "$line" ]] || continue
        kind="${line%%	*}"; rest="${line#*	}"
        case "$kind" in
            ERR)                                  errs+=("$rest") ;;
            PLACE|EDITED|OWNED|WITHDRAWN|ENTRY)   EXPERTISE_PLAN+=("$line") ;;
            *) die "the --expertise plan printed an unexpected line: $line
Nothing has been written." ;;
        esac
    done <<<"$out"
    [[ ${#errs[@]} -eq 0 ]] && return 0
    local msg="refusing --expertise; each id named below cannot be placed:" e
    for e in "${errs[@]}"; do msg+=$'\n  '"$e"; done
    msg+=$'\n'"Fix the list (\`install.sh <host> --expertise propose\` prints the ids this"
    msg+=$'\n'"project matches) and re-run. Nothing has been written."
    die "$msg"
}

# place_expertise: carry out the plan, once per run (each adapter calls
# place_docs_skeleton, and the first call places every page the projections
# then read). Each page is rendered into $STAGE through place_state and placed
# through place_generated, so an unchanged page is left alone, a changed one is
# backed up first (BACKUP_BEFORE_REPLACE), and the page is a real file in both
# link modes: it carries a line the seed's copy does not.
place_expertise() {
    [[ $EXPERTISE_DONE -eq 0 ]] || return 0
    EXPERTISE_DONE=1
    [[ ${#EXPERTISE_PLAN[@]} -gt 0 ]] || return 0
    local line kind cid rel sha how part staged
    log "placing the corpus pages recorded or listed for this plant (--expertise)"
    for line in "${EXPERTISE_PLAN[@]}"; do
        IFS='	' read -r kind cid rel sha how part <<<"$line"
        case "$kind" in
            PLACE)
                staged="$STAGE/expertise/$rel"
                place_state <(expertise_py render "$cid" "$rel") "$staged"
                place_generated "$staged" "$PROJECT_DIR/$rel"
                # a companion file is named only when it was re-placed; its
                # page's line already says where the folder came from
                [[ "$part" != "companion" || "$how" == "recreate" ]] || continue
                case "$how" in
                    new)      log "  $rel  ($cid, corpus@$SEED_VERSION)" ;;
                    refresh)  log "  $rel  refreshed from the running seed ($cid, corpus@$SEED_VERSION)" ;;
                    recreate) log "  $rel  RE-PLACED: .cypress/seed.json records $cid and the plant had"
                              log "    deleted the page. The record holds the owner's decision; remove the id from it to drop the page." ;;
                esac
                ;;
            EDITED)
                log "  $rel: the plant edited this corpus page ($cid); left as it is, for graft Phase 4 to merge the corpus's newer layer into it" ;;
            OWNED)
                log "  $rel: the plant's own page, not placed by the installer; left as it is and $cid not recorded, for graft Phase 4 to merge the corpus page into it" ;;
            WITHDRAWN)
                warn "expertise: .cypress/seed.json records $cid, which the running seed no longer"
                warn "  carries; $rel and its record entry are left as they are."
                warn "  graft Phase 4 decides whether the plant keeps the page as its own." ;;
        esac
    done
}

# check_expertise: the fourth part of --check (EXPERTISE_CHECK_NAMES_MISSING_OR_STALE).
# Silent for a plant that records no `expertise`; writes nothing.
check_expertise() {
    expertise_py check
}

# place_graph_scaffold: drop the knowledge-graph home (schema, linter,
# router index, empty nodes/) into docs/graph/. Add missing files only.
place_graph_scaffold() {
    local g="$PROJECT_DIR/docs/graph"
    log "ensuring unified knowledge graph in docs/graph/"
    ensure_dir "$g/nodes"
    place_if_missing "$SEED_ROOT/templates/knowledge-graph/_schema.md" "$g/_schema.md"
    # The frontmatter reader the graph engines share. NOT add-if-missing: it is
    # seed-owned code that every engine beside it imports, and a plant holding a
    # stale copy while the engines expect the current one is a crash, not a
    # customization. `place_file` fast-forwards it with a backup like any other
    # seed-owned file.
    place_file "$SEED_ROOT/templates/knowledge-graph/frontmatter.py" "$g/frontmatter.py"
    place_if_missing "$SEED_ROOT/templates/knowledge-graph/graph-lint.py" "$g/graph-lint.py"
    place_if_missing "$SEED_ROOT/templates/knowledge-graph/spec-lint.py" "$g/spec-lint.py"
    place_if_missing "$SEED_ROOT/templates/knowledge-graph/grill-lint.py" "$g/grill-lint.py"
    # the agent router is kernel-mandated on EVERY harness ("python3
    # docs/graph/agent-lint.py --route"); claude-code additionally projects
    # it to .claude/agent-lint.py. Unlike the graph engines (add-if-missing,
    # reconciled by graft-graph-engine.py), the router carries NO project
    # config, so it fast-forwards like machinery: identical -> untouched,
    # changed -> backed up and replaced (graft-audit inspects the backup).
    place_file "$SEED_ROOT/integrations/claude-code/agent-lint.py" "$g/agent-lint.py"
    # ...and the reader it imports, beside it. Every copy of an engine needs one:
    # they are standalone scripts, so the import resolves next to the script.
    # the agnosticism floor travels with the graph for the same reason: it
    # carries NO project config (forbidden tokens are --forbid at call time,
    # never baked in), so it fast-forwards like the router. It is available,
    # not mandatory -- it applies to artifacts a plant intends to be reusable
    # (a harvest candidate, a shared component), never to the plant's own
    # project-specific knowledge, where naming the project is correct.
    place_file "$SEED_ROOT/tools/agnosticism-lint.py" "$g/agnosticism-lint.py"
    # the prose floor under the humanizer skill: detectable AI-writing tells
    # plus the fact-preservation check (--against <rev>). Config-free, so it
    # fast-forwards like the router; it applies to prose a person reads.
    place_file "$SEED_ROOT/tools/prose-lint.py" "$g/prose-lint.py"
    # the brief composer: a delegation brief from the canonical templates, so
    # the bootstrap blocks are verbatim by construction (delegation.briefs).
    place_file "$SEED_ROOT/tools/brief.py" "$g/brief.py"
    # the role composer: the one composition of a role's charter, always-loaded
    # nodes and plant adaptation (SPEC-0001 ROLE_ADAPTATION_IS_COMPOSED_ONCE).
    # It sits beside brief.py, status-hook's plant and graph-lint.py, which load
    # it by path, and beside frontmatter.py, which it reads. Config-free, so it
    # fast-forwards like the router.
    place_file "$SEED_ROOT/tools/agent_compose.py" "$g/agent_compose.py"
    # the cycle driver (SPEC-0005): one read of the plan, the spawn log, the
    # batch record, the question files and git prints the build cycle's state;
    # it loads grill-lint.py beside it. Config-free, so it fast-forwards like
    # the router.
    place_file "$SEED_ROOT/tools/cycle.py" "$g/cycle.py"
    # the lifecycle status register: lint + query over every status-bearing
    # artifact. Config-free (vocabulary is the schema's), so it fast-forwards
    # like the router. A session-start hook injects its --summary once.
    place_file "$SEED_ROOT/tools/status-register.py" "$g/status-register.py"
    # the session-metrics reader (SPEC-0006): deliver runs its lint role on the
    # entry it appends to changelog.md; harvest reads its query role. Config-free
    # (the labels come from the deliver node at run time), so it fast-forwards
    # like the router.
    place_file "$SEED_ROOT/tools/session-metrics.py" "$g/session-metrics.py"
    # the code anchor (ADR-0018): the session-start hooks call it to record
    # and compare the code state. Config-free, so it fast-forwards like the
    # router. It writes no anchor at install time (SPEC-0003 owns that file).
    place_file "$SEED_ROOT/tools/code-anchor.py" "$g/code-anchor.py"
    # ...and the seed's path rules it imports, beside it (standalone scripts
    # resolve their imports next to themselves; same fast-forward class).
    place_file "$SEED_ROOT/tools/source_paths.py" "$g/source_paths.py"
    # the source index (SPEC-0007): impact, affected-tests and anchors queries
    # over the plant's code. Config-free (the plant's test config is its own
    # docs/graph/source-index.json, never placed), so it fast-forwards like the
    # router; its cache under .cypress/source-index/ is derived scratch the
    # next query rebuilds (ADR-0029): the installer carries none, and its last
    # step runs the placed build (build_source_index), which writes it. It
    # loads source_paths.py, plant_walk.py and source_readers.py by path, beside it.
    place_file "$SEED_ROOT/tools/source-index.py" "$g/source-index.py"
    place_file "$SEED_ROOT/tools/plant_walk.py" "$g/plant_walk.py"
    # ...and the stack readers (Java, Thymeleaf, YAML/Compose, SQL, Dockerfile,
    # nginx) it loads by path, beside it; same fast-forward class.
    place_file "$SEED_ROOT/tools/source_readers.py" "$g/source_readers.py"
    # the worth check (SPEC-0009): flags a test whose only assertions read back
    # a literal the same change adds. Config-free (it reads TEST_GLOBS from the
    # plant's spec-lint.py, as source-index.py does; its baseline,
    # docs/graph/worth-baseline.txt, is the plant's own and never placed), so it
    # fast-forwards like the router.
    place_file "$SEED_ROOT/tools/worth-check.py" "$g/worth-check.py"
    place_if_missing "$SEED_ROOT/templates/knowledge-graph/index.md" "$g/index.md"
    fill_plant_facts "$g/index.md"
    log "  run /initialize — it forks on whether this target has source to scout:"
    log "    source present -> protocol.grow (author the graph from that evidence)"
    log "    empty repo     -> protocol.from-scratch (nine-phase bootstrap)"
}

# fill_plant_facts INDEX
# The router's `plant:` block holds the four facts only the owner can assert
# (schema §"The plant: block"). A value passed on the command line replaces a
# PLACEHOLDER line only — a value the plant already declares is never
# overwritten. Whatever is still a placeholder afterwards is named as a NEXT
# STEP, because an agent otherwise re-asks or guesses it.
fill_plant_facts() {
    local idx="$1" out_log
    out_log="$(stage "plant-facts.log")"
    # Three states, not two. A project grown before the `plant:` block existed
    # has no block at all — no placeholder line to match — and the old code
    # read that as "already declared", suppressed the write AND the NEXT STEP
    # warning, and left the block missing. "Absent" and "already declared" are
    # opposite states. The canonical block shape is read from the index
    # template so it keeps one home.
    #
    # Writes to a staged file rather than capturing via `$(...)` around its own
    # heredoc: bash 3.2 (macOS's system bash, the gate's other CI leg) misparses
    # a heredoc nested inside a command substitution once another heredoc
    # follows later in the same script — install_github_copilot's skill loop,
    # ~400 lines down, was read as shell text instead of heredoc data.
    # Reproduced under bash 3.2.25 and 3.2.57 with `bash -n`; gone the moment
    # this heredoc's `$(...)` wrapper is removed.
    PLANT_ENV="${PLANT_ENV:-}" PLANT_ATTR="${PLANT_ATTR:-}" \
        PLANT_DLANG="${PLANT_DLANG:-}" PLANT_CLANG="${PLANT_CLANG:-}" \
        PROJECT_DIR="$PROJECT_DIR" \
        run_python - "$idx" "$SEED_ROOT/templates/knowledge-graph/index.md" \
        > "$out_log" <<'PYEOF' || die "could not write the plant: block into $idx"
import os, re, sys
from pathlib import Path

KEYS = ("environment_class", "commit_attribution",
        "deliverable_language", "comment_language")
VALUES = dict(zip(KEYS, (os.environ.get(v, "").strip() for v in
                         ("PLANT_ENV", "PLANT_ATTR", "PLANT_DLANG", "PLANT_CLANG"))))

idx, template = Path(sys.argv[1]), Path(sys.argv[2])

# docs/graph/index.md is PLANT-OWNED, and this is the one place the installer
# rewrites it in place rather than through place_file. write_text() FOLLOWS a
# symlink, so an index.md linked outside the target had the plant fact written
# into that outside file — reproduced, exit 0, no warning, and no backup to
# find it by. Same rule the preflight applies to destination directories: a
# link that stays inside the target is the plant's business, a link that leaves
# it is refused.
if idx.is_symlink():
    root = Path(os.environ["PROJECT_DIR"]).resolve()
    try:
        inside = idx.resolve().is_relative_to(root)
    except (OSError, ValueError):
        inside = False
    if not inside:
        print(f"docs/graph/index.md is a symlink leaving the target "
              f"({os.readlink(idx)}); refusing to write the plant facts through "
              f"it. Replace the link with a real file, or point it inside the "
              f"project, then re-run.", file=sys.stderr)
        sys.exit(3)

text = idx.read_text(encoding="utf-8")
FM = re.compile(r"\A---\n(.*?)\n---\n", re.S)


def block_from_template():
    """The canonical `plant:` block, taken from the index template so the
    placeholder vocabulary is not restated here."""
    m = FM.search(template.read_text(encoding="utf-8")) if template.is_file() else None
    if m:
        b = re.search(r"^plant:\n(?:[ \t]+\S.*\n)+", m.group(1) + "\n", re.M)
        if b:
            return b.group(0)
    return ("plant:\n"
            "  environment_class: <ephemeral-test | staging | real-production | mixed>\n"
            "  commit_attribution: <none | trailer text>\n"
            "  deliverable_language: <bcp47>\n"
            "  comment_language: <bcp47>\n")


log = []
m = FM.search(text)
if m is None:
    front, body, had_fm = "", text, False
else:
    front, body, had_fm = m.group(1) + "\n", text[m.end():], True

if not re.search(r"^plant:\s*$", front, re.M):
    front = front.rstrip("\n") + "\n" if front.strip() else ""
    if not re.search(r"^grown:", front, re.M):
        front = "grown: false\n" + front
    front += block_from_template()
    log.append("  plant: block was missing — created it in docs/graph/index.md")

still_unset = []
for key in KEYS:
    want = VALUES[key]
    km = re.search(rf"^(\s+){key}:[ \t]*(.*)$", front, re.M)
    if km is None:
        # The block predates this key. Append it in the template's own words,
        # after the last key already present, so the block keeps the canonical
        # shape instead of gaining an invented placeholder in an odd place.
        tpl = re.search(rf"^\s+{key}:[ \t]*(.*)$", block_from_template(), re.M)
        ph = tpl.group(1).strip() if tpl else "<unset>"
        last = None
        for prior in KEYS:
            pm = re.search(rf"^\s+{prior}:[ \t]*.*$", front, re.M)
            if pm:
                last = pm
        at = last.end() if last else re.search(r"^plant:[ \t]*$", front, re.M).end()
        front = front[:at] + f"\n  {key}: {ph}" + front[at:]
        km = re.search(rf"^(\s+){key}:[ \t]*(.*)$", front, re.M)
    current = km.group(2).strip()
    placeholder = current.startswith("<") or current == ""
    if want and placeholder:
        front = front[:km.start()] + f"{km.group(1)}{key}: {want}" + front[km.end():]
        log.append(f"  plant fact {key} set to {want}")
    elif want:
        log.append(f"  plant fact {key} already declared as {current}; "
                   f"--{key.replace('_', '-')} ignored")
    elif placeholder:
        still_unset.append(key)

new = ("---\n" + front.rstrip("\n") + "\n---\n" +
       ("" if had_fm or body.startswith("\n") else "\n") + body)
if new != text:
    # os.replace, never write_text: an in-place write follows a HARDLINK, and a
    # hardlink is not a symlink so the is_symlink() guard above never sees it.
    # Verified: `ln /outside/secret.md <target>/docs/graph/index.md` then a
    # re-install wrote the plant-facts block into the outside file, exit 0, no
    # warning. Renaming a staged file onto the path breaks the link instead —
    # which is why place_file, whose idiom is mv-then-cp, was never vulnerable.
    # An INTERNAL symlink is the plant's own business and must still receive the
    # facts in the real file behind it, so resolve it first (the escaping case
    # already died above). A HARDLINK is not a symlink, so this leaves `target`
    # as the path itself and os.replace gives it a fresh inode — which is what
    # stops the write reaching a file outside the target.
    _target = idx.resolve() if idx.is_symlink() else idx
    _tmp = _target.with_name(_target.name + ".plantfacts.tmp")
    _tmp.write_text(new, encoding="utf-8")
    os.replace(_tmp, _target)

if still_unset:
    log.append("")
    log.append("NEXT STEP — plant facts still unset in docs/graph/index.md: "
               + " ".join(still_unset))
    log.append("  These are the owner's explicit choices, never an agent's guess. Pass them")
    log.append("  now (--environment-class, --commit-attribution, --deliverable-language,")
    log.append("  --comment-language) or fill the plant: block before grow or graft.")
print("\n".join(log))
PYEOF
    while IFS= read -r line; do log "$line"; done < "$out_log"
}

# command_protocols: print the basename of every protocol node that
# declares `command: true` in its frontmatter — the single home for
# "which protocols are user-facing slash commands." The user-sovereign
# meta-loop (graft/grow/harvest) carry no
# such field, so they are commands in no harness.
command_protocols() {
    local f name
    for f in "$SEED_ROOT/protocols"/*.md; do
        name="${f##*/}"; name="${name%.md}"
        if awk '/^---$/{c++; next} c==1 && /^command:[[:space:]]*true[[:space:]]*$/{found=1} c>=2{exit} END{exit !found}' "$f"; then
            printf '%s\n' "$name"
        fi
    done
}

# retire_copilot_hook_duplicates — the other half of the double-injection guard.
#
# `install_github_copilot` skips `.github/hooks/` when `.claude/settings.json`
# is already there, because VS Code reads BOTH and the hook would fire twice.
# That guard only ran in one direction: install `github-copilot` first, then
# `claude-code`, and both hook sets end up wired — which is the natural order
# for a project that adopts Copilot and adds Claude Code later. Verified: two
# installs into one target, `.github/hooks/{route,status}.{py,json}` and
# `.claude/settings.json` all present.
#
# So the claude-code side retires the pair it supersedes. Not silently, and not
# irrecoverably: each file is moved to a timestamped backup beside itself, the
# same shape `place_file` produces, and the retirement is announced. A file a
# plant has edited is therefore still recoverable, and `graft-audit.py`
# classifies the backups like any other.
retire_copilot_hook_duplicates() {
    local retired=0 f bak
    for f in route-hook.py route.json status-hook.py status.json; do
        local dest="$PROJECT_DIR/.github/hooks/$f"
        [[ -e "$dest" || -L "$dest" ]] || continue
        bak="$(bak_path "$dest")"
        mv "$dest" "$bak" || die "could not retire $dest"
        BACKUPS_MADE+=("$bak")
        retired=$((retired + 1))
        log "  retired .github/hooks/$f -> $(basename "$bak")"
    done
    [[ $retired -eq 0 ]] && return 0
    log "  (.claude/settings.json now carries these hooks, and VS Code reads it;"
    log "   leaving both wired would fire every hook twice. Backups are beside them.)"
    rmdir "$PROJECT_DIR/.github/hooks" 2>/dev/null || true
}

# generate_slash_commands DEST_DIR
# Emit one thin slash-command file per command-protocol. Each command is a
# pure PROJECTION of its protocol node: it routes the session into
# docs/graph/protocols/<name>.md, which owns the full discipline. No command
# content is authored outside the graph — the node is the single home.
generate_slash_commands() {
    local dest="$1" name tmp
    ensure_dir "$dest"
    while IFS= read -r name; do
        tmp="$(stage "command-$name.md")"
        cat > "$tmp" <<EOF
---
description: Enter the \`$name\` protocol. See docs/graph/protocols/$name.md for the full discipline.
---

<!-- GENERATED from protocols/$name.md by install.sh — do not edit here; edit the node and re-run. -->

Enter the **$name** protocol. Read \`docs/graph/protocols/$name.md\` and follow
its discipline for the current task.

Before acting, state which protocol you are entering and confirm its entry
conditions are met; if they are not, back up to the protocol that produces the
missing inputs. Then run the protocol, and end the session with
\`docs/graph/protocols/deliver.md\`.
EOF
        place_generated "$tmp" "$dest/$name.md"
    done < <(command_protocols)
}

# --- per-tool installers --------------------------------------------

install_claude_code() {
    log "installing for Claude Code in $PROJECT_DIR"
    place_kernel "$PROJECT_DIR/CLAUDE.md"
    # Harness PROJECTIONS only — the home of agents and skills is
    # docs/graph/{agents,skills}/ (place_graph_machinery); these copies
    # exist because the harness spawns agents and loads skills from
    # fixed locations. Protocols, templates, method/posture nodes have
    # no harness location and are graph-only.
    # The graph home FIRST: docs/graph/{agents,skills}/ is the one home, and the
    # harness directories below are projections of it. Projecting before the home
    # exists would project the previous run's tree.
    place_docs_skeleton
    # Each charter that names `always_loads:` is composed with those nodes'
    # bodies (render_claude_agents); every other is placed as it is.
    local claude_rendered
    claude_rendered="$(stage claude/agents)"
    render_claude_agents "$claude_rendered" || exit 1
    project_agents "$PROJECT_DIR/.claude/agents" "$claude_rendered"
    place_orchestrator_style "$claude_rendered"
    project_skills "$PROJECT_DIR/.claude/skills"
    # Slash commands — generated projections of the command-protocol nodes
    # (those declaring `command: true`). No authored command tree; the node
    # is the single home, the command routes into it.
    generate_slash_commands "$PROJECT_DIR/.claude/commands"
    # Settings file is placed (so the project can edit it); an edited copy is
    # backed up before replacement — a graft never destroys a plant's hook config.
    # Each key the edited copy loses is named (name_dropped_settings_keys).
    local backups_before=${#BACKUPS_MADE[@]}
    place_claude_settings
    name_dropped_settings_keys "$PROJECT_DIR/.claude/settings.json" "$backups_before"
    retire_copilot_hook_duplicates
    # Progressive-discovery enforcement hook (referenced by settings.json).
    place_file "$SEED_ROOT/integrations/claude-code/route-hook.py" \
               "$PROJECT_DIR/.claude/route-hook.py"
    # Status-register surfacing hook (SessionStart; referenced by settings.json).
    place_file "$SEED_ROOT/integrations/claude-code/status-hook.py" \
               "$PROJECT_DIR/.claude/status-hook.py"
    place_file "$SEED_ROOT/integrations/claude-code/compact-hook.py" \
               "$PROJECT_DIR/.claude/compact-hook.py"
    # Bounded-execution guard (PreToolUse on Bash; referenced by settings.json).
    place_file "$SEED_ROOT/integrations/claude-code/bound-hook.py" \
               "$PROJECT_DIR/.claude/bound-hook.py"
    place_file "$SEED_ROOT/integrations/claude-code/durable-hook.py" \
               "$PROJECT_DIR/.claude/durable-hook.py"
    # Cold-resume guard (PreToolUse on SendMessage; referenced by settings.json).
    place_file "$SEED_ROOT/integrations/claude-code/resume-hook.py" \
               "$PROJECT_DIR/.claude/resume-hook.py"
    # Question check (Stop, and PreToolUse on AskUserQuestion; referenced by settings.json).
    place_file "$SEED_ROOT/integrations/claude-code/ask-hook.py" \
               "$PROJECT_DIR/.claude/ask-hook.py"
    # Mechanical agent-router / roster linter / eval gate, invoked as
    # `python3 .claude/agent-lint.py` by 00-orchestrator.md, the brief
    # templates, and the deliver assertion. Scores .claude/agents/.
    place_file "$SEED_ROOT/integrations/claude-code/agent-lint.py" \
               "$PROJECT_DIR/.claude/agent-lint.py"
    place_file "$SEED_ROOT/templates/knowledge-graph/frontmatter.py" \
               "$PROJECT_DIR/.claude/frontmatter.py"
    log "Claude Code install done."
    log "  CLAUDE.md             -> core/AGENTS.md (bootstrap kernel)"
    log "  docs/graph/           -> the ONE knowledge system: method surface"
    log "                           (protocols, skills, agents, method, templates) + project graph"
    log "  .claude/agents/       (harness projection of docs/graph/agents/)"
    log "  .claude/skills/       (harness projection of docs/graph/skills/)"
    log "  .claude/commands/     (tool-specific slash commands)"
    log "  .claude/settings.json (commit to share with team)"
    log_registration_notice ".claude/agents/"
}

install_opencode() {
    log "installing for opencode in $PROJECT_DIR"
    place_kernel "$PROJECT_DIR/AGENTS.md"   # NOT raw place_file: the kernel
    # may already be the CLAUDE.md-shared file; bypassing place_kernel made
    # this call and prime-agent's ping-pong the file into fresh .bak churn
    # on every re-run
    # Harness projections of docs/graph/{agents,skills}/ (the home).
    # The graph home FIRST: docs/graph/{agents,skills}/ is the one home, and the
    # harness directories below are projections of it. Projecting before the home
    # exists would project the previous run's tree.
    if [[ "$KERNEL_MODE" == compose ]]; then
        place_file "$SEED_ROOT/core/AGENTS.md" "$PROJECT_DIR/.opencode/hooks/cypress-kernel.md"
    fi
    place_docs_skeleton
    # Each agent's model: line comes from the plant's model map. All of them are
    # rendered before the first is placed, so a map the renderer refuses leaves
    # every projection as it was.
    local rendered counts
    rendered="$(stage opencode/agents)"
    counts="$(render_opencode_agents "$rendered")" || exit 1
    project_opencode_agents "$rendered"
    local first; first="$(sed -n 1p <<<"$counts")"
    log "opencode: ${first%% *} of ${first##* } agents carry no model: line, because docs/graph/models.md names no opencode model for their class and effort; each runs on its caller's model"
    log_lead_list "$counts"
    project_skills "$PROJECT_DIR/.opencode/skills"
    # Slash commands — the same generated projections as every other harness.
    generate_slash_commands "$PROJECT_DIR/.opencode/commands"
    # ONE config file only. opencode reads opencode.json OR opencode.jsonc and
    # the precedence between two files at the same tier is unspecified — the
    # seed shipped both and let the harness pick. Strict JSON is also the form
    # tests/seed-lint.py and tests/test-full-install.sh can parse; the rationale
    # for what this file does NOT declare lives in integrations/opencode/README.md.
    local backups_before=${#BACKUPS_MADE[@]}
    place_file "$SEED_ROOT/integrations/opencode/opencode.json" "$PROJECT_DIR/opencode.json"
    name_dropped_settings_keys "$PROJECT_DIR/opencode.json" "$backups_before"
    # The hook core: the same route-hook.py, status-hook.py and the two write and execution guards
    # Claude Code runs, byte-identical, so every hooked host keeps one decision
    # (ADR-0024). The plugin below is the OpenCode 2 envelope that runs them
    # from here: it finds this directory beside its own.
    ensure_dir "$PROJECT_DIR/.opencode/hooks"
    place_file "$SEED_ROOT/integrations/claude-code/route-hook.py" \
               "$PROJECT_DIR/.opencode/hooks/route-hook.py"
    place_file "$SEED_ROOT/integrations/claude-code/status-hook.py" \
               "$PROJECT_DIR/.opencode/hooks/status-hook.py"
    place_file "$SEED_ROOT/integrations/claude-code/bound-hook.py" \
               "$PROJECT_DIR/.opencode/hooks/bound-hook.py"
    place_file "$SEED_ROOT/integrations/claude-code/durable-hook.py" \
               "$PROJECT_DIR/.opencode/hooks/durable-hook.py"
    # Route suggestion, status register and the bounded-execution guard through
    # the cores. OpenCode 2 loads .opencode/plugins/ by convention; the plugin
    # imports only the host's bundled package, so no install step follows.
    ensure_dir "$PROJECT_DIR/.opencode/plugins"
    place_hook "$SEED_ROOT/integrations/opencode/cypress-plugin.ts" \
               "$PROJECT_DIR/.opencode/plugins/cypress.ts"
    log "opencode install done. This adapter targets OpenCode 2 (run it as opencode2); OpenCode 1 is not supported."
    log "  AGENTS.md             -> core/AGENTS.md (bootstrap kernel)"
    log "  docs/graph/           -> the ONE knowledge system (method surface + project graph)"
    log "  .opencode/agents/     (projection of docs/graph/agents/, model: lines from the map)"
    log "  .opencode/skills/     (harness projection of docs/graph/skills/)"
    log "  .opencode/commands/   (tool-specific slash commands)"
    log "  .opencode/hooks/      (route-hook.py, status-hook.py, bound-hook.py, durable-hook.py — the hook core the plugin runs)"
    log "  .opencode/plugins/    (cypress.ts — route suggestion, status register, bounded execution)"
    log "  opencode.json         (commit to share with team)"
    log_registration_notice ".opencode/agents/"
}

# Codex 0.174 discovers BOTH skill roots. Before any graph fast-forward,
# identify the old projections against their then-current graph source.
# Leave unrelated skills alone. A customized copy needs an owner decision.
CODEX_LEGACY=()
prepare_codex() {
    local f name old
    run_python -I -B "$SEED_ROOT/integrations/codex/wiring.py" \
        "$PROJECT_DIR/.codex/hooks.json" "$STAGE/codex-merged.json" "$PYTHON"
    for old in "$PROJECT_DIR"/.codex/skills/*/SKILL.md; do
        [[ -f "$old" ]] || continue
        name="${old%/*}"; name="${name##*/}"
        f="$PROJECT_DIR/docs/graph/skills/$name.md"
        [[ -f "$f" || -f "$SEED_ROOT/skills/$name/SKILL.md" ]] || continue
        if [[ "$_recorded_tools" != *" codex "* ]] || ! cmp -s "$old" "$f"; then
            die "Duplicate Codex skill $old. Reconcile this local skill with $f and move the old entry aside before installing. Nothing has been written."
        fi
        CODEX_LEGACY+=("$old")
    done
}

retire_codex_skills() {
    local old bak
    [[ ${#CODEX_LEGACY[@]} -gt 0 ]] || return 0
    for old in "${CODEX_LEGACY[@]}"; do
        [[ -f "$old" ]] || continue
        bak="$(bak_path "$old")"
        mv "$old" "$bak" || die "could not retire $old"
        BACKUPS_MADE+=("$bak")
        log "  retired duplicate Codex skill $old -> $bak"
    done
}

render_codex_agents() {
    command_protocols | run_python -I -B "$SEED_ROOT/integrations/codex/project.py" "$PROJECT_DIR" "$@"
}

project_codex_agents() {
    local f
    for f in "$1"/*.toml; do
        place_generated "$f" "$PROJECT_DIR/.codex/agents/${f##*/}"
    done
    project_skills "$PROJECT_DIR/.agents/skills" codex
    local name
    for f in "$1"/commands/*.md; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"
        place_generated "$f" "$PROJECT_DIR/.agents/skills/${name%.md}/SKILL.md"
    done
}

check_codex_projections() {
    local f name rc=0 home="$PROJECT_DIR/docs/graph/skills" dest="$PROJECT_DIR/.agents/skills"
    render_codex_agents "$STAGE/codex/check" --check || rc=1
    for f in "$home"/*.md; do
        [[ -f "$f" ]] || continue
        name="${f##*/}"; name="${name%.md}"
        case "$name" in _*|index|README) continue ;; esac
        if [[ -f "$PROJECT_DIR/.codex/skills/$name/SKILL.md" ]]; then
            warn "codex duplicate skill: review .codex/skills/$name/SKILL.md and rerun install.sh codex"
            rc=1
        fi
        if [[ -L "$dest/$name/SKILL.md" ]] || ! cmp -s "$f" "$dest/$name/SKILL.md"; then
            warn "codex skill STALE: .agents/skills/$name/SKILL.md"
            rc=1
        fi
    done
    if [[ $rc -ne 0 ]]; then
        warn "Rebuild Codex agents and skills with install.sh codex --recompose-agents, then start a new session."
    else
        log "codex agents and skills up to date."
    fi
    return "$rc"
}

install_codex() {
    log "installing for Codex CLI in $PROJECT_DIR"
    place_kernel "$PROJECT_DIR/AGENTS.md"   # NOT raw place_file: the kernel
    # may already be the CLAUDE.md-shared file; bypassing place_kernel made
    # this call and prime-agent's ping-pong the file into fresh .bak churn
    # on every re-run
    # Harness projections of docs/graph/{agents,skills}/ (the home).
    # The graph home FIRST: docs/graph/{agents,skills}/ is the one home, and the
    # harness directories below are projections of it. Projecting before the home
    # exists would project the previous run's tree.
    if [[ "$KERNEL_MODE" == compose ]]; then
        place_file "$SEED_ROOT/core/AGENTS.md" "$PROJECT_DIR/.codex/cypress-kernel.md"
    fi
    place_docs_skeleton
    render_codex_agents "$STAGE/codex/agents"
    project_codex_agents "$STAGE/codex/agents"
    local script
    for script in route-hook.py status-hook.py bound-hook.py durable-hook.py compact-hook.py; do
        place_file "$SEED_ROOT/integrations/claude-code/$script" "$PROJECT_DIR/.codex/$script"
    done
    place_file "$SEED_ROOT/integrations/codex/hook.py" "$PROJECT_DIR/.codex/hook.py"
    if [[ -f "$STAGE/codex-merged.json" ]]; then
        place_generated "$STAGE/codex-merged.json" "$PROJECT_DIR/.codex/hooks.json"
    else
        place_hook "$SEED_ROOT/integrations/codex/hooks.json" "$PROJECT_DIR/.codex/hooks.json"
    fi
    retire_codex_skills

    # Generate optional config snippet with resolved paths.
    # The path is substituted LITERALLY, in Python, not through a sed
    # replacement: `&` in a sed replacement expands to the whole match, `\`
    # escapes, and `|` closes the expression, so a project directory
    # containing any of them silently produced a corrupt path — and the
    # snippet can be merged into ~/.codex/config.toml, so the
    # corruption lands in a config file rather than failing loudly here.
    # TOML basic strings also need `\` and `"` escaped, which sed never did.
    local snippet="$PROJECT_DIR/.codex/codex-config-snippet.toml" tmp
    tmp="$(stage "codex-config-snippet.toml")"
    PROJECT_DIR="$PROJECT_DIR" run_python - \
        "$SEED_ROOT/integrations/codex/config.toml.example" "$tmp" <<'PYEOF'
import os, sys
src, dst = sys.argv[1], sys.argv[2]
# TOML basic-string escaping for the one value we substitute.
#
# `\\` and `"` are not the whole set. A TOML basic string also forbids a raw
# newline, tab or carriage return, and this file is what the owner PASTES into
# ~/.codex/config.toml — so an unescaped one lands as a corrupt config in their
# editor rather than failing loudly here. Verified: a target directory whose
# name contains a newline produced a snippet that `tomllib` refuses, at exit 0
# with no warning. That is U-08's own stated harm, one metacharacter further out
# than the five names its test set covers.
_TOML_ESCAPES = {"\\": "\\\\", '"': '\\"', "\n": "\\n", "\r": "\\r",
                 "\t": "\\t", "\f": "\\f", "\b": "\\b"}
path = "".join(_TOML_ESCAPES.get(ch, ch) for ch in os.environ["PROJECT_DIR"])
with open(src, encoding="utf-8") as fh:
    text = fh.read()
with open(dst, "w", encoding="utf-8") as fh:
    fh.write(text.replace("/abs/path/to/project", path))
PYEOF
    place_generated "$tmp" "$snippet"
    log "Codex install done."
    log "  AGENTS.md            -> core/AGENTS.md (bootstrap kernel)"
    log "  docs/graph/          -> the ONE knowledge system (method surface + project graph)"
    log "  .codex/agents/*.toml and .agents/skills/ projected from docs/graph/"
    log "  Review .codex/hooks.json and its scripts. In a trusted project, review /hooks and start a fresh session."
    log "  Optional skill settings: $snippet. No user config changes required."
    log_registration_notice ".codex/agents/"
}

install_github_copilot() {
    log "installing for GitHub Copilot in $PROJECT_DIR"
    # Repo-root kernel — Copilot reads both .github/copilot-instructions.md AND AGENTS.md.
    # place_file, not cp: a raw cp onto an existing symlink writes THROUGH it
    # and clobbers the target file; place_file's backup mv takes the link itself.
    ensure_dir "$PROJECT_DIR/.github"
    # Copilot reads this file on every session, so a project that already had
    # one had its own always-loaded instructions replaced — with a .bak and no
    # ledger entry, because this path goes through place_file rather than
    # place_kernel. The sweep did not reach it either (it globs the repo root),
    # so it was a permanent gap rather than a race something later closes.
    local _cop="$PROJECT_DIR/.github/copilot-instructions.md" _cop_had=0
    # An earlier seed kernel there (_cop_had=2) is a fast-forward, not work.
    [[ -f "$_cop" && ! -L "$_cop" ]] && ! cmp -s "$SEED_ROOT/core/AGENTS.md" "$_cop" \
        && _cop_had=1
    [[ $_cop_had -eq 1 ]] && earlier_seed_kernel "$_cop" && _cop_had=2
    place_file "$SEED_ROOT/core/AGENTS.md" "$_cop"
    if [[ $_cop_had -eq 1 ]]; then
        record_instruction_migration "$_cop" \
            "$(ls -1dt "$_cop".bak-* 2>/dev/null | head -1)"
    elif [[ $_cop_had -eq 2 ]]; then
        log "kernel: .github/copilot-instructions.md held an earlier seed kernel; fast-forwarded, previous body in $(ls -1dt "$_cop".bak-* 2>/dev/null | head -1)"
    fi
    place_kernel "$PROJECT_DIR/AGENTS.md"   # NOT raw place_file: the kernel
    # may already be the CLAUDE.md-shared file; bypassing place_kernel made
    # this call and prime-agent's ping-pong the file into fresh .bak churn
    # on every re-run

    # Agents -> .github/agents/<name>.agent.md (transformed frontmatter)
    # The graph home FIRST: docs/graph/{agents,skills}/ is the one home, and the
    # harness directories below are projections of it. Projecting before the home
    # exists would project the previous run's tree.
    place_docs_skeleton
    ensure_dir "$PROJECT_DIR/.github/agents"
    for f in "$PROJECT_DIR/docs/graph/agents"/*.md; do
        [[ -f "$f" ]] || continue
        case "${f##*/}" in _*|index.md|README.md) continue ;; esac
        local name tmp; name="${f##*/}"; name="${name%.md}"; [[ "$name" =~ ^[0-9]+-(.*)$ ]] && name="${BASH_REMATCH[1]}"
        # Strip the universal frontmatter; rewrite for Copilot. Generated into
        # the run's scratch dir and then PLACED, so a plant edit is backed up
        # and a destination symlink is replaced rather than written through.
        tmp="$(stage "copilot-agent-$name.md")"
        run_python - "$f" "$tmp" <<'PYEOF'
import re, sys
src, dst = sys.argv[1], sys.argv[2]
text = open(src).read()
m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
if not m:
    open(dst, "w").write(text); sys.exit(0)
fm = m.group(1)
body = text[m.end():]
desc = re.search(r"^description:\s*(.+?)(?=\n[a-z_]+:|\Z)", fm, re.S | re.M)
description = (desc.group(1).strip() if desc else "").replace("\n", " ").strip()
# Per-agent tool mapping — the source frontmatter's tools: allowlist IS the
# discipline; projecting one fixed superset (the old behavior) silently gave
# read-only agents editFiles/runCommands on Copilot.
tm = re.search(r"^tools:\s*\[([^\]]*)\]", fm, re.M)
src_tools = {t.strip() for t in (tm.group(1).split(",") if tm else []) if t.strip()}
# read set + runCommands always: the GRAPH DISCIPLINE bootstrap mandates
# `python3 docs/graph/graph-lint.py --plan` / agent-lint --route in EVERY
# session, so command execution is a baseline capability on Copilot even for
# Bash-less charters. Write access (editFiles) and web reach (fetch,
# githubRepo — a REMOTE GitHub search, not local) stay allowlist-derived;
# runTasks (workspace task runner) requires Bash. `Task` (subagent spawning)
# has no Copilot equivalent and is not projected.
cop = ["codebase", "search", "usages", "findTestFiles", "runCommands"]
if src_tools & {"Write", "Edit"}:
    cop.append("editFiles")
if "Bash" in src_tools:
    cop.append("runTasks")
if src_tools & {"WebSearch", "WebFetch"}:
    cop += ["fetch", "githubRepo"]
tools_line = "tools: [" + ", ".join(f"'{t}'" for t in cop) + "]"
out = (
    "---\n"
    f"description: {description}\n"
    f"{tools_line}\n"
    "---\n\n"
    f"<!-- GENERATED from {src.rsplit('/', 1)[-1]} by install.sh github-copilot — do not edit here; edit the seed source and re-run. -->\n\n"
) + body
open(dst, "w").write(out)
PYEOF
        place_generated "$tmp" "$PROJECT_DIR/.github/agents/$name.agent.md"
    done

    # Protocols -> .github/prompts/<name>.prompt.md, one per command-protocol
    # (frontmatter `command: true`). The user-sovereign meta-loop protocols
    # (graft/grow/harvest) carry no command
    # field, so they are not exposed as Copilot prompts either; the command
    # surface a user sees is the same on every harness.
    ensure_dir "$PROJECT_DIR/.github/prompts"
    local name f tmp generated=" "
    while IFS= read -r name; do
        f="$SEED_ROOT/protocols/$name.md"
        tmp="$(stage "copilot-prompt-$name.md")"
        run_python - "$f" "$tmp" <<'PYEOF'
import re, sys
src, dst = sys.argv[1], sys.argv[2]
text = open(src).read()
m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
fm = m.group(1) if m else ""
body = text[m.end():] if m else text
desc = re.search(r"^description:\s*(.+?)(?=\n[a-z_]+:|\Z)", fm, re.S | re.M)
description = (desc.group(1).strip() if desc else "").replace("\n", " ").strip()
out = (
    "---\n"
    "mode: 'agent'\n"
    f"description: {description}\n"
    "tools: ['codebase', 'editFiles', 'fetch', 'findTestFiles', "
    "'githubRepo', 'search', 'usages', 'runCommands']\n"
    "---\n\n"
    f"<!-- GENERATED from {src.rsplit('/', 1)[-1]} by install.sh github-copilot — do not edit here; edit the seed source and re-run. -->\n\n"
) + body
open(dst, "w").write(out)
PYEOF
        place_generated "$tmp" "$PROJECT_DIR/.github/prompts/$name.prompt.md"
        generated="$generated$name.prompt.md "
    done < <(command_protocols)
    # A prompt in that directory this run did not write is a leftover from a
    # generator that no longer produces it — a protocol that stopped carrying
    # `command: true`, or one the seed retired. It is NOT the installer's to
    # delete: this installer acts only on files it can prove it wrote, which is
    # the rule that bounds sweep_orphaned_instruction_backups too, and deleting
    # by inference is how a tool destroys work somebody meant to keep. Left
    # unmentioned, though, a stale prompt goes on being offered as a current
    # command. Name it, and leave the decision with the owner.
    local stray
    for stray in "$PROJECT_DIR/.github/prompts"/*.prompt.md; do
        [[ -f "$stray" ]] || continue
        case "$generated" in *" $(basename "$stray") "*) continue ;; esac
        warn "  .github/prompts/$(basename "$stray") is not generated by this seed;"
        warn "    left in place — remove it if the command it names is gone"
    done

    # Skills -> .github/instructions/<name>-skill.instructions.md
    ensure_dir "$PROJECT_DIR/.github/instructions"
    # From the GRAPH, like every other adapter: a skill the plant authored is
    # in docs/graph/skills/ and nowhere else, and this loop is what puts it in
    # front of the harness.
    for f in "$PROJECT_DIR/docs/graph/skills"/*.md; do
        [[ -f "$f" ]] || continue
        case "${f##*/}" in _*|index.md|README.md) continue ;; esac
        local name tmp; name="${f##*/}"; name="${name%.md}"
        tmp="$(stage "copilot-skill-$name.md")"
        run_python - "$f" "$tmp" <<'PYEOF'
import re, sys
src, dst = sys.argv[1], sys.argv[2]
text = open(src).read()
m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
fm = m.group(1) if m else ""
body = text[m.end():] if m else text
desc = re.search(r"^description:\s*(.+?)(?=\n[a-z_]+:|\Z)", fm, re.S | re.M)
description = (desc.group(1).strip() if desc else "").replace("\n", " ").strip()
# A POINTER, not the body. `applyTo: '**'` applies a file to every file in
# the workspace, so shipping every skill body this way made Copilot load
# 138 535 bytes (~34 600 tokens) before any routing — over five times every other
# harness, and the exact inversion of the progressive discovery this seed is
# built on. The bodies already live in docs/graph/skills/, which is the one
# home; what belongs in an always-applied file is the description that lets a
# session decide whether to open one, and the path to open.
# The description is NOT repeated in the body: `applyTo` applies the whole
# file, frontmatter included, so restating it there would pay for it twice.
stem = src.rsplit("/", 1)[-1].rsplit(".", 1)[0]
out = (
    "---\n"
    f"description: {description}\n"
    "applyTo: '**'\n"
    "---\n\n"
    f"<!-- GENERATED from {src.rsplit('/', 1)[-1]} by install.sh github-copilot — do not edit here; edit the seed source and re-run. -->\n\n"
    f"Pointer only — this file is applied to every file in the workspace.\n"
    f"Read `docs/graph/skills/{stem}.md` in full before acting on this skill;\n"
    f"the steps, contracts and failure modes are there, not here.\n"
)
open(dst, "w").write(out)
PYEOF
        place_generated "$tmp" "$PROJECT_DIR/.github/instructions/$name-skill.instructions.md"
    done

    # Progressive-discovery enforcement hook for VS Code Agent Hooks
    # (Preview). VS Code also reads .claude/settings.json hooks, so only
    # install the .github/hooks/ config when the Claude Code hook is
    # absent — otherwise the hook would fire twice.
    if [[ -f "$PROJECT_DIR/.claude/settings.json" ]]; then
        log "  (skipping .github/hooks/ — .claude/settings.json already carries the hook, which VS Code reads)"
    else
        ensure_dir "$PROJECT_DIR/.github/hooks"
        place_file "$SEED_ROOT/integrations/claude-code/route-hook.py" \
                   "$PROJECT_DIR/.github/hooks/route-hook.py"
        place_hook "$SEED_ROOT/integrations/github-copilot/hooks/route.json" \
                   "$PROJECT_DIR/.github/hooks/route.json"
        place_file "$SEED_ROOT/integrations/claude-code/status-hook.py" \
                   "$PROJECT_DIR/.github/hooks/status-hook.py"
        place_hook "$SEED_ROOT/integrations/github-copilot/hooks/status.json" \
                   "$PROJECT_DIR/.github/hooks/status.json"
        log "  .github/hooks/route.json + route-hook.py (enforce progressive discovery)"
        log "  .github/hooks/status.json + status-hook.py (status register at session start)"
    fi

    log "GitHub Copilot install done."
    log "  .github/copilot-instructions.md       (bootstrap kernel)"
    log "  AGENTS.md                              (kernel mirror)"
    log "  docs/graph/                            (the ONE knowledge system: method surface + project graph)"
    log "  .github/agents/<name>.agent.md         (harness projection, transformed from docs/graph/agents/)"
    log "  .github/prompts/<name>.prompt.md       (harness projection, transformed from docs/graph/protocols/)"
    log "  .github/instructions/<name>-skill.*    (harness projection, transformed from docs/graph/skills/)"
    log_registration_notice ".github/agents/"
}


install_prime_agent() {
    log "installing for Prime Agent in $PROJECT_DIR"
    # Kernel — Prime Agent auto-loads AGENTS.md (or CLAUDE.md) from the repo
    # root (AGENTS.md wins in a directory). place_kernel shares ONE kernel file
    # with a co-installed Claude Code (CLAUDE.md), so a single plant runs both
    # harnesses interchangeably off byte-identical project instructions.
    place_kernel "$PROJECT_DIR/AGENTS.md"
    # Roster BRIEF SOURCES. Prime Agent has NO static roster enumerated at
    # session start; delegation is a runtime rlm() spawn with an inline brief.
    # So agents/*.md land as on-disk brief sources the orchestrator reads and
    # embeds into rlm() calls. The golden routing corpus rides along (place_tree
    # skips the non-*.md file) so agent-lint.py can score the roster in CI —
    # the SAME gate claude-code runs, pointed at this dir (full parity).
    # The graph home FIRST: docs/graph/{agents,skills}/ is the one home, and the
    # harness directories below are projections of it. Projecting before the home
    # exists would project the previous run's tree.
    place_docs_skeleton
    project_agents "$PROJECT_DIR/.prime/agent/agents"
    # Skills — the same Agent-Skills SKILL.md shape, no transform.
    project_skills "$PROJECT_DIR/.prime/agent/skills"
    # Slash commands — generated prompt-template projections of the
    # command-protocol nodes, the same roster as every other harness.
    generate_slash_commands "$PROJECT_DIR/.prime/agent/prompts"
    # The hook core: the same route-hook.py and status-hook.py Claude Code runs,
    # byte-identical, so both first-class hosts keep one session ledger and one
    # decision (ADR-0024). The two extensions below are envelopes that run them
    # from here; each finds this directory beside its own.
    ensure_dir "$PROJECT_DIR/.prime/agent/hooks"
    place_file "$SEED_ROOT/integrations/claude-code/route-hook.py" \
               "$PROJECT_DIR/.prime/agent/hooks/route-hook.py"
    place_file "$SEED_ROOT/integrations/claude-code/status-hook.py" \
               "$PROJECT_DIR/.prime/agent/hooks/status-hook.py"
    # Progressive-discovery enforcement (before_agent_start): runs route-hook.py
    # on every prompt. Copied so it is editable.
    ensure_dir "$PROJECT_DIR/.prime/agent/extensions"
    place_hook "$SEED_ROOT/integrations/prime-agent/route-extension.ts" \
               "$PROJECT_DIR/.prime/agent/extensions/route-extension.ts"
    # Status register and code anchor once per session start, never in a child:
    # runs status-hook.py on the session events.
    place_hook "$SEED_ROOT/integrations/prime-agent/status-extension.ts" \
               "$PROJECT_DIR/.prime/agent/extensions/status-extension.ts"
    # Settings — placed (so the project can edit it); an edited copy is backed up.
    place_file "$SEED_ROOT/integrations/prime-agent/settings.json" "$PROJECT_DIR/.prime/agent/settings.json"
    # Native-execution overlay — APPENDED to Prime Agent's system prompt every
    # session (Claude Code never reads it). Teaches the model to run the seed's
    # discipline with Prime Agent's RLM-native primitives (recursive rlm()
    # subagents, the continual harness, agent_message handbacks, in-kernel gates)
    # instead of emulating a file-based harness. Copied so the project can edit it.
    place_file "$SEED_ROOT/integrations/prime-agent/APPEND_SYSTEM.md" \
               "$PROJECT_DIR/.prime/agent/APPEND_SYSTEM.md"
    log "Prime Agent install done."
    log "  AGENTS.md                  -> core/AGENTS.md (bootstrap kernel, auto-loaded)"
    log "  docs/graph/                -> the ONE knowledge system: method surface + project graph"
    log "  .prime/agent/agents/       (roster BRIEF SOURCES — read one, spawn an rlm() child with it)"
    log "  .prime/agent/skills/       (harness projection of docs/graph/skills/)"
    log "  .prime/agent/prompts/      (slash-command prompt templates)"
    log "  .prime/agent/hooks/        (route-hook.py + status-hook.py — the hook core the extensions run)"
    log "  .prime/agent/extensions/   (route-extension.ts — progressive discovery; status-extension.ts — status register)"
    log "  .prime/agent/settings.json (commit to share with team)"
    log "  .prime/agent/APPEND_SYSTEM.md (RLM-native execution overlay — appended to the system prompt)"
    # Unlike claude-code/opencode, Prime Agent does NOT enumerate a roster at
    # session start, so there is no "installed but not spawnable" lag here: a
    # brief written to .prime/agent/agents/ is usable by the very next rlm()
    # call in the same session. One home for the rule and why it does not bite
    # here: core/method/delegation-bounds.md (delegation.harness-registration).
    log ""
    log "NOTE: no roster-registration restart is needed on Prime Agent — the"
    log "  briefs in .prime/agent/agents/ are usable IMMEDIATELY by rlm()"
    log "  (docs/graph/method/delegation-bounds.md, delegation.harness-registration)."
}

# --- args ------------------------------------------------------------

usage() {
    sed -n '/^# install.sh/,/^$/p' "$0" | sed -E 's/^# ?//'
    exit "${1:-0}"
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        claude-code|opencode|codex|github-copilot|prime-agent|all) TOOLS+=("$1"); shift ;;
        --project-dir)
            # A bare `cd` here surfaced the shell's error, not this tool's —
            # `cd: /path: No such file or directory` — which is the one thing
            # ensure_dir and preflight_destinations exist to stop happening
            # anywhere else. INSTALL.md's own example does not imply the target
            # must already exist, and every test in the suite happens to
            # `mkdir -p` first, so this was the one unexercised path.
            [[ -e "$2" ]] || die "--project-dir: no such directory: $2
  Create it first, or point at an existing project."
            [[ -d "$2" ]] || die "--project-dir: not a directory: $2"
            # `-P`, physically, on both halves. A LOGICAL pwd leaves
            # PROJECT_DIR naming the symlink the user typed, and `find` does not
            # follow a symlink given as its START path — so BOTH deep preflight
            # walks, the unwritable-directory one and the escaping-symlink one
            # added to close exactly this class, enumerated nothing:
            #     find /tmp/x/link -type d | wc -l  ->  0
            #     find /tmp/x/real -type d | wc -l  ->  68
            # Verified: a target reached through a symlink, with
            # docs/graph/protocols pointing outside it, wrote 14 protocol nodes
            # outside --project-dir, REPLACED a pre-existing file out there,
            # left a .bak beside it, and exited 0. Only the final component
            # matters — a mid-path symlink still refused — which is what made it
            # survive a six-shape sweep that always passed a real path.
            PROJECT_DIR="$(cd -P "$2" && pwd -P)"; shift 2 ;;
        --symlink) LINK_MODE="symlink"; shift ;;
        --copy)    LINK_MODE="copy";    shift ;;
        --force)   FORCE=1; shift ;;
        --keep-diverged) KEEP_DIVERGED=1; shift ;;
        --recompose-agents) RECOMPOSE_AGENTS=1; shift ;;
        --print-config) PRINT_CONFIG=1; shift ;;
        --check)   CHECK=1; shift ;;
        --environment-class)   PLANT_ENV="$2";  shift 2 ;;
        --commit-attribution)  PLANT_ATTR="$2"; shift 2 ;;
        --deliverable-language) PLANT_DLANG="$2"; shift 2 ;;
        --comment-language)    PLANT_CLANG="$2"; shift 2 ;;
        --legal-corpus)        LEGAL_CORPUS="$2"; shift 2 ;;
        --legal-jurisdiction)  LEGAL_JURISDICTION="$(printf '%s' "$2" | tr '[:upper:]' '[:lower:]')"; shift 2 ;;
        --expertise)           EXPERTISE="${2:-}"; EXPERTISE_GIVEN=1; shift $(( $# > 1 ? 2 : 1 )) ;;
        --kernel-mode)         KERNEL_MODE_FLAG="${2:-}"; shift $(( $# > 1 ? 2 : 1 )) ;;
        --prompt-cache-ttl)    PROMPT_CACHE_TTL_FLAG="${2:-}"; shift $(( $# > 1 ? 2 : 1 )) ;;
        -h|--help) usage 0 ;;
        *) die "unknown argument: $1 (try --help)" ;;
    esac
done

[[ ${#TOOLS[@]} -gt 0 ]] || die "no tool specified (try --help)"
case "${KERNEL_MODE_FLAG-unset}" in
    unset|replace|compose) ;;
    *) die "--kernel-mode must be replace or compose (got: ${KERNEL_MODE_FLAG:-nothing})" ;;
esac
case "${PROMPT_CACHE_TTL_FLAG-unset}" in
    unset|1h|default) ;;
    *) die "--prompt-cache-ttl must be 1h or default (got: ${PROMPT_CACHE_TTL_FLAG:-nothing})" ;;
esac
# Every later step runs its Python on the floor interpreter, so it is found
# before the first of them and before the first write.
resolve_python
case "${PLANT_ENV:-}" in
    ""|ephemeral-test|staging|real-production|mixed) ;;
    *) die "--environment-class must be one of ephemeral-test | staging | real-production | mixed (got: $PLANT_ENV)" ;;
esac
case "${LEGAL_CORPUS:-}" in
    ""|yes|no) ;;
    *) die "--legal-corpus must be yes or no (got: $LEGAL_CORPUS). The corpus is placed whole or not at all; a subset is not an option." ;;
esac
# `no` means "this plant carries no legal corpus". Recording it while a corpus
# is ON DISK made the stamp state a falsehood: `agent.legal` reads the corpus,
# not the stamp, so the plant kept answering from instruments its own record
# said it did not have — and the coverage audit compares the two.
# The installer will not resolve that by DELETING the corpus. Removing law a
# plant may already have reasoned from is a destructive, user-sovereign act,
# and nothing in the seed may take it silently. So the contradiction is
# refused, and the two honest ways out are named.
if [[ "${LEGAL_CORPUS:-}" == "no" ]]; then
    # `set -o pipefail` is on: `find` on a missing directory fails the whole
    # pipeline, so the directory is tested before it is counted. A fresh plant
    # recording "no corpus" is the normal case and must not be refused.
    _corpus_dir="$PROJECT_DIR/docs/graph/legal/corpus"
    _corpus_pages="$(corpus_pages "$_corpus_dir" '*.md')"
    if [[ "${_corpus_pages:-0}" -gt 0 ]]; then
        die "refusing --legal-corpus no: $_corpus_pages corpus page(s) are installed at
  docs/graph/legal/corpus/
  Recording \"no\" would make .cypress/seed.json contradict the filesystem, and
  agent.legal answers from the corpus rather than from the stamp. This installer
  does not delete law a plant may already have reasoned from.
  Either keep the corpus and re-run with --legal-corpus yes, or remove it
  deliberately first (rm -rf docs/graph/legal/corpus) and then record no."
    fi
fi
case "${LEGAL_JURISDICTION:-}" in
    ""|[a-z][a-z]) ;;
    *) die "--legal-jurisdiction must be a two-letter country code (got: $LEGAL_JURISDICTION)" ;;
esac

# Which national jurisdictions the corpus actually carries, derived from the
# filenames rather than listed here — legal-corpus/README.md fixes the
# `<cc>-<instrument>.md` convention, and a second list would drift the moment
# an ingest lands.
corpus_jurisdictions() {
    local f
    for f in "$SEED_ROOT"/legal-corpus/national/*.md; do
        [[ -e "$f" ]] || continue
        basename "$f" | sed 's/-.*//'
    done | sort -u
}

# Sanity: refuse to install into the seed itself.
[[ "$PROJECT_DIR" != "$SEED_ROOT" ]] || die \
    "refusing to install the seed system into itself; pass --project-dir"

# --expertise (SPEC-0001 §6, selective placement). `propose` prints the corpus
# pages the project's manifests match and stops here, before any adapter, stamp
# or backup is written (EXPERTISE_PROPOSAL_WRITES_NOTHING); the matching is
# tools/corpus-match.py's, run from the seed and never placed. A list is
# validated by preflight_expertise below, before the first write.
if [[ ${EXPERTISE_GIVEN:-0} -eq 1 ]]; then
    [[ -n "${EXPERTISE:-}" ]] || die "--expertise wants 'propose' or a comma-separated list of corpus ids (library-corpus/<key>/<name>, skill-corpus/<key>/<name>, skill-corpus/<name>, tool-corpus/<category>/<name>)"
    if [[ "$EXPERTISE" == "propose" ]]; then
        run_python -B "$SEED_ROOT/tools/corpus-match.py" "$PROJECT_DIR" --seed "$SEED_ROOT"
        exit $?
    fi
    [[ ${CHECK:-0} -eq 0 ]] || die "--expertise <ids> places pages and --check writes nothing; run them separately. (Nothing has been written.)"
fi

# Host support tiers — the one home of the assignment (ADR-0009,
# docs/decisions/adr-0009-host-support-tiers.md). documentation/host-capability-matrix.md
# publishes it, and tests/seed-lint.py (check_host_tiers) holds that table to
# these arrays and `all` to the first two. ADR-0040 restores Codex CLI.
FIRST_CLASS_TOOLS=(claude-code opencode prime-agent codex)
SUPPORTED_TOOLS=()
FROZEN_TOOLS=(github-copilot)

# Keep stdout usable as TOML even when several hosts install together.
# Descriptor 3 belongs to place_state, including alternate hook interpreters.
if [[ $PRINT_CONFIG -eq 1 ]]; then exec 4>&1; exec 1>&2; fi

# Expand 'all'
expanded=()
for t in "${TOOLS[@]}"; do
    case "$t" in
        all) expanded+=(claude-code opencode prime-agent codex) ;;
        *)   expanded+=("$t") ;;
    esac
done

# `all --check` also checks the Copilot views of a plant whose record carries
# github-copilot (SPEC-0001, ALL_CHECK_INCLUDES_RECORDED_COPILOT). Checking
# writes nothing, so it is no new feature on a frozen host, and a CI job that
# ran `all --check` before ADR-0009 keeps failing on drift instead of turning
# green because `all` stopped naming the only host --check can check.
_recorded_tools=" $(stamp_field "$PROJECT_DIR/.cypress/seed.json" tools) "
if [[ $CHECK -eq 1 && " ${TOOLS[*]} " == *" all "* \
      && " ${expanded[*]} " != *" github-copilot "* \
      && "$_recorded_tools" == *" github-copilot "* ]]; then
    expanded+=(github-copilot)
fi

# Frozen hosts, announced once each, here and not inside
# install_github_copilot: this point is ahead of the --check branch, so the
# notice reaches every run that acts on a frozen host, a --check included, and
# the frozen adapters stay byte-unchanged. A plant whose record carries a frozen
# host that `all` no longer names would otherwise keep that host's projections
# at the old seed version unannounced (SPEC-0001, FROZEN_PROJECTION_LEFT_STALE);
# its tree is left exactly as it is.
for t in "${FROZEN_TOOLS[@]}"; do
    if [[ " ${expanded[*]} " == *" $t "* ]]; then
        deprecated "$t"
    elif [[ " ${TOOLS[*]} " == *" all "* && "$_recorded_tools" == *" $t "* ]]; then
        warn "$t not refreshed: .cypress/seed.json records it, and \`all\` no longer installs a frozen host (ADR-0009), so its files stay as they were. Refresh them with: install.sh all $t"
    fi
done

# PRIOR_INSTALL — snapshotted HERE, before this run places a single byte, so
# write_seed_stamp (which creates .cypress/seed.json on a fresh install) can
# never make a fresh install look like a re-install to place_file's D2 check.
#
# From more than one signal, because the stamp alone was too fragile to carry
# three mechanisms. `.cypress/` is gitignored by this very repository, so a
# plant that commits its seed and is then freshly cloned arrives with the whole
# graph on disk and no stamp — and everything keyed on PRIOR_INSTALL went quiet:
# the D2 re-creation notice was suppressed while nodes were silently restored,
# `sweep_orphaned_instruction_backups` returned at its first line so a backup of
# the team's own CLAUDE.md was never filed as work, and the recorded corpus and
# jurisdiction decisions were reset. Absence of the record is not absence of the
# plant. A populated machinery directory says so just as well.
if [[ -f "$PROJECT_DIR/.cypress/seed.json" ]]; then
    PRIOR_INSTALL=1
elif [[ -d "$PROJECT_DIR/docs/graph/protocols" ]] \
     && [[ -n "$(find "$PROJECT_DIR/docs/graph/protocols" -name '*.md' -print -quit 2>/dev/null)" ]]; then
    PRIOR_INSTALL=1
    warn "this target carries docs/graph/protocols/ but no .cypress/seed.json."
    warn "  Treating it as an existing plant whose record is missing (a .gitignore"
    warn "  that ignores .cypress/ whole drops it from a fresh clone; the end of this"
    warn "  run prints the lines that keep it tracked when this repository ignores it)."
    warn "  Owner decisions it recorded — the legal corpus and its jurisdiction —"
    warn "  cannot be recovered from disk; re-state them with their flags if they"
    warn "  applied."
fi

# The owner's RECORDED corpus decision drives placement, not just this run's
# flag. Without this, a plant that decided `yes` and then lost the corpus
# out-of-band kept a stamp saying `yes` over an empty directory, reachable by an
# entirely ordinary sequence: decide yes, delete the corpus, later add a second
# adapter with no legal flag at all. The refusal path only ever fired on an
# explicit `--legal-corpus no`, so nothing re-checked the recorded decision
# against the disk, and S6 ("the record cannot contradict the filesystem") had a
# hole that never required the owner to type anything wrong.
# Inheriting the decision here closes it at the source: the corpus is restored
# to match what the plant says it carries. Restoring is announced rather than
# silent, because a plant that deleted those pages on purpose deserves to be
# told the fast-forward brought them back — the same rule as D2.
if [[ -z "${LEGAL_CORPUS:-}" && $PRIOR_INSTALL -eq 1 ]]; then
    _recorded="$(stamp_field "$PROJECT_DIR/.cypress/seed.json" legal_corpus)"
    if [[ "$_recorded" == "yes" ]]; then
        LEGAL_CORPUS="yes"
        _corpus_dir="$PROJECT_DIR/docs/graph/legal/corpus"
        _have="$(corpus_pages "$_corpus_dir" '*.md')"
        # Guarded like the rest: an absent seed corpus made `find` fail the
        # pipeline under `pipefail` and killed the run with a raw shell error,
        # never reaching place_legal_corpus's own graceful die.
        # '*.md' on BOTH sides. `_have` counted '*.md' and `_want` the default
        # '*', balancing only because every seed corpus file happens to be .md
        # today. One ingest artifact — a .csv of retention periods, a .json
        # index — and a plant carrying the COMPLETE corpus is told "16 of 17
        # pages" on every install, for ever, with destructive advice attached.
        _want="$(corpus_pages "$SEED_ROOT/legal-corpus" '*.md')"
        if [[ "${_have:-0}" -lt "$_want" ]]; then
            warn "legal corpus: this plant records \`legal_corpus: yes\` but carries"
            warn "  ${_have:-0} of $_want pages. Restoring the whole corpus to match the"
            warn "  record. If those pages were removed deliberately, re-run with"
            warn "  --legal-corpus no AFTER removing them again, so the record agrees."
        fi
    elif [[ "$_recorded" == "undecided" || -z "$_recorded" ]]; then
        # The third arm, and it was missing. `yes` and `no` each re-check the
        # disk; `undecided` — the DEFAULT, and the state the installer's own
        # NEXT STEP tells the owner to sit in while deciding — had none. So an
        # ingest could land pages under legal/corpus/ and every later install
        # exited 0 with the record still saying `undecided` over 8 statutes on
        # disk, which agent.legal answers from. RECORD_AGREES_WITH_DISK covers
        # one of three enum values without this.
        _corpus_dir="$PROJECT_DIR/docs/graph/legal/corpus"
        _have="$(corpus_pages "$_corpus_dir" '*.md')"
        if [[ "${_have:-0}" -gt 0 ]]; then
            warn "legal corpus: this plant records \`legal_corpus: undecided\` and carries"
            warn "  ${_have:-0} page(s) at docs/graph/legal/corpus/. agent.legal answers from"
            warn "  the corpus, not the stamp, so the record understates what it can reach."
            warn "  Re-run with --legal-corpus yes to record what is there, or remove the"
            warn "  pages and re-run with --legal-corpus no."
        fi
    elif [[ "$_recorded" == "no" ]]; then
        # The symmetric half, and it was missing. RECORD_AGREES_WITH_DISK says
        # the stamp cannot contradict the filesystem, and the check above only
        # ever ran for `yes`. So: install with --legal-corpus no, let an ingest
        # land pages under legal/corpus/, re-install silently — exit 0, no
        # warning, and the record says `no` over statutes that are on disk and
        # that agent.legal will answer from. The flag path at :1381 refuses
        # exactly this; silence did not.
        _corpus_dir="$PROJECT_DIR/docs/graph/legal/corpus"
        _have="$(corpus_pages "$_corpus_dir" '*.md')"
        if [[ "${_have:-0}" -gt 0 ]]; then
            die "this plant records \`legal_corpus: no\` and carries ${_have:-0} corpus\
 page(s) at docs/graph/legal/corpus/. The record would contradict the filesystem, and\
 agent.legal answers from the corpus rather than from the stamp. Either re-run with\
 --legal-corpus yes to record what is there, or remove those pages and re-run."
        fi
    fi
fi

# The jurisdiction is resolved here, once: the flag first, then the stamp's
# recorded code (SPEC-0001 JURISDICTION_RESOLVED_ONCE). The national-layer
# report, the stamp writer and the closing NEXT STEP banner all read
# LEGAL_JURISDICTION after this point. Before it, only the writer consulted the
# stamp, so a silent re-install kept the recorded code in the file while the
# report said no --legal-jurisdiction was given and the banner called the
# jurisdiction undecided: the log and the record disagreeing about one value.
# Only a two-letter code is inherited; `undecided`, or an out-of-domain value
# in a hand-edited stamp, leaves the variable empty, so the banner still asks
# and the writer carries the recorded text forward as it did.
if [[ -z "${LEGAL_JURISDICTION:-}" && $PRIOR_INSTALL -eq 1 ]]; then
    _recorded_juris="$(stamp_field "$PROJECT_DIR/.cypress/seed.json" legal_jurisdiction)"
    case "$_recorded_juris" in
        [a-z][a-z]) LEGAL_JURISDICTION="$_recorded_juris" ;;
    esac
fi

# adapter_dirs TOOL — the destination directories (relative to PROJECT_DIR)
#
# This list is a SECOND HOME for something the install_* functions already know,
# and it drifted within one release of being written: `.github/hooks` was
# missing, so a target carrying a FILE at that path still wrote 195 files and
# then died on the same raw `mkdir` error the preflight exists to replace.
# tests/test-install-adoption.sh now derives the real directory set from an
# actual install of every adapter and fails when this list does not cover it —
# the list stays hand-written, but it can no longer be quietly incomplete.
# that installing TOOL will create. Read by preflight_destinations below so a
# `claude-code`-only run is never refused over an unrelated `.github` file it
# will never touch (D1) — the check is derived from the SELECTED adapters,
# not a hardcoded list of all five integrations.
adapter_dirs() {
    case "$1" in
        claude-code)    printf '%s\n' docs docs/graph \
                             .claude .claude/agents .claude/skills .claude/commands ;;
        opencode)       printf '%s\n' docs docs/graph \
                             .opencode .opencode/agents .opencode/skills .opencode/commands .opencode/hooks .opencode/plugins ;;
        codex)          printf '%s\n' docs docs/graph \
                             .codex .codex/agents .agents .agents/skills ;;
        github-copilot) printf '%s\n' docs docs/graph \
                             .github .github/agents .github/prompts \
                             .github/instructions .github/hooks ;;
        prime-agent)    printf '%s\n' docs docs/graph .prime .prime/agent \
                             .prime/agent/agents .prime/agent/skills \
                             .prime/agent/prompts .prime/agent/extensions \
                             .prime/agent/hooks ;;
    esac
}

# Does a path resolve to somewhere still inside PROJECT_DIR? Used by the
# preflight to refuse a destination that would carry writes out of the target.
# `cd -P` resolves symlinks without needing `realpath`, which is not portable
# (BSD lacks the GNU flags, and this file supports bash 3.2).
dest_inside_target() {
    local path="$1" real root
    real="$(cd -P "$path" 2>/dev/null && pwd -P)" || return 1
    root="$(cd -P "$PROJECT_DIR" 2>/dev/null && pwd -P)" || return 1
    [[ "$real" == "$root" || "$real" == "$root"/* ]]
}

# preflight_destinations — D1 CRASH / PARTIAL INSTALL. Until this check, a
# destination directory that already existed as a REGULAR FILE (or a symlink
# to one) — e.g. a project that happens to contain a file literally named
# `.claude` — let place_kernel and the whole docs/graph/ scaffold run to
# completion and then die on a raw, unwrapped `mkdir: ... Not a directory`
# several placements later, deep inside place_tree/place_file — never this
# tool's own die(). The target was left half-installed: CLAUDE.md, AGENTS.md
# and a full docs/graph/ tree on disk, no .claude/ at all. Running this ONCE,
# before place_kernel or place_docs_skeleton ever writes anything, turns that
# into a clean refusal that names every offending path and nothing on disk.
preflight_destinations() {
    local dirs=() t d rel path bad=()
    # docs/ and .cypress/ are written on EVERY run regardless of which
    # adapters were picked (place_docs_skeleton, write_seed_stamp) so they are
    # always checked; everything else comes only from the adapters actually
    # requested this run.
    # `docs/graph/plans` is here because record_instruction_migration writes
    # into it AFTER place_kernel has already replaced the plant's own
    # instruction file. Blocked, that died cleanly — but with the kernel
    # already overwritten and no note written, and the NEXT run saw no
    # deviation (the kernel now matches the seed) so it never filed one
    # either. The original body sat in a .bak nobody would ever be told about.
    # Refusing here means the kernel is untouched when that path is in the way.
    dirs=(docs docs/graph docs/graph/plans .cypress)
    for t in "${expanded[@]}"; do
        while IFS= read -r d; do
            [[ -n "$d" ]] && dirs+=("$d")
        done < <(adapter_dirs "$t")
    done

    local seen=" "
    for rel in "${dirs[@]}"; do
        [[ "$seen" == *" $rel "* ]] && continue
        seen+="$rel "
        path="$PROJECT_DIR/$rel"
        # `-e` alone misses a DANGLING symlink (false when the referent is
        # gone) and `-d` alone follows a symlink so a symlink-to-a-file reads
        # as "not a directory" correctly; combined, this catches a plain
        # file, a symlink to one, and a dangling symlink — every shape that
        # makes `mkdir -p` fail with the raw, unwrapped error D1 named.
        if [[ ( -e "$path" || -L "$path" ) && ! -d "$path" ]]; then
            bad+=("$path")
        elif [[ -L "$path" && -d "$path" ]] && ! dest_inside_target "$path"; then
            # A symlink TO A DIRECTORY passes both tests above: -e is true and
            # -d follows the link, so `! -d` is false and nothing flagged it.
            # `mkdir -p` then succeeds and every later write goes THROUGH the
            # link, landing outside the target — reproduced with `.cypress`
            # symlinked out, which put seed.json outside the plant. An install
            # that writes outside PROJECT_DIR breaks the invariant this file
            # states at the top, so it is refused here rather than discovered
            # afterwards. A symlink that stays inside the target is fine and is
            # deliberately still allowed.
            bad+=("$path (symlink leaving the target: $(readlink "$path"))")
        elif [[ -d "$path" && ! -w "$path" ]]; then
            # A read-only destination directory is as blocking as a file in the
            # way, and catching it here is the difference between refusing and
            # half-installing.
            bad+=("$path (exists but is not writable)")
        fi
    done

    # ...and every directory that ALREADY EXISTS beneath the target, at any
    # depth. adapter_dirs() reaches one level, so a read-only leaf a level
    # deeper — a per-skill directory, or docs/graph/protocols/ — fell through to
    # ensure_dir's late check: a clean error, but only after the kernel and most
    # of the graph were already on disk. Preflight's whole promise is that a
    # refusal writes nothing, and a list-driven check cannot keep it. Walking
    # what is there can: an unwritable directory is found before the first byte
    # regardless of whether anyone remembered to list it.
    # Only EXISTING directories are walked — this is a pre-write check, so there
    # is nothing else to walk, and it costs one find over a directory the
    # installer is about to traverse anyway.
    # SCOPE: the trees the installer writes, never the whole project. Walking
    # $PROJECT_DIR refused every plant whose Docker builds or test runs left
    # root-owned directories in node_modules/, .next/, a database volume or a
    # nested checkout: directories this script never opens. A refusal is owed
    # for what a run would WRITE (SPEC-0001 PREFLIGHT_SCOPED_TO_WRITTEN_TREES).
    # The roots derive from `dirs` above, so an adapter added tomorrow is
    # covered by its adapter_dirs() entry and nobody has to remember this list:
    # docs/graph and .cypress whole, each adapter's top directory whole, and
    # .github only by its four written subdirectories (the rest of .github is
    # the project's own workflows).
    local roots=() root walked=" "
    for rel in "${dirs[@]}"; do
        case "$rel" in docs|.github) continue ;; esac
        [[ "$walked" == *" ${rel%%/*} "* && "$rel" == */* && "$rel" != .github/* ]] && continue
        [[ -e "$PROJECT_DIR/$rel" || -L "$PROJECT_DIR/$rel" ]] || continue
        roots+=("$PROJECT_DIR/$rel")
        [[ "$rel" == .github/* ]] || walked+="${rel%%/*} "
    done
    if [[ ${#roots[@]} -gt 0 ]]; then
        local existing
        # -print0 / read -d '': a path containing a NEWLINE is one path, and
        # line-wise reading split it into two. A directory literally named
        # "we\nird" was reported as two paths that do not exist — "…/we" and
        # "ird" — and the real one was never named. It refused, so it failed
        # safe; it just could not say what to fix.
        while IFS= read -r -d '' existing; do
            [[ -n "$existing" ]] || continue
            case "$existing" in *"/.git"|*"/.git/"*) continue ;; esac
            [[ -w "$existing" ]] || bad+=("$existing (exists but is not writable)")
        done < <(find "${roots[@]}" -type d -not -path '*/.git/*' -print0 2>/dev/null || true)

        # ...and every existing SYMLINK-TO-A-DIRECTORY that leaves the target,
        # at any depth. The loop above is `-type d`, which does not follow
        # symlinks, so an escaping link was never visited; and the list-driven
        # check further up reaches one level and names no docs/graph/ subtree at
        # all. The result was that pointing docs/graph/protocols at a directory
        # outside the target wrote 14 protocol nodes there, REPLACED a file that
        # was already outside, left a .bak outside too, and exited 0 with no
        # warning — falsifying §5's Security NFR and AC-2 while the whole gate
        # stayed green. The same shape works for .claude/skills/<name>,
        # docs/graph/{method,agents,skills,templates} and legal/corpus.
        #
        # Walking what is there is what keeps preflight's promise; a list cannot,
        # and the control for this is that `.claude` — the one entry the list DID
        # carry — was refused correctly all along.
        local link
        while IFS= read -r -d '' link; do
            [[ -n "$link" ]] || continue
            case "$link" in *"/.git"|*"/.git/"*) continue ;; esac
            [[ -d "$link" ]] || continue          # links to files are caught above
            dest_inside_target "$link" && continue
            bad+=("$link (symlink leaving the target: $(readlink "$link"))")
        done < <(find "${roots[@]}" -type l -not -path '*/.git/*' -print0 2>/dev/null || true)
    fi

    # Read-only target: a `cp` failing mid-install used to surface as a raw
    # "Permission denied" from deep inside a helper, with everything up to
    # that point already written. Checked here it is a clean die() instead.
    [[ -e "$PROJECT_DIR" && ! -w "$PROJECT_DIR" ]] && bad+=("$PROJECT_DIR (not writable)")

    [[ ${#bad[@]} -eq 0 ]] && return 0
    local msg="refusing to install — the following path(s) block a required write:"
    for path in "${bad[@]}"; do
        msg+=$'\n  '"$path"
    done
    msg+=$'\n'"Each must be either absent or an empty/writable directory. Remove or"
    msg+=$'\n'"rename the offending path(s) (or chmod the target writable) and re-run;"
    msg+=$'\n'"nothing has been written."
    die "$msg"
}
# The seed version this run installs: the stamp's `version` and the provenance
# of every page --expertise places (PLACED_PAGE_CARRIES_ITS_PROVENANCE).
SEED_VERSION="$(sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
               "$SEED_ROOT/manifest.json" | head -1)"
[[ ${CHECK:-0} -eq 1 ]] || preflight_state_record

# The kernel mode: this run's flag, else the mode the stamp records (the
# owner's decision survives silence, DECISIONS_SURVIVE_SILENCE), else replace.
case "${KERNEL_MODE_FLAG:-}" in
    compose) KERNEL_MODE=compose ;;
    replace) KERNEL_MODE="" ;;
    *) [[ "$(stamp_field "$PROJECT_DIR/.cypress/seed.json" kernel_mode)" == compose ]] \
           && KERNEL_MODE=compose ;;
esac
# The lead prompt-cache opt-in, resolved the same way; the default writes nothing.
PROMPT_CACHE_TTL=""
case "${PROMPT_CACHE_TTL_FLAG:-}" in
    1h) PROMPT_CACHE_TTL=1h ;;
    default) ;;
    *) [[ "$(stamp_field "$PROJECT_DIR/.cypress/seed.json" prompt_cache_ttl)" == 1h ]] \
           && PROMPT_CACHE_TTL=1h ;;
esac
# preflight_kernel_mode — HUB_NOT_COMPOSABLE: compose keeps the plant's own
# AGENTS.md canonical, so a hub that is absent, a link, or a body the seed wrote
# is refused before the first write; composing over it would import nothing of
# the plant's, or the kernel twice.
preflight_kernel_mode() {
    [[ "$KERNEL_MODE" == compose ]] || return 0
    local hub="$PROJECT_DIR/AGENTS.md" why=""
    if [[ -L "$hub" ]]; then
        why="is a symbolic link; the hub is the plant's own file, kept as it is"
    elif [[ ! -f "$hub" ]]; then
        why="does not exist; compose mode keeps the plant's own AGENTS.md as its instruction hub (rules kept in CLAUDE.md move to AGENTS.md first)"
    elif seed_kernel_body "$hub"; then
        why="holds a body the seed wrote, not the plant's rules; restore the team's hub into it (an AGENTS.md.bak-* backup may hold it) or keep --kernel-mode replace"
    fi
    local from="--kernel-mode compose"
    [[ -n "${KERNEL_MODE_FLAG:-}" ]] || from="compose mode (recorded as kernel_mode in .cypress/seed.json; --kernel-mode replace leaves it)"
    [[ -z "$why" ]] || die "refusing $from: AGENTS.md $why. Nothing has been written."
}
[[ ${CHECK:-0} -eq 1 ]] || preflight_kernel_mode
[[ ${CHECK:-0} -eq 1 ]] || preflight_expertise
[[ ${CHECK:-0} -eq 1 ]] || preflight_destinations

# report_recreated_nodes — D2 SILENT RESTORE, the announcement half. See
# place_file and place_graph_machinery for how RECREATED_NODES is filled;
# this is the one place it is read, so the tree is walked exactly once.
# recreated_nodes_sorted prints this run's re-created nodes, sorted and
# unique, one per line: the console notice below and the whole list the stamp
# step writes to .cypress/recreated-nodes.txt read the same list.
recreated_nodes_sorted() {
    [[ ${#RECREATED_NODES[@]} -eq 0 ]] && return 0
    printf '%s\n' "${RECREATED_NODES[@]}" | sort -u
}
report_recreated_nodes() {
    [[ ${#RECREATED_NODES[@]} -eq 0 ]] && return 0
    local uniq=()
    while IFS= read -r rel; do uniq+=("$rel"); done < <(recreated_nodes_sorted)
    log ""
    log "NOTICE — ${#uniq[@]} seed-owned graph node(s) were RE-CREATED: this plant"
    log "  already carried the seed (.cypress/seed.json predates this run) but was"
    log "  missing them. The seed owns this machinery and fast-forwards it back —"
    log "  correct behaviour — but if any of these was a DELIBERATE deletion, that"
    log "  deletion was just reverted with no other trace. Re-apply it or ratify it"
    log "  in the plant's own record; otherwise it will keep being restored."
    local n=0 total=${#uniq[@]}
    for rel in "${uniq[@]}"; do
        n=$((n + 1))
        if [[ $n -gt 10 ]]; then
            log "  ... and $((total - 10)) more"
            break
        fi
        log "  $rel"
    done
    # The notice stops at ten; the file holds them all, for graft's gate.
    log "  The whole list is in .cypress/recreated-nodes.txt."
}

# --check: verify the generated views are in sync, and write nothing. Two sets
# are generated rather than placed from the seed, so only they can drift: the
# github-copilot views (transformed), and the opencode agent projections, whose
# model: line comes from the plant's map. Each is regenerated to a scratch
# directory and compared. The opencode projections are in scope when the run
# names opencode, directly or through `all`, and the plant's record carries it
# (check_opencode_projections). Copilot is in scope when the run names it,
# which `all` does under --check only when the plant records it (above). With
# neither in scope there is nothing to check, and a CI job relying on the exit 0
# is told so rather than handed a silent green.
# check_wired_hooks: the other half of --check (SPEC-0001
# CHECK_EXECUTES_EACH_WIRED_HOOK). Every context hook the plant wires is fail-
# open by design, so a dead one lets each prompt through without its route and
# nothing in a session says so for long. This runs each wired context hook once,
# before a session would: the UserPromptSubmit and SessionStart commands of
# .claude/settings.json and of the Copilot .github/hooks/{route,status}.json,
# and the .prime/agent/hooks/ scripts the Prime Agent extensions call. Each is
# run from the target, without the command's `|| true`, on the check envelope
# (SPEC-0001 §6), which carries no session id, so neither script writes the
# ledger; bytecode caching is off, so the plant stays byte-identical. A script
# that is absent, exits non-zero, or prints nothing fails the check. On that
# envelope a sound hook always prints: route-hook.py gives the full injection,
# the pointer line or the no-graph message, and status-hook.py ends with the
# code-anchor line or its not-checked line even when the status register is
# absent or silent (SPEC-0003 STATUS_HOOK_RESETS_WITHOUT_REGISTER), so "printed
# nothing" names a broken script, never a quiet plant. A PreToolUse guard
# is not run. Check the durability guard against its seed source. A missing script
# fails the check naming the event, matcher and path
# (CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT). Each hook runs on the interpreter its
# command or extension names (place_hook wrote it), so an interpreter this
# machine lacks, or one below the Python floor, fails the check by name instead
# of failing every session silently behind `|| true`. Returns 1 when any hook
# failed.
check_wired_hooks() {
    CYPRESS_CHECK_HOSTS="$_recorded_tools ${TOOLS[*]} " FLOOR="$PYTHON_FLOOR" SEED_TOOLS="$SEED_ROOT/tools" run_python -B - "$PROJECT_DIR" <<'PY'
import json, os, re, shutil, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1])
FLOOR = tuple(int(x) for x in os.environ["FLOOR"].split("."))
PROMPT = "cypress install check: route this task"
ENVELOPE = {"UserPromptSubmit": {"hook_event_name": "UserPromptSubmit", "prompt": PROMPT},
            "SessionStart": {"hook_event_name": "SessionStart", "source": "startup"}}
ARGV = {"UserPromptSubmit": ["--prompt=" + PROMPT], "SessionStart": ["--source=startup"]}
SCRIPT = re.compile(r"\$\{CLAUDE_PROJECT_DIR:-\$PWD\}/([^\"'\s;|&]+\.py)")
RUNNER = re.compile(r"\bthen\s+([^\s\"';|&]+)(?:\s+-[A-Za-z]+)*\s+\"\$f\"")
TS_RUNNER = re.compile(r'^const PYTHON = "([^"\s]+)";$', re.M)
GUARDED = re.compile(r'\bif \[ -f "\$f" \]; then\b')
hooks, failed = [], 0
usable = {}


def interpreter_problem(name):
    """Why the interpreter a hook names cannot run it here, or None."""
    if name not in usable:
        where = shutil.which(name)
        if where is None:
            usable[name] = f"names the interpreter {name}, which is not on this PATH"
        else:
            probe = subprocess.run([where, "-c", "import sys; print('%d.%d' % sys.version_info[:2])"],
                                   capture_output=True, text=True, timeout=30)
            got = probe.stdout.strip()
            ok = probe.returncode == 0 and tuple(int(x) for x in got.split(".")) >= FLOOR \
                if re.fullmatch(r"\d+\.\d+", got) else False
            usable[name] = None if ok else (
                f"names the interpreter {name}, which is below the Python floor "
                f"{'.'.join(map(str, FLOOR))} ({got or 'no version'})")
    return usable[name]


integrations = Path(os.environ["SEED_TOOLS"]).parent / "integrations"
claude = integrations / "claude-code"


def durable_core(folder):
    dest = root / folder / "durable-hook.py"
    if dest.read_bytes() != (claude / dest.name).read_bytes():
        raise ValueError(f"STALE {dest}")


def durable_settings(settings):
    """Local guards may coexist. Neither a lookalike command nor an inactive hook counts."""
    data = json.loads(settings.read_text(encoding="utf-8"))
    template = (claude / "settings.json").read_text(encoding="utf-8")
    deny = (data.get("permissions") or {}).get("deny")
    if not isinstance(deny, list) or not all(rule in deny for rule in json.loads(template)["permissions"]["deny"]):
        raise ValueError("merge permissions.deny for system temporary storage")
    if data.get("disableAllHooks"):
        raise ValueError("project hooks are disabled")
    for group in data["hooks"].get("PreToolUse", []):
        match = re.search(r"\b(python3(?:\.\d+)?) -I -B ", json.dumps(group))
        if match:
            want = json.loads(template.replace("python3 -I", match[1] + " -I"))
            if group in [g for g in want["hooks"]["PreToolUse"] if "durable-hook.py" in str(g)]:
                problem = interpreter_problem(match[1])
                if problem:
                    raise ValueError(problem)
                return
    raise ValueError("merge the current PreToolUse write guard")


if " claude-code " in os.environ["CYPRESS_CHECK_HOSTS"] or (root / ".claude/durable-hook.py").is_file():
    try:
        durable_core(".claude")
        durable_settings(root / ".claude/settings.json")
    except (OSError, ValueError, TypeError, KeyError, AttributeError) as error:
        print(f"[seed] WARNING: --check: .claude/durable-hook.py: {error}. "
              "Preserve local settings during graft.", file=sys.stderr)
        failed = 1

for rel in (".claude/settings.json", ".github/hooks/route.json", ".github/hooks/status.json"):
    path = root / rel
    if not path.is_file():
        if rel == ".claude/settings.json" and (root / ".claude/compact-hook.py").is_file():
            print("[seed] WARNING: --check: hook SessionStart .claude/compact-hook.py failed wiring check. "
                  "Restore the missing .claude/settings.json.", file=sys.stderr)
            failed = 1
        continue
    try:
        events = json.loads(path.read_text(encoding="utf-8")).get("hooks") or {}
    except (OSError, ValueError, AttributeError) as e:
        print(f"[seed] WARNING: --check: {rel} is not a readable hook config ({type(e).__name__}); "
              f"its hooks cannot run", file=sys.stderr)
        failed = 1
        continue
    for event in ("UserPromptSubmit", "SessionStart"):
        for entry in events.get(event) or []:
            for h in (entry.get("hooks", [entry]) if isinstance(entry, dict) else []):
                if not isinstance(h, dict) or h.get("type") != "command":
                    continue
                m = SCRIPT.search(str(h.get("command", "")))
                if m is None:
                    print(f"[seed] --check: {rel} {event} runs a command that names no plant script; not run")
                    continue
                runner = RUNNER.search(str(h.get("command", "")))
                mode = "compact" if m.group(1) == ".claude/compact-hook.py" else "stdin"
                hooks.append((event, m.group(1), mode, runner.group(1) if runner else "python3"))
    if rel == ".claude/settings.json" and any((root / ".claude" / name).is_file()
                                               for name in ("compact-hook.py", "output-styles/orchestrator.md")):
        for event, required in (("PreCompact", {"auto", "manual"}), ("SessionStart", {"compact", "clear"}),
                                ("PostToolUse", {"Read", "Skill"}),
                                ("InstructionsLoaded", {"path_glob_match", "nested_traversal", "include"})):
            if not any(isinstance(entry, dict) and required <= set(str(entry.get("matcher", "")).split("|"))
                       and any(isinstance(h, dict) and h.get("type") == "command"
                               and (match := SCRIPT.search(str(h.get("command", ""))))
                               and match.group(1) == ".claude/compact-hook.py"
                               for h in entry.get("hooks", []))
                       for entry in events.get(event, [])):
                print(f"[seed] WARNING: --check: hook {event} .claude/compact-hook.py failed wiring check. "
                      "Merge the seed's recovery hooks into .claude/settings.json.", file=sys.stderr)
                failed = 1
# Prime Agent: evidence of an installation is any of its extensions or hook
# cores. Given that evidence every component the session depends on must be
# present; a plant with none of them is not a Prime plant and owes it nothing.
# No Prime repair names --recompose-agents: Prime has no projection to rewrite,
# its parent reads the graph again at a session start or reset.
PRIME = (".prime/agent/extensions/route-extension.ts", ".prime/agent/extensions/status-extension.ts",
         ".prime/agent/hooks/route-hook.py", ".prime/agent/hooks/status-hook.py")
prime_flags = []
if any((root / c).is_file() for c in PRIME):
    for c in PRIME + ("docs/graph/agent_compose.py",):
        if not (root / c).is_file():
            print(f"[seed] WARNING: --check: Prime Agent is installed but {c} is missing, so its "
                  f"{'parent role prompt and status' if 'status' in c or 'compose' in c else 'routing'} "
                  f"cannot work; re-run install.sh prime-agent to restore it", file=sys.stderr)
            failed = 1
# Check the adapter and its declared interpreter without executing arbitrary
# commands in the plant's JSON. Exercise the shared cores on read-only input.
if " codex " in os.environ["CYPRESS_CHECK_HOSTS"] or (root / ".codex/hook.py").is_file():
    seed = Path(os.environ["SEED_TOOLS"]).parent / "integrations"
    try:
        cx = root / ".codex"
        sys.path.insert(0, str(seed / "codex"))
        from wiring import verify
        runner = verify(cx / "hooks.json")
        for script in ("hook.py", "route-hook.py", "status-hook.py", "bound-hook.py", "durable-hook.py", "compact-hook.py"):
            origin = "codex" if script == "hook.py" else "claude-code"
            if (cx / script).read_bytes() != (seed / origin / script).read_bytes():
                raise ValueError(f"STALE .codex/{script}")
        for event, script in (("UserPromptSubmit", "route-hook.py"), ("SessionStart", "status-hook.py")):
            hooks.append((event, ".codex/" + script, "argv", runner))
    except (OSError, ValueError) as error:
        print(f"[seed] WARNING: --check: Codex hooks: {error}. Re-run install.sh codex.", file=sys.stderr)
        failed = 1

for ext, event, script in (("route-extension.ts", "UserPromptSubmit", "route-hook.py"),
                           ("status-extension.ts", "SessionStart", "status-hook.py")):
    path = root / ".prime/agent/extensions" / ext
    if path.is_file():
        src = path.read_text(encoding="utf-8", errors="replace")
        runner = TS_RUNNER.search(src)
        mode = "argv"
        if ext == "status-extension.ts":
            mode = "prime-status"            # the orchestrator startup the extension performs
            m = re.search(r"pi\.exec\(PYTHON,\s*\[((?:\s*\"-[A-Za-z]+\",)*)", src)
            prime_flags = re.findall(r'"(-[A-Za-z]+)"', m.group(1)) if m else []
        hooks.append((event, ".prime/agent/hooks/" + script, mode,
                      runner.group(1) if runner else "python3"))

# opencode: one plugin envelope runs the two context cores and asks the bound
# guard. A plant that carries .opencode/agents/ and no plugin is the earlier
# shape: nothing routes and nothing is bounded, so it is named.
oc_plugin = root / ".opencode/plugins/cypress.ts"
oc_guards = []
if oc_plugin.is_file():
    runner = TS_RUNNER.search(oc_plugin.read_text(encoding="utf-8", errors="replace"))
    try:
        durable_core(".opencode/hooks")
        if "durable-hook.py" not in oc_plugin.read_text(encoding="utf-8"):
            raise ValueError("merge the write guard into the OpenCode plugin")
    except (OSError, ValueError) as error:
        print(f"[seed] WARNING: --check: OpenCode durable-hook.py: {error}", file=sys.stderr)
        failed = 1
    for event, script in (("UserPromptSubmit", "route-hook.py"), ("SessionStart", "status-hook.py")):
        hooks.append((event, ".opencode/hooks/" + script, "argv", runner.group(1) if runner else "python3"))
    oc_guards.append(("shell", ".opencode/hooks/bound-hook.py"))
elif (root / ".opencode/agents").is_dir():
    print("[seed] WARNING: --check: .opencode/plugins/cypress.ts is missing; opencode routes, "
          "reports status and bounds shell commands through it, so none of the three happens; "
          "re-run install.sh opencode to restore it", file=sys.stderr)
    failed = 1

# Blocking hooks (PreToolUse) are guards: looked for, never run
# (CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT).
guards = list(oc_guards)
settings = root / ".claude/settings.json"
if settings.is_file():
    try:
        pre = (json.loads(settings.read_text(encoding="utf-8")).get("hooks") or {}).get("PreToolUse") or []
    except (OSError, ValueError, AttributeError):
        pre = []  # already reported above as an unreadable hook config
    for entry in pre:
        if not isinstance(entry, dict):
            continue
        for h in entry.get("hooks", []):
            m = SCRIPT.search(str(h.get("command", ""))) if isinstance(h, dict) and h.get("type") == "command" else None
            if m:
                guards.append((str(entry.get("matcher", "")), m.group(1),
                               bool(GUARDED.search(str(h.get("command", ""))))))
for matcher, script, *guarded in guards:
    name = f"hook PreToolUse[{matcher}] {script}"
    if (root / script).is_file():
        print(f"[seed] --check: {name} is present; a guard is not run.")
    elif script == ".claude/durable-hook.py":
        print(f"[seed] WARNING: --check: {name} is wired but missing. "
              "Writes block until the project guard is restored.", file=sys.stderr)
        failed = 1
    elif guarded and not guarded[0]:
        # An older seed's wiring runs the script with no existence test: the
        # interpreter exits 2 on a missing file and the host blocks the tool
        # (CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL).
        print(f"[seed] WARNING: --check: {name} is wired without an existence test and the "
              f"script is missing, so the host's interpreter exits 2 on it and every {matcher} "
              f"call is blocked; re-run install.sh to restore the script and the guarded wiring",
              file=sys.stderr)
        failed = 1
    else:
        print(f"[seed] WARNING: --check: {name} is wired but the script is missing; "
              f"the guard is off; re-run install.sh to restore it", file=sys.stderr)
        failed = 1

def prime_orchestrator_problem(out):
    """Why a Prime startup response does not lead with the orchestrator's effective
    prompt, or None. The expected prompt is composed by the SEED's composer over
    the plant's graph, so a plant file that fakes the header cannot pass."""
    try:
        ctx = json.loads(out)["hookSpecificOutput"]["additionalContext"]
        if not isinstance(ctx, str):
            raise TypeError
    except (ValueError, KeyError, TypeError):
        return ("its stdout is not a hook response carrying hookSpecificOutput.additionalContext; "
                "re-run install.sh prime-agent to restore .prime/agent/hooks/status-hook.py")
    sys.dont_write_bytecode = True
    sys.path.insert(0, os.environ["SEED_TOOLS"])
    try:
        import agent_compose
        want = agent_compose.effective_text(str(root / "docs" / "graph"), "orchestrator")
    except Exception as e:  # noqa: BLE001 - the composer's own error is the finding
        why = " ".join(str(e).split())[:600]
        return (f"the graph does not compose the orchestrator ({why}). Fix the node it names "
                f"(python3 docs/graph/agent_compose.py --role orchestrator --inspect), then start a "
                f"new Prime session; Prime reads the graph again at each session start and reset")
    head, sep, rest = ctx.partition("\n\n")
    if not head.startswith("CYPRESS role context: orchestrator.") or not sep:
        first = " ".join(ctx.split("\n", 1)[0].split())[:240]
        return (f"the response leads with {first!r} instead of the orchestrator header. Re-run "
                f"install.sh prime-agent if the composer or the hook is missing; otherwise run "
                f"python3 docs/graph/agent_compose.py --role orchestrator --inspect and repair what it names")
    if not rest.startswith(want):
        return ("the response's leading prompt differs from the orchestrator's effective prompt "
                "composed from this plant's graph; re-run install.sh prime-agent to restore the hook "
                "and docs/graph/agent_compose.py")
    return None


def compact_response(out):
    try:
        response = json.loads(out)["hookSpecificOutput"]
        text = response["additionalContext"]
        return (response["hookEventName"] == "SessionStart" and isinstance(text, str)
                and len(text) <= 10000 and text.startswith("CYPRESS recovery after compaction")
                and "Role sources:" in text)
    except (ValueError, KeyError, TypeError):
        return False


env = dict(os.environ, CLAUDE_PROJECT_DIR=str(root), PYTHONDONTWRITEBYTECODE="1")
for event, script, mode, interpreter in hooks:
    name = f"hook {event} {script}"
    if not (root / script).is_file():
        print(f"[seed] WARNING: --check: {name} is wired but the script is missing; "
              f"re-run install.sh to restore it", file=sys.stderr)
        failed = 1
        continue
    problem = interpreter_problem(interpreter)
    if problem:
        print(f"[seed] WARNING: --check: {name} {problem}; re-run install.sh on a PATH "
              f"that carries a Python at the floor", file=sys.stderr)
        failed = 1
        continue
    if mode == "prime-status":
        # the extension's own startup call: its flags, no session id (so no ledger write)
        argv = [shutil.which(interpreter), *prime_flags, str(root / script), "--source=startup",
                "--depth=0", "--role-context=orchestrator"]
    else:
        argv = [shutil.which(interpreter), str(root / script)] + (ARGV[event] if mode.startswith("argv") else [])
    stdin = "" if mode.startswith(("argv", "prime")) else json.dumps(ENVELOPE[event])
    if mode == "compact":
        stdin = json.dumps(dict(ENVELOPE[event], source="compact"))
    try:
        r = subprocess.run(argv, input=stdin, capture_output=True, text=True,
                           timeout=60, cwd=str(root), env=env)
        rc, out = r.returncode, r.stdout
    except subprocess.TimeoutExpired:
        rc, out = "a timeout after 60 s", ""
    except OSError as e:
        rc, out = type(e).__name__, ""
    if rc != 0:
        print(f"[seed] WARNING: --check: {name} failed (exit {rc})", file=sys.stderr)
        failed = 1
    elif not out.strip():
        print(f"[seed] WARNING: --check: {name} printed nothing on stdout", file=sys.stderr)
        failed = 1
    elif mode == "compact" and not compact_response(out):
        print(f"[seed] WARNING: --check: {name} failed to restore role sources", file=sys.stderr)
        failed = 1
    elif mode == "prime-status" and (why := prime_orchestrator_problem(out)):
        print(f"[seed] WARNING: --check: {name} is not ready to deliver the orchestrator prompt: {why}",
              file=sys.stderr)
        failed = 1
    else:
        print(f"[seed] --check: {name} ran and printed its context.")
sys.exit(failed)
PY
}

# check_harness_homes: the third part of --check (SPEC-0001
# CHECK_FLAGS_RETIRED_HARNESS_ENTRY, CHECK_FLAGS_ORPHAN_HARNESS_ENTRY). An agent
# or skill in a harness directory with no live graph home is named, RETIRED for
# an origin: seed one the running seed does not ship and ORPHAN for one the
# plant authored there, in every harness directory the plant carries. An
# origin: seed node under docs/graph/protocols/ or method/ whose seed file is
# gone is named RETIRED too (no harness projects it). The
# classification has one home, tools/graft-audit.py --harness, which a graft
# runs as well. A flag is never a failure and nothing is deleted (the owner's
# decision), so this returns 1 only when the classification itself could not run: a
# check that did not run is not reported as run.
check_harness_homes() {
    [[ -d "$PROJECT_DIR/docs/graph" ]] || return 0
    local out rc=0
    out="$(run_python -B "$SEED_ROOT/tools/graft-audit.py" "$PROJECT_DIR" "$SEED_ROOT" --harness 2>&1)" || rc=$?
    if [[ $rc -ne 0 ]]; then
        warn "--check could not classify the harness entries (exit $rc):"
        printf '%s\n' "$out" | sed 's/^/    /' >&2
        return 1
    fi
    printf '%s\n' "$out" | sed 's/^/[seed] --check: /'
}

# The --recompose-agents exit: a stop after validation is a write failure, and
# it says what was written so a partial write is never read as unchanged. The
# ERR trap (set only once placement begins) calls it; the run's EXIT trap still
# removes the stage.
recompose_report() {
    local rc="$1"
    if [[ $rc -ne 0 ]]; then
        echo "[seed] ERROR: --recompose-agents stopped (exit $rc) AFTER validation, during placement. Written before the stop: ${_recompose_done:-nothing}. Hosts may now differ in revision; a file moved aside is the .bak-* beside its projection, and the destination may be missing until the retry; nothing under docs/graph/ was touched. Fix the cause named above and re-run the same command: placement is idempotent and finishes the remaining hosts." >&2
    fi
}

# Prepare every selected native projection before changing any host.
if [[ ${RECOMPOSE_AGENTS:-0} -eq 1 ]]; then
    for t in "${expanded[@]}"; do
        case "$t:$CHECK" in
            claude-code:0|opencode:0|codex:0) ;;
            *) die "--recompose-agents takes claude-code, opencode and/or codex, and no --check. Nothing has been written." ;;
        esac
    done
    [[ -d "$PROJECT_DIR/docs/graph/agents" ]] \
        || die "--recompose-agents: $PROJECT_DIR has no docs/graph/agents/ to compose from. Nothing has been written."
    # Every selected host is rendered into the stage and validated BEFORE the
    # first placement (SPEC-0001 RECOMPOSE_VALIDATES_EVERY_HOST_FIRST): a model
    # map the opencode render refuses must not leave the Claude Code files on a
    # newer revision than opencode's. The placers below reuse these renders.
    _want_cc=0; _want_oc=0; _want_cx=0
    if [[ " ${expanded[*]} " == *" codex "* ]]; then
        _want_cx=1
        render_codex_agents "$STAGE/codex/agents" || { warn "--recompose-agents: the codex render failed, so nothing was written to any host."; exit 1; }
    fi
    [[ " ${expanded[*]} " == *" claude-code "* ]] && _want_cc=1
    [[ " ${expanded[*]} " == *" opencode "* ]] && _want_oc=1
    if [[ $_want_cc -eq 1 ]]; then
        _rendered_cc="$(stage claude/agents)"
        render_claude_agents "$_rendered_cc" || { warn "--recompose-agents: the claude-code render failed, so nothing was written to any host."; exit 1; }
    fi
    if [[ $_want_oc -eq 1 ]]; then
        _rendered_oc="$(stage opencode/agents)"
        _report="$(render_opencode_agents "$_rendered_oc")" || { warn "--recompose-agents: the opencode render failed, so nothing was written to any host (no projection, style, skill or backup changed)."; exit 1; }
    fi
    # Past this line a failure is a write failure, not a validation one: say so
    # and name the retry, so a partial write is never read as "unchanged".
    _recompose_done=""
    set -E; trap 'recompose_report $?' ERR
    if [[ $_want_cc -eq 1 ]]; then
        _recompose_done="claude-code (in progress)"
        project_agents "$PROJECT_DIR/.claude/agents" "$_rendered_cc"
        place_orchestrator_style "$_rendered_cc"
        project_skills "$PROJECT_DIR/.claude/skills"
        _recompose_done="claude-code (.claude/agents/, output style, .claude/skills/)"
        log "recomposed .claude/agents/, .claude/output-styles/orchestrator.md and .claude/skills/ from docs/graph/; nothing else was written. A session already running keeps the prompt it loaded: start a new session to use them."
    fi
    if [[ $_want_oc -eq 1 ]]; then
        project_opencode_agents "$_rendered_oc"
        _recompose_done="${_recompose_done:+$_recompose_done; }opencode (.opencode/agents/ only; .opencode/skills/ may be partial)"
        log_lead_list "$_report"
        project_skills "$PROJECT_DIR/.opencode/skills"
        log "recomposed .opencode/agents/ and .opencode/skills/ from docs/graph/; nothing else was written. A session already running keeps the prompt it loaded: start a new session to use them."
    fi
    if [[ $_want_cx -eq 1 ]]; then
        _recompose_done="${_recompose_done:+$_recompose_done; }codex (in progress)"
        project_codex_agents "$STAGE/codex/agents"
        log "recomposed .codex/agents/ and .agents/skills/ from docs/graph/. Start a fresh Codex session."
    fi
    exit 0
fi

if [[ ${CHECK:-0} -eq 1 ]]; then
    log "--check covers installation and selected host wiring only. For workflow readiness run tools/graft-ready.py and the Phase 7 gates."
    hooks_rc=0
    check_wired_hooks || hooks_rc=1
    if [[ "$KERNEL_MODE" == compose ]]; then
        for t in codex opencode; do
            [[ "$_recorded_tools" == *" $t "* ]] || continue
            case "$t" in
                codex) kernel_view=.codex/cypress-kernel.md ;;
                opencode) kernel_view=.opencode/hooks/cypress-kernel.md ;;
            esac
            if ! cmp -s "$SEED_ROOT/core/AGENTS.md" "$PROJECT_DIR/$kernel_view"; then
                warn "compose kernel STALE or missing: $kernel_view. Re-run install.sh $t."
                hooks_rc=1
            fi
        done
    fi
    check_harness_homes || hooks_rc=1
    if [[ " ${expanded[*]} " == *" claude-code "* ]]; then
        check_claude_projections || hooks_rc=1
    fi
    if [[ " ${expanded[*]} " == *" codex "* && ( "$_recorded_tools" == *" codex "* || " ${TOOLS[*]} " == *" codex "* ) ]]; then
        check_codex_projections || hooks_rc=1
    fi
    check_expertise || hooks_rc=1
    check_opencode=0
    [[ " ${expanded[*]} " == *" opencode "* && "$_recorded_tools" == *" opencode "* ]] \
        && check_opencode=1
    if [[ $check_opencode -eq 0 && " ${expanded[*]} " != *" github-copilot "* ]]; then
        log "--check: no generated views for Copilot or OpenCode are in scope. The github-copilot views are"
        log "  checked when the run names github-copilot, and the opencode projections"
        log "  when it names opencode and the plant's record carries it. This run has"
        log "  neither. The hook and harness results above still apply."
        exit $hooks_rc
    fi
    stale=$hooks_rc
    if [[ $check_opencode -eq 1 ]]; then
        check_opencode_projections || stale=1
    fi
    for tool in "${expanded[@]}"; do
        [[ "$tool" == "github-copilot" ]] || continue
        # Inside STAGE, so the run's single trap reclaims it on every exit
        # path. A bare `mktemp -d` here leaked a full regenerated view tree
        # into /tmp whenever --check was interrupted, and a second trap would
        # only have duplicated the ownership STAGE already has.
        tmp="$(mktemp -d "$STAGE/check-XXXXXX")"; orig="$PROJECT_DIR"
        # The projections are taken FROM docs/graph/, so a regeneration that
        # starts from an empty directory regenerates from the SEED's roster
        # alone and can never match a target whose graph also carries nodes the
        # plant authored. Every such plant would read STALE for ever, with no
        # re-run able to clear it — a drift gate that is always red is a drift
        # gate nobody runs. Carry the real graph in.
        if [[ -d "$orig/docs/graph" ]]; then
            mkdir -p "$tmp/docs/graph"
            for sub_dir in agents skills; do
                [[ -d "$orig/docs/graph/$sub_dir" ]] && \
                    cp -R "$orig/docs/graph/$sub_dir" "$tmp/docs/graph/"
            done
        fi
        # Reproduce the target's multi-tool hook state. Copilot installation
        # intentionally omits .github/hooks when Claude's settings already
        # provide the same VS Code-compatible hook; an empty temp directory
        # otherwise generates hooks that can never match the real target.
        if [[ -f "$orig/.claude/settings.json" ]]; then
            mkdir -p "$tmp/.claude"
            : > "$tmp/.claude/settings.json"
        fi
        PROJECT_DIR="$tmp"; FORCE=1
        gen_rc=0
        gen_log="$(stage "check-copilot.log")"
        # In a SUBSHELL, and this is the whole of the fix. On the left of `||`,
        # bash disables errexit INSIDE the function, so a failing generator did
        # not abort it; the loop ran on to `place_generated` -> `place_file` ->
        # `die`, and `die` runs `exit`, which terminated the entire installer.
        # `|| gen_rc=$?` was therefore never reached, the branch below was
        # unreachable for every failure the generator can actually produce, and
        # both diagnostics went to $gen_log inside $STAGE, which the EXIT trap
        # then deleted. Observed at HEAD, with no seed mutation at all — a plant
        # node that is not UTF-8 is enough: `--check` exited 1 having printed
        # ZERO bytes. That is worse than the behaviour this block replaced,
        # which at least said "STALE". A subshell makes `exit` end the
        # generation instead of the run, so the status reaches the branch.
        ( install_github_copilot ) >"$gen_log" 2>&1 || gen_rc=$?
        PROJECT_DIR="$orig"
        # A generation that CRASHED used to be reported as "views are STALE":
        # the only difference a reader saw between a drift finding and a broken
        # installer was a word that named the wrong one. Say which happened,
        # and show the error rather than swallowing it.
        if [[ $gen_rc -ne 0 ]]; then
            warn "--check could not regenerate the Copilot views (exit $gen_rc):"
            sed 's/^/    /' "$gen_log" >&2
            stale=1
            rm -rf "$tmp"
            continue
        fi
        # ...and the fourth thing the regeneration does not produce is the
        # installer's OWN backups. `.bak-*` accumulates in .github/ from every
        # earlier run, so without this exclusion a target reads STALE from its
        # second install onward whatever the views actually say, and no re-run
        # clears it. `-x` matches by basename at any depth, which is the
        # intended reading of a suffix this installer is the one writing.
        if diff -rq -x '*.bak-*' "$tmp/.github" "$orig/.github" >/dev/null 2>&1 \
           && diff -q "$tmp/AGENTS.md" "$orig/AGENTS.md" >/dev/null 2>&1; then
            log "Copilot views up to date."
        else
            warn "Copilot views are STALE — re-run: install.sh github-copilot --force"
            stale=1
        fi
        rm -rf "$tmp"
    done
    exit $stale
fi

# keep_diverged_paths: --keep-diverged's list, read before the first write
# from tools/graft-ledger.py's three-way table: each KEEP-PLANT or MERGE row
# whose file the plant still carries (a deletion is not an edit to keep).
keep_diverged_paths() {
    local out rc=0
    out="$(run_python -B "$SEED_ROOT/tools/graft-ledger.py" "$PROJECT_DIR" "$SEED_ROOT" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || die "--keep-diverged: tools/graft-ledger.py could not build the three-way table (exit $rc), so the files the plant diverged on are unknown. Nothing has been written.
$out"
    KEPT_PATHS="$(printf '%s\n' "$out" | while read -r cls rel arrow _; do
        [[ "$arrow" == "<-" && ( "$cls" == KEEP-PLANT || "$cls" == MERGE ) ]] || continue
        [[ -f "$PROJECT_DIR/$rel" ]] && printf '%s %s\n' "$cls" "$rel"
    done)"
}
# The plant's role adaptations are validated before anything is placed
# (SPEC-0001 ROLE_ADAPTATION_BINDING_IS_VALIDATED): a run that would fast-forward
# the graph machinery and then refuse to render the projections would leave the
# plant half-upgraded. The seed's composer reads the plant's graph as it stands;
# a plant with no graph yet, or no adaptation, passes through unchanged.
validate_role_adaptations() {
    [[ -d "$PROJECT_DIR/docs/graph/agents" ]] || return 0
    local out rc=0
    out="$(run_python -B -c 'import sys
sys.path.insert(0, sys.argv[1])
from agent_compose import ComposeError, load_adaptations
try:
    load_adaptations(sys.argv[2])
except ComposeError as e:
    print(e)
    sys.exit(1)' "$SEED_ROOT/tools" "$PROJECT_DIR/docs/graph" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || die "$out
  Fix the named node (python3 docs/graph/agent_compose.py --role <name> --inspect names it) and re-run. Nothing has been written."
}
validate_role_adaptations
if [[ " ${expanded[*]} " == *" codex "* ]]; then prepare_codex; fi

if [[ $KEEP_DIVERGED -eq 1 && $PRIOR_INSTALL -eq 1 ]]; then
    keep_diverged_paths
fi

for tool in "${expanded[@]}"; do
    case "$tool" in
        claude-code)    install_claude_code ;;
        opencode)       install_opencode ;;
        codex)          install_codex ;;
        github-copilot) install_github_copilot ;;
        prime-agent)    install_prime_agent ;;
        *)              die "unknown tool: $tool" ;;
    esac
done

# D2: every adapter has now had its chance to fast-forward docs/graph/, so
# every RE-creation this run is going to produce has happened by this point.
report_recreated_nodes

# Keep the canonical tool-neutral entry discoverable from the installed
# project. This is orchestration control, not project knowledge; maintained
# project facts still live exclusively below docs/graph/.
sweep_orphaned_instruction_backups

place_file "$SEED_ROOT/INSTALL_PROMPT.md" "$PROJECT_DIR/EXPERT_SEED_INSTALL_PROMPT.md"

# The seed stamp: which seed this plant carries, written by the only step that
# knows for certain. protocols/graft.md has always described `.cypress/seed.json`
# as the provenance marker, but nothing ever wrote it — so every plant's stamp
# was whatever a graft session happened to hand-record, and the coverage audit's
# check that a plant's stamp agrees with its coverage record could never fire.
# Tracked, like the coverage record beside it; `.cypress/growth/` is the
# transient scratch and stays ignored.
# Where each adapter expects to find a SPAWNABLE agent. `docs/graph/agents/` is
# the home of every agent node; these are projections of it, and the host reads
# its roster from them, not from the graph — so an agent that exists only in
# the graph is on disk and unspawnable. This is the ONE home of that mapping:
# it is recorded into the plant's stamp below, and the growth audit reads it
# from there rather than keeping a copy that could drift.
# `{name}` is the agent file's stem; `verbatim` is false where the projection is
# transformed at install time (Codex TOML, Copilot views, opencode model from the
# plant's map) and so cannot be compared byte-for-byte: `--check` compares it.
# Claude Code's stays `true`: a charter that names `always_loads:` is composed
# (render_claude_agents) and begins with the charter's bytes, every other is
# the charter; the audits compare that, and `--check` the whole composition.
agent_projection_for() {
    case "$1" in
        claude-code)    printf '.claude/agents/{name}.md true' ;;
        opencode)       printf '.opencode/agents/{name}.md false' ;;
        codex)          printf '.codex/agents/{name}.toml false' ;;
        prime-agent)    printf '.prime/agent/agents/{name}.md true' ;;
        github-copilot) printf '.github/agents/{name}.agent.md false' ;;
    esac
}


# The stamp keys an earlier seed's graft wrote by hand and no seed reads now:
# the date of a graft, the version it grafted from, the step that wrote them,
# and the seed's own name. `installed_from` and `version` carry what they meant.
RETIRED_STAMP_KEYS="grafted base by name"
write_seed_stamp() {
    local stamp="$PROJECT_DIR/.cypress/seed.json" version tmp
    version="$(sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
               "$SEED_ROOT/manifest.json" | head -1)"
    [[ -n "$version" ]] || { warn "manifest.json has no version — stamp skipped"; return; }
    ensure_dir "$PROJECT_DIR/.cypress"
    tmp="$(stage "seed.json")"
    # The stamp is the plant's record of what it CARRIES, not a log of the last
    # command typed — so a run MERGES into it and never narrows it. Installing
    # one adapter into a plant that already runs five adds that adapter; it does
    # not retract the other four, forget where the plant came from, or reset the
    # owner's corpus decisions to `undecided`. Every field below is therefore
    # "what this run states, else what the stamp already held".
    local now; now="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

    # A stamp that parses but whose top level is not one object (an array, a
    # string, a number, true, false or null) has no keys to merge or carry:
    # stamp_field reads nothing from it, so the stamp below is written from this
    # run's keys alone. preflight_state_record lets it through, and it is not
    # replaced silently: it is placed with place_file, whose backup is then the
    # only home of its content (SPEC-0001 STAMP_NOT_AN_OBJECT). Not through a
    # link, for the reason stamp_field gives.
    local not_an_object=0
    if [[ -f "$stamp" && ! -L "$stamp" ]]; then
        local shape_rc=0
        run_python -c 'import json, sys
sys.exit(0 if isinstance(json.load(open(sys.argv[1], encoding="utf-8")), dict) else 3)' \
            "$stamp" >/dev/null 2>&1 || shape_rc=$?
        [[ $shape_rc -eq 3 ]] && not_an_object=1
    fi

    # The keys this installer does not own are the plant's, not the run's: a
    # readable stamp's other keys are carried forward with JSON-equal values, in
    # their original order, after the installer's own keys (SPEC-0001
    # UNKNOWN_STAMP_KEYS_SURVIVE). Each value is rendered as `json.dumps(...,
    # indent=2)` would render it at this depth, so a stamp in that layout keeps
    # those lines byte-identical across runs. The owned set is exactly the keys
    # the block below writes; anything else is carried, never interpreted.
    local carried=""
    if [[ -f "$stamp" && ! -L "$stamp" ]]; then
        carried="$(STAMP_PATH="$stamp" run_python - <<'PYEOF' 2>/dev/null || true
import json, os, sys
OWNED = {"seed", "version", "installed_at", "installed_from", "tools",
         "legal_corpus", "legal_jurisdiction", "agent_projections", "expertise",
         "kernel_mode", "prompt_cache_ttl"}
with open(os.environ["STAMP_PATH"], encoding="utf-8") as fh:
    data = json.load(fh)
if isinstance(data, dict):
    out = []
    for key, value in data.items():
        if key in OWNED:
            continue
        body = json.dumps(value, indent=2, ensure_ascii=False).replace("\n", "\n  ")
        out.append(",\n  " + json.dumps(key, ensure_ascii=False) + ": " + body)
    sys.stdout.buffer.write("".join(out).encode("utf-8"))
PYEOF
)"
    fi

    local prev prev_from prev_tools prev_corpus prev_juris
    prev="$(stamp_field "$stamp" version)"
    prev_from="$(stamp_field "$stamp" installed_from)"
    prev_tools="$(stamp_field "$stamp" tools)"
    prev_corpus="$(stamp_field "$stamp" legal_corpus)"
    prev_juris="$(stamp_field "$stamp" legal_jurisdiction)"

    # An existing stamp records where the plant came FROM; keep that as
    # `installed_from` so a graft can see the version it advanced off. A re-run
    # at the SAME version must not erase it — the plant still came from there.
    local from="$prev_from"
    [[ -n "$prev" && "$prev" != "$version" ]] && from="$prev"

    # Adapters accumulate: the union of what the plant already carried and what
    # this run installed, de-duplicated, in first-seen order.
    #
    # `${tools[@]}` is guarded on a non-empty count rather than expanded
    # directly: bash 3.2 (macOS's system bash) treats the all-elements
    # expansion of a still-empty array as an unset parameter under `set -u`
    # and dies with "tools[@]: unbound variable" on this loop's first pass —
    # fixed in bash 4.4, not present here. `${#tools[@]}` (a count, not an
    # expansion) never has this problem, which is why the guard above it
    # (`${#bad[@]}`, `${#RECREATED_NODES[@]}`) never needed one.
    local tools=() t seen
    for t in $prev_tools "${expanded[@]}"; do
        seen=0
        if [[ ${#tools[@]} -gt 0 ]]; then
            local u; for u in "${tools[@]}"; do [[ "$u" == "$t" ]] && seen=1; done
        fi
        [[ $seen -eq 0 ]] && tools+=("$t")
    done

    # The corpus and jurisdiction are the OWNER's decisions, recorded once and
    # re-stated only when the owner re-states them. A run that passes no flag
    # inherits; only `undecided` is ever overwritten by silence.
    # A stamp that exists but parses to nothing is CORRUPT, not absent. Treating
    # the two alike silently reset a plant's recorded decisions to `undecided`
    # on the next re-run — the same "record contradicts disk" failure this
    # release closed from the other direction, reached by damaging the record
    # instead of the corpus.
    # Whole-file emptiness was the only corruption this noticed. A stamp whose
    # ONE truncated field is `legal_corpus` — a crash mid-write leaving
    # `"legal_corpus": "ye` — kept version and tools intact, so the check stayed
    # silent and the decision reset to `undecided` looking exactly like a fresh
    # plant. Ask the parser instead of guessing from field emptiness.
    local stamp_ok=1
    if [[ -f "$stamp" ]]; then
        run_python -c 'import json,sys; json.load(open(sys.argv[1]))' "$stamp" \
            >/dev/null 2>&1 || stamp_ok=0
    fi
    # A warning was not enough, and the comment above claims this case is
    # closed. It is not: a single truncated field ("legal_corpus": "ye,) makes
    # the parse fail, `prev_corpus` comes back EMPTY from the sed-based reader,
    # and the line below defaults a recorded `yes` to `undecided` — verified,
    # exit 0, with 16 corpus pages still on disk and the record now contradicting
    # them. An unreadable record is not a fresh plant, and the one thing the
    # installer must never do is overwrite a decision it could not read. The
    # warning stays for the case where nothing was recorded; where a decision
    # WAS recorded and cannot be read, it refuses.
    if [[ -f "$stamp" && $stamp_ok -eq 0 ]]; then
        warn "the existing .cypress/seed.json could not be parsed."
        if grep -qE '"(legal_corpus|legal_jurisdiction|environment_class|commit_attribution)"' "$stamp" 2>/dev/null; then
            die "refusing to re-derive: .cypress/seed.json is unparseable but names owner
  decisions, and re-deriving them from this run would overwrite whatever it
  records with this run's defaults. Repair or remove the file, or re-state the
  decisions explicitly with their flags, then re-run. Nothing has been written."
        fi
        warn "  it records no owner decisions, so this run's values are being used."
    fi
    local corpus="${LEGAL_CORPUS:-${prev_corpus:-undecided}}"
    local juris="${LEGAL_JURISDICTION:-${prev_juris:-undecided}}"
    [[ -z "${LEGAL_CORPUS:-}" && -n "$prev_corpus" ]] && corpus="$prev_corpus"
    [[ -z "${LEGAL_JURISDICTION:-}" && -n "$prev_juris" ]] && juris="$prev_juris"

    # The flag domain is validated on the command line; a hand-edited stamp is
    # not, and an out-of-domain value was carried forward for ever while the
    # NEXT STEP notice below printed the hardcoded word "undecided" — the log
    # and the file disagreeing about what the record says. `agent.legal` reads
    # this field, and `yes|no|undecided` is the whole domain, so anything else
    # is repaired to `undecided` and said out loud rather than propagated.
    case "$corpus" in
        yes|no|undecided) ;;
        *) # `${corpus@Q}` would read better and is bash 4.4+; macOS ships 3.2,
           # and this file is run by the mac leg of the CI matrix. Plain quotes.
           warn "the recorded legal_corpus value '$corpus' is not yes/no/undecided;"
           warn "  resetting it to 'undecided'. Re-state the decision with"
           warn "  --legal-corpus to record it properly."
           corpus="undecided" ;;
    esac

    {
        printf '{\n'
        printf '  "seed": "cypress",\n'
        printf '  "version": "%s",\n' "$version"
        printf '  "installed_at": "%s",\n' "$now"
        [[ -n "$from" ]] && printf '  "installed_from": "%s",\n' "$from"
        printf '  "tools": "%s",\n' "${tools[*]}"
        printf '  "legal_corpus": "%s",\n' "$corpus"
        printf '  "legal_jurisdiction": "%s",\n' "$juris"
        # The owner's opt-in to compose mode; absent in replace mode, the default.
        [[ "$KERNEL_MODE" == compose ]] && printf '  "kernel_mode": "compose",\n'
        # The owner's opt-in to a one-hour lead prompt cache; absent by default.
        [[ "$PROMPT_CACHE_TTL" == 1h ]] && printf '  "prompt_cache_ttl": "1h",\n'
        printf '  "agent_projections": [\n'
        local proj sep=""
        for t in "${tools[@]}"; do
            proj="$(agent_projection_for "$t")"
            [[ -n "$proj" ]] || continue
            printf '%s    {"tool": "%s", "path": "%s", "verbatim": %s}' \
                   "$sep" "$t" "${proj% *}" "${proj##* }"
            sep=$',\n'
        done
        printf '\n  ]'
        # The installer-owned `expertise` key (EXPERTISE_IS_RECORDED_IN_THE_STAMP):
        # the ENTRY lines of this run's plan, sorted by id, and no key at all when
        # nothing is recorded. Ids and paths are validated to a plain path
        # alphabet by the plan, so they need no JSON escaping.
        local entry kind eid epath esha efiles efile fsep esep=""
        for entry in ${EXPERTISE_PLAN[@]+"${EXPERTISE_PLAN[@]}"}; do
            IFS='	' read -r kind eid epath esha efiles <<<"$entry"
            [[ "$kind" == "ENTRY" ]] || continue
            [[ -n "$esep" ]] || printf ',\n  "expertise": [\n'
            printf '%s    {"id": "%s", "path": "%s", "sha256": "%s"' "$esep" "$eid" "$epath" "$esha"
            # a corpus skill's companion files, each with the hash it was placed with
            if [[ -n "$efiles" ]]; then
                printf ', "files": ['
                fsep=""
                while IFS= read -r -d ';' efile; do
                    printf '%s{"path": "%s", "sha256": "%s"}' "$fsep" "${efile%=*}" "${efile##*=}"
                    fsep=", "
                done <<<"$efiles;"
                printf ']'
            fi
            printf '}'
            esep=$',\n'
        done
        [[ -z "$esep" ]] || printf '\n  ]'
        printf '%s\n' "$carried"
        printf '}\n'
    } > "$tmp"
    # Staged, then placed atomically. A truncate-in-place write that failed
    # part way through left a stamp whose fields `stamp_field` reads back as
    # empty — indistinguishable from "never set" — so the next run would
    # silently reset the owner's corpus decisions and forget every installed
    # adapter. Rendering to scratch first makes the transition all-or-nothing.
    if [[ $not_an_object -eq 1 ]]; then
        # place_file moves the old stamp to a `.bak-<ts>` sibling (bak_path)
        # before it copies. Its own per-file warning is silenced here so that
        # exactly one line names the backup, and it copies whatever --symlink
        # says, because a stamp linked into the staging tree would not survive.
        local before=" " b stamp_bak=""
        for b in "$stamp".bak-*; do [[ -e "$b" || -L "$b" ]] && before+="$b "; done
        LINK_MODE=copy FORCE=1 place_file "$tmp" "$stamp"
        for b in "$stamp".bak-*; do
            [[ "$before" == *" $b "* ]] || stamp_bak="$b"
        done
        warn ".cypress/seed.json was JSON but not an object; moved it to .cypress/${stamp_bak##*/} and wrote a stamp from this run's keys. Keys the installer does not own could not be carried; they are in the backup only."
    else
        place_state "$tmp" "$stamp"
    fi
    log "  .cypress/seed.json     (seed stamp: cypress $version — commit it)"
    # Keys an earlier seed's graft wrote into the stamp by hand, which no seed
    # reads now (RETIRED_STAMP_KEYS_NAMED_AND_KEPT). They are carried like every
    # key the installer does not own, because a plant may read one of them; the
    # run names them, so two records of a plant's base cannot sit side by side
    # unseen, and deleting them stays the owner's act.
    local retired
    retired="$(STAMP_PATH="$stamp" RETIRED="$RETIRED_STAMP_KEYS" run_python -c 'import json, os
d = json.load(open(os.environ["STAMP_PATH"], encoding="utf-8"))
print(", ".join(k for k in sorted(os.environ["RETIRED"].split()) if isinstance(d, dict) and k in d))' \
        2>/dev/null)" || retired=""
    if [[ -n "$retired" ]]; then
        log "  .cypress/seed.json carries key(s) an earlier seed wrote and no seed reads now: $retired."
        log "    Kept as they are; deleting them is the owner's call, once nothing of the plant's reads them."
    fi
    # The whole list of this run's re-created nodes, written by every run that
    # writes the stamp, so it always describes that run: a run that re-created
    # nothing leaves the header alone. The console notice stops at ten paths;
    # graft's re-created-nodes gate reads this file. It is derived state like
    # the stamp, so it goes through place_state (no backup); the process
    # substitution is its source, so no staged copy is written by hand.
    place_state <(printf '# install.sh %s %s: seed-owned graph nodes re-created by this run\n' \
                         "$version" "$now"; recreated_nodes_sorted) \
                "$PROJECT_DIR/.cypress/recreated-nodes.txt"
}
write_seed_stamp

# The source index build (SPEC-0007 INSTALL_RUNS_THE_BUILD): the last step of
# every install that placed files, after the stamp and before the NEXT STEP
# notices, so a build cannot leave a file unplaced and its report is read where
# the install ends. A re-install or a graft's apply runs it too, because the
# tool, a repository's HEAD or the plant's config may have moved the cache key.
# The placed copy runs from the plant root on this run's floor interpreter in isolated
# mode (-I keeps every docs/graph/ file off the module path, -B writes no
# bytecode), stdin closed, bounded by Python's subprocess timeout (macOS has no
# `timeout`). The build alone decides what it writes; the installer writes and
# deletes nothing for it. Its stdout is printed only on exit 0, its stderr
# never; any other outcome, a crash of the Python that runs it included, prints
# one INSTALL_BUILD_FAILED line and leaves the exit code as it was.
INSTALL_BUILD_TIMEOUT=120
INSTALL_BUILD_HEAD='source index build (advice, never a failure of the install; SPEC-0007 "Build report"):'
INSTALL_BUILD_FAILED='source index: the build did not finish (%s); the install is complete. Run from the plant root: python3 docs/graph/source-index.py build'
build_source_index() {
    local report rc=0 status body why line
    report="$(BUILD_DIR="$PROJECT_DIR" BUILD_TIMEOUT="$INSTALL_BUILD_TIMEOUT" run_python -I -B - 2>/dev/null <<'PYEOF'
import os, subprocess, sys
why = None
try:
    r = subprocess.run([sys.executable, "-I", "-B", "docs/graph/source-index.py", "build"],
                       cwd=os.environ["BUILD_DIR"], stdin=subprocess.DEVNULL,
                       stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                       timeout=int(os.environ["BUILD_TIMEOUT"]))
except subprocess.TimeoutExpired:
    why = "timeout"
except (OSError, ValueError, subprocess.SubprocessError) as e:  # it could not start
    why = type(e).__name__
else:
    if r.returncode != 0:
        why = f"exit {r.returncode}"
if why is None:
    sys.stdout.buffer.write(b"ok\n" + r.stdout.decode("utf-8", errors="replace").encode("utf-8"))
else:
    sys.stdout.buffer.write(f"failed\t{why}\n".encode("utf-8"))
PYEOF
)" || rc=$?
    status="${report%%$'\n'*}"
    log ""
    log "$INSTALL_BUILD_HEAD"
    if [[ $rc -eq 0 && "$status" == ok ]]; then
        body="${report#ok}"
        body="${body#$'\n'}"
        [[ -z "$body" ]] && return 0
        while IFS= read -r line; do log "  $line"; done <<< "$body"
        return 0
    fi
    why="exit $rc"
    [[ "$status" == failed$'\t'* ]] && why="${status#failed$'\t'}"
    log "$(printf "$INSTALL_BUILD_FAILED" "$why")"
}
build_source_index

# report_backups — BACKUPS_LISTED_BY_DATE. A backup sits beside the file it
# replaced, as an untracked file in the plant's working tree, so a broad
# `git add` commits it with the change and every later count of the tree
# carries it. A run that made one lists every installer backup in the plant by
# date, for the owner's retention call, and says to stage by explicit path.
# Nothing is moved or deleted: graft-audit reads the backups where they are.
report_backups() {
    [[ ${#BACKUPS_MADE[@]} -gt 0 ]] || return 0
    local d line roots=()
    for d in docs/graph .claude .opencode .codex .agents .prime .github .cypress; do
        [[ -d "$PROJECT_DIR/$d" ]] && roots+=("$PROJECT_DIR/$d")
    done
    log ""
    log "BACKUPS — this run made ${#BACKUPS_MADE[@]} backup(s): each file it replaced keeps its"
    log "  previous body beside it as <path>.bak-<YYYYMMDD-HHMMSS>. Every installer"
    log "  backup in this plant, by date:"
    while IFS= read -r line; do
        log "    $line"
    done < <({ find "$PROJECT_DIR" -maxdepth 1 -name '*.bak-*'
               [[ ${#roots[@]} -eq 0 ]] || find "${roots[@]}" -name '*.bak-*' -not -path '*/.git/*'; } \
             | sed -nE 's/.*\.bak-([0-9]{4})([0-9]{2})([0-9]{2})-[0-9]{6}([0-9]{2})?$/\1-\2-\3/p' \
             | sort -r | uniq -c | awk '{print $2 "  " $1}')
    log "  They sit in the working tree, untracked unless ignored: stage by explicit path"
    log "  (git add <path>), never with git add -A or git add ., or the backups are"
    log "  committed with the change. Keeping or deleting them is the owner's call"
    log "  once graft-audit has read them (protocols/graft.md)."
}
report_backups

# report_stamp_tracking — STAMP_TRACKING_LINES_PRINTED. The stamp is the plant's
# record of which seed it carries and is tracked; the rest of .cypress/ is
# scratch. A plant that is its own Git work tree and ignores the record (a
# `.cypress/` rule, often copied from the seed's own .gitignore) loses its seed
# version on every fresh clone. The installer never edits .gitignore; it prints
# the lines that keep the record and the coverage record tracked. A plant with
# no repository of its own is told nothing here: graft makes its baseline.
report_stamp_tracking() {
    command -v git >/dev/null 2>&1 || return 0
    local top
    top="$(git -C "$PROJECT_DIR" rev-parse --show-toplevel 2>/dev/null)" || return 0
    [[ "$(cd "$top" && pwd -P)" == "$(cd "$PROJECT_DIR" && pwd -P)" ]] || return 0
    git -C "$PROJECT_DIR" check-ignore -q .cypress/seed.json 2>/dev/null || return 0
    log ""
    log "NEXT STEP — this repository ignores .cypress/seed.json, the plant's record of"
    log "  the seed it carries, so a fresh clone arrives without it. Keep the records"
    log "  tracked and the rest of .cypress/ ignored with these lines in .gitignore, in"
    log "  place of a rule that ignores .cypress/ itself (Git cannot re-include a file"
    log "  inside an ignored directory):"
    log "    .cypress/*"
    log "    !.cypress/seed.json"
    log "    !.cypress/coverage.json"
    log "  The installer does not edit .gitignore."
}
report_stamp_tracking

# The hooks run on the interpreter this run found; an agent session runs the
# graph tools as `python3 docs/graph/<tool>.py`, as the kernel and the protocols
# write them. When `python3` here is below the floor, say so while the
# installer still has the owner's attention.
if [[ "$PYTHON" != python3 ]]; then
    log ""
    log "NEXT STEP — python3 on this PATH is missing or below Python $PYTHON_FLOOR. The"
    log "  hooks this run wired call $PYTHON, but the kernel, the agents and the"
    log "  protocols run the graph tools as \`python3 docs/graph/<tool>.py\`, which"
    log "  needs $PYTHON_FLOOR or newer: put a python3 at the floor first on PATH for agent"
    log "  sessions (for example a directory holding a python3 link to $PYTHON)."
fi

# The corpus decision is the owner's and it is asked BEFORE a run, not settled
# during one: an analyst with no corpus can only refuse, and a run that meets
# that refusal mid-flight either stops or invents. Say so while the installer
# still has the owner's attention.
# Gated on the RESOLVED value, not on flag silence. `-z "${LEGAL_CORPUS:-}"` is
# true on every silent re-run, so a plant that recorded `no` was told its record
# said "undecided" — the installer printing a false statement about its own
# file, which is the defect :1801 records as fixed for the out-of-domain case.
_resolved_corpus="${LEGAL_CORPUS:-}"
if [[ -z "$_resolved_corpus" && $PRIOR_INSTALL -eq 1 ]]; then
    _resolved_corpus="$(stamp_field "$PROJECT_DIR/.cypress/seed.json" legal_corpus)"
fi
if [[ -z "$_resolved_corpus" || "$_resolved_corpus" == "undecided" ]]; then
    log ""
    log "NEXT STEP — legal corpus undecided (.cypress/seed.json: \"legal_corpus\": \"undecided\")."
    if [[ "$(corpus_pages "$PROJECT_DIR/docs/graph/legal/corpus" '*.md')" -gt 0 ]]; then
        # Never claim the directory is empty while it is not. This sentence was
        # unconditional and printed over a corpus that was on disk.
        log "  docs/graph/legal/corpus/ is NOT empty — pages are there but the record"
        log "  does not say so. Decide BEFORE grow or graft — re-run with"
    else
    log "  docs/graph/legal/ holds only its scaffold, so agent.legal can do exactly"
    log "  one thing: refuse. Decide BEFORE grow or graft — re-run with"
    fi
    log "  --legal-corpus yes to place the whole corpus under legal/corpus/, or"
    log "  --legal-corpus no to record that this plant carries none."
    log "  It is placed whole or not at all. Which instruments bear on this project"
    log "  is an instruction to the analyst in docs/graph/legal/index.md, revised as"
    log "  the project evolves — never a subset of pages on disk."
fi
if [[ -z "${LEGAL_JURISDICTION:-}" ]]; then
    log ""
    log "NEXT STEP — national jurisdiction undecided (.cypress/seed.json)."
    log "  The corpus's EU and international layers are jurisdiction-neutral; its"
    log "  national layer carries: $(corpus_jurisdictions | tr '\n' ' ')."
    log "  Re-run with --legal-jurisdiction <cc>. A code the corpus does not carry"
    log "  is a recorded ingest request, not an error — another country's statute"
    log "  is retrieved by a research-scout, never assumed from a neighbour's."
fi

log "done. FILES ARE PLACED — the project is NOT grown yet."
log ""
if [[ $KEEP_DIVERGED -eq 1 ]]; then
    log "Graft placement only. Keep the pre-install ledger base and the backup dates."
    log "Complete Phase 7 of the new seed's protocols/graft.md before handing off."
    log "Use tools/graft-ready.py to reconcile the engines and verify the installed workflow."
    log "Start a new plant session after the gates pass."
elif [[ $PRIOR_INSTALL -eq 1 ]]; then
    log "Existing installation. A re-install preserves configured engines and does not complete a graft."
    log "For an established plant use the new seed's GRAFT_PROMPT.md. For unfinished growth resume grow."
    log "Verify with tools/graft-ready.py and start a new plant session after the gates pass."
else
    log "Next step (the HAND OFF phase): open a NEW agent-capable chat ROOTED AT the"
    log "target directory (never the seed — a first install's roster may not be"
    log "registered until then, see delegation.harness-registration) and paste the"
    log "one entry prompt from:"
    log ""
    log "    $PROJECT_DIR/EXPERT_SEED_INSTALL_PROMPT.md"
    log ""
    log "That prompt drives the GROW IN FULL phase: Sonnet-class scouts and"
    log "Opus-class authors execute docs/graph/protocols/grow.md end to end under"
    log "its completeness contract (grow.completeness-contract) — every"
    log "evidence-backed node and leaf, not a skeleton. /initialize is only a"
    log "coding-tool adapter to the entry fork: grow when there is source to"
    log "scout, from-scratch when the repository is empty."
fi

# Print one complete snippet only on success, even for "all codex".
if [[ $PRINT_CONFIG -eq 1 && " ${expanded[*]} " == *" codex "* ]]; then
    cat "$PROJECT_DIR/.codex/codex-config-snippet.toml" >&4
fi
