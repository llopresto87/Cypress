# Tool: env-secret-rotation

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool: the safety rails
> and the subcommand shape are portable; adopt them verbatim.

## 0. Identity

- **Category:** ops
- **Name:** env-secret-rotation
- **Language / runtime:** bash + `openssl` (CSPRNG) + `git` (tracking check)
- **Stability:** **portable**: a self-contained script with no project-specific
  wiring

## 1. What it does

Safely rotates secrets held in a `.env`-style file (`KEY=value` lines). It exists
because hand-editing a secret file is where credentials leak: into shell
history, into a git commit, into a truncated file, into terminal scrollback. This
tool makes rotation atomic, order-preserving, and permission-safe, and it refuses
the unsafe cases outright rather than trusting the operator to remember them.

## 2. Interface & invocation

Per-**secret-class** subcommands, because generated and supplied secrets have
different safe input paths:

```sh
rotate.sh [--env-file <path>] generate <KEY>  # CSPRNG value made locally, written in place
rotate.sh [--env-file <path>] set      <KEY>  # externally-supplied value read from STDIN ONLY
rotate.sh [--env-file <path>] all             # every generated key, then every supplied key
rotate.sh [--env-file <path>] --check         # report which keys still hold placeholder defaults
```

- **Inputs:** the target key name; for `set`, the secret value **on stdin only**
  (never argv, never an env var, never echoed). The `.env` file path from
  `--env-file <path>` or `--env-file=<path>`, else from config.
- **Outputs:** the rewritten file (same path, in place); for `--check`, a report
  **by key NAME only**, never the value, and a non-zero exit if any placeholder
  remains.
- **Exit codes:** 0 done (or `--check` clean); 1 `--check` found a placeholder;
  2 usage error or a refused request (tracked file, missing file, empty value,
  a key on `INIT_ONCE_KEYS` for `generate`); 3 could not run (`git` absent, so
  tracked-ness cannot be proven; xtrace on).
- **Preconditions:** the file exists and is **not tracked by git**; write access.
  A missing file is refused ("bootstrap first"), never created: a rotation that
  creates the file has guessed every other key in it.

## 3. Approach / algorithm

- **Generated class (`generate`):** draw a value from a CSPRNG
  (`openssl rand -base64 N` / `-hex`), never from `$RANDOM` or a timestamp.
- **Supplied class (`set`):** read the value from **stdin only** (`read -rs` /
  `cat`). Keeping it off argv keeps it out of the process table and shell
  history; not echoing keeps it out of scrollback. An empty read is refused
  ("no <KEY> provided on stdin (nothing written)"), never written as an empty
  secret.
- **`all`:** generated keys first, then the supplied keys in a fixed,
  documented stdin order (one value per line), so a caller can pipe them. A
  class with no key configured is skipped. Stage all values in memory and
  reject invalid or duplicate names and missing values before rewriting.
  An empty batch leaves the file alone.
- **Argument rails:** `--env-file` with no value, or a value starting with
  `--`, dies "requires a path value" instead of falling through to the default
  path; an unknown `--flag` dies; a bare positional after the key is ignored
  and never taken as a secret value.
- **Atomic in-place rewrite:** write the new file to a **temp file** in the same
  directory, replace every requested `KEY=value` while copying other lines
  (preserve comments, blanks, ordering), append missing keys, then `mv` the
  temp over the original. A crash mid-write never leaves a half-written secret
  file. The temp file and its cleanup `trap` live in a **subshell**: a global
  `trap … EXIT` / `trap - EXIT` clobbers the caller's EXIT trap when the code is
  sourced as a library, and a RETURN trap fires on the caller's return and
  trips `set -u`.
- **Permission floor, never widened:** the new file takes the existing mode
  intersected with `600` (`$(( 8#$mode & 8#600 ))`), read with
  `stat -c '%a'` (GNU) and else `stat -f '%Lp'` (BSD/macOS). A bare `chmod 600`
  widens a `400` file. Any side file that will hold a secret is created
  `( umask 077; : > "$file" )` before the value is written.
- **Refuse tracked files:** ask git from **the file's own directory**
  (`git -C <dir of file> ls-files --error-unmatch -- <name>`), never from the
  caller's working directory, which may sit in another repository or in none.
  If it succeeds the file is tracked: **refuse and exit non-zero**. Rotating
  a tracked secret file commits the secret; the fix is to untrack it first,
  not to proceed. The rail states its failure direction: a directory inside
  no work tree is one no repository tracks, so the rotation proceeds; with no
  `git` available the rail cannot prove anything, so it **refuses** rather
  than reading "could not ask" as "untracked".
- **`--check` mode:** scan for values still equal to known placeholder/template
  sentinels (e.g. `changeme`, `REPLACE_ME`, empty) and report the **key names**
  that still hold them; exit non-zero if any remain, so CI can gate on it.

## 4. Portable vs blueprint

- **Portable (use as-is):** the whole thing: subcommand split, stdin-only input,
  atomic temp+trap+mv rewrite, permission floor, tracked-file refusal, and
  `--check`. This is genuinely stack-neutral (bash + openssl + git).
- **Fill in:** the file path, the list of placeholder sentinels, and which byte
  length each generated secret class needs.

Portable skeleton:

```bash
#!/usr/bin/env bash
set -euo pipefail
# WARNING: never run this under xtrace (set -x): it echoes secret values.
case "$-" in *x*) echo "refusing: set -x leaks secrets" >&2; exit 3;; esac

die() { echo "$1" >&2; exit "${2:-2}"; }
ENV_FILE="${ENV_FILE:-}"
# Space-separated key lists for `all`; the stdin order of SUPPLY_KEYS is the documented one.
GENERATE_KEYS="${GENERATE_KEYS:-}" SUPPLY_KEYS="${SUPPLY_KEYS:-}"
# Keys a datastore reads only when it initializes an empty data directory,
# e.g. INIT_ONCE_KEYS="DB_PASSWORD DB_ROOT_PASSWORD" (space-separated).
INIT_ONCE_KEYS="${INIT_ONCE_KEYS:-}"

refuse_generate_if_init_once() {   # its value must reach the database first
  case " $INIT_ONCE_KEYS " in *" $1 "*)
    echo "refusing: $1 is on INIT_ONCE_KEYS. Make a value (openssl rand -base64 32)," >&2
    echo "  change it inside the database first, then write it with: rotate.sh set $1" >&2
    exit 2;;
  esac
}

warn_if_init_once() {
  case " $INIT_ONCE_KEYS " in *" $1 "*)
    echo "warning: $1 is applied only when the datastore initializes an empty" >&2
    echo "  data directory. An initialized one keeps the old credential: change it" >&2
    echo "  inside the database first, or re-initialize the data directory." >&2;;
  esac
}

refuse_if_tracked() {                  # asked from the file's own directory
  local dir name
  dir="$(cd "$(dirname "$ENV_FILE")" && pwd)"; name="$(basename "$ENV_FILE")"
  if ! command -v git >/dev/null 2>&1; then
    echo "refusing: git is not available, so $ENV_FILE cannot be proven untracked" >&2; exit 3
  fi
  git -C "$dir" rev-parse --is-inside-work-tree >/dev/null 2>&1 || return 0  # in no work tree
  if git -C "$dir" ls-files --error-unmatch -- "$name" >/dev/null 2>&1; then
    echo "refusing: $ENV_FILE is git-tracked; untrack it first" >&2; exit 2
  fi
}

keys=() values=() count=0
queue_key() {
  local i
  [[ $1 =~ ^[a-zA-Z_][a-zA-Z0-9_]*$ ]] || die "invalid key name (nothing written)"
  for ((i=0; i<count; i++)); do
    [[ ${keys[i]} != "$1" ]] || die "duplicate key $1 (nothing written)"
  done
  keys[count]=$1; values[count]=$2; count=$((count + 1))
}

rewrite_batch() (                      # subshell: the trap never touches the caller's
  trap 'exit 3' ERR
  mode="$(stat -c '%a' "$ENV_FILE" 2>/dev/null || stat -f '%Lp' "$ENV_FILE")"
  safe="$(printf '%o' $(( 8#$mode & 8#600 )))"   # intersect: never widen a 400 file
  tmp="$(umask 077; mktemp "${ENV_FILE}.XXXXXX")"; trap 'rm -f "$tmp"' EXIT
  found=()
  while IFS= read -r line || [ -n "$line" ]; do
    for ((i=0; i<count; i++)); do
      if [[ "$line" == "${keys[i]}="* ]]; then
        line="${keys[i]}=${values[i]}"; found[i]=1; break
      fi
    done
    printf '%s\n' "$line"
  done < "$ENV_FILE" > "$tmp"
  for ((i=0; i<count; i++)); do
    [ -n "${found[i]:-}" ] || printf '%s=%s\n' "${keys[i]}" "${values[i]}" >> "$tmp"
  done
  chmod "$safe" "$tmp"; mv "$tmp" "$ENV_FILE"
)

generate_key() {
  refuse_generate_if_init_once "$1"
  local val                             # errexit ignores a failed $( ) in an argument
  val="$(openssl rand -base64 "${BYTES:-32}" | tr -d '\n')" && [ -n "$val" ] ||
    die "openssl failed (nothing written)" 3
  queue_key "$1" "$val"
}

set_key() {                            # one value from stdin, never empty
  local val; IFS= read -rs val || true; echo >&2
  [ -n "$val" ] || die "no $1 provided on stdin (nothing written)"
  queue_key "$1" "$val"
}

args=()
while [ "$#" -gt 0 ]; do
  case "$1" in
    --env-file) [ "$#" -ge 2 ] && [[ "$2" != --* ]] || die "--env-file requires a path value"
                ENV_FILE="$2"; shift 2;;
    --env-file=*) ENV_FILE="${1#--env-file=}"; [ -n "$ENV_FILE" ] || die "--env-file requires a path value"; shift;;
    --check) args+=("$1"); shift;;
    --*) die "unknown option: $1";;
    *) args+=("$1"); shift;;
  esac
done
set -- "${args[@]+"${args[@]}"}"       # positionals past the key are ignored, never a value
[ -n "$ENV_FILE" ] || die "set ENV_FILE or pass --env-file <path>"
[ -f "$ENV_FILE" ] || die "$ENV_FILE does not exist: bootstrap first (it is never created here)"

case "${1:-}" in
  generate) [ -n "${2:-}" ] || die "usage: rotate.sh generate <KEY>"
            refuse_if_tracked; generate_key "$2";;
  set)      [ -n "${2:-}" ] || die "usage: rotate.sh set <KEY>"
            refuse_if_tracked; set_key "$2";;
  all)      refuse_if_tracked; set -f  # no pathname expansion of configured key lists
            for k in $GENERATE_KEYS; do generate_key "$k"; done   # generated first
            for k in $SUPPLY_KEYS; do set_key "$k"; done;;        # then stdin, in order
  --check)  [ -r "$ENV_FILE" ] || die "cannot read $ENV_FILE" 3
            bad=0
            while IFS='=' read -r k v || [ -n "$k" ]; do
              case "$k" in ''|'#'*) continue;; esac   # blank and comment lines
              case "$v" in changeme|REPLACE_ME|""|CHANGE_ME) echo "placeholder: $k"; bad=1;; esac
            done < "$ENV_FILE"; exit "$bad";;
  *) die "usage: rotate.sh [--env-file <path>] {generate <KEY>|set <KEY>|all|--check}";;
esac
if [ "$count" -gt 0 ]; then
  rewrite_batch
  for k in "${keys[@]}"; do warn_if_init_once "$k"; done
fi
```

## 5. Pitfalls and sharp edges

- **`set -x` leaks every secret.** Under xtrace, the shell echoes the values it
  handles. The tool must **refuse to run** if xtrace is on (checked above), and
  the operator must never wrap it in a traced shell.
- **Value on argv leaks it** into the process table and shell history, which is
  why `set` reads stdin only (`core/method/secrets-posture.md` §1).
- **Non-atomic rewrite risks a truncated secret file** if the process dies
  mid-write; the temp+trap+`mv` pattern is not optional, and it runs in a
  subshell so a sourcing caller keeps its own EXIT trap.
- **`chmod 600` on the temp file widens a stricter file.** The skeleton once
  did exactly that to a `400` file, against its own "never widen". Intersect
  the existing mode with `600` instead (§3).
- **A missing flag value falls through to the default path.** `--env-file`
  followed by nothing, or by another flag, would rotate the default file
  without a word; refuse it (§3).
- **Rotating a git-tracked file commits the secret**: refuse rather than
  proceed.
- **A tracked-ness check run from the wrong directory answers the wrong
  question.** `git ls-files` run from the caller's working directory asks
  the repository *that directory* belongs to; a secret file in another
  repository, or a caller outside any, gets "not tracked" for a file that is
  tracked. And a check written as "any git failure means untracked" passes
  silently when `git` is missing. Ask from the file's own directory, and
  decide each failure direction on purpose (§3).
- **Rotating a datastore credential in the file does nothing to an
  initialized datastore.** The official database images read their credential
  variables only when they initialize an empty data directory; once it holds a
  database the variables are ignored (`library-corpus/container/postgres.md`,
  `library-corpus/container/mysql.md` and `library-corpus/container/mongo.md`,
  "Environment, first start only"). A new value written here meets a database
  that still expects the old one, and the services that read the file fail to
  connect on their next restart. The order that works on a live data
  directory:
  1. change the credential **inside the database** while the old one still
     works (MySQL `ALTER USER '<user>'@'<host>' IDENTIFIED BY ...`;
     PostgreSQL `ALTER ROLE`, or `psql`'s `\password`, which "encrypts it, and
     sends it to the server as an `ALTER ROLE` command" so the new password
     stays out of the history and the server log);
  2. write the same value into the file with `set` (stdin only);
  3. restart or recreate the services that read it.

  Re-initializing the data directory instead also works, and destroys the
  data. List such keys in `INIT_ONCE_KEYS`. The tool then refuses `generate`
  for them, because a value written before step 1 is one the database does not
  know yet, and `set` prints this warning after it writes.
- **`--check` must report names, not values**, or the safety check itself becomes
  a leak (logs, CI output).

## 6. Tests that cover it

For `all`, omit the last supplied value after staging earlier values and
verify that the original bytes and mode survive. Repeat with a duplicate
key, then check a successful batch replaces and appends keys together.

Cover: `generate` produces a high-entropy value and preserves all other lines
byte-for-byte; `generate` on a key listed in `INIT_ONCE_KEYS` refuses and
leaves the file unchanged, `set` on such a key prints the re-initialization
warning, and rotating any other key does neither; `--check` skips comment and
blank lines; `set` reads stdin and never appears on argv; a tracked file is
refused when the tool is run from a directory outside its repository; a file
in a directory inside no work tree is rotated; with `git` absent from `PATH`
the tool refuses; `--check` exits non-zero iff a placeholder remains and prints only key
names; an interrupted rewrite leaves the original intact.

- **How to run the tests:** `<the plant's test command for shell tooling>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/ops/self-signed-tls-cert.md` (another local
  credential-material generator); `tool-corpus/ops/container-deploy-pipeline.md`
  (consumes the rotated secrets at deploy time);
  `tool-corpus/ops/disposable-test-identity-provisioner.md` (the same CSPRNG,
  print-once, owner-only-permission discipline applied to test identities).
- **Library pages:** `library-corpus/container/postgres.md`,
  `library-corpus/container/mysql.md`, `library-corpus/container/mongo.md`
  (which variables apply only on first initialization).
- **Sources:** distilled from practice; PostgreSQL `psql`
  `\password` (<https://www.postgresql.org/docs/current/app-psql.html>).

## 8. Changelog

- 2026-07-16: created by docs-librarian.
- 2026-10-05: enriched by tool-smith: the
  initialize-once datastore credential pitfall with its rotation order, and an
  `INIT_ONCE_KEYS` warning in the skeleton.
- 2026-10-05: review fixes. `generate` refuses a key on `INIT_ONCE_KEYS`,
  because it wrote a value the database did not know yet, against the page's
  own order; `set` keeps the warning. `--check` skips comment and blank lines,
  which it used to report as placeholders.
- 2026-10-14: the tracked-file rail asks git from the secret file's own
  directory instead of the caller's, and states its failure direction:
  outside every work tree it proceeds, without `git` it refuses (§3, §4
  skeleton, §5, §6). By harvest.
- 2026-11-20: the rewrite intersects the existing mode with `600` instead of
  widening a `400` file, and keeps its temp file and trap in a subshell; argument
  rails for `--env-file`, refusal of an empty stdin value and of a missing file,
  the `all` subcommand, `umask 077` for secret side files, and one exit table
  (usage and refusals 2, `git` absent 3). By harvest.
