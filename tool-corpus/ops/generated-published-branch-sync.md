# Tool: generated-published-branch-sync

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). A blueprint with a complete implementation: the
> import, the index-only export, the compare-and-swap advance and the three
> hooks are stack-neutral and need only git and a POSIX shell; the branch
> names, the exclude list, the import allowlist and the operator guide are the
> project's.

## 0. Identity

- **Category:** ops
- **Name:** generated-published-branch-sync
- **Language / runtime:** POSIX `sh` and git; nothing else.
- **Stability:** **blueprint**: the implementation below is complete. It is
  generalized from a version proven in live publications, where the branch it
  generated was the one other people worked on. This copy ran a smoke in a
  scratch repository (an export, an idempotent re-run, an operator import
  inside the allowlist, one refused outside it, the pre-commit and pre-push
  refusals). The seed's `tests/test-tool-corpus.sh` exercises bootstrap,
  refusal of unmarked branches and idempotent import. Build the remaining
  cases in §6 when adopting.

## 1. What it does

Keeps two branches of one repository in step. The **maintainer branch**
(`<maintainer>`) holds the full tree, maintainer-local tooling included. The
**published branch** (`<published>`) is the same project minus that tooling,
and other people (operators) work on it, committing only edits to the
contract files they own (`<operator-editable paths>`). Hand-stripping a
delivery branch has no enforcement: the next maintainer commit carries a
local tool across, and the operator's edits drift away from the maintainer's
tree. This tool makes the published branch a **generated** artifact.

Three phases on every run, in order:

1. **Import**: operator commits made on `<published>` since the last export
   are replayed onto `<maintainer>`, each once, and only when every path they
   touch is in the allowlist.
2. **Export**: `<maintainer>` minus the excluded paths, plus a few injected
   files, becomes a new `<published>` commit, built in a temporary index so
   the worktree and the real index are never touched.
3. **Push** both branches.

A post-commit hook runs it after every maintainer commit; a pre-commit hook
refuses a direct commit on the generated branch in the maintainer clone; a
pre-push hook refuses a published tip whose tree holds an excluded path.

## 2. Interface & invocation

```
tools/published-sync.sh                  # import, export, push
tools/published-sync.sh install-hooks    # copy the three hooks into this clone
```

- **Configuration:** a block of variables at the top of the script, each
  overridable from the environment. The prefix (`PUBSYNC_` below, `<TOOL>_SYNC`
  in general) is the project's choice. The maintainer and published branch
  names, the remote, the exclude file (gitignore syntax, read from
  `<maintainer>`), the import allowlist (an extended regex of
  `<operator-editable paths>`, anchored as `^(...)$`: unanchored it matches
  any substring of a path), and optionally the operator guide's path on
  `<maintainer>`, the name it takes on `<published>` (the agent-guide file),
  and a kernel file on `<published>` that only includes the guide.
- **Opt-outs:** `PUBSYNC_NO_PUSH=1` stops before the push; `PUBSYNC_OFF=1`
  makes the post-commit hook do nothing for that commit.
- **Output:** one line per imported commit, the new published commit (or
  `nothing to publish`), and on a refusal a message naming the commit, the
  paths and the move that clears it.
- **Exit codes** (the durable-gate grammar, `skills/toolcraft`): 0 done or
  nothing to publish; 1 the repository needs a hand move (branches diverged,
  an import refused or not applicable, a merge to bring in, staged work in the
  way); 2 configuration invalid (HEAD is not the maintainer branch, no
  allowlist or an invalid one, no exclude file, a foreign hook or hooks path);
  3 could not run (fetch, push or the exclude evaluation failed; a failed push
  names the exact re-run command); 130 cancelled.

## 3. Approach / algorithm

**Step 0, follow the remote.** Query the published ref explicitly, even
in a single-branch clone. Use the newer of the local and remote tips if
one descends from the other. Stop on divergence. Validate the selected tip
before moving the local branch.

**Step 1, import (published to maintainer).** The last export is the newest
first-parent commit carrying a single `Published-From: <sha>` trailer.
Reserve this trailer for the exporter. It identifies a full commit ID in
maintainer history and relies on a trusted publication history. For each commit of
`git rev-list --reverse --no-merges <last>..<published>`:

A merge commit in that range stops the run first: `--no-merges` would drop
what its resolution changed, and the next export would revert it. It is
cleared like any hand import, below. The hand commit carries what the merge
changed against its first parent; the commits it merged are then not applied
again.

- skip it when `<maintainer>` already carries `Imported-From: <sha>`, which
  makes the import idempotent;
- list its paths (`git diff-tree --no-commit-id --name-only -r`); any path
  outside the allowlist stops the run naming the commit and the paths, with
  the remedy "bring it into the maintainer branch by hand, in a commit that
  carries `Imported-From: <sha>`, then re-run";
- refuse while the index holds staged changes, which the import's commit would
  publish with it;
- apply it with `git cherry-pick --no-commit`; on failure
  `git cherry-pick --abort` (or `git reset --merge`) and stop;
- commit with the original author and message plus an `Imported-From:`
  trailer, `--allow-empty` so a change the maintainer already has still
  records that it was seen.

Bootstrap only if the published branch is absent both locally and remotely.
An existing branch without a usable export marker needs reconciliation.
Fetch missing history first. If it was never managed by this tool, preserve
its tip, reconcile operator changes into the maintainer branch, and verify
the projected tree against the preserved branch before establishing a
reviewed export baseline. Never invent a marker to silence the refusal.

**Step 2, export without touching the worktree or the index.** Point
`GIT_INDEX_FILE` at a path inside a fresh temporary directory (an empty file
made by `mktemp` is not a valid index, so the path must not exist yet) and
`git read-tree <maintainer>`. List the tree (`git ls-tree -r -z --name-only`),
keep the excluded paths and drop them with
`git update-index -z --force-remove --stdin`.

The exclude list is gitignore syntax and git evaluates it: write
`git show <maintainer>:<exclude file>` as `.gitignore` in a scratch
directory, `git init -q` there with `GIT_DIR`, `GIT_WORK_TREE` and
`GIT_INDEX_FILE` unset (a hook runs with some of them set), and pipe the path
list into `git check-ignore --no-index -z --stdin`. A path under an excluded
directory is reported too. A `!` re-include needs its parent un-excluded
first:

```
/.x/*
!/.x/keep/
/.x/keep/*
!/.x/keep/<name>/
```

Then inject the replaced files as blobs (`git hash-object -w --stdin`,
`git update-index --add --cacheinfo`): the operator guide as the agent-guide
file, the kernel file as a one-line include of it (`@<guide file>`), and an
ignore file that is the maintainer's ignore file plus a comment plus the
exclude rules, so an operator's clone ignores the maintainer-local paths too.

`git write-tree`. A tree equal to `<published>^{tree}` prints `nothing to
publish`. Otherwise `git commit-tree <tree> -p <old>` with the maintainer
HEAD's subject, a body of `git log --no-merges --format='- %s'
<prev>..<maintainer>` (`<prev>` is the previous `Published-From:` value, used
only when it is an ancestor of the maintainer branch) and the trailer
`Published-From: <maintainer sha>`. Advance with a compare-and-swap,
`git update-ref refs/heads/<published> <new> <old>`, so a concurrent move of
the branch fails the update instead of being overwritten.

**Step 3, push** both branches in one `git push`; on failure stop with the
exact re-run command.

**Guards.** Refuse unless HEAD is the maintainer branch. Export a marker
variable (`PUBSYNC_RUNNING`) so the tool's own import commits do not
re-trigger the post-commit hook.

**Hooks.**

- **post-commit** (maintainer branch only): skips the tool's own commits, the
  opt-out variable and every mid-operation state (`rebase-merge`,
  `rebase-apply`, `sequencer`, `CHERRY_PICK_HEAD`, `MERGE_HEAD` in the git
  dir), runs the tool, and on failure prints a line and exits 0. It never
  undoes the commit: the maintainer's work is kept, the publication is the
  part that waits.
- **pre-commit**: refuses a direct commit on the generated branch in the
  maintainer clone.
- **pre-push**: refuses a push whose generated-branch tip tree holds any
  excluded path, by the same `check-ignore --no-index` evaluation; a deletion
  (an all-zero local oid) is skipped.

**Installing the hooks.** Copy them into
`$(git rev-parse --git-common-dir)/hooks` and `git config --unset
core.hooksPath`. The installer refuses to overwrite a hook it did not write,
and refuses when `core.hooksPath` is still set from outside the clone. A `core.hooksPath` pointing into the tree stops working while
the published branch, which lacks that directory, is checked out. The
installer bakes the configuration into each hook, so re-run it after changing
the configuration or a hook.

### The implementation

```sh
#!/bin/sh
# published-sync: regenerate the published branch from the maintainer branch,
# minus maintainer-local paths, and fold operator commits back first.
#   published-sync.sh                 import, export, push
#   published-sync.sh install-hooks   copy the three hooks into the clone
# Exit: 0 done or nothing to publish; 1 the repository is in a state to fix
# by hand (diverged, refused import, failed apply, merge, staged work);
# 2 configuration invalid; 3 could not run; 130 cancelled.
set -eu

# --- configuration: the project's values; the environment may override ---
MAINT=${PUBSYNC_MAINTAINER:-main}
PUB=${PUBSYNC_PUBLISHED:-published}
REMOTE=${PUBSYNC_REMOTE:-origin}
EXCLUDE=${PUBSYNC_EXCLUDE_FILE:-.publish-exclude}   # gitignore syntax, on MAINT
ALLOW=${PUBSYNC_ALLOW:-}           # anchored ERE of the paths operators may change
GUIDE=${PUBSYNC_GUIDE:-}           # MAINT path of the operator guide (optional)
GUIDE_AS=${PUBSYNC_GUIDE_AS:-AGENTS.md}
KERNEL_AS=${PUBSYNC_KERNEL_AS:-}   # published file that only includes the guide
TOOL=${PUBSYNC_TOOL:-tools/published-sync.sh}

die() { code=$1; shift; echo "published-sync: $*" >&2; exit "$code"; }

# Print the paths (NUL-separated on stdin) that the exclude rules on MAINT
# exclude. git evaluates the rules itself, in a scratch repository, so the
# gitignore semantics (anchors, `!` re-includes) are git's, not ours.
excluded() {
  ex_dir=$(mktemp -d)
  git show "$MAINT:$EXCLUDE" > "$ex_dir/.gitignore" || { rm -rf "$ex_dir"; return 2; }
  (
    unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
    cd "$ex_dir" && git init -q &&
      { git -c core.excludesFile=/dev/null check-ignore --no-index -z --stdin ||
        [ $? -eq 1 ]; }
  )
  rc=$?
  rm -rf "$ex_dir"
  return $rc
}

install_hooks() {
  hd="$(git rev-parse --git-common-dir)/hooks"
  mkdir -p "$hd"
  for h in post-commit pre-commit pre-push; do   # never overwrite another's hook
    [ ! -e "$hd/$h" ] || grep -qx '# published-sync' "$hd/$h" ||
      die 2 "$hd/$h exists and is not ours; merge it by hand"
  done
  # A hooksPath into the tree stops working while a branch without that
  # directory is checked out, so the hooks are copies, not links. Unsetting it
  # silences every hook it held, so look there first.
  [ -z "$(git config --system --get core.hooksPath 2>/dev/null)$(git config --global --get core.hooksPath 2>/dev/null)" ] ||
    die 2 "core.hooksPath is set outside this clone; the hooks would not run"
  hp=$(git config --path --get core.hooksPath || true)
  case $hp in ''|/*) ;; *) hp="$(git rev-parse --show-toplevel)/$hp" ;; esac
  if [ -n "$hp" ] && ! [ "$hp" -ef "$hd" ]; then
    for h in "$hp"/*; do
      [ ! -f "$h" ] || [ ! -x "$h" ] || grep -qx '# published-sync' "$h" ||
        die 2 "$h would stop running; merge it by hand"
    done
  fi
  git config --unset core.hooksPath 2>/dev/null || true
  [ -z "$(git config --get core.hooksPath || true)" ] ||
    die 2 "core.hooksPath is still set; the hooks would not run"
  hookhead() { printf "#!/bin/sh\n# published-sync\nMAINT='%s'\nPUB='%s'\nEXCLUDE='%s'\nTOOL='%s'\n" \
             "$MAINT" "$PUB" "$EXCLUDE" "$TOOL"; }
  { hookhead; cat <<'EOF'
# post-commit: publish after every maintainer commit; never undo the commit.
[ -n "${PUBSYNC_RUNNING:-}" ] && exit 0
[ "${PUBSYNC_OFF:-0}" = 1 ] && exit 0
gd=$(git rev-parse --git-dir)
for s in rebase-merge rebase-apply sequencer CHERRY_PICK_HEAD MERGE_HEAD; do
  [ -e "$gd/$s" ] && exit 0
done
[ "$(git symbolic-ref --short -q HEAD)" = "$MAINT" ] || exit 0
"$(git rev-parse --show-toplevel)/$TOOL" ||
  echo "published-sync failed; the commit stands. Fix the cause, then run $TOOL" >&2
exit 0
EOF
  } > "$hd/post-commit"
  { hookhead; cat <<'EOF'
# pre-commit: the published branch is generated; nobody commits on it here.
if [ "$(git symbolic-ref --short -q HEAD)" = "$PUB" ]; then
  echo "refusing: $PUB is generated from $MAINT; commit on $MAINT" >&2
  exit 1
fi
exit 0
EOF
  } > "$hd/pre-commit"
  { hookhead; cat <<'EOF'
# pre-push: refuse a published tip whose tree holds an excluded path.
# Only the tip tree is checked: history keeps what earlier tips held.
while read -r lref loid rref roid; do
  [ "$rref" = "refs/heads/$PUB" ] || continue
  case $loid in *[!0]*) ;; *) continue ;; esac   # a deletion
  d=$(mktemp -d)
  git show "$MAINT:$EXCLUDE" > "$d/.gitignore" || { rm -rf "$d"; exit 1; }
  git ls-tree -r -z --name-only "$loid" > "$d/.paths" &&
  ( unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
    cd "$d" && git init -q &&
      { git -c core.excludesFile=/dev/null check-ignore --no-index -z --stdin \
          < .paths > .hits || [ $? -eq 1 ]; }
  ) || { rm -rf "$d"; echo "refusing to push $PUB: cannot evaluate the exclude rules" >&2; exit 1; }
  hits=$(tr '\0' '\n' < "$d/.hits")
  rm -rf "$d"
  if [ -n "$hits" ]; then
    echo "refusing to push $PUB: its tree holds excluded paths:" >&2
    printf '%s\n' "$hits" >&2
    exit 1
  fi
done
exit 0
EOF
  } > "$hd/pre-push"
  chmod +x "$hd/post-commit" "$hd/pre-commit" "$hd/pre-push"
  echo "published-sync: hooks installed in $hd (re-run after editing them)"
}

[ "${1:-}" = install-hooks ] && { install_hooks; exit 0; }
[ -n "$ALLOW" ] || die 2 "set PUBSYNC_ALLOW to the regex of operator-editable paths"
[ "$(git symbolic-ref --short -q HEAD || true)" = "$MAINT" ] ||
  die 2 "refusing: HEAD is not $MAINT"
git cat-file -e "$MAINT:$EXCLUDE" 2>/dev/null || die 2 "no $EXCLUDE on $MAINT"
export PUBSYNC_RUNNING=1        # our own commits must not re-trigger the hook

# --- step 0: follow the remote's published branch, never auto-resolve ---
ref="refs/heads/$PUB"
l=$(git rev-parse -q --verify "$ref") || [ $? -eq 1 ] || die 3 "cannot inspect $ref"
old=$l
remote_tip=$(git ls-remote --refs "$REMOTE" "$ref") || die 3 "cannot inspect $REMOTE/$PUB"
if [ -n "$remote_tip" ]; then
  git fetch -q "$REMOTE" "$ref" || die 3 "fetch from $REMOTE failed"
  r=$(git rev-parse --verify FETCH_HEAD) || die 3 "cannot read fetched tip"
  if [ -z "$l" ] || git merge-base --is-ancestor "$l" "$r"; then
    old=$r
  elif ! git merge-base --is-ancestor "$r" "$l"; then
    die 1 "$PUB and $REMOTE/$PUB diverged; reconcile by hand, then re-run"
  fi
fi

# --- step 1: import operator commits made on PUB since the last export ---
last="" prev=""
if [ -n "$old" ]; then
  last=$(git log --first-parent -1 --format=%H --grep='^Published-From:' "$old") ||
    die 3 "cannot read $PUB history"
  [ -n "$last" ] || die 1 "$PUB exists without a Published-From: trailer; reconcile by hand"
  prev=$(git log -1 --format='%(trailers:key=Published-From,valueonly)' "$last") ||
    die 3 "cannot read the export trailer"
  case "$prev" in ''|*[!0-9a-f]*) die 1 "invalid Published-From: on $last; reconcile by hand";; esac
  [ "${#prev}" -eq "${#old}" ] && git merge-base --is-ancestor "$prev" "$MAINT" ||
    die 1 "unknown Published-From: on $last; fetch history or reconcile by hand"
  if [ "$old" != "$l" ]; then
    git update-ref "$ref" "$old" "$l" || die 3 "$PUB moved during fetch; re-run"
  fi
  merges=$(git rev-list --merges "$last..$old") || die 3 "cannot list $last..$old"
  brought=""
  for m in $merges; do
    b=$(git rev-list "$m^1..$m") || die 3 "cannot list what $m merged"
    brought="$brought
$b"
    [ -n "$(git log -1 --format=%H --grep="^Imported-From: $m\$" "$MAINT")" ] ||
      die 1 "$PUB carries merge commit $m; bring what it changes against its first
parent into $MAINT by hand, in a commit that carries 'Imported-From: $m', then re-run"
  done
  commits=$(git rev-list --reverse --no-merges "$last..$old") || die 3 "cannot list $last..$old"
  for c in $commits; do
    printf '%s\n' "$brought" | grep -qx "$c" && continue
    [ -n "$(git log -1 --format=%H --grep="^Imported-From: $c\$" "$MAINT")" ] && continue
    paths=$(git diff-tree --no-commit-id --name-only -r "$c") || die 3 "cannot list the paths of $c"
    g=0; outside=$(printf '%s\n' "$paths" | grep -Ev "$ALLOW") || g=$?
    [ "$g" -le 1 ] || die 2 "PUBSYNC_ALLOW is not a valid regex"
    [ -z "$outside" ] || die 1 "commit $c changes paths outside the import allowlist:
$outside
bring it into $MAINT by hand, in a commit that carries 'Imported-From: $c', then re-run"
    git diff --cached --quiet ||
      die 1 "staged changes in the index; commit or unstage them, then re-run"
    if ! git cherry-pick --no-commit "$c" >/dev/null 2>&1; then
      git cherry-pick --abort 2>/dev/null || git reset -q --merge
      die 1 "commit $c does not apply to $MAINT; bring it in by hand, in a commit that carries 'Imported-From: $c', then re-run"
    fi
    git commit -q --allow-empty --author="$(git log -1 --format='%an <%ae>' "$c")" \
      -m "$(git log -1 --format=%B "$c")" -m "Imported-From: $c"
    echo "published-sync: imported $c"
  done
fi

# --- step 2: export MAINT minus the excluded paths, worktree and index untouched ---
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 130' INT TERM
idx="$work/index"               # must not exist yet: an empty file is no index
GIT_INDEX_FILE=$idx git read-tree "$MAINT" || die 3 "cannot read $MAINT; nothing published"
git ls-tree -r -z --name-only "$MAINT" > "$work/paths" || die 3 "cannot list $MAINT; nothing published"
excluded < "$work/paths" > "$work/drop" || die 3 "cannot evaluate $EXCLUDE; nothing published"
GIT_INDEX_FILE=$idx git update-index -z --force-remove --stdin < "$work/drop" ||
  die 3 "cannot drop the excluded paths; nothing published"
blob() { git hash-object -w --stdin; }
put() { GIT_INDEX_FILE=$idx git update-index --add --cacheinfo "100644,$1,$2" ||
  die 3 "cannot add $2; nothing published"; }
if [ -n "$GUIDE" ]; then
  git cat-file -e "$MAINT:$GUIDE" 2>/dev/null || die 2 "no $GUIDE on $MAINT"
  put "$(git show "$MAINT:$GUIDE" | blob)" "$GUIDE_AS"
  [ -z "$KERNEL_AS" ] || put "$(printf '@%s\n' "$GUIDE_AS" | blob)" "$KERNEL_AS"
fi
put "$({ git show "$MAINT:.gitignore" 2>/dev/null || true
         printf '\n# maintainer-local paths: never committed on this branch\n'
         git show "$MAINT:$EXCLUDE"; } | blob)" .gitignore
tree=$(GIT_INDEX_FILE=$idx git write-tree) || die 3 "cannot write the tree; nothing published"
head_sha=$(git rev-parse "$MAINT")
if [ -n "$old" ] && [ "$tree" = "$(git rev-parse "$old^{tree}")" ]; then
  echo "published-sync: nothing to publish"
else
  {
    git log -1 --format=%s "$MAINT"
    echo
    if [ -n "$prev" ] && git merge-base --is-ancestor "$prev" "$MAINT" 2>/dev/null; then
      git log --no-merges --format='- %s' "$prev..$MAINT"
    else
      git log -1 --format='- %s' "$MAINT"
    fi
    echo
    echo "Published-From: $head_sha"
  } > "$work/msg"
  if [ -n "$old" ]; then
    new=$(git commit-tree "$tree" -p "$old" -F "$work/msg") || die 3 "cannot commit; nothing published"
    git update-ref "refs/heads/$PUB" "$new" "$old" ||   # compare-and-swap
      die 3 "$PUB moved while publishing; re-run"
  else
    new=$(git commit-tree "$tree" -F "$work/msg") || die 3 "cannot commit; nothing published"
    git update-ref "$ref" "$new" "" || die 3 "$PUB appeared while publishing; re-run"
  fi
  echo "published-sync: $PUB now $new (from $head_sha)"
fi

# --- step 3: push both branches ---
if [ "${PUBSYNC_NO_PUSH:-0}" = 1 ]; then
  echo "published-sync: PUBSYNC_NO_PUSH=1, stopping before the push"
  exit 0
fi
git push -q "$REMOTE" "refs/heads/$MAINT:refs/heads/$MAINT" "refs/heads/$PUB:refs/heads/$PUB" ||
  die 3 "push failed; re-run: git push $REMOTE $MAINT $PUB"
```

## 4. Portable vs blueprint

- **Portable (carry over):** the three phases and their order; the
  `Published-From:` / `Imported-From:` trailer pair as the only state; the
  allowlist check before any apply; the temporary-index export; git's own
  evaluation of the exclude rules; the compare-and-swap advance; the hook trio
  and copy-not-link installation.
- **Fill in per project:** branch names, remote, the exclude file's rules,
  the allowlist regex, the operator guide and the files injected in its name,
  and the variable prefix.

## 5. Pitfalls and sharp edges

- **Every maintainer commit publishes both branches.** The hook pushes, so
  the maintainer branch is never a place for resting local work; use another
  branch, or `PUBSYNC_OFF=1` for one commit.
- **A fresh clone has no hooks** until `install-hooks` runs. Hooks are not
  cloned; the first commit in a new clone publishes nothing and refuses
  nothing.
- **An operator commit outside the allowlist stops the sync** for every later
  commit too, because the import runs first. That is the design: the stop
  names the commit, and the maintainer brings it in by hand, with the
  `Imported-From:` trailer the next run looks for.
- **Pre-push checks only the tip tree.** History on the published branch
  keeps any excluded path an earlier tip held. This is an accepted residual;
  say so to whoever relies on the branch, and rewrite history only as a
  deliberate, announced act.
- **A hooks path into the tree breaks on the other branch.** Copy the hooks;
  do not point `core.hooksPath` at a directory the published branch lacks.
- **An empty temporary file is not an index.** `mktemp` then
  `GIT_INDEX_FILE=<that file> git read-tree` fails ("index file smaller than
  expected"); give `read-tree` a path that does not exist yet.
- **Hook environments carry `GIT_DIR`.** Unset `GIT_DIR`, `GIT_WORK_TREE` and
  `GIT_INDEX_FILE` before initialising the scratch repository the exclude
  evaluation uses, or `git init` and `check-ignore` act on the real one.

## The operator guide the published branch carries

The published branch is worked by people, and often by their agents, who do
not see the maintainer's tooling. The guide is the one file that tells them
where their edits stop. It is written on the maintainer branch and injected as
the published branch's agent-guide file, so it cannot be edited downstream.

- **A boundary table.** What the operator MAY edit (the contract files) and
  what they must NOT edit (roles, playbooks, plugins, scripts, tests,
  configuration). When a request needs one of those, stop and say so; never
  write an ad-hoc script or a direct API call around a missing capability.
  Behaviour the guide does not describe is reported, not improvised.
- **An effects table per entry point**: each command the operator may run,
  what it does, and a column saying whether it is read-only, writes, or is
  guarded (needs an explicit flag or confirmation).
- **Rules.** Preview with the dry run AND show the contract diff before
  applying. A run reporting "changed=0" is not evidence; read the state back.
  Never trigger a physical or network-cutting action on one's own initiative.
  Never flip an apply flag inside the contract.
- **Committing.** Commit only the contract files changed, with a message
  naming the target and the change; never the vault password file, backups or
  ignored files; push only when asked.
- **A projection table on the maintainer side.** The maintainer's graph maps
  each guide section to the node that owns its fact. After any change to an
  owner node, the mapped sections are re-checked, and the guide changes in the
  same commit as the owner.

## 6. Tests that cover it

The cases to build before adopting, each in a throwaway repository with a
bare remote:

- the first export from a maintainer branch with excluded files, nested
  excluded directories and a `!` re-include; the published tree holds exactly
  the expected paths plus the injected files;
- an existing local or remote published branch without a valid export
  trailer exits 1 and preserves the operator's tree and both tips;
- an immediate re-run prints `nothing to publish` and creates no commit;
- an operator commit inside the allowlist is imported once, with its author
  and an `Imported-From:` trailer, and a second run does not import it again;
- an operator commit outside the allowlist exits 1 naming the commit and
  the paths, and changes neither branch;
- an operator commit that does not apply leaves no cherry-pick in progress;
- a diverged published branch exits 1 and moves nothing;
- the worktree and the real index are byte-identical before and after an
  export with uncommitted changes present;
- a commit on the published branch in the maintainer clone is refused; a
  push of a published tip holding an excluded path is refused; a deletion
  push is not;
- the post-commit hook does nothing during a rebase, a cherry-pick or a
  merge, and a failing sync leaves the commit in place.

- **How to run the tests:** `<the plant's test command for shell tooling>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/testing/staged-index-commit-gate.md` (also
  works in a temporary index, there only to gate a commit);
  `tool-corpus/ops/outgoing-tree-secret-gate.md` (the publication-time secret
  scan a published branch also wants).
- **Library pages:** `library-corpus/cli/git.md`.
- **Sources:** git documentation for `check-ignore`, `read-tree`,
  `update-index`, `commit-tree`, `update-ref` and githooks; distilled from
  practice.

## 8. Changelog

- 2026-11-20: created from a harvest, with its implementation, from a
  generated delivery branch proven in live publications and corroborated by a
  hand-stripped branch that had no enforcement; generalized and smoke-run in a
  scratch repository; the source project's tests were not mined, so §6 states
  the cases to build.
