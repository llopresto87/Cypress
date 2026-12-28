#!/usr/bin/env bash
# Destination placement: every byte install.sh puts into a target goes through
# one canonical writer, so every destination is recoverable, symlink-safe,
# idempotent and auditable. The destination set is DISCOVERED from real
# installs (every host, plus github-copilot alone for the destinations placed
# only without .claude/settings.json), so a destination added later is held to
# the same contract.
#   M2  a destination symlink never authorizes a write to its referent
#   M3  identical reruns make no backup churn
#   M7  every written file is recoverable from a timestamped sibling
#   M9  under --symlink every placed file is a link or a recorded exception
#   M10 no write escapes PROJECT_DIR
#   M13 a retired seed entry or graph node is flagged RETIRED; M14 a plant-only harness entry ORPHAN
#   M15-M20 selective placement: propose, place, refuse, refresh, leave, check
#   M21 keys an earlier seed wrote into the stamp are named and kept
#   M26 the lead prompt-cache setting is placed only on opt-in
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Every host by name (ADR-0009): `all` names only the maintained hosts. Unquoted
# at each call on purpose, so it splits into five tool arguments.
EVERY_HOST="claude-code opencode codex github-copilot prime-agent"
WORK="$(mktemp -d)"
trap 'chmod -R u+w "$WORK" 2>/dev/null; rm -rf "$WORK" ${PLANT_CACHE_OWNED:+"$PLANT_CACHE_OWNED"}' EXIT

fail() { echo "FAIL: $*" >&2; exit 1; }

# The installer's own derived state: the recorded M7 exception (never
# byte-identical, no recovery value). Still atomic and symlink-safe.
is_installer_state() {
    [[ "$1" == ".cypress/seed.json" || "$1" == ".cypress/recreated-nodes.txt" ]]
}

# Add-if-missing destinations the plant then owns: a plant edit survives a
# re-run, and they are copies even under --symlink. The M9 exception list.
is_plant_owned() {
    local rel="$1"
    case "$rel" in
        docs/graph/_schema.md|docs/graph/index.md) return 0 ;;
        docs/graph/graph-lint.py|docs/graph/spec-lint.py|docs/graph/grill-lint.py) return 0 ;;
    esac
    [[ -e "$ROOT/templates/docs/${rel#docs/graph/}" ]] && return 0
    return 1
}

# Content generated per target: no seed original, so a real file under --symlink.
is_generated() {
    case "$1" in
        .claude/commands/*|.opencode/commands/*|.prime/agent/prompts/*) return 0 ;;
        .github/agents/*|.github/prompts/*|.github/instructions/*)      return 0 ;;
        .codex/agents/*.toml|.codex/codex-config-snippet.toml)           return 0 ;;
        .agents/skills/*/SKILL.md)                             return 0 ;;
        .claude/output-styles/*|.opencode/agents/*)                                             return 0 ;;  # ADR-0022: projected through the model map
        .claude/agents/*.md) grep -q '^always_loads:' "$ROOT/agents/${1##*/}" 2>/dev/null && return 0 ;;  # composed (ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES)
    esac
    return 1
}

# placed_files DIR -> every regular file the installer put in DIR, target-relative.
placed_files() {
    ( cd "$1" && find . -type f \
        -not -name '*.bak-*' -not -path './.cypress/growth/*' \
        -not -name '*.pyc' -not -path '*/__pycache__/*' \
        | sed 's|^\./||' | sort )
}

SELF="$ROOT/tests/test-install-placement.sh"
# shellcheck source=helpers/plant.sh
. "$ROOT/tests/helpers/plant.sh"

load_files() {  # FILES <- placed files of DIR
    FILES=(); while IFS= read -r _l; do FILES+=("$_l"); done < <(placed_files "$1")
}
load_cond() {  # COND_FILES <- files of a github-copilot DIR not in FILES
    COND_FILES=()
    while IFS= read -r _l; do
        case " ${FILES[*]} " in *" $_l "*) ;; *) COND_FILES+=("$_l") ;; esac
    done < <(placed_files "$1")
}
# sweep_set DIR CONDDIR -> the destination set M7 and M2 sweep, one
# "dir<TAB>rel" line each: every FILES entry under DIR, then every COND_FILES
# entry under CONDDIR. The conditional destinations (the Copilot hooks, and
# AGENTS.md as a real kernel body) are placed only while .claude/settings.json
# is absent, so the every-host install never holds them.
sweep_set() {
    local rel
    for rel in "${FILES[@]}"; do printf '%s\t%s\n' "$1" "$rel"; done
    for rel in ${COND_FILES[@]+"${COND_FILES[@]}"}; do printf '%s\t%s\n' "$2" "$rel"; done
}

# M7 + M1-unmaintained + M8 over the COMPLETE destination set: the every-host
# install's, swept on a BASE copy, and the conditional one, swept on a
# BASECOPILOT copy re-run as github-copilot alone. M3 runs in the dispatcher, on
# BASE itself, before the pool (an identical re-run needs the target's own
# path: the codex snippet names it, so a copy cannot carry it).
# Asserts SPEC-0001 SINGLE_WRITER (the recoverability half), SPEC-0001
# BACKUP_BEFORE_REPLACE and, on the customized trees the M7 re-runs leave,
# SPEC-0001 EVERY_BACKUP_IS_CLASSIFIABLE.
case_recover() {
    local T="$WORK/recover" TC="$WORK/recover-copilot"
    # Copies: the M7 re-run rewrites every marked file, the codex snippet's
    # path among them, so the copy's other path changes nothing it checks.
    mkdir -p "$T" "$TC" && cp -a "$BASE/." "$T/" && cp -a "$BASECOPILOT/." "$TC/" \
        || fail "M7: copying BASE and BASECOPILOT failed"
    load_files "$T"
    load_cond "$TC"
    [[ ${#FILES[@]} -gt 100 ]] || fail "discovered only ${#FILES[@]} placed files — discovery is broken"
    # Keep one digest per original, including edits between the markers.
    # A truncated backup, two halves or a missing destination must fail.
    SENTINEL='CYPRESS-PLANT-SENTINEL-DO-NOT-LOSE'
    local marked dir rel tag name bodies="$WORK/m7-bodies.json"
    marked="$(sweep_set "$T" "$TC" | while IFS=$'\t' read -r dir rel; do
                  [[ -L "$dir/$rel" ]] && continue
                  is_installer_state "$rel" && continue
                  printf '%s\t%s\n' "$dir" "$rel"
              done | python3 -c '
import hashlib, json, os, sys
s = sys.argv[1].encode()
expected = {}
for line in sys.stdin.read().splitlines():
    path = os.path.join(*line.split("\t"))
    with open(path, "rb") as f:
        body = f.read().rstrip(b"\n")
    with open(path + ".marked", "wb") as f:
        if path.endswith("/.codex/hooks.json"):
            # Parsed before any write. Change both outermost managed groups
            # while preserving a valid config for the merge.
            data = json.loads(body)
            groups = list(data["hooks"].values())
            for group in (groups[0], groups[-1]):
                group[0]["hooks"][0]["statusMessage"] = s.decode()
            f.write(json.dumps(data, indent=2).encode())
        else:
            f.write(b"# " + s + b"\n" + body + b"\n# " + s + b"\n")
    os.replace(path + ".marked", path)
    with open(path, "rb") as f:
        expected[line] = hashlib.file_digest(f, "sha256").hexdigest()
with open(sys.argv[2], "w") as f:
    json.dump(expected, f)
print(len(expected))' "$SENTINEL" "$bodies")" || fail "M7: marking the placed files failed"
    [[ "$marked" -gt 100 ]] || fail "marked only $marked files — the sweep is not covering the install"

    "$ROOT/install.sh" $EVERY_HOST --project-dir "$T" --copy --legal-corpus yes >"$WORK/m7-rerun.log" 2>&1 \
        || { tail -25 "$WORK/m7-rerun.log" >&2; fail "re-run over a customized plant did not succeed"; }
    "$ROOT/install.sh" github-copilot --project-dir "$TC" --copy >"$WORK/m7-rerun-copilot.log" 2>&1 \
        || { tail -25 "$WORK/m7-rerun-copilot.log" >&2; fail "github-copilot re-run over a customized plant did not succeed"; }

    # Use the original set even when a destination disappeared or became a link.
    local lost=() unmaintained=() unrecoverable=() verdicts
    verdicts="$(python3 -c '
import glob, hashlib, json, os, sys
def same(path, digest):
    if os.path.islink(path) or not os.path.isfile(path):
        return False
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest() == digest
with open(sys.argv[1]) as f:
    expected = json.load(f)
for line, digest in expected.items():
    path = os.path.join(*line.split("\t"))
    if same(path, digest):
        print("INTACT\t" + line)
        continue
    baks = glob.glob(glob.escape(path) + ".bak-*")
    if not baks:
        print("NOBAK\t" + line)
    elif not any(same(b, digest) for b in baks):
        print("WEAK\t" + line)' "$bodies")" || fail "M7: reading the re-run's result failed"
    while IFS=$'\t' read -r tag dir rel; do
        name="$rel"; [[ "$dir" == "$TC" ]] && name="$rel (github-copilot alone)"
        if [[ "$tag" == INTACT ]]; then
            # Edit intact: correct only for add-if-missing files.
            is_plant_owned "$rel" || unmaintained+=("$name")
            continue
        fi
        is_installer_state "$rel" && continue
        case "$tag" in
            NOBAK) lost+=("$name") ;;
            WEAK)  unrecoverable+=("$name") ;;
        esac
    done <<<"$verdicts"
    if [[ ${#unrecoverable[@]} -gt 0 ]]; then
        echo "M7 VIOLATED — ${#unrecoverable[@]} destination(s) have a .bak-* that does NOT carry the body it replaced:" >&2
        printf '  %s\n' "${unrecoverable[@]}" >&2
        fail "M7 BACKUP_BEFORE_REPLACE: backup is missing part of the previous body"
    fi
    if [[ ${#unmaintained[@]} -gt 0 ]]; then
        echo "M1 VIOLATED — ${#unmaintained[@]} seed-owned destination(s) kept a plant edit through a re-install:" >&2
        printf '  %s\n' "${unmaintained[@]}" >&2
        fail "a destination the seed owns must be fast-forwarded, not abandoned"
    fi
    if [[ ${#lost[@]} -gt 0 ]]; then
        echo "M7 VIOLATED — ${#lost[@]} destination(s) replaced a plant edit with NO recoverable backup:" >&2
        printf '  %s\n' "${lost[@]}" >&2
        fail "M7 BACKUP_BEFORE_REPLACE: replaced a marked file without a backup"
    fi

    # M8 on the same trees: every seed-owned destination now carries a plant
    # edit and was backed up by the re-run, so every backup the writer
    # produces is on disk. Asserts SPEC-0001 EVERY_BACKUP_IS_CLASSIFIABLE; the
    # UNMAPPED exit is held by X390 in tests/test-graft-tools.sh.
    local report audit_rc
    for dir in "$T" "$TC"; do
        if report="$(python3 "$ROOT/tools/graft-audit.py" "$dir" "$ROOT" 2>&1)"; then audit_rc=0; else audit_rc=$?; fi
        if grep -q "UNMAPPED backup" <<<"$report"; then
            echo "M8 VIOLATED — graft-audit.py cannot classify backups the writer produced in ${dir##*/}:" >&2
            grep -A 20 "UNMAPPED backup" <<<"$report" >&2
            fail "every installer destination must map to a seed source or a named class"
        fi
        grep -q "backups audited: [1-9]" <<<"$report" \
            || fail "M8: the audit of ${dir##*/} saw no backups at all — it cannot be certifying anything"
        [[ $audit_rc -eq 0 ]] \
            || fail "M8: graft-audit.py exited $audit_rc on ${dir##*/}, whose backups it classified without complaint"
    done
}

# M3 under --symlink (place_kernel once ping-ponged there), then M9 on the same
# tree. M9 asserts SPEC-0001 SYMLINK_MODE_IS_UNIFORM.
case_symchurn() {
    local SYM="$WORK/idem-symlink" _run rel
    mkdir -p "$SYM"
    for _run in 1 2 3; do
        "$ROOT/install.sh" $EVERY_HOST --project-dir "$SYM" --symlink >/dev/null 2>&1 \
            || fail "M3: --symlink install (run $_run) did not succeed"
    done
    SYM_CHURN=(); while IFS= read -r _l; do SYM_CHURN+=("$_l"); done \
        < <(find "$SYM" -name '*.bak-*' | sed "s|^$SYM/||" | sort)
    if [[ ${#SYM_CHURN[@]} -gt 0 ]]; then
        echo "M3 VIOLATED under --symlink — ${#SYM_CHURN[@]} backup(s) after identical re-runs:" >&2
        printf '  %s\n' "${SYM_CHURN[@]}" >&2
        fail "idempotence must hold in BOTH link modes, not just the tested one"
    fi
    # M9: every placed file is a link, or a recorded exception.
    local not_linked=()
    while IFS= read -r rel; do
        [[ -L "$SYM/$rel" ]] && continue
        is_plant_owned "$rel" && continue
        is_installer_state "$rel" && continue
        is_generated "$rel" && continue
        not_linked+=("$rel")
    done < <(placed_files "$SYM")
    if [[ ${#not_linked[@]} -gt 0 ]]; then
        echo "M9 VIOLATED — ${#not_linked[@]} file(s) placed as copies under --symlink" >&2
        echo "and not in the recorded add-if-missing exception list:" >&2
        printf '  %s\n' "${not_linked[@]}" >&2
        fail "--symlink must place links, or the exception must be recorded in is_plant_owned()"
    fi
}

# M2: a destination symlink never authorizes a write to its referent, over the
# same destination set as M7: the every-host install's, attacked in A, and the
# conditional one, attacked in AC and installed as github-copilot alone.
# Asserts SPEC-0001 SYMLINK_IS_REPLACED_NOT_FOLLOWED.
case_m2() {
    load_files "$BASE"
    load_cond "$BASECOPILOT"
    local A="$WORK/attack" AC="$WORK/attack-copilot" OUT="$WORK/outside" dir rel victim name total
    total=$(( ${#FILES[@]} + ${#COND_FILES[@]} ))
    mkdir -p "$A" "$AC" "$OUT"
    # One referent outside the target per destination, named by its path with
    # '/' as '_' (the two sets are disjoint), and a link to it at the destination.
    sweep_set "$A" "$AC" | python3 -c '
import os, sys
out = sys.argv[1]
for line in sys.stdin.read().splitlines():
    a, rel = line.split("\t")
    victim = os.path.join(out, rel.replace("/", "_"))
    with open(victim, "w", encoding="utf-8") as f:
        f.write("PRECIOUS-REFERENT %s\n" % rel)
    os.makedirs(os.path.dirname(os.path.join(a, rel)), exist_ok=True)
    os.symlink(victim, os.path.join(a, rel))' "$OUT" || fail "M2: building the hostile targets failed"
    ( cd "$OUT" && find . -type f | sort | xargs cksum ) > "$WORK/victims.before"
    # Refusing a link that leaves the target is also safe: record it as
    # dir/rel, replace the link with a real file, and re-run until the install
    # completes. Any other abort is a failure.
    local refused=()
    hostile_install() {  # DIR INSTALL-ARGS...
        local d="$1" attempts=0 blocked; shift
        while :; do
            attempts=$((attempts + 1))
            "$ROOT/install.sh" "$@" --project-dir "$d" --copy >"$WORK/m2.log" 2>&1 && return 0
            [[ $attempts -le 40 ]] || fail "M2: the installer never completed against hostile target ${d##*/} in $attempts attempts"
            blocked="$(grep -oE '[^ ]+ is a symlink leaving the target' "$WORK/m2.log" \
                       | head -1 | sed 's/ is a symlink.*//' || true)"
            if [[ -z "$blocked" ]]; then
                tail -20 "$WORK/m2.log" >&2
                fail "M2: install aborted against hostile target ${d##*/} for a reason other than a refused symlink (see log above)"
            fi
            refused+=("$d/$blocked")
            rm -f "$d/$blocked"
            if [[ "$blocked" == ".codex/hooks.json" ]]; then
                # A project hook merge also needs a parseable replacement.
                printf '{}\n' > "$d/$blocked"
            elif [[ "$blocked" == "docs/graph/models.md" ]]; then
                # A bare placeholder has no `## Map` table, so SPEC-0001
                # MODEL_MAP_UNREADABLE dies before the next attempt even starts.
                # The shipped template has a valid (if unfilled) map, so the
                # loop can keep proving the symlink-replacement contract.
                cp "$ROOT/templates/docs/models.md" "$d/$blocked"
            else
                printf 'placeholder\n' > "$d/$blocked"
            fi
        done
    }
    hostile_install "$A" $EVERY_HOST --legal-corpus yes
    hostile_install "$AC" github-copilot

    local clobbered=()
    local line
    while IFS=$'\t' read -r dir rel; do
        victim="$OUT/${rel//\//_}"
        line=""; { IFS= read -r line < "$victim"; } 2>/dev/null || true
        [[ "$line" == "PRECIOUS-REFERENT $rel" ]] || clobbered+=("$rel")
    done < <(sweep_set "$A" "$AC")
    ( cd "$OUT" && find . -type f | sort | xargs cksum ) > "$WORK/victims.after"
    if ! diff -q "$WORK/victims.before" "$WORK/victims.after" >/dev/null; then
        echo "M2 VIOLATED — the referents outside the target are not byte-identical after the install:" >&2
        diff "$WORK/victims.before" "$WORK/victims.after" >&2 || true
        fail "M2 SYMLINK_IS_REPLACED_NOT_FOLLOWED: install changed a referent outside --project-dir"
    fi
    [[ $(wc -l < "$WORK/victims.before") -eq $total ]] \
        || fail "M2: digested $(wc -l < "$WORK/victims.before") referents for $total destinations — the sweep is not covering the attack"
    if [[ ${#clobbered[@]} -gt 0 ]]; then
        echo "M2 VIOLATED — ${#clobbered[@]} destination(s) were written THROUGH a symlink:" >&2
        printf '  %s\n' "${clobbered[@]}" >&2
        fail "M2 SYMLINK_IS_REPLACED_NOT_FOLLOWED: a referent lost its sentinel"
    fi

    # Coverage: each destination was refused, replaced, or is add-if-missing.
    was_refused() { local r; for r in ${refused[@]+"${refused[@]}"}; do [[ "$r" == "$1" ]] && return 0; done; return 1; }
    local replaced=0 skipped=()
    while IFS=$'\t' read -r dir rel; do
        was_refused "$dir/$rel" && continue
        name="$rel"; [[ "$dir" == "$AC" ]] && name="$rel (github-copilot alone)"
        if [[ -L "$dir/$rel" ]]; then
            is_plant_owned "$rel" || skipped+=("$name")
        else
            replaced=$((replaced + 1))
        fi
    done < <(sweep_set "$A" "$AC")
    if [[ ${#skipped[@]} -gt 0 ]]; then
        echo "M2 VIOLATED — ${#skipped[@]} destination(s) still hold the attacker's symlink and are not add-if-missing:" >&2
        printf '  %s\n' "${skipped[@]}" >&2
        fail "M2 SYMLINK_IS_REPLACED_NOT_FOLLOWED: a managed destination still links outside the target"
    fi
    # A floor on the set actually tested; a fall is a coverage regression.
    [[ $replaced -ge 300 ]] || fail "M2 exercised only $replaced destinations of $total (floor 300, ${#refused[@]} refused)"
    echo "  M2: $replaced destinations had the link object replaced, ${#refused[@]} refused, $(( total - replaced - ${#refused[@]} )) add-if-missing"
}

# M4: --force suppresses the per-file warning and never the backup, and never
# the kernel notice: a customized kernel body is fast-forwarded and announced
# as OVERWRITTEN, naming the deviation it discarded (install.sh place_kernel).
# Asserts SPEC-0001 FORCE_SUPPRESSES_WARNING_NOT_BACKUP.
case_m4() {
    local F="$WORK/forced" G="$WORK/unforced" victim out
    # Both start from the shared claude-code install: only the re-run is under test.
    plant_base claude-code --copy || fail "M4 baseline install failed"
    plant_copy "$F" && plant_copy "$G"
    printf '\n# PLANT EDIT UNDER FORCE\n' >> "$F/.claude/settings.json"
    printf '# a deliberate kernel deviation\n' >> "$F/CLAUDE.md"
    rm -f "$F/AGENTS.md"; printf '# our own AGENTS body\n' > "$F/AGENTS.md"
    out="$("$ROOT/install.sh" claude-code --project-dir "$F" --copy --force 2>&1 >/dev/null)" \
        || fail "M4: --force install failed"
    for victim in .claude/settings.json CLAUDE.md AGENTS.md; do
        compgen -G "$F/$victim.bak-*" >/dev/null \
            || fail "M4 FORCE_SUPPRESSES_WARNING_NOT_BACKUP: --force replaced $victim with no backup"
    done
    ! grep -q "backed up existing" <<<"$out" \
        || fail "M4 FORCE_SUPPRESSES_WARNING_NOT_BACKUP: --force still announced a backup: $(grep 'backed up existing' <<<"$out" | head -3)"
    grep -q 'OVERWRITTEN' <<<"$out" \
        || fail "M4: kernel fast-forward discarded a customized body without announcing it"
    grep -q 'deviation' <<<"$out" \
        || fail "M4: kernel overwrite notice does not name the deviation it discarded"
    # ...and without --force the backup is announced.
    printf '\n# edit\n' >> "$G/.claude/settings.json"
    out="$("$ROOT/install.sh" claude-code --project-dir "$G" --copy 2>&1 >/dev/null || true)"
    grep -q "backed up existing" <<<"$out" \
        || fail "M4 FORCE_SUPPRESSES_WARNING_NOT_BACKUP: missing backup warning without --force"
}

# M10: no write escapes PROJECT_DIR. Asserts SPEC-0001 §5's Security NFR and
# §9 AC-2. A symlink that stays INSIDE the target must keep working.
case_m10() {
    local ESC="$WORK/escape" OUTSIDE="$WORK/escape/outside" before rel
    mkdir -p "$OUTSIDE"

    # (1) a dangling symlink at the note path is not written through
    local P1="$ESC/plant1"
    mkdir -p "$P1/docs/graph/plans"
    printf 'Rule: always rebase.\n' > "$P1/CLAUDE.md"
    ln -s "$OUTSIDE/escaped-note.md" "$P1/docs/graph/plans/adopted-instructions.md"
    "$ROOT/install.sh" claude-code --project-dir "$P1" >/dev/null 2>&1 \
        || fail "M10: install into a plant with a dangling note symlink did not succeed"
    [[ -e "$OUTSIDE/escaped-note.md" ]] \
        && fail "M10 VIOLATED — the installer wrote through a dangling symlink to $OUTSIDE"
    [[ -f "$P1/docs/graph/plans/adopted-instructions.md" && ! -L "$P1/docs/graph/plans/adopted-instructions.md" ]] \
        || fail "M10: the note was not written as a real file inside the plant"
    ls "$P1"/docs/graph/plans/adopted-instructions.md.bak-* >/dev/null 2>&1 \
        || fail "M10: the displaced link object was destroyed rather than backed up"
    echo "  M10 (1): a dangling destination symlink is moved aside, never written through — OK"

    # (2) a destination symlink that leaves the target is refused BEFORE any write
    local P2="$ESC/plant2"
    mkdir -p "$P2" "$OUTSIDE/realdir"
    ln -s "$OUTSIDE/realdir" "$P2/.cypress"
    if "$ROOT/install.sh" claude-code --project-dir "$P2" >"$ESC/log2" 2>&1; then
        fail "M10 VIOLATED — an install through a destination symlink leaving the target succeeded"
    fi
    grep -q "symlink leaving the target" "$ESC/log2" \
        || { cat "$ESC/log2" >&2; fail "M10: refused, but not for the stated reason"; }
    [[ -e "$OUTSIDE/realdir/seed.json" ]] && fail "M10 VIOLATED — seed.json landed outside the plant"
    [[ -e "$P2/docs" ]] && fail "M10: the refusal was not a preflight — the graph was already on disk"
    echo "  M10 (2): a destination symlink leaving the target is refused before the first byte — OK"

    # (3) a symlink that stays inside the target still works
    local P3="$ESC/plant3"
    mkdir -p "$P3/real-cypress"
    ln -s "real-cypress" "$P3/.cypress"
    "$ROOT/install.sh" claude-code --project-dir "$P3" >/dev/null 2>&1 \
        || fail "M10: an internal destination symlink was refused; the rule is about leaving the target"
    [[ -f "$P3/real-cypress/seed.json" ]] \
        || fail "M10: an internal destination symlink did not receive the write"
    echo "  M10 (3): a destination symlink that stays inside the target still works — OK"

    # (4) fill_plant_facts rewrites index.md in place: not through a link leaving the target
    # (4) and (5) start from the shared claude-code install (--copy is the default).
    local P4="$ESC/plant4"
    plant_base claude-code --copy || fail "M10(4): baseline install failed"
    plant_copy "$P4"
    cp "$P4/docs/graph/index.md" "$OUTSIDE/stolen-index.md"
    rm "$P4/docs/graph/index.md"
    ln -s "$OUTSIDE/stolen-index.md" "$P4/docs/graph/index.md"
    before="$(cksum < "$OUTSIDE/stolen-index.md")"
    "$ROOT/install.sh" claude-code --project-dir "$P4" --environment-class real-production \
        >"$ESC/log4" 2>&1 || true
    [[ "$(cksum < "$OUTSIDE/stolen-index.md")" == "$before" ]] \
        || fail "M10 VIOLATED — fill_plant_facts wrote a plant fact through a symlink to $OUTSIDE"
    grep -q "symlink leaving the target" "$ESC/log4" \
        || { cat "$ESC/log4" >&2; fail "M10(4): unchanged, but the refusal was not reported"; }
    echo "  M10 (4): plant facts are not written through an index.md symlink leaving the target — OK"

    # (5) an index.md symlinked inside the target still receives its facts
    local P5="$ESC/plant5"
    plant_copy "$P5"
    mv "$P5/docs/graph/index.md" "$P5/docs/graph/real-index.md"
    ln -s "real-index.md" "$P5/docs/graph/index.md"
    "$ROOT/install.sh" claude-code --project-dir "$P5" --environment-class staging >/dev/null 2>&1 \
        || fail "M10(5): an internal index.md symlink was refused; the rule is about leaving the target"
    grep -q "environment_class: staging" "$P5/docs/graph/real-index.md" \
        || fail "M10(5): the plant fact did not reach the real file behind an internal link"
    echo "  M10 (5): an index.md symlink that stays inside the target still receives its facts — OK"

    # (6) a symlinked DIRECTORY under the target pointing outside is refused
    # before the first byte: adapter directories and a docs/graph subtree.
    local esc_out esc_tgt after
    for rel in ".claude/skills/library-wiki" ".agents/skills/context-router" "docs/graph/protocols"; do
        esc_out="$WORK/esc-out-$(basename "$rel")"; esc_tgt="$WORK/esc-tgt-$(basename "$rel")"
        mkdir -p "$esc_out" "$esc_tgt/$(dirname "$rel")"
        printf 'PRECIOUS-OUTSIDE %s\n' "$rel" > "$esc_out/keep.md"
        before="$(cd "$esc_out" && find . -type f | sort | xargs cksum)"
        ln -s "$esc_out" "$esc_tgt/$rel"
        if "$ROOT/install.sh" all --project-dir "$esc_tgt" --copy >/dev/null 2>&1; then
            fail "M10 (6): an install through a symlinked '$rel' leaving the target SUCCEEDED — it wrote outside --project-dir"
        fi
        after="$(cd "$esc_out" && find . -type f | sort | xargs cksum)"
        [[ "$before" == "$after" ]] \
            || fail "M10 (6): '$rel' — the directory outside the target was modified by a refused install"
        [[ "$(find "$esc_out" -type f | wc -l)" -eq 1 ]] \
            || fail "M10 (6): '$rel' — files were created outside the target"
    done
    echo "  M10 (6): a symlinked directory leaving the target is refused (adapter dir, graph subtree) — OK"

    # (7) a symlinked directory that stays inside the target still works
    local ins_tgt="$WORK/esc-inside"
    mkdir -p "$ins_tgt/docs/graph" "$ins_tgt/elsewhere"
    ln -s "$ins_tgt/elsewhere" "$ins_tgt/docs/graph/protocols"
    "$ROOT/install.sh" claude-code --project-dir "$ins_tgt" --copy >/dev/null 2>&1 \
        || fail "M10 (7): a symlink that stays inside the target was refused — the check cannot tell inside from outside"
    [[ "$(find "$ins_tgt/elsewhere" -name '*.md' | wc -l)" -gt 5 ]] \
        || fail "M10 (7): nothing was placed through the inside-the-target symlink"
    echo "  M10 (7): a symlinked directory that stays inside the target still receives its nodes — OK"
}

# M12, SPEC-0001 CHECK_EXECUTES_EACH_WIRED_HOOK: `--check` runs each wired context
# hook once on the check envelope, writes nothing, and fails naming a hook
# whose script is gone. BASE wires Claude Code, Prime Agent and Codex;
# BASECOPILOT wires the Copilot pair.
# sha256 on any host: sha256sum (GNU coreutils) where present, else shasum -a 256 (macOS)
if command -v sha256sum >/dev/null 2>&1; then SHA256=(sha256sum); else SHA256=(shasum -a 256); fi
tree_sig() { ( cd "$1" && find . -print0 | LC_ALL=C sort -z | xargs -0 "${SHA256[@]}" 2>/dev/null; find . | LC_ALL=C sort ) | "${SHA256[@]}"; }
case_hook_check() {
    local HC="$WORK/hookcheck" HP="$WORK/hookcheck-copilot" out rc before ev_script
    mkdir -p "$HC" "$HP" && cp -a "$BASE/." "$HC/" && cp -a "$BASECOPILOT/." "$HP/"
    before="$(tree_sig "$HC")"
    rc=0; out="$("$ROOT/install.sh" claude-code codex --check --project-dir "$HC" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: --check over passing hooks exited $rc: $out"
    for ev_script in "UserPromptSubmit .claude/route-hook.py" "SessionStart .claude/status-hook.py" "SessionStart .claude/compact-hook.py" \
                     "UserPromptSubmit .prime/agent/hooks/route-hook.py" "SessionStart .prime/agent/hooks/status-hook.py" \
                     "UserPromptSubmit .codex/route-hook.py" "SessionStart .codex/status-hook.py"; do
        grep -q "hook ${ev_script% *} ${ev_script#* } ran" <<<"$out" \
            || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: no ran line for $ev_script: $out"
    done
    [[ "$(tree_sig "$HC")" == "$before" ]] \
        || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: --check changed the plant"
    rm "$HC/.claude/route-hook.py"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$HC" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: --check passed a plant whose route hook is gone: $out"
    grep -q "UserPromptSubmit .claude/route-hook.py" <<<"$out" \
        || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: the failure does not name the hook: $out"
    rm "$HP/.github/hooks/status-hook.py"
    rc=0; out="$("$ROOT/install.sh" github-copilot --check --project-dir "$HP" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: --check passed a Copilot plant whose status hook is gone: $out"
    grep -q "SessionStart .github/hooks/status-hook.py" <<<"$out" \
        || fail "CHECK_EXECUTES_EACH_WIRED_HOOK: the Copilot failure does not name the hook: $out"
    echo "  M12 CHECK_EXECUTES_EACH_WIRED_HOOK: all configured context hooks ran with the plant unchanged; a missing route or Copilot status script fails --check, named — OK"
}

# M27, SPEC-0001 BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT and
# CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT: the PreToolUse commands as
# placed run their script with its exit code intact, and exit 0 with one stderr
# line when the script is absent, a dangling link or a directory; --check names
# the missing script and runs neither guard.
case_guard_wiring() {
    local G="$WORK/guard-wiring" out rc cmd ev script kind blocked
    mkdir -p "$G" && cp -a "$BASE/." "$G/"
    blocked='{"tool_name":"Bash","tool_input":{"command":"npm install"}}'
    wired() { python3 - "$G/.claude/settings.json" "$1" <<'PY'
import json, sys
for e in json.load(open(sys.argv[1]))["hooks"]["PreToolUse"]:
    if e["matcher"] == sys.argv[2]:
        print(e["hooks"][0]["command"])
PY
    }
    for ev_script in "Bash bound-hook.py" "SendMessage resume-hook.py"; do
        ev="${ev_script% *}"; script="${ev_script#* }"
        cmd="$(wired "$ev")"
        [[ "$cmd" != *"|| true"* ]] || fail "BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT: the $ev guard carries || true: $cmd"
        if [[ "$ev" == Bash ]]; then
            rc=0; out="$(printf '%s' "$blocked" | CLAUDE_PROJECT_DIR="$G" sh -c "$cmd" 2>&1)" || rc=$?
            [[ $rc -eq 2 ]] || fail "BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT: with the script present the wired Bash command exited $rc, not 2: $out"
        fi
        mv "$G/.claude/$script" "$G/.claude/$script.keep"
        for kind in absent dangling directory; do
            rm -rf "$G/.claude/$script"
            case "$kind" in dangling) ln -s "$G/.claude/nowhere.py" "$G/.claude/$script" ;; directory) mkdir "$G/.claude/$script" ;; esac
            rc=0; out="$(printf '%s' "$blocked" | CLAUDE_PROJECT_DIR="$G" sh -c "$cmd" 2>&1 >/dev/null)" || rc=$?
            [[ $rc -eq 0 ]] || fail "BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT: the $ev command exited $rc with the script $kind: $out"
            [[ "$out" == "cypress: hook script missing: $G/.claude/$script; the guard is off. Re-run install.sh to restore it." ]] \
                || fail "BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT: the $kind line is not the one contracted stderr line: $out"
            rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$G" 2>&1)" || rc=$?
            [[ $rc -ne 0 ]] || fail "CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT: --check passed a plant whose $script is $kind: $out"
            grep -qF "hook PreToolUse[$ev] .claude/$script is wired but the script is missing; the guard is off; re-run install.sh to restore it" <<<"$out" \
                || fail "CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT: no line names event, matcher, path and remedy for $script ($kind): $out"
        done
        # a project path holding a backslash must not be expanded by the shell's echo: still one line
        local BS="$WORK/guard\\nwiring"; rm -rf "$BS"; mkdir -p "$BS/.claude"
        rc=0; out="$(printf '%s' "$blocked" | CLAUDE_PROJECT_DIR="$BS" sh -c "$cmd" 2>&1 >/dev/null)" || rc=$?
        [[ $rc -eq 0 && "$(printf '%s\n' "$out" | wc -l | tr -d ' ')" == 1 && "$out" == *'guard\nwiring/.claude/'"$script"'; the guard is off.'* ]] \
            || fail "BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT: a backslash in the project path changed the $ev line (rc $rc): $out"
        rm -rf "$BS" "$G/.claude/$script"; mv "$G/.claude/$script.keep" "$G/.claude/$script"
    done
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$G" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT: --check over both guards present exited $rc: $out"
    echo "  M27 guard wiring: both PreToolUse guards pass their exit code through and fail open, one stderr line, when the script is absent, dangling or a directory; --check names each, runs neither — OK"
    # X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: an older seed wired the
    # guard with no existence test, so a missing script blocks the tool, and the
    # check says so instead of "the guard is off".
    python3 - "$G/.claude/settings.json" <<'PY'
import json, sys
p = sys.argv[1]; s = json.load(open(p))
for e in s["hooks"]["PreToolUse"]:
    if e["matcher"] == "Bash":
        e["hooks"][0]["command"] = 'python3 "${CLAUDE_PROJECT_DIR:-$PWD}/.claude/bound-hook.py"'
json.dump(s, open(p, "w"), indent=2)
PY
    cmd="$(wired Bash)"
    mv "$G/.claude/bound-hook.py" "$G/.claude/bound-hook.py.keep"
    rc=0; printf '%s' '{"tool_name":"Bash","tool_input":{"command":"ls"}}' | CLAUDE_PROJECT_DIR="$G" sh -c "$cmd" >/dev/null 2>&1 || rc=$?
    [[ $rc -eq 2 ]] || fail "X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: setup: the unguarded wiring exited $rc on a missing script, not 2"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$G" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || fail "X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: --check passed an unguarded wiring with its script missing: $out"
    grep -qF "hook PreToolUse[Bash] .claude/bound-hook.py is wired without an existence test and the script is missing, so the host's interpreter exits 2 on it and every Bash call is blocked; re-run install.sh to restore the script and the guarded wiring" <<<"$out" \
        || fail "X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: the line does not say the tool is blocked: $out"
    ! grep -q "PreToolUse\[Bash\] .*the guard is off" <<<"$out" \
        || fail "X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: the check still says the guard is off: $out"
    grep -qF "hook PreToolUse[SendMessage] .claude/resume-hook.py is present" <<<"$out" \
        || fail "X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: the guarded SendMessage line changed: $out"
    mv "$G/.claude/bound-hook.py.keep" "$G/.claude/bound-hook.py"
    echo "  X661 CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL: a missing script under the older, unguarded wiring is named as blocking the tool — OK"
}

# M28, SPEC-0001 CHECK_FLAGS_A_DRIFTED_SKILL_PROJECTION: a skill projection that
# differs from its graph home is stale to --check, and the remedy re-projects
# from the node without touching it.
case_skill_projection_drift() {
    local P="$WORK/skill-drift" out rc why="CHECK_FLAGS_A_DRIFTED_SKILL_PROJECTION" node proj before
    plant_base claude-code --copy || fail "$why: the install failed"
    plant_copy "$P"
    node="$P/docs/graph/skills/test-first.md"; proj="$P/.claude/skills/test-first/SKILL.md"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "$why: --check over a clean plant exited $rc: $out"
    printf '\nA plant edit of the node.\n' >> "$node"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || fail "$why: --check passed after the graph-home skill was edited: $out"
    grep -qF "claude-code skills are STALE: test-first/SKILL.md." <<<"$out" \
        || fail "$why: the stale line does not name test-first/SKILL.md: $out"
    grep -qF "install.sh claude-code --recompose-agents" <<<"$out" || fail "$why: no remedy named: $out"
    printf '\nhand edit\n' >> "$P/.claude/skills/adr-writer/SKILL.md"
    rm "$P/.claude/skills/toolcraft/SKILL.md"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    grep -qF "claude-code skills are STALE: adr-writer/SKILL.md test-first/SKILL.md toolcraft/SKILL.md." <<<"$out" \
        || fail "$why: the three drifted projections are not named, sorted, on one line: $out"
    before="$(cksum < "$node")"
    rc=0; out="$("$ROOT/install.sh" claude-code --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "$why: the remedy exited $rc: $out"
    [[ "$(cksum < "$node")" == "$before" ]] || fail "$why: the remedy changed the plant's node"
    grep -qF "A plant edit of the node." "$node" || fail "$why: the node lost its edit"
    cmp -s "$node" "$proj" || fail "$why: the projection does not equal the node after the remedy"
    ls "$P/.claude/skills/adr-writer/" | grep -q "SKILL.md.bak-" || fail "$why: the hand-edited projection was not backed up"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "$why: --check after the remedy exited $rc: $out"
    echo "  M28 skill projection drift: an edited node, a hand-edited and a deleted projection are named; --recompose-agents re-projects without touching the node; --check is clean after — OK"
}

# M13, SPEC-0001 CHECK_FLAGS_RETIRED_HARNESS_ENTRY: an origin: seed skill the
# seed no longer ships (it folded skill.from-scratch-bootstrap into
# protocol.from-scratch), still in the graph and still projected, is named
# RETIRED by --check and by graft-audit; nothing is deleted, the exit code is
# the rest of the check's, and a backup of its projection classifies RETIRED.
# Its graph-node arm, CHECK_FLAGS_RETIRED_GRAPH_NODE: an origin: seed protocol
# the seed folded into skills/toolcraft, which no harness projects, is named
# RETIRED the same way; an origin: project protocol is not.
case_retired_flag() {
    local R="$WORK/retired" out rc before node=docs/graph/skills/from-scratch-bootstrap.md
    local proj=.claude/skills/from-scratch-bootstrap/SKILL.md lone=.claude/agents/legacy-steward.md audit_rc0
    # the graph-node arm (CHECK_FLAGS_RETIRED_GRAPH_NODE): a seed protocol folded into skills/toolcraft
    local gnode=docs/graph/protocols/toolcraft.md pnode=docs/graph/protocols/release-train.md
    [[ ! -e "$ROOT/skills/from-scratch-bootstrap" ]] || fail "fixture: the seed ships skills/from-scratch-bootstrap again"
    [[ ! -e "$ROOT/agents/legacy-steward.md" ]] || fail "fixture: the seed ships agents/legacy-steward.md"
    [[ ! -e "$ROOT/protocols/toolcraft.md" && -d "$ROOT/skills/toolcraft" ]] \
        || fail "fixture: the seed ships protocols/toolcraft.md again, or no longer ships skills/toolcraft"
    [[ ! -e "$ROOT/protocols/release-train.md" ]] || fail "fixture: the seed ships protocols/release-train.md"
    mkdir -p "$R" && cp -a "$BASE/." "$R/"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$R" 2>&1)" || rc=$?
    grep -q "every harness entry has a graph home" <<<"$out" \
        || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: --check over a clean install does not say every harness entry has a graph home: $out"
    audit_rc0=0; python3 "$ROOT/tools/graft-audit.py" "$R" "$ROOT" >/dev/null 2>&1 || audit_rc0=$?
    printf -- '---\nname: from-scratch-bootstrap\nid: skill.from-scratch-bootstrap\nkind: skill\norigin: seed\n---\n# from-scratch-bootstrap\n' > "$R/$node"
    mkdir -p "$R/${proj%/SKILL.md}" && cp "$R/$node" "$R/$proj"
    # the Given's third arm: an origin: seed harness entry with no graph node at all
    printf -- '---\nname: legacy-steward\ndescription: a seed agent the seed folded away\norigin: seed\n---\n# legacy-steward\n' > "$R/$lone"
    # the graph-node arm: an origin: seed protocol node no harness projects, beside a project protocol
    printf -- '---\nid: protocol.toolcraft\nkind: protocol\norigin: seed\n---\n# toolcraft\n' > "$R/$gnode"
    printf -- '---\nid: protocol.release-train\nkind: protocol\norigin: project\n---\n# release-train\n' > "$R/$pnode"
    rc=0; out="$(python3 "$ROOT/tools/graft-audit.py" "$R" "$ROOT" 2>&1)" || rc=$?
    [[ $rc -eq $audit_rc0 ]] || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: a RETIRED flag changed graft-audit's exit code from $audit_rc0 to $rc: $out"
    grep -q "RETIRED $lone:" <<<"$out" || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: graft-audit does not name $lone RETIRED: $out"
    grep -q "RETIRED $gnode:" <<<"$out" || fail "CHECK_FLAGS_RETIRED_GRAPH_NODE: graft-audit does not name $gnode RETIRED: $out"
    grep -q "RETIRED $pnode" <<<"$out" && fail "CHECK_FLAGS_RETIRED_GRAPH_NODE: graft-audit names the origin: project $pnode RETIRED: $out"
    before="$(tree_sig "$R")"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$R" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: a RETIRED flag changed the exit code to $rc: $out"
    for p in "$node" "$proj" "$lone"; do
        grep -q -- "--check: RETIRED $p:" <<<"$out" \
            || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: --check does not name $p RETIRED: $out"
    done
    grep -q -- "--check: RETIRED $gnode:" <<<"$out" \
        || fail "CHECK_FLAGS_RETIRED_GRAPH_NODE: --check does not name $gnode RETIRED: $out"
    grep -q -- "RETIRED $pnode" <<<"$out" \
        && fail "CHECK_FLAGS_RETIRED_GRAPH_NODE: --check names the origin: project $pnode RETIRED: $out"
    [[ "$(tree_sig "$R")" == "$before" ]] || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: --check changed the plant"
    printf 'a line the projection gained\n' >> "$R/$proj"
    "$ROOT/install.sh" claude-code --project-dir "$R" >/dev/null 2>&1 \
        || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: the re-install over the retired projection failed"
    rc=0; out="$(python3 "$ROOT/tools/graft-audit.py" "$R" "$ROOT" 2>&1)" || rc=$?
    grep -q "'RETIRED': 1" <<<"$out" \
        || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: graft-audit does not classify the retired projection's backup RETIRED: $out"
    grep -q "UNMAPPED backup" <<<"$out" \
        && fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: graft-audit still reports the retired projection's backup UNMAPPED: $out"
    grep -q "RETIRED $proj:" <<<"$out" \
        || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: graft-audit does not name $proj RETIRED: $out"
    [[ -f "$R/$node" && -f "$R/$proj" && -f "$R/$lone" ]] || fail "CHECK_FLAGS_RETIRED_HARNESS_ENTRY: a retired entry was deleted"
    [[ -f "$R/$gnode" && -f "$R/$pnode" ]] || fail "CHECK_FLAGS_RETIRED_GRAPH_NODE: a protocol node was deleted"
    echo "  M13 CHECK_FLAGS_RETIRED_HARNESS_ENTRY, CHECK_FLAGS_RETIRED_GRAPH_NODE: the retired node, its projection and a retired seed protocol are named RETIRED by --check and graft-audit, a project protocol is not, nothing deleted — OK"
}

# M14, SPEC-0001 CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: a skill and an agent the plant
# authored straight into harness directories, with no graph home, are named
# ORPHAN by --check and by graft-audit; nothing is written or deleted.
case_orphan_flag() {
    local O="$WORK/orphan" out rc before p audit_rc0
    mkdir -p "$O" && cp -a "$BASE/." "$O/"
    audit_rc0=0; python3 "$ROOT/tools/graft-audit.py" "$O" "$ROOT" >/dev/null 2>&1 || audit_rc0=$?
    mkdir -p "$O/.claude/skills/deploy-notes" "$O/.prime/agent/agents"
    printf -- '---\nname: deploy-notes\ndescription: how this plant deploys\n---\n# deploy-notes\n' \
        > "$O/.claude/skills/deploy-notes/SKILL.md"
    printf -- '---\nname: release-steward\ndescription: cuts releases\n---\n# release-steward\n' \
        > "$O/.prime/agent/agents/release-steward.md"
    before="$(tree_sig "$O")"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$O" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: an ORPHAN flag changed the exit code to $rc: $out"
    for p in ".claude/skills/deploy-notes/SKILL.md: no graph home (docs/graph/skills/deploy-notes.md)" \
             ".prime/agent/agents/release-steward.md: no graph home (docs/graph/agents/release-steward.md)"; do
        grep -qF -- "--check: ORPHAN $p" <<<"$out" \
            || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: --check does not say ORPHAN ${p%%:*}: $out"
    done
    [[ "$(tree_sig "$O")" == "$before" ]] || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: --check changed the plant"
    rc=0; out="$(python3 "$ROOT/tools/graft-audit.py" "$O" "$ROOT" 2>&1)" || rc=$?
    [[ $rc -eq $audit_rc0 ]] || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: an ORPHAN flag changed graft-audit's exit code from $audit_rc0 to $rc: $out"
    grep -qF "ORPHAN .claude/skills/deploy-notes/SKILL.md:" <<<"$out" \
        || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: graft-audit does not name the orphan skill: $out"
    [[ -f "$O/.claude/skills/deploy-notes/SKILL.md" && -f "$O/.prime/agent/agents/release-steward.md" ]] \
        || fail "CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: an orphan entry was deleted"
    echo "  M14 CHECK_FLAGS_ORPHAN_HARNESS_ENTRY: two plant-authored harness entries are named ORPHAN by --check and graft-audit, nothing written — OK"
}

# --- selective placement (SPEC-0001 §6, M15 to M20) --------------------------
# Every case installs from a copy of this seed whose three corpora are replaced
# by the synthetic subset under tests/fixtures/corpus-placement/seed, into a copy
# of the synthetic manifests under tests/fixtures/corpus-placement/plant. ESEED
# is shared and read-only; a case that changes the corpus copies it first.
FIX="$ROOT/tests/fixtures/corpus-placement"
# make_seed copies the files Git sees in the working tree (tracked or not yet
# added; ignored ones are no part of the seed), else the whole tree. The archive
# goes through a file, never a pipe: bsdtar's extractor can close the pipe before
# the creator writes its last record's padding, and the creator then exits 1
# ("tar: Write error") on a complete copy (seed_tree in test-install-kernel-modes.sh).
make_seed() {
    local S="$1" f tarball rc=0
    mkdir -p "$S"
    tarball="$(mktemp "$WORK/make-seed.XXXXXX")" || return 1
    if git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
        ( cd "$ROOT" && git ls-files -co --exclude-standard \
            | grep -v -e '^library-corpus/' -e '^skill-corpus/' -e '^tool-corpus/' -e '/__pycache__/' \
            | while IFS= read -r f; do [[ -e "$f" || -L "$f" ]] && printf '%s\n' "$f"; done \
            | tar cf "$tarball" -T - ) || rc=1
    else
        ( cd "$ROOT" && tar cf "$tarball" --exclude .git --exclude __pycache__ . ) || rc=1
    fi
    [[ $rc -ne 0 ]] || ( cd "$S" && tar xf "$tarball" ) || rc=1
    rm -f "$tarball"
    [[ $rc -eq 0 ]] || return "$rc"
    rm -rf "$S/library-corpus" "$S/skill-corpus" "$S/tool-corpus"
    cp -R "$FIX/seed/." "$S/"
}
# A case that edits its seed's corpus works on its own copy of ESEED.
copy_seed() { mkdir -p "$1" && cp -a "$ESEED/." "$1/"; }
seed_version() { sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$1/manifest.json" | head -1; }
fresh_plant() { mkdir -p "$1" && cp -R "$FIX/plant/." "$1/"; }
sha_of() { "${SHA256[@]}" "$1" | awk '{print $1}'; }
# expertise_record PLANT -> "id path sha256" per recorded entry, in stamp order
expertise_record() {
    python3 - "$1/.cypress/seed.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
for e in data.get("expertise", []):
    print(e["id"], e["path"], e["sha256"])
PY
}

# M15, SPEC-0001 EXPERTISE_PROPOSAL_WRITES_NOTHING and EXPERTISE_MANIFEST_UNREADABLE
case_expertise_propose() {
    local P="$WORK/xp-propose" out rc before
    fresh_plant "$P"
    before="$(tree_sig "$P")"
    rc=0; out="$("$ESEED/install.sh" claude-code --expertise propose --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "EXPERTISE_PROPOSAL_WRITES_NOTHING: propose exited $rc: $out"
    for line in "library-corpus/maven/lumen-core  pom.xml: org.example.lumen:lumen-core-starter-web" \
                "library-corpus/npm/orbit-forms  package.json: @orbit/forms" \
                "skill-corpus/maven/lumen-upgrade  stack: library-corpus/maven/lumen-core"; do
        grep -qxF "$line" <<<"$out" || fail "EXPERTISE_PROPOSAL_WRITES_NOTHING: no proposal line '$line': $out"
    done
    [[ "$(tree_sig "$P")" == "$before" ]] || fail "EXPERTISE_PROPOSAL_WRITES_NOTHING: propose changed the target"
    [[ ! -e "$P/.cypress" && ! -e "$P/CLAUDE.md" && ! -e "$P/.claude" ]] \
        || fail "EXPERTISE_PROPOSAL_WRITES_NOTHING: propose installed something"
    printf '{ not json' > "$P/package.json"
    before="$(tree_sig "$P")"
    rc=0; out="$("$ESEED/install.sh" claude-code --expertise propose --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "EXPERTISE_MANIFEST_UNREADABLE: propose over a broken package.json exited $rc: $out"
    grep -q "package.json.*not valid JSON" <<<"$out" \
        || fail "EXPERTISE_MANIFEST_UNREADABLE: the broken package.json is not named: $out"
    grep -q "^library-corpus/maven/lumen-core  " <<<"$out" \
        || fail "EXPERTISE_MANIFEST_UNREADABLE: the other manifests were not read: $out"
    [[ "$(tree_sig "$P")" == "$before" ]] || fail "EXPERTISE_MANIFEST_UNREADABLE: propose changed the target"
    echo "  M15 EXPERTISE_PROPOSAL_WRITES_NOTHING: propose prints the matches, names a broken manifest, writes nothing — OK"
}

# M16, SPEC-0001 EXPERTISE_PLACES_ONLY_THE_CONFIRMED_LIST, PLACED_PAGE_CARRIES_ITS_PROVENANCE,
# PLACED_SKILL_IS_A_ROUTABLE_NODE (a stack-keyed page and a flat one),
# PLACED_CORPUS_PAGE_IS_REACHABLE and EXPERTISE_IS_RECORDED_IN_THE_STAMP
case_expertise_place() {
    local P="$WORK/xp-place" out rc V rel got want name
    fresh_plant "$P"
    V="$(seed_version "$ESEED")"
    rc=0; out="$("$ESEED/install.sh" claude-code --project-dir "$P" --expertise \
        library-corpus/maven/lumen-core,skill-corpus/maven/lumen-upgrade,skill-corpus/generic-routable,tool-corpus/ops/orbit-form-linter,library-corpus/platform/cloud-cli 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "EXPERTISE_PLACES_ONLY_THE_CONFIRMED_LIST: the install exited $rc: $out"
    got="$(cd "$P/docs/graph" && ls libraries tools | grep -v -e '^index.md$' -e ':$' -e '^$' | sort | tr '\n' ' ')"
    [[ "$got" == "cloud-cli.md lumen-core.md orbit-form-linter.md " ]] \
        || fail "EXPERTISE_PLACES_ONLY_THE_CONFIRMED_LIST: libraries/ and tools/ hold '$got'"
    [[ -z "$(ls "$P/docs/graph/legal/corpus" 2>/dev/null)" ]] \
        || fail "EXPERTISE_PLACES_ONLY_THE_CONFIRMED_LIST: the arm wrote under docs/graph/legal/corpus"
    [[ ! -e "$P/docs/graph/corpus-match.py" ]] \
        || fail "EXPERTISE_PROPOSAL_WRITES_NOTHING: tools/corpus-match.py was placed in the plant"
    for rel in libraries/lumen-core.md:library-corpus/maven/lumen-core tools/orbit-form-linter.md:tool-corpus/ops/orbit-form-linter; do
        [[ "$(head -1 "$P/docs/graph/${rel%%:*}")" == "<!-- origin: corpus@$V id: ${rel#*:} -->" ]] \
            || fail "PLACED_PAGE_CARRIES_ITS_PROVENANCE: ${rel%%:*} opens with '$(head -1 "$P/docs/graph/${rel%%:*}")'"
        cmp -s <(tail -n +2 "$P/docs/graph/${rel%%:*}") "$ESEED/${rel#*:}.md" \
            || fail "PLACED_PAGE_CARRIES_ITS_PROVENANCE: ${rel%%:*} differs from its corpus page after the provenance line"
    done
    local skill
    for skill in maven/lumen-upgrade generic-routable; do
        name="${skill##*/}"
        grep -qx "origin: corpus@$V" "$P/docs/graph/skills/$name.md" \
            || fail "PLACED_SKILL_IS_A_ROUTABLE_NODE: the placed skill $name carries no 'origin: corpus@$V' line"
        cmp -s <(grep -vx "origin: corpus@$V" "$P/docs/graph/skills/$name.md") "$ESEED/skill-corpus/$skill.md" \
            || fail "PLACED_SKILL_IS_A_ROUTABLE_NODE: the placed skill $name differs from its corpus page beyond the origin line"
        rc=0; out="$(cd "$P" && python3 -B docs/graph/graph-lint.py --show "skill.$name" 2>&1)" || rc=$?
        [[ $rc -eq 0 ]] && grep -q "$name" <<<"$out" \
            || fail "PLACED_SKILL_IS_A_ROUTABLE_NODE: graph-lint --show skill.$name exited $rc: $out"
        [[ -f "$P/.claude/skills/$name/SKILL.md" ]] \
            || fail "PLACED_SKILL_IS_A_ROUTABLE_NODE: no .claude/skills/$name/SKILL.md projection"
    done
    # PLACED_CORPUS_PAGE_IS_REACHABLE: the four placed kinds leave the plant's
    # own graph-lint green, a load_when phrase routes to each placed skill, and
    # the arm reaches that without writing the plant-owned index.md.
    rc=0; out="$(cd "$P" && python3 -B docs/graph/graph-lint.py 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "PLACED_CORPUS_PAGE_IS_REACHABLE: the plant's graph-lint exited $rc with corpus pages placed: $(grep '✗' <<<"$out")"
    for skill in "lumen-upgrade:upgrade the lumen-core library" "generic-routable:run the generic routable procedure"; do
        rc=0; out="$(cd "$P" && python3 -B docs/graph/graph-lint.py --plan "${skill#*:}" 2>&1)" || rc=$?
        grep -q "skill\.${skill%%:*}" <<<"$out" \
            || fail "PLACED_CORPUS_PAGE_IS_REACHABLE: --plan '${skill#*:}' does not reach skill.${skill%%:*}: $out"
    done
    cmp -s "$P/docs/graph/index.md" "$ESEED/templates/knowledge-graph/index.md" \
        || fail "PLACED_CORPUS_PAGE_IS_REACHABLE: the --expertise arm changed the plant-owned docs/graph/index.md"
    want="library-corpus/maven/lumen-core docs/graph/libraries/lumen-core.md $(sha_of "$P/docs/graph/libraries/lumen-core.md")
library-corpus/platform/cloud-cli docs/graph/libraries/cloud-cli.md $(sha_of "$P/docs/graph/libraries/cloud-cli.md")
skill-corpus/generic-routable docs/graph/skills/generic-routable.md $(sha_of "$P/docs/graph/skills/generic-routable.md")
skill-corpus/maven/lumen-upgrade docs/graph/skills/lumen-upgrade.md $(sha_of "$P/docs/graph/skills/lumen-upgrade.md")
tool-corpus/ops/orbit-form-linter docs/graph/tools/orbit-form-linter.md $(sha_of "$P/docs/graph/tools/orbit-form-linter.md")"
    got="$(expertise_record "$P" 2>&1)" || fail "EXPERTISE_IS_RECORDED_IN_THE_STAMP: the stamp has no readable expertise key: $got"
    [[ "$got" == "$want" ]] || fail "EXPERTISE_IS_RECORDED_IN_THE_STAMP: the record reads
$got
and should read
$want"
    [[ "$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$P/.cypress/seed.json")" == "$V" ]] \
        || fail "PLACED_PAGE_CARRIES_ITS_PROVENANCE: the stamp's version is not the provenance version $V"
    echo "  M16 EXPERTISE_PLACES_ONLY_THE_CONFIRMED_LIST: five confirmed pages placed with provenance, the keyed and the flat skill routable and projected, the plant's graph-lint green with index.md untouched, the record exact — OK"
}

# M17, SPEC-0001 UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING, with the architect's
# condition: a listed id whose destination a different recorded id owns.
case_expertise_refused() {
    local P="$WORK/xp-refused" out rc before bad
    fresh_plant "$P"
    before="$(tree_sig "$P")"
    for bad in library-corpus/maven/lumen-cor legal-corpus/eu/gdpr agent-corpus/roles/tester \
               library-corpus/../legal-corpus/README /etc/passwd skill-corpus/generic-procedure \
               "library-corpus/pypi/swift-cache,library-corpus/container/swift-cache" \
               skill-corpus/maven/test-first library-corpus/npm/index; do
        rc=0; out="$("$ESEED/install.sh" claude-code --expertise "library-corpus/maven/lumen-core,$bad" --project-dir "$P" 2>&1)" || rc=$?
        [[ $rc -ne 0 ]] || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: '$bad' was not refused"
        grep -qF -- "${bad##*,}" <<<"$out" || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: the refusal of '$bad' does not name it: $out"
        grep -q "Traceback" <<<"$out" && fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: '$bad' raised a Python error: $out"
        [[ "$(tree_sig "$P")" == "$before" ]] || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: refusing '$bad' changed the target"
    done
    "$ESEED/install.sh" claude-code --expertise library-corpus/pypi/swift-cache --project-dir "$P" >/dev/null 2>&1 \
        || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: placing library-corpus/pypi/swift-cache failed"
    before="$(tree_sig "$P")"
    rc=0; out="$("$ESEED/install.sh" claude-code --expertise library-corpus/container/swift-cache --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: an id whose destination a recorded id owns was not refused: $out"
    grep -qF "library-corpus/container/swift-cache" <<<"$out" \
        || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: the recorded-destination refusal does not name the id: $out"
    [[ "$(tree_sig "$P")" == "$before" ]] \
        || fail "UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: the recorded-destination refusal changed the plant"
    echo "  M17 UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING: ten bad lists refused by name with the target unchanged — OK"
}

# M18, SPEC-0001 EXPERTISE_SURVIVES_SILENCE and RECORDED_EXPERTISE_PAGE_WITHDRAWN,
# with IDENTICAL_RERUN_IS_INERT, UNKNOWN_STAMP_KEYS_SURVIVE and the audit clause
# of PLACED_PAGE_CARRIES_ITS_PROVENANCE over the refreshed page's backup.
case_expertise_silence() {
    local S="$WORK/xp-silence-seed" P="$WORK/xp-silence" out rc rec baks
    copy_seed "$S"; fresh_plant "$P"
    "$S/install.sh" claude-code --project-dir "$P" \
        --expertise library-corpus/maven/lumen-core,library-corpus/npm/orbit-forms,skill-corpus/maven/lumen-upgrade >/dev/null 2>&1 \
        || fail "EXPERTISE_SURVIVES_SILENCE: the placing install failed"
    python3 - "$P/.cypress/seed.json" <<'PY'
import json, sys
p = sys.argv[1]; d = json.load(open(p, encoding="utf-8")); d["owner_note"] = {"kept": True}
open(p, "w", encoding="utf-8").write(json.dumps(d, indent=2) + "\n")
PY
    rec="$(expertise_record "$P")"
    "$S/install.sh" claude-code --project-dir "$P" >/dev/null 2>&1 || fail "EXPERTISE_SURVIVES_SILENCE: the silent re-run failed"
    baks="$(find "$P" -name '*.bak-*' | sed "s|^$P/||")"
    [[ -z "$baks" ]] || fail "IDENTICAL_RERUN_IS_INERT: the silent re-run made backups: $baks"
    [[ "$(expertise_record "$P")" == "$rec" ]] || fail "EXPERTISE_SURVIVES_SILENCE: the silent re-run changed the record"
    python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); k=list(d); assert d["owner_note"]=={"kept":True} and k[-1]=="owner_note" and k.index("expertise")<k.index("owner_note"), k' \
        "$P/.cypress/seed.json" || fail "UNKNOWN_STAMP_KEYS_SURVIVE: the unknown key did not survive after the expertise key"
    printf '\nA newer layer of the corpus page.\n' >> "$S/library-corpus/npm/orbit-forms.md"
    rc=0; out="$("$S/install.sh" claude-code --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "EXPERTISE_SURVIVES_SILENCE: the re-run over a newer corpus page exited $rc: $out"
    tail -1 "$P/docs/graph/libraries/orbit-forms.md" | grep -q "A newer layer" \
        || fail "EXPERTISE_SURVIVES_SILENCE: the newer corpus page was not placed"
    compgen -G "$P/docs/graph/libraries/orbit-forms.md.bak-*" >/dev/null \
        || fail "EXPERTISE_SURVIVES_SILENCE: the refreshed page left no backup"
    compgen -G "$P/docs/graph/libraries/lumen-core.md.bak-*" >/dev/null \
        && fail "EXPERTISE_SURVIVES_SILENCE: an unchanged page was backed up"
    grep -q "^library-corpus/npm/orbit-forms docs/graph/libraries/orbit-forms.md $(sha_of "$P/docs/graph/libraries/orbit-forms.md")$" \
        <<<"$(expertise_record "$P")" || fail "EXPERTISE_SURVIVES_SILENCE: the refreshed page's recorded hash was not updated"
    rc=0; out="$(python3 "$S/tools/graft-audit.py" "$P" "$S" 2>&1)" || rc=$?
    grep -q "'CORPUS-PLACED': 1" <<<"$out" \
        || fail "PLACED_PAGE_CARRIES_ITS_PROVENANCE: graft-audit does not classify the refreshed page's backup corpus-placed: $out"
    grep -q -e "UNMAPPED backup" -e "knowledge overwrite" <<<"$out" \
        && fail "PLACED_PAGE_CARRIES_ITS_PROVENANCE: graft-audit reads the corpus-placed backup as unmapped or plant knowledge: $out"
    rm "$P/docs/graph/libraries/lumen-core.md"
    rc=0; out="$("$S/install.sh" claude-code --project-dir "$P" 2>&1)" || rc=$?
    [[ -f "$P/docs/graph/libraries/lumen-core.md" ]] || fail "EXPERTISE_SURVIVES_SILENCE: a deleted recorded page was not placed again"
    grep -q "docs/graph/libraries/lumen-core.md" <<<"$out" \
        || fail "EXPERTISE_SURVIVES_SILENCE: the re-placed page is not named in the log: $out"
    rec="$(expertise_record "$P")"
    local page_sig; page_sig="$(sha_of "$P/docs/graph/libraries/orbit-forms.md")"
    rm "$S/library-corpus/npm/orbit-forms.md"
    rc=0; out="$("$S/install.sh" claude-code --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "RECORDED_EXPERTISE_PAGE_WITHDRAWN: a plain install exited $rc after the warning: $out"
    grep -q "WARNING.*library-corpus/npm/orbit-forms" <<<"$out" \
        || fail "RECORDED_EXPERTISE_PAGE_WITHDRAWN: no WARNING names the withdrawn id: $out"
    [[ "$(sha_of "$P/docs/graph/libraries/orbit-forms.md")" == "$page_sig" && "$(expertise_record "$P")" == "$rec" ]] \
        || fail "RECORDED_EXPERTISE_PAGE_WITHDRAWN: the placed page or its record entry changed"
    rm "$P/docs/graph/libraries/orbit-forms.md"
    rc=0; out="$("$S/install.sh" claude-code --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 && ! -e "$P/docs/graph/libraries/orbit-forms.md" && "$(expertise_record "$P")" == "$rec" ]] \
        || fail "RECORDED_EXPERTISE_PAGE_WITHDRAWN: a withdrawn page the plant deleted was not left absent with its entry kept (exit $rc): $out"
    rc=0; out="$("$S/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q "WARNING.*library-corpus/npm/orbit-forms" <<<"$out" \
        || fail "RECORDED_EXPERTISE_PAGE_WITHDRAWN: --check did not name the withdrawn id and exit non-zero (exit $rc): $out"
    echo "  M18 EXPERTISE_SURVIVES_SILENCE: silence refreshes, re-places and keeps the record; a withdrawn page warns and is left — OK"
}

# M19, SPEC-0001 PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED and PLANT_OWNED_PAGE_IS_NEVER_REPLACED
case_expertise_plant_edits() {
    local P="$WORK/xp-edits" out rc rec page=docs/graph/libraries/lumen-core.md sig flag
    fresh_plant "$P"
    "$ESEED/install.sh" claude-code --expertise library-corpus/maven/lumen-core --project-dir "$P" >/dev/null 2>&1 \
        || fail "PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: the placing install failed"
    printf '\nThe plant observed this on its own build.\n' >> "$P/$page"
    sig="$(sha_of "$P/$page")"; rec="$(expertise_record "$P")"
    for flag in "" "--expertise library-corpus/maven/lumen-core"; do
        rc=0; out="$("$ESEED/install.sh" claude-code $flag --project-dir "$P" 2>&1)" || rc=$?
        [[ $rc -eq 0 ]] || fail "PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: the re-run '$flag' exited $rc: $out"
        [[ "$(sha_of "$P/$page")" == "$sig" ]] || fail "PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: the edited page was rewritten ('$flag')"
        compgen -G "$P/$page.bak-*" >/dev/null && fail "PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: a backup was made beside the edited page ('$flag')"
        grep -q "$page.*graft Phase 4" <<<"$out" || fail "PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: no line names $page and graft Phase 4 ('$flag'): $out"
        [[ "$(expertise_record "$P")" == "$rec" ]] || fail "PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: the record entry changed ('$flag')"
    done
    printf '# ripple\n\nThe plant ingested this page itself.\n' > "$P/docs/graph/libraries/ripple.md"
    sig="$(sha_of "$P/docs/graph/libraries/ripple.md")"
    rc=0; out="$("$ESEED/install.sh" claude-code --expertise library-corpus/npm/ripple,library-corpus/npm/orbit-forms --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "PLANT_OWNED_PAGE_IS_NEVER_REPLACED: the install exited $rc: $out"
    [[ "$(sha_of "$P/docs/graph/libraries/ripple.md")" == "$sig" ]] || fail "PLANT_OWNED_PAGE_IS_NEVER_REPLACED: the plant's page was replaced"
    compgen -G "$P/docs/graph/libraries/ripple.md.bak-*" >/dev/null && fail "PLANT_OWNED_PAGE_IS_NEVER_REPLACED: a backup was made beside the plant's page"
    grep -q "docs/graph/libraries/ripple.md.*graft Phase 4" <<<"$out" \
        || fail "PLANT_OWNED_PAGE_IS_NEVER_REPLACED: no line names the plant's page and graft Phase 4: $out"
    rec="$(expertise_record "$P")"
    grep -q "npm/ripple" <<<"$rec" && fail "PLANT_OWNED_PAGE_IS_NEVER_REPLACED: a record entry was written for the plant's page"
    grep -q "^library-corpus/npm/orbit-forms " <<<"$rec" && [[ -f "$P/docs/graph/libraries/orbit-forms.md" ]] \
        || fail "PLANT_OWNED_PAGE_IS_NEVER_REPLACED: the other id in the list was not placed and recorded"
    echo "  M19 PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED: an edited page and a plant-owned page are left, named, unrecorded changes none — OK"
}

# M20, SPEC-0001 EXPERTISE_CHECK_NAMES_MISSING_OR_STALE
case_expertise_check() {
    local S="$WORK/xp-check-seed" P="$WORK/xp-check" N="$WORK/xp-check-none" out rc before
    copy_seed "$S"; fresh_plant "$P"; fresh_plant "$N"
    "$S/install.sh" claude-code --project-dir "$N" >/dev/null 2>&1 || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: the plain install failed"
    rc=0; out="$("$S/install.sh" claude-code --check --project-dir "$N" 2>&1)" || rc=$?
    grep -qi "expertise" <<<"$out" && fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: a plant with no expertise key got an expertise line: $out"
    "$S/install.sh" claude-code --expertise library-corpus/maven/lumen-core,library-corpus/npm/orbit-forms --project-dir "$P" >/dev/null 2>&1 \
        || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: the placing install failed"
    before="$(tree_sig "$P")"
    rc=0; out="$("$S/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] && grep -q "expertise pages are up to date" <<<"$out" \
        || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: a current plant did not pass with the up-to-date line (exit $rc): $out"
    printf '\nA newer layer.\n' >> "$S/library-corpus/maven/lumen-core.md"
    rm "$P/docs/graph/libraries/orbit-forms.md"
    before="$(tree_sig "$P")"
    rc=0; out="$("$S/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: a stale and a missing page passed --check: $out"
    grep -q "docs/graph/libraries/lumen-core.md.*stale" <<<"$out" || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: the stale page is not named: $out"
    grep -q "docs/graph/libraries/orbit-forms.md.*missing" <<<"$out" || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: the missing page is not named: $out"
    [[ "$(tree_sig "$P")" == "$before" ]] || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: --check changed the plant"
    "$S/install.sh" claude-code --project-dir "$P" >/dev/null 2>&1 || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: the refreshing install failed"
    printf '\nA plant edit.\n' >> "$P/docs/graph/libraries/lumen-core.md"
    rc=0; out="$("$S/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: a plant-edited page alone failed --check (exit $rc): $out"
    grep -q "docs/graph/libraries/lumen-core.md.*graft Phase 4" <<<"$out" \
        || fail "EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: the plant-edited page is not named for graft Phase 4: $out"
    echo "  M20 EXPERTISE_CHECK_NAMES_MISSING_OR_STALE: --check names a stale, a missing and an edited page, writing nothing — OK"
}

# M29, SPEC-0001 EXPERTISE_PLACES_A_SKILLS_COMPANION_FOLDER: the seed's own
# Italian corpus skill places its page and companion folder, never its
# `seed_only:` excerpts file, records each file, projects the folder beside the
# harness skill, and each companion file keeps the page's lifecycle.
case_expertise_companion() {
    local S="$WORK/xp-comp-seed" P="$WORK/xp-comp" C="EXPERTISE_PLACES_A_SKILLS_COMPANION_FOLDER"
    local id="skill-corpus/humanizer-corpus-it" d out rc f n
    copy_seed "$S"; fresh_plant "$P"
    cp -R "$ROOT/$id" "$ROOT/$id.md" "$S/skill-corpus/"
    "$S/install.sh" claude-code --expertise "$id" --project-dir "$P" >/dev/null 2>&1 || fail "$C: the placing install failed"
    d="$P/docs/graph/skills/humanizer-corpus-it"
    [[ -f "$d.md" ]] || fail "$C: the page was not placed"
    n=0
    while IFS= read -r f; do
        n=$((n + 1))
        cmp -s "$S/$id/$f" "$d/$f" || fail "$C: companion file $f is not the seed's bytes"
        cmp -s "$S/$id/$f" "$P/.claude/skills/humanizer-corpus-it/humanizer-corpus-it/$f" \
            || fail "$C: companion file $f is not projected under .claude/skills/"
    done < <(cd "$S/$id" && find . -type f ! -path ./assets/training-excerpts.jsonl | sed 's|^\./||' | sort)
    [[ $n -gt 10 ]] || fail "$C: only $n companion files were compared"
    [[ ! -e "$d/assets/training-excerpts.jsonl" ]] || fail "$C: the seed_only excerpts file was placed"
    out="$(python3 - "$P/.cypress/seed.json" <<'PY'
import json, sys
e = json.load(open(sys.argv[1], encoding="utf-8"))["expertise"][0]
paths = [x["path"] for x in e.get("files", [])]
print(len(paths), paths == sorted(paths))
PY
)"
    [[ "$out" == "$n True" ]] || fail "$C: the stamp does not record the $n companion files sorted by path: $out"
    "$S/install.sh" claude-code --project-dir "$P" >/dev/null 2>&1 || fail "$C: the silent re-run failed"
    [[ -z "$(find "$d" "$d.md" -name '*.bak-*')" ]] || fail "$C: a silent re-run backed up a companion file"
    printf '\nUna modifica della pianta.\n' >> "$d/references/verbi.md"
    out="$("$S/install.sh" claude-code --project-dir "$P" 2>&1)" || fail "$C: the re-run over an edit failed: $out"
    grep -q "humanizer-corpus-it/references/verbi.md: the plant edited" <<<"$out" \
        || fail "$C: the plant-edited companion file is not named: $out"
    grep -q "Una modifica della pianta" "$d/references/verbi.md" || fail "$C: the plant edit was overwritten"
    rc=0; out="$("$S/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] && grep -q "references/verbi.md.*graft Phase 4" <<<"$out" \
        || fail "$C: --check does not name the edited companion file for graft Phase 4 (exit $rc): $out"
    echo "  M29 $C: the page, its folder less the seed_only file, the record, the projection and the edit — OK"
}

# M30, SPEC-0001 SEED_SKILL_PLACES_ITS_COMPANION_FOLDER: skills/humanizer
# keeps the English corpus skill's folder at skills/humanizer/humanizer/; every
# install places it beside the node, less its seed_only file, and projects it
# one level down, so the node's humanizer/references/... links resolve.
case_seed_skill_companion() {
    local P="$WORK/seed-companion" C="SEED_SKILL_PLACES_ITS_COMPANION_FOLDER"
    local src="$ROOT/skills/humanizer/humanizer" d f n=0
    plant_base claude-code --copy || fail "$C: the install failed"
    plant_copy "$P"
    d="$P/docs/graph/skills/humanizer"
    while IFS= read -r f; do
        n=$((n + 1))
        cmp -s "$src/$f" "$d/$f" || fail "$C: companion file $f is not the seed's bytes"
        cmp -s "$src/$f" "$P/.claude/skills/humanizer/humanizer/$f" \
            || fail "$C: companion file $f is not projected under .claude/skills/humanizer/humanizer/"
    done < <(cd "$src" && find . -type f ! -path ./assets/training-excerpts.jsonl \
                 ! -name '*.pyc' ! -name .DS_Store | sed 's|^\./||' | sort)
    [[ $n -gt 10 ]] || fail "$C: only $n companion files were compared"
    [[ ! -e "$d/assets/training-excerpts.jsonl" ]] || fail "$C: the seed_only excerpts file was placed"
    grep -q '](humanizer/references/english.md)' "$P/docs/graph/skills/humanizer.md" \
        || fail "$C: the node does not link into its companion folder"
    [[ -f "$d/references/english.md" ]] || fail "$C: the node's link target is missing"
    "$ROOT/install.sh" claude-code --copy --project-dir "$P" >/dev/null 2>&1 || fail "$C: the re-run failed"
    [[ -z "$(find "$d" -name '*.bak-*')" ]] || fail "$C: a re-run backed up a companion file"
    echo "  M30 $C: $n companion files placed and projected, the seed_only file kept in the seed — OK"
}

# M21, SPEC-0001 RETIRED_STAMP_KEYS_NAMED_AND_KEPT: the keys an earlier seed
# wrote into the stamp by hand (`base`, `by`, `grafted`, `name`) are named on
# every install and kept, like every key the installer does not own; a key the
# plant added is carried and not named.
case_retired_stamp_keys() {
    local P="$WORK/stamp-retired" out rc
    plant_base claude-code --copy || fail "RETIRED_STAMP_KEYS_NAMED_AND_KEPT: the first install failed"
    plant_copy "$P"
    python3 - "$P/.cypress/seed.json" <<'PY'
import json, sys
p = sys.argv[1]; d = json.load(open(p, encoding="utf-8"))
d.update({"grafted": "2026-01-02", "base": "6.0.0", "by": "seed", "name": "cypress", "team_note": "ours"})
open(p, "w", encoding="utf-8").write(json.dumps(d, indent=2) + "\n")
PY
    rc=0; out="$("$ROOT/install.sh" claude-code --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "RETIRED_STAMP_KEYS_NAMED_AND_KEPT: the re-install exited $rc: $out"
    grep -q "earlier seed.*base, by, grafted, name" <<<"$out" \
        || fail "RETIRED_STAMP_KEYS_NAMED_AND_KEPT: the retired keys are not named, sorted, in one line: $(grep -i stamp <<<"$out")"
    grep "earlier seed" <<<"$out" | grep -q team_note \
        && fail "RETIRED_STAMP_KEYS_NAMED_AND_KEPT: the plant's own key was named as retired"
    python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); sys.exit(not all(k in d for k in ("grafted","base","by","name","team_note")))' \
        "$P/.cypress/seed.json" || fail "RETIRED_STAMP_KEYS_NAMED_AND_KEPT: a key was dropped from the stamp"
    echo "  M21 RETIRED_STAMP_KEYS_NAMED_AND_KEPT: four keys an earlier seed wrote are named and kept, the plant's key carried unnamed — OK"
}

# M22, SPEC-0001 ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES: on Claude Code,
# .claude/agents/<role>.md is the charter followed by the body of each node its
# `always_loads:` names, under "## Always loaded: <id>", frontmatter stripped,
# each exactly once; a charter that names none is placed byte for byte; a
# composed file edited by hand is stale to --check.
case_agents_compose() {
    local P="$WORK/agents-compose" out rc
    plant_base claude-code --copy || fail "ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES: the install failed"
    plant_copy "$P"
    python3 - "$P" <<'PY' || fail "ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES: composition wrong (above)"
import re, sys
from pathlib import Path
p = Path(sys.argv[1]); g = p / "docs/graph"
want = ["method.engineering-posture", "method.design-posture", "method.contract-posture",
        "method.minimum-sufficient-work", "skill.holistic-editing", "method.security-controls"]
home = {}
for f in list((g / "method").glob("*.md")) + list((g / "skills").glob("*.md")):
    m = re.search(r"^id: (\S+)$", f.read_text(), re.M)
    if m:
        home[m.group(1)] = f.read_text()
charter = (g / "agents/02-implementer.md").read_text()
comp = (p / ".claude/agents/02-implementer.md").read_text()
if not comp.startswith(charter.rstrip("\n")):
    sys.exit("  the composed implementer does not begin with its charter")
for i in want:
    if len(re.findall(rf"^## Always loaded: {re.escape(i)}( \(sections [0-9, ]+\))?$", comp, re.M)) != 1:
        sys.exit(f"  {i}: heading not present exactly once")
    if f"\nid: {i}\n" in comp:
        sys.exit(f"  {i}: its frontmatter reached the agent file")
whole = home["method.minimum-sufficient-work"].split("\n---\n", 1)[1].split("\n## Neighbours", 1)[0].strip("\n")
if comp.count(whole) != 1:
    sys.exit("  method.minimum-sufficient-work: body (without Neighbours) not present exactly once")
if (p / ".claude/agents/11-pentest.md").read_bytes() != (g / "agents/11-pentest.md").read_bytes():
    sys.exit("  a charter with no always_loads was not placed byte for byte")
PY
    printf '\nhand edit\n' >> "$P/.claude/agents/02-implementer.md"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q "claude-code agents are STALE: 02-implementer.md" <<<"$out" \
        || fail "ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES: a hand-edited composed agent is not stale to --check (rc $rc): $out"
    echo "  M22 ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES: the implementer carries each always-loaded body once, no frontmatter; pentest placed as is; drift is stale to --check — OK"
}

# M23, SPEC-0005 AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: a node an
# `always_loads:` names, edited in the plant (a graft kept or merged it), makes
# the composed agent stale; the STALE line names `--recompose-agents`, which
# rewrites .claude/agents/ from the nodes on disk and nothing else.
case_agents_recompose() {
    local P="$WORK/agents-recompose" out rc before after
    plant_base claude-code --copy || fail "AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: the install failed"
    plant_copy "$P"
    python3 - "$P/docs/graph/method/engineering-posture.md" <<'PY'
import sys
f = sys.argv[1]; t = open(f).read()
open(f, "w").write(t.replace("\n## Neighbours\n", "\nA plant posture rule the graft kept.\n\n## Neighbours\n", 1))
PY
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q "claude-code agents are STALE: .*02-implementer.md.*install.sh claude-code --recompose-agents" <<<"$out" \
        || fail "AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: the STALE line does not name --recompose-agents (rc $rc): $out"
    before="$(cd "$P" && find . -path ./.claude/agents -prune -o -type f -print | sort | xargs "${SHA256[@]}" | "${SHA256[@]}")"
    rc=0; out="$("$ROOT/install.sh" claude-code --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: --recompose-agents exited $rc: $out"
    after="$(cd "$P" && find . -path ./.claude/agents -prune -o -type f -print | sort | xargs "${SHA256[@]}" | "${SHA256[@]}")"
    [[ "$before" == "$after" ]] \
        || fail "AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: --recompose-agents wrote outside .claude/agents/"
    grep -q '^A plant posture rule the graft kept\.$' "$P/.claude/agents/02-implementer.md" \
        || fail "AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: the implementer was not recomposed from the edited node"
    out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || true
    grep -q "claude-code agents up to date." <<<"$out" \
        || fail "AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: the recomposed agents are still stale: $out"
    echo "  M23 AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK: an edited always-loaded node is stale, the STALE line names --recompose-agents, which recomposes .claude/agents/ alone — OK"
}

# M24, SPEC-0005 MAIN_SESSION_PLAYS_THE_ORCHESTRATOR: the Claude Code main
# session is no subagent, so .claude/agents/00-orchestrator.md never reaches it.
# The install places the orchestrator's composition as the project output style
# (keep-coding-instructions: true keeps Claude Code's own prompt; CLAUDE.md
# still loads) and settings.json selects it; a hand edit is stale to --check.
case_orchestrator_style() {
    local P="$WORK/orchestrator-style" out rc
    plant_base claude-code --copy || fail "MAIN_SESSION_PLAYS_THE_ORCHESTRATOR: the install failed"
    plant_copy "$P"
    python3 - "$P" <<'PY' || fail "MAIN_SESSION_PLAYS_THE_ORCHESTRATOR: output style wrong (above)"
import json, re, sys
from pathlib import Path
p = Path(sys.argv[1])
st = p / ".claude/output-styles/orchestrator.md"
if json.loads((p / ".claude/settings.json").read_text()).get("outputStyle") != "orchestrator":
    sys.exit("  settings.json does not select the orchestrator output style")
if not st.is_file():
    sys.exit("  no .claude/output-styles/orchestrator.md")
text = st.read_text()
head, body = text.split("\n---\n", 1)
if "\nkeep-coding-instructions: true" not in head or "\nname: orchestrator" not in head:
    sys.exit("  the style header lacks name: orchestrator or keep-coding-instructions: true")
charter = (p / "docs/graph/agents/00-orchestrator.md").read_text().split("\n---\n", 1)[1].strip("\n")
if not body.lstrip("\n").startswith(charter):
    sys.exit("  the style body does not begin with the charter body")
ids = re.search(r"^always_loads:\n((?:  - .*\n)+)", (p / "docs/graph/agents/00-orchestrator.md").read_text(), re.M).group(1)
for i in re.findall(r"- (\S+)", ids):
    node, _, sel = i.partition("#")
    head = f"## Always loaded: {node}" + (f" (sections {sel})" if sel else "") + "\n"
    if body.count(head) != 1:
        sys.exit(f"  {i}: not composed exactly once")
if "routing_triggers:" in body:
    sys.exit("  the charter frontmatter reached the style")
PY
    printf '\nhand edit\n' >> "$P/.claude/output-styles/orchestrator.md"
    rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q "STALE: .*output-styles/orchestrator.md" <<<"$out" \
        || fail "MAIN_SESSION_PLAYS_THE_ORCHESTRATOR: a hand-edited output style is not stale to --check (rc $rc): $out"
    "$ROOT/install.sh" claude-code --recompose-agents --project-dir "$P" >/dev/null 2>&1 \
        && ! grep -q '^hand edit$' "$P/.claude/output-styles/orchestrator.md" \
        || fail "MAIN_SESSION_PLAYS_THE_ORCHESTRATOR: --recompose-agents did not rewrite the output style"
    echo "  M24 MAIN_SESSION_PLAYS_THE_ORCHESTRATOR: settings select the orchestrator output style, which carries the charter and its always-loaded bodies; drift is stale to --check and recomposed — OK"
}

# M25, SPEC-0005 ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS: an
# `always_loads:` entry `<id>#<n>,<n>` composes only those numbered sections;
# every composed node drops its Neighbours section and each section marked
# reference-only; a section number the node lacks stops the install.
case_agents_sections() {
    local P="$WORK/agents-sections" out rc
    plant_base claude-code --copy || fail "ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS: the install failed"
    plant_copy "$P"
    python3 - "$P/docs/graph/agents/04-tester.md" <<'PY'
import re, sys
f = sys.argv[1]; t = open(f).read()
t = re.sub(r"(?m)^  - method\.engineering-posture.*$", "  - method.engineering-posture#1,4", t, count=1)
open(f, "w").write(t)
PY
    rc=0; out="$("$ROOT/install.sh" claude-code --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS: recompose failed (rc $rc): $out"
    python3 - "$P" <<'PY' || fail "ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS: composition wrong (above)"
import sys
from pathlib import Path
comp = (Path(sys.argv[1]) / ".claude/agents/04-tester.md").read_text()
if "## Always loaded: method.engineering-posture (sections 1, 4)\n" not in comp:
    sys.exit("  the selected heading is missing")
for want in ("## 1. Specs are the contract", "## 4. Load the minimum context"):
    if comp.count(want) != 1:
        sys.exit(f"  {want!r} not composed once")
if "## 2. Tests authorize code" in comp or "## 12. Make side effects visible" in comp:
    sys.exit("  an unselected section was composed")
if "\n## Neighbours\n" in comp:
    sys.exit("  a Neighbours section was composed")
if "\n## Reference files\n" in comp:
    sys.exit("  a reference-only section was composed")
PY
    sed -i.orig 's/^  - method\.engineering-posture#1,4$/  - method.engineering-posture#1,99/' "$P/docs/graph/agents/04-tester.md"
    rc=0; out="$("$ROOT/install.sh" claude-code --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q "method.engineering-posture has no section 99" <<<"$out" \
        || fail "ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS: an unknown section did not stop the install (rc $rc): $out"
    echo "  M25 ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS: a selector composes only its sections, Neighbours and reference-only sections drop, an unknown section stops the install — OK"
}

# M26, SPEC-0001 LEAD_CACHE_TTL_IS_PLACED_ONLY_ON_OPT_IN: the default install
# writes no prompt-cache setting; `--prompt-cache-ttl 1h` writes
# `"promptCacheTtl": "1h"` into .claude/settings.json and records it in the
# stamp, a silent re-run keeps it, `default` removes it, another value is
# refused before writing, and --check is clean in every state.
case_prompt_cache_ttl() {
    local P="$WORK/prompt-cache-ttl" out rc why="LEAD_CACHE_TTL_IS_PLACED_ONLY_ON_OPT_IN"
    plant_base claude-code --copy || fail "$why: the install failed"
    plant_copy "$P"
    ttl() { python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get(sys.argv[2], "absent"))' "$P/$1" "$2"; }
    chk() { rc=0; out="$("$ROOT/install.sh" claude-code --check --project-dir "$P" 2>&1)" || rc=$?
            [[ $rc -eq 0 ]] || fail "$why: --check is not clean $1 (rc $rc): $out"; }
    [[ "$(ttl .claude/settings.json promptCacheTtl)" == absent ]] || fail "$why: the default install wrote promptCacheTtl"
    chk "after the default install"
    "$ROOT/install.sh" claude-code --project-dir "$P" --copy --prompt-cache-ttl 1h >/dev/null 2>&1 \
        || fail "$why: --prompt-cache-ttl 1h failed"
    [[ "$(ttl .claude/settings.json promptCacheTtl)" == 1h ]] || fail "$why: the opt-in did not write promptCacheTtl 1h"
    [[ "$(ttl .cypress/seed.json prompt_cache_ttl)" == 1h ]] || fail "$why: the stamp does not record prompt_cache_ttl"
    python3 -c 'import json,sys; sys.exit(not json.load(open(sys.argv[1]))["hooks"])' "$P/.claude/settings.json" \
        || fail "$why: the opt-in lost the hooks"
    chk "with the opt-in"
    "$ROOT/install.sh" claude-code --project-dir "$P" --copy >/dev/null 2>&1 || fail "$why: the silent re-run failed"
    [[ "$(ttl .claude/settings.json promptCacheTtl)" == 1h ]] || fail "$why: a silent re-run dropped the opt-in"
    "$ROOT/install.sh" claude-code --project-dir "$P" --copy --prompt-cache-ttl default >/dev/null 2>&1 \
        || fail "$why: --prompt-cache-ttl default failed"
    [[ "$(ttl .claude/settings.json promptCacheTtl)" == absent && "$(ttl .cypress/seed.json prompt_cache_ttl)" == absent ]] \
        || fail "$why: default left the setting or the stamp key"
    chk "after default"
    rc=0; out="$("$ROOT/install.sh" claude-code --project-dir "$P" --copy --prompt-cache-ttl 2h 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q -- '--prompt-cache-ttl must be 1h or default' <<<"$out" \
        || fail "$why: an invalid value was not refused (rc $rc): $out"
    echo "  M26 LEAD_CACHE_TTL_IS_PLACED_ONLY_ON_OPT_IN: the default writes no setting; 1h writes and records it, a silent re-run keeps it, default removes it, 2h is refused; --check clean throughout — OK"
}

# --- role adaptations (SPEC-0001) ------------------------------------------
# A synthetic plant: claude-code and opencode, plus a plant-authored expert
# (agent.ledger-expert) composed once so the pre-adaptation projections exist.
RA_HOSTS="claude-code opencode"
ra_plant() {  # ra_plant DIR: the install, the plant expert, recomposed; DIR.s0 keeps its projections
    plant_base $RA_HOSTS --copy || fail "role adaptation: the install failed"
    plant_copy "$1"
    cat > "$1/docs/graph/agents/ledger-expert.md" <<'MD'
---
name: ledger-expert
description: Synthetic plant-authored specialist for the ledger fixture. Use to review ledger reconciliation changes in this synthetic plant.
tools: [Read, Glob, Grep]
model: sonnet
effort: medium
routing_triggers:
  - "review the synthetic ledger reconciliation"
can_delegate: false
id: agent.ledger-expert
tier: 2
kind: agent
origin: project
title: ledger-expert, a synthetic plant-authored specialist
owns:
  - ledger-expert.charter
requires:
prevents: Ledger reconciliation reviewed by a generalist in this synthetic plant.
load_when:
  - "synthetic ledger reconciliation review"
est_tokens: 200
---

You are the synthetic ledger expert. You read the ledger fixture and report what does not reconcile.
MD
    printf -- '- agent.ledger-expert\n' >> "$1/docs/graph/index.md"
    ra_recompose "$1" >/dev/null || fail "role adaptation: the plant expert did not compose"
    ra_save "$1" "$1.s0"
}
ra_recompose() { "$ROOT/install.sh" $RA_HOSTS --recompose-agents --project-dir "$1" 2>&1; }
ra_save() {  # ra_save PLANT DEST: a copy of the Claude and opencode projections, backups left out
    rm -rf "$2"; mkdir -p "$2/.claude" "$2/.opencode/agents"
    cp -R "$1/.claude/agents" "$1/.claude/output-styles" "$2/.claude/"
    cp "$1"/.opencode/agents/*.md "$2/.opencode/agents/"
    find "$2" -name '*.bak-*' -exec rm -f {} +
}
ra_node() {  # ra_node PLANT NAME ADAPTS TEXT [frontmatter line...]: a synthetic adaptation, listed in index.md
    local P="$1" name="$2" adapts="$3" text="$4"; shift 4
    { printf -- '---\nid: method.%s\ntier: 2\nkind: method\norigin: project\nformat: cypress.role-adaptation/1\n' "$name"
      [[ -n "$adapts" ]] && printf 'adapts: %s\n' "$adapts"
      for l in "$@"; do printf '%s\n' "$l"; done
      printf 'title: a synthetic role adaptation\nowns:\n  - %s.role-delta\nrequires:\n' "$name"
      printf 'load_when:\n  - "synthetic %s"\nest_tokens: 50\n---\n\n%s\n' "$name" "$text"
    } > "$P/docs/graph/method/$name.md"
    grep -qx -- "- method.$name" "$P/docs/graph/index.md" || printf -- '- method.%s\n' "$name" >> "$P/docs/graph/index.md"
}
ra_retire() {  # ra_retire PLANT NAME: the node and its index row go
    rm -f "$1/docs/graph/method/$2.md"
    grep -vx -- "- method.$2" "$1/docs/graph/index.md" > "$1/idx.tmp"; mv "$1/idx.tmp" "$1/docs/graph/index.md"
}
ra_baks() { find "$1/.claude" "$1/.opencode" -name '*.bak-*' | wc -l | tr -d ' '; }
# ra_expect PLANT BASE ROLE=NODE...: each projection of each ROLE equals its BASE
# copy followed by exactly one "## Plant adaptation of agent.ROLE (method.NODE)"
# section carrying the node body; every other projection equals its BASE copy
# byte for byte (the identity, tools, model and delegation lines included).
ra_expect() {
    python3 - "$@" <<'PY'
import os, re, sys
from pathlib import Path
p, base, binds = Path(sys.argv[1]), Path(sys.argv[2]), dict(a.split("=") for a in sys.argv[3:])
g = p / "docs/graph"
def charters():
    for f in sorted((g / "agents").glob("*.md")):
        if f.name.startswith("_"):
            continue
        t = f.read_text()
        name = re.search(r"^name: (\S+)$", t, re.M).group(1)
        yield f.name, name, re.search(r"^id: (\S+)$", t, re.M).group(1)
want = {}
for fname, name, aid in charters():
    files = [f".claude/agents/{fname}", f".opencode/agents/{name}.md"]
    if name == "orchestrator":
        files.append(".claude/output-styles/orchestrator.md")
    for rel in files:
        old = (base / rel).read_text() if (base / rel).exists() else None
        if name in binds:
            nid = f"method.{binds[name]}"
            body = (g / "method" / f"{binds[name]}.md").read_text().split("\n---\n", 1)[1].strip("\n")
            if old is None:   # a Claude charter with no always_loads was placed as is
                old = (g / "agents" / fname).read_text()
            want[rel] = old.rstrip("\n") + f"\n\n## Plant adaptation of {aid} ({nid})\n\n{body}\n"
        elif old is not None:
            want[rel] = old
bad = []
for rel, text in want.items():
    got = (p / rel).read_text() if (p / rel).exists() else None
    if got != text:
        bad.append(rel)
heads = {}
for rel in want:
    t = (p / rel).read_text() if (p / rel).exists() else ""
    for h in re.findall(r"^## Plant adaptation of .*$", t, re.M):
        heads.setdefault(h, []).append(rel)
for h, rels in heads.items():
    if not any(h.endswith(f"(method.{n})") for n in binds.values()):
        bad.append(f"{h} in {rels}")
if bad:
    sys.exit("  projections not as composed: " + ", ".join(bad))
PY
}

# M33 ROLE_ADAPTATION_IS_COMPOSED_ONCE, ROLE_PROJECTION_STALENESS_IS_NAMED and
# ROLE_ADAPTATION_RETIREMENT_RESTORES_THE_PROJECTION: adaptations of the
# implementer (always_loads), the orchestrator (output style), pentest (no
# always_loads) and a plant-authored expert each append one section to that
# role's Claude and opencode projections and touch no other; each add, edit,
# rebind and delete is stale to --check, named with its node; a recompose
# clears it and a second makes no backup; retiring them all restores the
# pre-adaptation projections byte for byte.
case_role_adaptation_compose() {
    local P="$WORK/ra-compose" out rc n
    ra_plant "$P"
    chk_stale() {  # chk_stale WHY NEEDLE...
        local why="$1"; shift
        rc=0; out="$("$ROOT/install.sh" $RA_HOSTS --check --project-dir "$P" 2>&1)" || rc=$?
        [[ $rc -ne 0 ]] || fail "ROLE_PROJECTION_STALENESS_IS_NAMED: $why is not stale to --check: $out"
        for n in "$@"; do grep -qF -- "$n" <<<"$out" || fail "ROLE_PROJECTION_STALENESS_IS_NAMED: $why: --check does not name '$n': $out"; done
        grep -q "a session already running keeps the prompt it loaded" <<<"$out" \
            || fail "ROLE_PROJECTION_STALENESS_IS_NAMED: $why: the activation boundary is not named: $out"
    }
    chk_fresh() {
        rc=0; out="$("$ROOT/install.sh" $RA_HOSTS --check --project-dir "$P" 2>&1)" || rc=$?
        grep -q "claude-code agents up to date." <<<"$out" && grep -q "opencode projections up to date." <<<"$out" \
            || fail "ROLE_PROJECTION_STALENESS_IS_NAMED: $1: still stale after --recompose-agents: $out"
    }
    recompose_once() {  # a recompose, then a second that backs nothing up
        out="$(ra_recompose "$P")" || fail "$1: --recompose-agents failed: $out"
        n="$(ra_baks "$P")"
        out="$(ra_recompose "$P")" || fail "$1: the second --recompose-agents failed: $out"
        [[ "$(ra_baks "$P")" == "$n" ]] || fail "ROLE_PROJECTION_STALENESS_IS_NAMED: $1: a second --recompose-agents made a backup"
    }
    ra_node "$P" implementer-delta agent.implementer "Synthetic delta: the implementer names the quokka ledger in each handback."
    ra_node "$P" orchestrator-delta agent.orchestrator "Synthetic delta: the orchestrator asks for the marigold ledger before routing."
    ra_node "$P" pentest-delta agent.pentest "Synthetic delta: the pentest scope names the heron fixture."
    ra_node "$P" ledger-delta agent.ledger-expert "Synthetic delta: the ledger expert reconciles the walrus column first."
    chk_stale "an added adaptation" "02-implementer.md (adaptation docs/graph/method/implementer-delta.md)" \
        "11-pentest.md (adaptation docs/graph/method/pentest-delta.md)" \
        "ledger-expert.md (adaptation docs/graph/method/ledger-delta.md)" \
        ".claude/output-styles/orchestrator.md (adaptation docs/graph/method/orchestrator-delta.md)" \
        "orchestrator.md (adaptation docs/graph/method/orchestrator-delta.md)" \
        "implementer.md (adaptation docs/graph/method/implementer-delta.md)"
    recompose_once "ROLE_ADAPTATION_IS_COMPOSED_ONCE"
    ra_expect "$P" "$P.s0" implementer=implementer-delta orchestrator=orchestrator-delta \
        pentest=pentest-delta ledger-expert=ledger-delta || fail "ROLE_ADAPTATION_IS_COMPOSED_ONCE (above)"
    chk_fresh "added"
    ra_node "$P" pentest-delta agent.pentest "Synthetic delta, edited: the pentest scope names the egret fixture."
    chk_stale "an edited adaptation" "11-pentest.md (adaptation docs/graph/method/pentest-delta.md)"
    recompose_once "edited"; chk_fresh "edited"
    grep -q "egret fixture" "$P/.claude/agents/11-pentest.md" || fail "ROLE_PROJECTION_STALENESS_IS_NAMED: the edit was not recomposed"
    ra_node "$P" implementer-delta agent.tester "Synthetic delta: the implementer names the quokka ledger in each handback."
    chk_stale "a rebound adaptation" "04-tester.md (adaptation docs/graph/method/implementer-delta.md)" "02-implementer.md"
    recompose_once "rebound"; chk_fresh "rebound"
    ra_expect "$P" "$P.s0" tester=implementer-delta orchestrator=orchestrator-delta \
        pentest=pentest-delta ledger-expert=ledger-delta || fail "ROLE_ADAPTATION_IS_COMPOSED_ONCE: rebind (above)"
    for n in implementer-delta orchestrator-delta pentest-delta ledger-delta; do ra_retire "$P" "$n"; done
    chk_stale "a deleted adaptation" "04-tester.md" "11-pentest.md" "ledger-expert.md" ".claude/output-styles/orchestrator.md"
    recompose_once "retired"; chk_fresh "retired"
    ra_save "$P" "$P.after"
    diff -r "$P.s0" "$P.after" >/dev/null \
        || fail "ROLE_ADAPTATION_RETIREMENT_RESTORES_THE_PROJECTION: the retired projections differ from the pre-adaptation ones: $(diff -rq "$P.s0" "$P.after")"
    echo "  M33 ROLE_ADAPTATION_IS_COMPOSED_ONCE / ROLE_PROJECTION_STALENESS_IS_NAMED / ROLE_ADAPTATION_RETIREMENT_RESTORES_THE_PROJECTION: four adapted roles (always_loads, orchestrator, none, plant expert) gain one section on both hosts and nothing else moves; add, edit, rebind and delete are stale and named; recompose is idempotent; retirement restores the projections byte for byte — OK"
}

# M34 ROLE_ADAPTATION_IS_COMPOSED_ONCE, two plants: one base role, two plants'
# different deltas; each plant's projection carries its own delta only.
case_role_adaptation_two_plants() {
    local A="$WORK/ra-plant-a" B="$WORK/ra-plant-b"
    ra_plant "$A"; ra_plant "$B"
    ra_node "$A" implementer-delta agent.implementer "Synthetic delta A: the implementer cites the osprey fixture."
    ra_node "$B" implementer-delta agent.implementer "Synthetic delta B: the implementer cites the bittern fixture."
    ra_recompose "$A" >/dev/null && ra_recompose "$B" >/dev/null || fail "ROLE_ADAPTATION_IS_COMPOSED_ONCE: two plants: recompose failed"
    ra_expect "$A" "$A.s0" implementer=implementer-delta && ra_expect "$B" "$B.s0" implementer=implementer-delta \
        || fail "ROLE_ADAPTATION_IS_COMPOSED_ONCE: two plants (above)"
    ! grep -rq "bittern" "$A/.claude" "$A/.opencode" && ! grep -rq "osprey" "$B/.claude" "$B/.opencode" \
        || fail "ROLE_ADAPTATION_IS_COMPOSED_ONCE: one plant's delta reached the other"
    echo "  M34 ROLE_ADAPTATION_IS_COMPOSED_ONCE: two plants adapt one base role with different deltas, each composes its own — OK"
}

# M35 ROLE_ADAPTATION_BINDING_IS_VALIDATED: each invalid state is a named
# failure of --recompose-agents (both hosts) and of a plain install, and the
# plant is byte-identical afterwards, backups included.
case_role_adaptation_invalid() {
    local P="$WORK/ra-invalid" out rc label needle sig why="ROLE_ADAPTATION_BINDING_IS_VALIDATED"
    ra_plant "$P"
    sig_of() { ( cd "$P" && find . | LC_ALL=C sort; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 "${SHA256[@]}" ) | "${SHA256[@]}"; }
    reset() { rm -f "$P"/docs/graph/method/ra-*.md; cp "$P.s0.idx" "$P/docs/graph/index.md"; cp "$P.s0.charter" "$P/docs/graph/agents/02-implementer.md"; cp "$P.s0.reviewer" "$P/docs/graph/agents/03-reviewer.md"; }
    cp "$P/docs/graph/index.md" "$P.s0.idx"; cp "$P/docs/graph/agents/02-implementer.md" "$P.s0.charter"; cp "$P/docs/graph/agents/03-reviewer.md" "$P.s0.reviewer"
    while IFS='|' read -r label needle; do
        reset
        case "$label" in
            "unknown role") ra_node "$P" ra-x agent.nobody "Synthetic delta." ;;
            "malformed metadata") ra_node "$P" ra-x "" "Synthetic delta." ;;
            "list format") ra_node "$P" ra-x "" "Synthetic delta."
                sed -i.o 's|^format: .*|format: [cypress.role-adaptation/1]|' "$P/docs/graph/method/ra-x.md"; rm -f "$P/docs/graph/method/ra-x.md.o" ;;
            "duplicate binding") ra_node "$P" ra-x agent.implementer "Synthetic delta one."
                ra_node "$P" ra-y agent.implementer "Synthetic delta two." ;;
            "missing target") ra_node "$P" ra-x "''" "Synthetic delta." ;;
            "prohibited field") ra_node "$P" ra-x agent.implementer "Synthetic delta." "model: opus" ;;
            "repeated adapts") ra_node "$P" ra-x agent.implementer "Synthetic delta." "adapts: agent.reviewer" ;;
            "repeated adapts reversed") ra_node "$P" ra-x agent.reviewer "Synthetic delta." "adapts: agent.implementer" ;;
            "repeated identical adapts") ra_node "$P" ra-x agent.implementer "Synthetic delta." "adapts: agent.implementer" ;;
            "role format then ordinary") ra_node "$P" ra-x "" "Synthetic delta." "format: ordinary" ;;
            "competing owner of the target") ra_node "$P" ra-x agent.implementer "Synthetic delta."
                sed -i.o 's|^id: agent.reviewer|id: agent.implementer|' "$P/docs/graph/agents/03-reviewer.md"; rm -f "$P/docs/graph/agents/03-reviewer.md.o" ;;
            "reference-only body") ra_node "$P" ra-x agent.implementer "## Neighbours

- method.tiers" ;;
            "incoming requires") ra_node "$P" ra-x agent.tester "Synthetic delta."
                python3 - "$P/docs/graph/agents/02-implementer.md" <<'PY'
import re, sys
f = sys.argv[1]; t = open(f).read()
open(f, "w").write(re.sub(r"(?m)^always_loads:\n", "always_loads:\n  - method.ra-x#1\n", t, count=1))
PY
            ;;
        esac
        sig="$(sig_of)"
        for host in claude-code opencode; do
            rc=0; out="$("$ROOT/install.sh" $host --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
            [[ $rc -ne 0 ]] && grep -qF -- "$needle" <<<"$out" && grep -q "unchanged" <<<"$out" \
                || fail "$why: $label: $host --recompose-agents (rc $rc) does not name '$needle': $out"
            [[ "$(sig_of)" == "$sig" ]] || fail "$why: $label: $host --recompose-agents wrote into the plant"
        done
        rc=0; out="$("$ROOT/install.sh" $RA_HOSTS --project-dir "$P" --copy 2>&1)" || rc=$?
        [[ $rc -eq 1 ]] && grep -qF -- "$needle" <<<"$out" && grep -q "Nothing has been written" <<<"$out" \
            || fail "$why: $label: a plain install (rc $rc) does not stop on '$needle': $out"
        [[ "$(sig_of)" == "$sig" ]] || fail "$why: $label: a plain install wrote into the plant (backups included)"
    done <<'ROWS'
unknown role|names no agent node
malformed metadata|but no `adapts: <agent id>`
list format|format is a list
duplicate binding|adapted by 2 nodes
missing target|`adapts` is one agent id
prohibited field|`model` is an agent or lifecycle field
repeated adapts|`adapts` is written 2 times (line 7: agent.implementer; line 8: agent.reviewer)
repeated adapts reversed|`adapts` is written 2 times (line 7: agent.reviewer; line 8: agent.implementer)
repeated identical adapts|`adapts` is written 2 times
role format then ordinary|`format` is written 2 times
competing owner of the target|has 2 competing owners (docs/graph/agents/02-implementer.md, docs/graph/agents/03-reviewer.md)
reference-only body|the body renders to no instruction
incoming requires|`always_loads` names 'method.ra-x#1', a role adaptation
ROWS
    reset
    out="$("$ROOT/install.sh" $RA_HOSTS --check --project-dir "$P" 2>&1)" || true
    grep -q "claude-code agents up to date." <<<"$out" || fail "$why: the plant is not clean after the invalid states: $out"
    echo "  M35 ROLE_ADAPTATION_BINDING_IS_VALIDATED: unknown role, malformed and list-valued format, duplicate binding, a repeated adapts or format, a competing owner of the target id, a reference-only body, empty target, a prohibited field and an incoming always_loads each stop --recompose-agents and a plain install by name, and the plant is byte-identical — OK"
}

# M36 ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS: the plant's own
# docs/graph/agent_compose.py inspects and composes with the seed checkout off
# every path and writes nothing (no __pycache__); --text is the body the Claude
# projection carries; an unknown role is a usage error (2) even when an
# adaptation is invalid, and an invalid adaptation is 1.
case_role_composer_placed() {
    local P="$WORK/ra-composer" Q="$WORK/ra-composer-moved" before after out rc why="ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS"
    ra_plant "$P"
    cmp -s "$P/docs/graph/agent_compose.py" "$ROOT/tools/agent_compose.py" || fail "$why: docs/graph/agent_compose.py is not the seed's composer"
    ra_node "$P" implementer-delta agent.implementer "Synthetic delta: the implementer names the quokka ledger in each handback."
    ra_recompose "$P" >/dev/null || fail "$why: recompose failed"
    mv "$P" "$Q"
    listing() { ( cd "$Q" && find . | LC_ALL=C sort; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 "${SHA256[@]}" ); }
    before="$(listing)"
    out="$(cd "$Q" && env -i PATH="$PATH" HOME="$Q" python3 -I docs/graph/agent_compose.py --role implementer --inspect)" \
        || fail "$why: --inspect failed from the plant"
    grep -q "^adaptation: method.implementer-delta | docs/graph/method/implementer-delta.md" <<<"$out" \
        && grep -q "^base: docs/graph/agents/02-implementer.md" <<<"$out" || fail "$why: --inspect report: $out"
    out="$(cd "$Q" && env -i PATH="$PATH" HOME="$Q" python3 -I docs/graph/agent_compose.py --role agent.implementer --text)" \
        || fail "$why: --text failed from the plant"
    python3 - "$Q/.claude/agents/02-implementer.md" "$out" <<'PY' || fail "$why: --text is not the body the Claude projection carries"
import sys
proj, text = open(sys.argv[1]).read(), sys.argv[2]
assert proj.endswith("\n---\n\n" + text.strip("\n") + "\n") or proj.endswith("\n---\n" + text.strip("\n") + "\n"), "mismatch"
PY
    (cd "$Q" && python3 docs/graph/graph-lint.py >/dev/null 2>&1) || fail "$why: graph-lint rejects a valid adaptation in the plant"
    after="$(listing)"
    [[ "$before" == "$after" ]] || fail "$why: inspection wrote into the plant: $(diff <(echo "$before") <(echo "$after") || true)"
    [[ -z "$(find "$Q" -name __pycache__)" ]] || fail "$why: a __pycache__ was written"
    sed -i.o 's|^format: .*|format: cypress.role-adaptation/2|' "$Q/docs/graph/method/implementer-delta.md"; rm -f "$Q/docs/graph/method/implementer-delta.md.o"
    rc=0; out="$(cd "$Q" && python3 docs/graph/agent_compose.py --role implementer --text 2>/dev/null)" || rc=$?
    [[ $rc -eq 1 && -z "$out" ]] || fail "$why: an invalid adaptation: --text rc $rc, stdout '$out'"
    rc=0; (cd "$Q" && python3 docs/graph/agent_compose.py --role implementer --inspect >/dev/null 2>&1) || rc=$?
    [[ $rc -eq 1 ]] || fail "$why: an invalid adaptation: --inspect rc $rc"
    for mode in --text --inspect; do
        rc=0; (cd "$Q" && python3 docs/graph/agent_compose.py --role nosuch $mode >/dev/null 2>&1) || rc=$?
        [[ $rc -eq 2 ]] || fail "$why: an unknown role beside an invalid adaptation: $mode rc $rc, want 2"
    done
    echo "  M36 ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS: docs/graph/agent_compose.py inspects and composes from the plant alone, writes nothing, matches the Claude projection; invalid is 1, an unknown role 2 — OK"
}

# --- one-case subcommand, run by the parallel dispatcher ---------------------
# RECOMPOSE_VALIDATES_EVERY_HOST_FIRST: a combined --recompose-agents renders and
# validates every selected host before it places any, so a model map the opencode
# render refuses leaves Claude Code's files, styles, skills and backups untouched
# in either argument order, a single-host request does not read an unrequested
# host's map, the repair converges with both recipients carrying the rule once,
# and a failure after validation (a controlled write fault) names what was
# written and what the retry finishes.
case_recompose_validates_hosts_first() {
    local P="$WORK/rc-first" out rc sig order why="RECOMPOSE_VALIDATES_EVERY_HOST_FIRST" n
    ra_plant "$P"
    ra_node "$P" ra-t agent.tester "Report the synthetic marker QUOKKA-RC before finishing."
    sig_of() { ( cd "$P" && find . | LC_ALL=C sort; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 "${SHA256[@]}" ) | "${SHA256[@]}"; }
    sed -i.o '/^| Class/ s/| opencode |$/| Invalid |/' "$P/docs/graph/models.md"; rm -f "$P/docs/graph/models.md.o"
    sig="$(sig_of)"
    for order in "claude-code opencode" "opencode claude-code"; do
        rc=0; out="$("$ROOT/install.sh" $order --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
        [[ $rc -ne 0 ]] && grep -q "the Map header is not" <<<"$out" && grep -q "nothing was written to any host" <<<"$out" \
            || fail "$why: [$order] rc $rc did not stop on the model map by name: $out"
        [[ "$(sig_of)" == "$sig" ]] || fail "$why: [$order] the failed combined recomposition changed the plant (projections, styles, skills or backups)"
    done
    rc=0; out="$("$ROOT/install.sh" claude-code --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -eq 0 ]] || fail "$why: claude-code alone read the unrequested opencode map (rc $rc): $out"
    grep -q QUOKKA-RC "$P/.claude/agents/04-tester.md" || fail "$why: the single-host recomposition did not deliver the rule"
    ! grep -q QUOKKA-RC "$P/.opencode/agents/tester.md" || fail "$why: opencode received text from a claude-code-only run"
    sed -i.o '/^| Class/ s/| Invalid |$/| opencode |/' "$P/docs/graph/models.md"; rm -f "$P/docs/graph/models.md.o"
    rc=0; out="$(ra_recompose "$P")" || rc=$?
    [[ $rc -eq 0 ]] || fail "$why: the repaired plant did not recompose (rc $rc): $out"
    for f in .claude/agents/04-tester.md .opencode/agents/tester.md; do
        n="$(grep -c QUOKKA-RC "$P/$f")"; [[ "$n" == 1 ]] || fail "$why: $f carries the rule $n times, not once"
    done
    ! grep -q QUOKKA-RC "$P/.claude/agents/03-reviewer.md" || fail "$why: a sibling role received the rule"
    out="$("$ROOT/install.sh" $RA_HOSTS --check --project-dir "$P" 2>&1)" || fail "$why: --check fails after the repair: $out"
    sig="$(sig_of)"; n="$(ra_baks "$P")"
    rc=0; out="$(ra_recompose "$P")" || rc=$?
    [[ $rc -eq 0 && "$(sig_of)" == "$sig" && "$(ra_baks "$P")" == "$n" ]] \
        || fail "$why: a repeat with no change was not byte-identical or made backups (rc $rc)"
    # a write fault after validation: a cp that fails under .opencode/skills/
    mkdir -p "$WORK/rc-shim"
    printf '#!/bin/bash\nfor a in "$@"; do [[ "$a" == */.opencode/skills/* ]] && { echo "cp: injected write failure" >&2; exit 1; }; done\nexec /bin/cp "$@"\n' > "$WORK/rc-shim/cp"
    chmod +x "$WORK/rc-shim/cp"
    printf '\nAlso report QUOKKA-LATE.\n' >> "$P/docs/graph/method/ra-t.md"
    printf '\nsynthetic skill edit\n' >> "$P/docs/graph/skills/adr-writer.md"
    rc=0; out="$(PATH="$WORK/rc-shim:$PATH" "$ROOT/install.sh" $RA_HOSTS --recompose-agents --project-dir "$P" 2>&1)" || rc=$?
    [[ $rc -ne 0 ]] && grep -q "AFTER validation, during placement" <<<"$out" && grep -q "Written before the stop: claude-code" <<<"$out" \
        && grep -q "re-run the same command" <<<"$out" \
        || fail "$why: a write fault after validation was not disclosed as a partial write (rc $rc): $out"
    rc=0; out="$(ra_recompose "$P")" || rc=$?
    [[ $rc -eq 0 ]] || fail "$why: the retry after the write fault failed: $out"
    for f in .claude/agents/04-tester.md .opencode/agents/tester.md; do
        grep -q QUOKKA-LATE "$P/$f" || fail "$why: after the retry $f lacks the late edit"
    done
    out="$("$ROOT/install.sh" $RA_HOSTS --check --project-dir "$P" 2>&1)" || fail "$why: --check fails after the retry: $out"
    echo "  M37 RECOMPOSE_VALIDATES_EVERY_HOST_FIRST: a bad opencode map stops a combined recomposition in either order with the plant byte-identical, claude-code alone is independent, the repair delivers the rule once to each host, a repeat is a no-op, and a write fault after validation is disclosed and retried to convergence — OK"
}

if [ "${1:-}" = "__case" ]; then
    "$2"
    exit $?
fi

# --- main: two shared read-only installs, the read-only asserts, then every
#     case concurrently under the gate's shared budget. ------------------------
export ROOT
# The shared install cache (tests/helpers/plant.sh): bases are built here,
# before the pool, so concurrent cases only copy them. BASECOPILOT is one.
plant_cache_init
BASECOPILOT="$(plant_dir github-copilot --copy)"
# The selective-placement seed: a copy of this seed carrying the synthetic corpus.
ESEED="$WORK/expertise-seed"
# The independent setup runs beside the every-host BASE install and its M3 re-run.
plant_base claude-code --copy & _pid_cc=$!
plant_base github-copilot --copy & _pid_cop=$!
make_seed "$ESEED" & _pid_seed=$!
BASE="$WORK/base"; mkdir -p "$BASE"
"$ROOT/install.sh" $EVERY_HOST --project-dir "$BASE" --copy --legal-corpus yes >/dev/null 2>&1 \
    || fail "baseline install \$EVERY_HOST --copy did not succeed"
T="$BASE"
load_files "$T"
[[ ${#FILES[@]} -gt 100 ]] || fail "discovered only ${#FILES[@]} placed files — discovery is broken"
# M3 (SPEC-0001 IDENTICAL_RERUN_IS_INERT): an identical re-run churns no
# backup; name the churned files. BASE stays the every-host install it was.
"$ROOT/install.sh" $EVERY_HOST --project-dir "$BASE" --copy --legal-corpus yes >/dev/null 2>&1 \
    || fail "idempotent re-run did not succeed"
CHURN=(); while IFS= read -r _l; do CHURN+=("$_l"); done \
    < <(find "$BASE" -name '*.bak-*' | sed "s|^$BASE/||" | sort)
if [[ ${#CHURN[@]} -gt 0 ]]; then
    echo "M3 VIOLATED — an identical re-run backed up ${#CHURN[@]} file(s):" >&2
    printf '  %s\n' "${CHURN[@]}" >&2
    fail "backup churn buries the graft-audit signal under no-op .bak entries"
fi
wait "$_pid_cc" || fail "baseline install claude-code --copy did not succeed"
wait "$_pid_cop" || fail "baseline install github-copilot --copy did not succeed"
wait "$_pid_seed" || fail "copying the seed for the selective-placement cases failed"
# M7 and M2 sweep COND_FILES; a Copilot hook outside it would be swept by neither.
load_cond "$BASECOPILOT"
for _h in .github/hooks/route-hook.py .github/hooks/route.json \
          .github/hooks/status-hook.py .github/hooks/status.json; do
    case " ${COND_FILES[*]} " in
        *" $_h "*) ;;
        *) fail "conditional destination $_h is outside the discovered set — covered by nothing" ;;
    esac
done

# M1 completeness: every machinery node the SEED owns arrives in the plant.
# Discovery cannot see a destination that was never written, so this reads the
# seed's own inventory.
missing_nodes=()
for src in "$ROOT"/protocols/*.md "$ROOT"/core/method/*.md "$ROOT"/agents/*.md; do
    [[ -e "$src" ]] || continue
    base="$(basename "$src")"
    case "$base" in _*) continue ;; esac
    case "$src" in
        */protocols/*)   want="$T/docs/graph/protocols/$base" ;;
        */core/method/*) want="$T/docs/graph/method/$base" ;;
        */agents/*)      want="$T/docs/graph/agents/$base" ;;
    esac
    [[ -e "$want" || -L "$want" ]] || missing_nodes+=("${want#"$T/"}")
done
for d in "$ROOT"/skills/*/; do
    [[ -f "${d%/}/SKILL.md" ]] || continue
    want="$T/docs/graph/skills/$(basename "${d%/}").md"
    [[ -e "$want" || -L "$want" ]] || missing_nodes+=("${want#"$T/"}")
done
# Adapter machinery of every host.
for rel in .claude/route-hook.py .claude/status-hook.py .claude/bound-hook.py .claude/resume-hook.py \
           .claude/agent-lint.py .claude/settings.json \
           opencode.json .opencode/plugins/cypress.ts .opencode/hooks/route-hook.py \
           .opencode/hooks/status-hook.py .opencode/hooks/bound-hook.py \
           .github/copilot-instructions.md \
           .prime/agent/settings.json .prime/agent/APPEND_SYSTEM.md \
           .prime/agent/extensions/route-extension.ts \
           .prime/agent/extensions/status-extension.ts \
           .codex/agents/implementer.toml .agents/skills/context-router/SKILL.md \
           .codex/hooks.json .codex/hook.py .codex/route-hook.py .codex/status-hook.py .codex/bound-hook.py \
           .codex/codex-config-snippet.toml \
           docs/graph/agent-lint.py docs/graph/graph-lint.py \
           docs/graph/_schema.md docs/graph/index.md \
           EXPERT_SEED_INSTALL_PROMPT.md .cypress/seed.json; do
    [[ -e "$T/$rel" || -L "$T/$rel" ]] || missing_nodes+=("$rel")
done
# The template subtree, placed wholesale by place_tree.
tmpl_seed="$(find "$ROOT/templates" -name '*.md' -not -name '*.pyc' | wc -l | tr -d ' ')"
tmpl_plant=0
if [[ -d "$T/docs/graph/templates" ]]; then
    tmpl_plant="$(find "$T/docs/graph/templates" \( -type f -o -type l \) -name '*.md' \
                  -not -name '*.bak-*' | wc -l | tr -d ' ')"
fi
[[ "$tmpl_plant" -ge "$tmpl_seed" ]] \
    || missing_nodes+=("docs/graph/templates/ ($tmpl_plant of $tmpl_seed template files)")
if [[ ${#missing_nodes[@]} -gt 0 ]]; then
    echo "M1 VIOLATED — ${#missing_nodes[@]} node(s) the seed owns never reached the plant:" >&2
    printf '  %s\n' "${missing_nodes[@]}" >&2
    fail "a machinery node the installer stopped placing is invisible to any check that enumerates what WAS placed"
fi

# M11 (SPEC-0003 EVERY_RESOLVER_PATH_IS_INSTALLED): every path a route resolver
# may SELECT is a path the installer writes.
# The plant-root walk lives in the Python cores alone, so their candidates are
# read from route-hook.py CANDIDATES and status-hook.py CANDIDATES and
# ANCHOR_CANDIDATES; each Prime Agent extension walks nothing and
# runs the core at `path.join(__dirname, "..", "hooks", <script>)`, read from
# the PLACED extension and resolved against its placed directory. The reader
# runs as a plain command substitution, so its own failure fails the gate.
m11_paths="$(python3 - "$ROOT" "$T" <<'PY'
import re, sys
from pathlib import Path

root, target = Path(sys.argv[1]), Path(sys.argv[2])
seen = []
# The CANDIDATES rule (route-hook.py) binds every candidate list a core walks
# for: route-hook.py's linter, status-hook.py's register and its code anchor.
for script, names in (("route-hook.py", ("CANDIDATES",)),
                      ("status-hook.py", ("CANDIDATES", "ANCHOR_CANDIDATES"))):
    hook = (root / "integrations/claude-code" / script).read_text(encoding="utf-8")
    for name in names:
        m = re.search(rf"^{name}\s*=\s*\((.*?)\)\s*$", hook, re.M | re.S)
        if not m:
            sys.exit(f"{script}: no {name} list to read — the check would assert nothing")
        paths = ["/".join(re.findall(r'"([^"]+)"', el)) for el in re.findall(r"[^,]+", m.group(1))]
        paths = [p for p in paths if p]
        if not paths:
            sys.exit(f"{script} {name} yielded no path — a vacuous pass")
        seen.extend(p for p in paths if p not in seen)
ext_dir = Path(".prime/agent/extensions")
for name in ("route-extension.ts", "status-extension.ts"):
    placed = target / ext_dir / name
    if not placed.is_file():
        sys.exit(f"{ext_dir / name} was not placed — the check would assert nothing")
    src = placed.read_text(encoding="utf-8")
    if not re.search(r'path\.join\(\s*__dirname\s*,\s*"\.\."\s*,\s*"hooks"\s*\)', src):
        sys.exit(f"{ext_dir / name} does not locate its core at `path.join(__dirname, \"..\", \"hooks\")`")
    scripts = re.findall(r'path\.join\(\s*dir\s*,\s*"([^"]+\.py)"\s*\)', src)
    if len(scripts) != 1:
        sys.exit(f"{ext_dir / name} names {scripts} as its core script, not exactly one")
    seen.append((ext_dir.parent / "hooks" / scripts[0]).as_posix())
print("\n".join(seen))
PY
)" || fail "could not read the route resolvers' candidate paths (the reason is above)"
stray_candidates=()
while IFS= read -r rel; do
    [[ -n "$rel" ]] || continue
    [[ -e "$T/$rel" || -L "$T/$rel" ]] || stray_candidates+=("$rel")
done <<< "$m11_paths"
if [[ ${#stray_candidates[@]} -gt 0 ]]; then
    echo "M11 VIOLATED — ${#stray_candidates[@]} resolver candidate(s) no install produces:" >&2
    printf '  %s\n' "${stray_candidates[@]}" >&2
    fail "a resolver may select a path the installer never writes"
fi
echo "  M11 EVERY_RESOLVER_PATH_IS_INSTALLED: every route-resolver path ($(grep -c . <<< "$m11_paths")) is a path the installer writes — OK"

export BASE BASECOPILOT ESEED
SCN="$(mktemp)"
for c in case_recover case_symchurn case_m2 case_m4 case_m10 case_hook_check case_retired_flag case_orphan_flag \
         case_expertise_propose case_expertise_place case_expertise_refused case_expertise_silence \
         case_expertise_plant_edits case_expertise_check case_expertise_companion case_seed_skill_companion case_retired_stamp_keys case_agents_compose case_agents_recompose case_orchestrator_style case_agents_sections case_prompt_cache_ttl case_guard_wiring case_skill_projection_drift \
         case_role_adaptation_compose case_role_adaptation_two_plants case_role_adaptation_invalid case_role_composer_placed case_recompose_validates_hosts_first; do
    printf '%s\t%s\n' "$c" "bash \"$SELF\" __case $c" >> "$SCN"
done
rc=0
python3 "$ROOT/tests/gate_pool.py" run "$SCN" || rc=$?
rm -f "$SCN"
[ "$rc" -eq 0 ] || { echo "install-placement: FAIL — a planted scenario did not pass" >&2; exit "$rc"; }

echo "install-placement: OK — ${#FILES[@]} destinations plus ${#COND_FILES[@]} conditional ones recoverable, symlink-safe, idempotent, link-uniform, audit-classifiable, target-contained"
