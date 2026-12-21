#!/usr/bin/env bash
# Kernel placement: install.sh's place_kernel leaves ONE real kernel body plus a
# project-local relative symlink, so Claude Code and Prime Agent load identical
# instructions. K2 pins --copy isolation, K3 pins a live --symlink kernel, K5
# pins install order (no .bak ping-pong), K7 pins earlier-kernel upgrades.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

fail() { echo "FAIL: $*" >&2; exit 1; }
. "$ROOT/tests/helpers/lintcase.sh"

# seed_tree <dst>: the seed's own files laid into <dst>, without .git. In a Git
# checkout these are the files Git lists (tracked, or untracked and not
# ignored), so a working copy's ignored clutter is not copied; elsewhere, all.
# The archive goes through a file, never a pipe: bsdtar's extractor stops at the
# end-of-archive blocks and closes the pipe while the creator may still be
# writing its last record's padding, and that creator, which ignores SIGPIPE,
# then exits 1 ("tar: Write error") whenever the reader lags, as under the
# gate's parallel load.
seed_tree() {
    local tarball rc=0
    tarball="$(mktemp "$WORK/seed-tree.XXXXXX")" || return 1
    if git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
        (cd "$ROOT" && git ls-files -co --exclude-standard -z \
            | while IFS= read -r -d '' f; do if [[ -e "$f" || -L "$f" ]]; then printf '%s\0' "$f"; fi; done \
            | tar --null -T - -cf "$tarball") || rc=1
    else
        (cd "$ROOT" && tar cf "$tarball" --exclude=./.git .) || rc=1
    fi
    [[ $rc -ne 0 ]] || (cd "$1" && tar xf "$tarball") || rc=1
    rm -f "$tarball"
    return "$rc"
}

# assert_shared_kernel DIR LABEL: exactly one of CLAUDE.md/AGENTS.md is a
# symlink, its target a bare sibling basename, and both resolve to equal bytes.
assert_shared_kernel() {
    local d="$1" label="$2" links=0 k tgt
    [[ -e "$d/CLAUDE.md" && -e "$d/AGENTS.md" ]] || fail "$label: CLAUDE.md or AGENTS.md missing"
    [[ -L "$d/CLAUDE.md" ]] && links=$((links + 1))
    [[ -L "$d/AGENTS.md" ]] && links=$((links + 1))
    [[ "$links" -eq 1 ]] || fail "$label: expected exactly one kernel symlink, got $links"
    for k in CLAUDE.md AGENTS.md; do
        [[ -L "$d/$k" ]] || continue
        tgt="$(readlink "$d/$k")"
        [[ "$tgt" == "CLAUDE.md" || "$tgt" == "AGENTS.md" ]] \
            || fail "$label: $k symlink target '$tgt' is not a project-local sibling basename"
    done
    diff -q "$d/CLAUDE.md" "$d/AGENTS.md" >/dev/null \
        || fail "$label: CLAUDE.md and AGENTS.md content differs"
}

# --- K1/K4 (+K6) and K2 ------------------------------------------------------
# Asserts SPEC-0001 ONE_KERNEL_BODY (K1/K4/K5), SPEC-0001 COPY_MODE_ISOLATES
# (K2) and SPEC-0001 SYMLINK_MODE_IS_UNIFORM (K3).
# K2: --copy isolates the plant: install from a seed copy, edit the copy's
# kernel, and the plant must not see it. The real seed is never edited.
SEEDCOPY="$WORK/seedcopy-k2"; mkdir -p "$SEEDCOPY"
seed_tree "$SEEDCOPY" \
    || fail "K2: copying the seed without .git failed"
T="$WORK/k2-plant"; mkdir -p "$T"
"$SEEDCOPY/install.sh" claude-code --project-dir "$T" --copy >/dev/null 2>&1 \
    || fail "K2: install from SEEDCOPY did not succeed"
# K1/K4/K6 read that same claude-code --copy install, before K2 edits the copy's
# kernel: the copy's core/AGENTS.md is still the seed's own bytes.
assert_shared_kernel "$T" "K1/K4"
# K6: the placed kernel is byte-identical to the seed's core/AGENTS.md.
cmp -s "$ROOT/core/AGENTS.md" "$T/CLAUDE.md" \
    || fail "K6 VIOLATED — the placed kernel is not byte-identical to core/AGENTS.md"
echo "K1/K4/K6: one real kernel body + one project-local symlink, byte-identical to core/AGENTS.md — OK"
SENTINEL_K2="CYPRESS-KERNEL-SENTINEL-K2-$$"
printf '\n%s\n' "$SENTINEL_K2" >> "$SEEDCOPY/core/AGENTS.md"
grep -q "$SENTINEL_K2" "$T/CLAUDE.md" "$T/AGENTS.md" 2>/dev/null \
    && fail "K2 VIOLATED — copy mode did not isolate the plant: a seed kernel edit after install reached the plant"
echo "K2: --copy isolates the plant from a later seed kernel edit — OK"

# --- K3 ----------------------------------------------------------------
# --symlink kernel is live: a later seed edit reaches the plant with no reinstall.
T2="$WORK/k3-plant"; mkdir -p "$T2"
"$SEEDCOPY/install.sh" claude-code --project-dir "$T2" --symlink >/dev/null 2>&1 \
    || fail "K3: install from SEEDCOPY --symlink did not succeed"
[[ -L "$T2/CLAUDE.md" || -L "$T2/AGENTS.md" ]] \
    || fail "K3 VIOLATED — neither kernel file is a symlink under --symlink mode"
SENTINEL_K3="CYPRESS-KERNEL-SENTINEL-K3-$$"
printf '\n%s\n' "$SENTINEL_K3" >> "$SEEDCOPY/core/AGENTS.md"
grep -q "$SENTINEL_K3" "$T2/CLAUDE.md" \
    || fail "K3 VIOLATED — --symlink kernel is frozen: a seed edit after install did not reach the plant"
grep -q "$SENTINEL_K3" "$T2/AGENTS.md" \
    || fail "K3 VIOLATED — --symlink kernel is frozen (AGENTS.md side)"
echo "K3: --symlink kernel is live — a seed edit reaches the plant with no reinstall — OK"

# --- K5 ----------------------------------------------------------------
# Install order does not change the kernel and churns no .bak at the root.
for order in "claude-code prime-agent" "prime-agent claude-code"; do
    D="$WORK/k5-$(tr ' ' '-' <<<"$order")"; mkdir -p "$D"
    "$ROOT/install.sh" $order --project-dir "$D" --copy --force >/dev/null 2>&1 \
        || fail "K5 ($order): install did not succeed"
    assert_shared_kernel "$D" "K5 ($order)"
    n="$(find "$D" -maxdepth 1 -name '*.bak-*' | wc -l | tr -d ' ')"
    [[ "$n" -eq 0 ]] || fail "K5 ($order): $n .bak file(s) churned at the project root"
done
diff -q "$WORK/k5-claude-code-prime-agent/CLAUDE.md" \
        "$WORK/k5-prime-agent-claude-code/CLAUDE.md" >/dev/null \
    || fail "K5: the two install orders produced different kernel content"
echo "K5: install order (claude-code<->prime-agent) does not change kernel semantics, no .bak churn — OK"

# --- K7: an earlier seed kernel is not a migration ---------------------------
# Asserts SPEC-0001 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION and SPEC-0001
# SEED_HISTORY_UNAVAILABLE. The seed under test is a `git clone --local
# --no-hardlinks` of the real seed with its working tree laid over it; a shallow
# clone gains two commits (an earlier body, then the current one). Each case
# prints its own result.
# Rows of the plant's adopted-instructions.md naming a backup, or nothing.
k7_rows_for() {  # $1 plant, $2 backup basename
    local note="$1/docs/graph/plans/adopted-instructions.md"
    [[ -f "$note" ]] || return 0
    grep -F -- "$2" "$note" || true
}

K7_SEED="$WORK/k7-seed"
K7_PRIOR="$WORK/k7-prior-kernel.md"
k7_fixture() {
    git clone --local --no-hardlinks --quiet "$ROOT" "$K7_SEED" >/dev/null 2>&1 \
        || { echo "fixture: git clone --local of the seed failed"; return 1; }
    seed_tree "$K7_SEED" \
        || { echo "fixture: laying the seed's working tree over the clone failed"; return 1; }
    local rev
    for rev in $(git -C "$K7_SEED" log --format=%H -- core/AGENTS.md); do
        git -C "$K7_SEED" show "$rev:core/AGENTS.md" > "$K7_PRIOR" 2>/dev/null || continue
        cmp -s "$K7_PRIOR" "$K7_SEED/core/AGENTS.md" || return 0
    done
    # Shallow history: record an earlier body, then the current one, in the clone.
    sed '$d' "$K7_SEED/core/AGENTS.md" > "$K7_PRIOR"
    cmp -s "$K7_PRIOR" "$K7_SEED/core/AGENTS.md" \
        && { echo "fixture: could not derive an earlier kernel body"; return 1; }
    local cur="$WORK/k7-current-kernel.md"
    cp "$K7_SEED/core/AGENTS.md" "$cur"
    cp "$K7_PRIOR" "$K7_SEED/core/AGENTS.md"
    git -C "$K7_SEED" -c user.name=k7 -c user.email=k7@example.invalid \
        commit --quiet --no-verify -m "k7: earlier kernel" -- core/AGENTS.md >/dev/null 2>&1 \
        || { echo "fixture: could not commit an earlier kernel in the clone"; return 1; }
    cp "$cur" "$K7_SEED/core/AGENTS.md"
    git -C "$K7_SEED" -c user.name=k7 -c user.email=k7@example.invalid \
        commit --quiet --no-verify -m "k7: current kernel" -- core/AGENTS.md >/dev/null 2>&1 \
        || { echo "fixture: could not commit the current kernel in the clone"; return 1; }
}

case_k7_prior_kernel_fast_forwards() {
    # K7 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION: the first run, then a second run.
    local t="$WORK/k7-prior" out rc baks
    mkdir -p "$t"
    cp "$K7_PRIOR" "$t/CLAUDE.md"
    out="$("$K7_SEED/install.sh" claude-code --project-dir "$t" --copy 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "install over an earlier seed kernel exited $rc: $(tail -3 <<<"$out")"; return 1; }
    baks="$(find "$t" -maxdepth 1 -name 'CLAUDE.md.bak-*' | wc -l | tr -d ' ')"
    [[ "$baks" -eq 1 ]] || { echo "expected exactly one CLAUDE.md.bak-*, found $baks"; return 1; }
    local bak; bak="$(basename "$(find "$t" -maxdepth 1 -name 'CLAUDE.md.bak-*')")"
    [[ -z "$(k7_rows_for "$t" "$bak")" ]] \
        || { echo "adopted-instructions.md gained a row for $bak, whose body is an earlier seed kernel: $(k7_rows_for "$t" "$bak")"; return 1; }
    grep -q OVERWRITTEN <<<"$out" \
        && { echo "the install printed an OVERWRITTEN line for an earlier seed kernel: $(grep OVERWRITTEN <<<"$out")"; return 1; }
    grep -qi "earlier seed kernel" <<<"$out" \
        || { echo "the log does not name the replacement as a fast-forward from an earlier seed kernel"; return 1; }
    cmp -s "$t/CLAUDE.md" "$K7_SEED/core/AGENTS.md" \
        || { echo "the kernel was not brought to the current seed kernel"; return 1; }
    cmp -s "$t/$bak" "$K7_PRIOR" || { echo "the backup does not hold the earlier kernel"; return 1; }
    out="$("$K7_SEED/install.sh" claude-code --project-dir "$t" --copy 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "the second run exited $rc: $(tail -3 <<<"$out")"; return 1; }
    [[ -z "$(k7_rows_for "$t" "$bak")" ]] \
        || { echo "the second run filed a row for $bak: $(k7_rows_for "$t" "$bak")"; return 1; }
    return 0
}

case_k7_sweep_skips_prior_kernel_backup() {
    # K7 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION: a later run's orphan sweep.
    local t="$WORK/k7-sweep" out rc bak="CLAUDE.md.bak-20260101-000000"
    mkdir -p "$t"
    "$K7_SEED/install.sh" claude-code --project-dir "$t" --copy >/dev/null 2>&1 \
        || { echo "fixture: the first install failed"; return 1; }
    cp "$K7_PRIOR" "$t/$bak"
    out="$("$K7_SEED/install.sh" claude-code --project-dir "$t" --copy 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "the re-run exited $rc: $(tail -3 <<<"$out")"; return 1; }
    [[ -z "$(k7_rows_for "$t" "$bak")" ]] \
        || { echo "the orphan sweep filed a row for $bak, whose body is an earlier seed kernel: $(k7_rows_for "$t" "$bak")"; return 1; }
    return 0
}

case_k7_plant_line_is_still_filed() {
    # K7 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION, guard: a body that matches no
    # seed kernel is filed exactly as today.
    local t="$WORK/k7-plant-line" out rc bak
    mkdir -p "$t"
    { cat "$K7_PRIOR"; printf '%s\n' "- K7 plant rule: run the linter before every commit."; } > "$t/CLAUDE.md"
    out="$("$K7_SEED/install.sh" claude-code --project-dir "$t" --copy 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "install exited $rc: $(tail -3 <<<"$out")"; return 1; }
    bak="$(basename "$(find "$t" -maxdepth 1 -name 'CLAUDE.md.bak-*' | head -1)")"
    [[ "$bak" == CLAUDE.md.bak-* ]] || { echo "no CLAUDE.md.bak-* was left"; return 1; }
    [[ -n "$(k7_rows_for "$t" "$bak")" ]] \
        || { echo "a kernel carrying a plant line was not filed in adopted-instructions.md"; return 1; }
    grep -q OVERWRITTEN <<<"$out" \
        || { echo "a kernel carrying a plant line was replaced with no OVERWRITTEN line"; return 1; }
    return 0
}

case_k7_no_history_falls_back() {
    # K7 SEED_HISTORY_UNAVAILABLE: with no .git the row is filed, and one log
    # line says so.
    # SEEDCOPY (K2) is the seed without .git; its kernel carries K2/K3 sentinels,
    # so K7_PRIOR is still an earlier body.
    local seed="$SEEDCOPY" t="$WORK/k7-nogit" out rc bak n
    mkdir -p "$t"
    [[ ! -e "$seed/.git" ]] || { echo "fixture: the seed copy still has .git"; return 1; }
    cp "$K7_PRIOR" "$t/CLAUDE.md"
    out="$("$seed/install.sh" claude-code --project-dir "$t" --copy 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "install from a seed with no history exited $rc: $(tail -3 <<<"$out")"; return 1; }
    bak="$(basename "$(find "$t" -maxdepth 1 -name 'CLAUDE.md.bak-*' | head -1)")"
    [[ -n "$(k7_rows_for "$t" "$bak")" ]] \
        || { echo "with no seed history the earlier kernel was not filed for migration"; return 1; }
    n="$(grep -ci 'history' <<<"$out" || true)"
    [[ "$n" -eq 1 ]] \
        || { echo "expected one log line saying the seed history is unavailable (a line naming 'history'), found $n"; return 1; }
    return 0
}

if why="$(k7_fixture 2>&1)"; then
    collect_case "K7 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION" case_k7_prior_kernel_fast_forwards \
        "an earlier seed kernel is replaced with one backup, no row, no OVERWRITTEN line, and a re-run files none"
    collect_case "K7 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION (sweep)" case_k7_sweep_skips_prior_kernel_backup \
        "the orphan sweep files no row for a backup holding an earlier seed kernel"
    collect_case "K7 PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION (guard)" case_k7_plant_line_is_still_filed \
        "a kernel with one plant line added is filed and announced as before"
    collect_case "K7 SEED_HISTORY_UNAVAILABLE" case_k7_no_history_falls_back \
        "a seed with no Git history files the row and says so in one line"
else
    echo "FAIL K7 fixture: $why" >&2
    CASE_FAILED=1
fi
[[ $CASE_FAILED -eq 0 ]] || fail "K7: one or more cases above failed"

# --- K8: compose mode keeps a plant's instruction hub canonical --------------
# Asserts SPEC-0001 HUB_KEPT_CANONICAL_IN_COMPOSE_MODE and failure
# HUB_NOT_COMPOSABLE. A plant whose own AGENTS.md predates the seed, installed
# with --kernel-mode compose, keeps that file byte-identical; CLAUDE.md is a
# real file that imports it on its first line and then carries the seed kernel;
# nothing is filed for migration; the stamp records the mode, so a silent
# re-install keeps it and changes nothing; `--kernel-mode replace` returns the
# plant to the one shared kernel. A hub that is absent, a link, or a seed
# kernel is refused before the first write.
HUB_BODY='# Team rules

- Every change ships with its migration script.
'
case_k8_compose_keeps_the_hub() {
    local t="$WORK/k8" out rc n
    mkdir -p "$t"
    printf '%s' "$HUB_BODY" > "$t/AGENTS.md"
    cp "$t/AGENTS.md" "$WORK/k8-hub.before"
    out="$("$ROOT/install.sh" claude-code prime-agent --kernel-mode compose --project-dir "$t" 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "the compose install exited $rc: $(tail -3 <<<"$out")"; return 1; }
    [[ -f "$t/AGENTS.md" && ! -L "$t/AGENTS.md" ]] && cmp -s "$t/AGENTS.md" "$WORK/k8-hub.before" \
        || { echo "AGENTS.md, the hub, was changed or replaced"; return 1; }
    [[ -f "$t/CLAUDE.md" && ! -L "$t/CLAUDE.md" ]] || { echo "CLAUDE.md is not a real file"; return 1; }
    cmp -s "$t/CLAUDE.md" <(printf '@AGENTS.md\n\n'; cat "$ROOT/core/AGENTS.md") \
        || { echo "CLAUDE.md is not '@AGENTS.md', a blank line, then the seed kernel: $(head -3 "$t/CLAUDE.md")"; return 1; }
    n="$(find "$t" -maxdepth 1 -name '*.bak-*' | wc -l | tr -d ' ')"
    [[ "$n" -eq 0 ]] || { echo "$n backup(s) at the root of a first compose install"; return 1; }
    [[ ! -e "$t/docs/graph/plans/adopted-instructions.md" ]] \
        || { echo "the hub was filed for migration: $(tail -2 "$t/docs/graph/plans/adopted-instructions.md")"; return 1; }
    grep -qF "never sees the seed kernel" <<<"$out" || { echo "the run does not state compose mode's cost"; return 1; }
    python3 -c 'import json,sys; sys.exit(json.load(open(sys.argv[1])).get("kernel_mode") != "compose")' \
        "$t/.cypress/seed.json" || { echo "the stamp does not record kernel_mode: compose"; return 1; }
    cp "$t/CLAUDE.md" "$WORK/k8-claude.before"
    out="$("$ROOT/install.sh" claude-code --project-dir "$t" 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "the silent re-install exited $rc: $(tail -3 <<<"$out")"; return 1; }
    cmp -s "$t/AGENTS.md" "$WORK/k8-hub.before" && cmp -s "$t/CLAUDE.md" "$WORK/k8-claude.before" \
        || { echo "a silent re-install did not keep compose mode"; return 1; }
    n="$(find "$t" -maxdepth 1 -name '*.bak-*' | wc -l | tr -d ' ')"
    [[ "$n" -eq 0 ]] || { echo "the silent re-install made $n backup(s) at the root"; return 1; }
    # graft-audit reads the stamp's kernel_mode: the hub is the plant's, and
    # CLAUDE.md is current after its import line, so the audit passes.
    out="$(python3 "$ROOT/tools/graft-audit.py" "$t" "$ROOT" 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] && ! grep -q '!! KERNEL' <<<"$out" \
        || { echo "graft-audit on a current compose plant exited $rc: $(grep KERNEL <<<"$out")"; return 1; }
    out="$("$ROOT/install.sh" claude-code --kernel-mode replace --project-dir "$t" 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "the replace install exited $rc: $(tail -3 <<<"$out")"; return 1; }
    assert_shared_kernel "$t" "K8 (replace)"
    grep -qF "AGENTS.md.bak-" "$t/docs/graph/plans/adopted-instructions.md" 2>/dev/null \
        || { echo "returning to replace mode did not file the hub's body for migration"; return 1; }
    python3 -c 'import json,sys; sys.exit("kernel_mode" in json.load(open(sys.argv[1])))' \
        "$t/.cypress/seed.json" || { echo "the stamp still records a kernel_mode after replace"; return 1; }
    return 0
}

case_k8_hub_not_composable() {
    local t out rc shape
    for shape in absent link kernel claude-only; do
        t="$WORK/k8-refuse-$shape"; mkdir -p "$t"
        case "$shape" in
            link)        printf '%s' "$HUB_BODY" > "$t/rules.md"; ln -s rules.md "$t/AGENTS.md" ;;
            kernel)      cp "$ROOT/core/AGENTS.md" "$t/AGENTS.md" ;;
            claude-only) printf '%s' "$HUB_BODY" > "$t/CLAUDE.md" ;;
        esac
        local before; before="$(cd "$t" && find . | LC_ALL=C sort | tr '\n' ' ')"
        out="$("$ROOT/install.sh" claude-code --kernel-mode compose --project-dir "$t" 2>&1)"; rc=$?
        [[ $rc -ne 0 ]] || { echo "$shape: compose over this AGENTS.md was not refused"; return 1; }
        grep -q '^ERROR:.*AGENTS.md' <<<"$out" || { echo "$shape: the refusal does not name AGENTS.md: $out"; return 1; }
        grep -q Traceback <<<"$out" && { echo "$shape: a Python error: $out"; return 1; }
        [[ "$(cd "$t" && find . | LC_ALL=C sort | tr '\n' ' ')" == "$before" ]] \
            || { echo "$shape: the refused install wrote into the target"; return 1; }
    done
    # A mode the stamp recorded, with no flag on this run: the refusal says
    # where the mode came from and how to leave it.
    t="$WORK/k8-refuse-stamped"; mkdir -p "$t"
    printf '%s' "$HUB_BODY" > "$t/AGENTS.md"
    out="$("$ROOT/install.sh" claude-code --kernel-mode compose --project-dir "$t" 2>&1)"; rc=$?
    [[ $rc -eq 0 ]] || { echo "stamped: the compose install exited $rc: $(tail -3 <<<"$out")"; return 1; }
    rm "$t/AGENTS.md"
    out="$("$ROOT/install.sh" claude-code --project-dir "$t" 2>&1)"; rc=$?
    [[ $rc -ne 0 ]] || { echo "stamped: a recorded compose mode over an absent hub was not refused"; return 1; }
    grep -q '^ERROR:.*kernel_mode in \.cypress/seed\.json.*--kernel-mode replace' <<<"$out" \
        || { echo "stamped: the refusal does not name the stamp's kernel_mode and the way out: $out"; return 1; }
    grep -q 'refusing --kernel-mode compose' <<<"$out" \
        && { echo "stamped: the refusal names a flag the owner did not pass: $out"; return 1; }
    return 0
}

# --- K9 ----------------------------------------------------------------
# A graft's apply with --keep-diverged leaves the plant's diverged kernel as
# the plant's. place_file keeps it and makes no backup, so the kernel's own
# overwrite notice has nothing to name and nothing happened to announce: the
# run exits 0, the kernel is byte-identical, and neither OVERWRITTEN nor
# "is current with the seed kernel" is printed (SPEC-0001
# KEPT_KERNEL_IS_NOT_ANNOUNCED_AS_PLACED).
case_k9_keep_diverged_kernel() {
    local s="$WORK/k9-seed" t="$WORK/k9-plant" v out rc real
    kgit() { GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 git -c user.name=fixture \
        -c user.email=fixture@example.invalid -c init.defaultBranch=main \
        -c commit.gpgsign=false -c tag.gpgsign=false "$@"; }
    mkdir -p "$s" "$t"; seed_tree "$s"
    v="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$s/manifest.json")"
    kgit -C "$s" init -q && kgit -C "$s" add -A && kgit -C "$s" commit -q -m base && kgit -C "$s" tag "v$v" \
        || { echo "fixture: the seed copy could not be committed"; return 1; }
    "$s/install.sh" claude-code --project-dir "$t" >/dev/null 2>&1 \
        || { echo "fixture: the first install failed"; return 1; }
    if [[ -L "$t/AGENTS.md" ]]; then real="$t/CLAUDE.md"; else real="$t/AGENTS.md"; fi
    printf 'A plant kernel rule.\n' >> "$real"
    cp "$real" "$WORK/k9-kernel.before"
    printf 'A seed kernel line.\n' >> "$s/core/AGENTS.md"
    kgit -C "$s" commit -q -am advance || { echo "fixture: the seed advance could not be committed"; return 1; }
    out="$("$s/install.sh" claude-code --project-dir "$t" --keep-diverged 2>&1)" && rc=0 || rc=$?
    [[ $rc -eq 0 ]] || { echo "--keep-diverged over a diverged kernel exited $rc: $(tail -4 <<<"$out")"; return 1; }
    cmp -s "$WORK/k9-kernel.before" "$real" || { echo "the kept kernel was changed"; return 1; }
    grep -q 'OVERWRITTEN' <<<"$out" && { echo "a kept kernel was announced OVERWRITTEN: $out"; return 1; }
    grep -q 'is current with the seed kernel' <<<"$out" \
        && { echo "a kept, diverged kernel was announced current: $out"; return 1; }
    return 0
}

# --- K10 ---------------------------------------------------------------
# A plant can carry both kernel files as real, diverged bodies. --keep-diverged
# keeps every diverged file, so neither is moved to a .bak nor replaced by the
# project-local symlink (SPEC-0001 KEPT_KERNEL_PAIR_STAYS_TWO_FILES).
case_k10_keep_diverged_kernel_pair() {
    local s="$WORK/k10-seed" t="$WORK/k10-plant" v out rc f
    kgit() { GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 git -c user.name=fixture \
        -c user.email=fixture@example.invalid -c init.defaultBranch=main \
        -c commit.gpgsign=false -c tag.gpgsign=false "$@"; }
    mkdir -p "$s" "$t"; seed_tree "$s"
    v="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$s/manifest.json")"
    kgit -C "$s" init -q && kgit -C "$s" add -A && kgit -C "$s" commit -q -m base && kgit -C "$s" tag "v$v" \
        || { echo "fixture: the seed copy could not be committed"; return 1; }
    "$s/install.sh" claude-code --project-dir "$t" >/dev/null 2>&1 \
        || { echo "fixture: the first install failed"; return 1; }
    for f in AGENTS.md CLAUDE.md; do
        rm -f "$t/$f"; cp "$s/core/AGENTS.md" "$t/$f"
        printf 'A plant rule only %s carries.\n' "$f" >> "$t/$f"
        cp "$t/$f" "$WORK/k10-$f.before"
    done
    printf 'A seed kernel line.\n' >> "$s/core/AGENTS.md"
    kgit -C "$s" commit -q -am advance || { echo "fixture: the seed advance could not be committed"; return 1; }
    out="$("$s/install.sh" claude-code --project-dir "$t" --keep-diverged 2>&1)" && rc=0 || rc=$?
    [[ $rc -eq 0 ]] || { echo "--keep-diverged over two diverged kernels exited $rc: $(tail -4 <<<"$out")"; return 1; }
    for f in AGENTS.md CLAUDE.md; do
        [[ ! -L "$t/$f" ]] || { echo "the kept $f was replaced by a symlink"; return 1; }
        cmp -s "$WORK/k10-$f.before" "$t/$f" || { echo "the kept $f was changed"; return 1; }
        grep -q "kept the plant's kernel $f (--keep-diverged)" <<<"$out" \
            || { echo "the run did not say it kept $f"; return 1; }
    done
    return 0
}

CASE_FAILED=0
collect_case "K8 HUB_KEPT_CANONICAL_IN_COMPOSE_MODE" case_k8_compose_keeps_the_hub \
    "the hub stays byte-identical, CLAUDE.md imports it then carries the kernel, the mode survives silence and replace undoes it"
collect_case "K8 HUB_NOT_COMPOSABLE" case_k8_hub_not_composable \
    "an absent hub, a linked hub, a hub that is the seed kernel and a hub kept in CLAUDE.md are refused before the first write"
collect_case "K9 KEPT_KERNEL_IS_NOT_ANNOUNCED_AS_PLACED" case_k9_keep_diverged_kernel \
    "--keep-diverged over a diverged kernel exits 0, leaves it byte-identical and announces neither an overwrite nor currency"
collect_case "K10 KEPT_KERNEL_PAIR_STAYS_TWO_FILES" case_k10_keep_diverged_kernel_pair \
    "--keep-diverged over two real diverged kernels leaves both byte-identical and says so"
[[ $CASE_FAILED -eq 0 ]] || fail "K8: one or more cases above failed"

echo "install-kernel-modes: OK — copy isolates, symlink is live, order is commutative, placement is byte-identical, compose keeps the hub"
