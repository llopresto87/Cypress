# plant.sh: one install per base, copied per case. Source it; needs bash.
#   plant_cache_init               point PLANT_CACHE (exported) at the install
#                                  cache; a suite's dispatcher calls it once
#   plant_base <hosts> [flags...]  install once into the cache, keyed by hosts
#                                  and flags; sets PLANT_BASE to that directory.
#                                  $PLANT_BASE.out and $PLANT_BASE.err hold that
#                                  first install's stdout and stderr, and
#                                  $PLANT_BASE.log both, stdout first
#   plant_dir <hosts> [flags...]   print the directory plant_base fills
#   plant_copy <dst>               cp -a the last plant_base into <dst>
# Under tests/run.sh, which exports GATE_POOL_DIR, every suite of the run shares
# one cache in the gate's temp root and the gate removes it; run alone, a suite
# gets a cache of its own, and PLANT_CACHE_OWNED names it for the suite's EXIT
# trap. The suites run in parallel, so each base is built under a lock. A base
# is read-only: a case copies it, or reads it, and never writes into it. A case
# that asserts first-install behavior reads the base's own .out/.err/.log, or
# installs fresh.
PLANT_SEED_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PLANT_BASE=""

plant_cache_init() {
  if [ -n "${GATE_POOL_DIR:-}" ]; then
    PLANT_CACHE="$GATE_POOL_DIR/plant-cache"; PLANT_CACHE_OWNED=""
  else
    PLANT_CACHE="$(mktemp -d)"; PLANT_CACHE_OWNED="$PLANT_CACHE"
  fi
  mkdir -p "$PLANT_CACHE"; export PLANT_CACHE
}

# --copy is install.sh's default link mode (LINK_MODE="copy"), so a flag list
# with or without it names the same install and the same base.
plant_dir() {
  local words="" w
  for w in "$@"; do [ "$w" = --copy ] || words="$words $w"; done
  printf '%s/%s\n' "${PLANT_CACHE:?plant.sh: call plant_cache_init first}" \
    "$(printf '%s' "${words# }" | tr -c 'A-Za-z0-9._-' '_')"
}

# The lock is a directory holding its builder's pid. A waiter takes over a lock
# whose builder is gone (no such pid, or no pid written a minute after mkdir).
plant_base() {
  local lock holder rc
  PLANT_BASE="$(plant_dir "$@")"; lock="$PLANT_BASE.lock"
  mkdir -p "${PLANT_BASE%/*}"
  while [ ! -f "$PLANT_BASE.ok" ]; do
    if mkdir "$lock" 2>/dev/null; then
      printf '%s\n' "${BASHPID:-$$}" > "$lock/pid"
      rc=0; _plant_build "$@" || rc=$?
      rm -rf "$lock"
      return "$rc"
    fi
    holder="$(cat "$lock/pid" 2>/dev/null || true)"
    if { [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; } \
        || { [ -z "$holder" ] && [ -n "$(find "$lock" -maxdepth 0 -mmin +1 2>/dev/null)" ]; }; then
      [ "$(cat "$lock/pid" 2>/dev/null || true)" = "$holder" ] && rm -rf "$lock"
      continue
    fi
    sleep 0.2
  done
}

_plant_build() {  # under the lock: install into PLANT_BASE, then mark it .ok
  local w flags=()
  for w in "${@:2}"; do [ "$w" = --copy ] || flags+=("$w"); done
  rm -rf "$PLANT_BASE" "$PLANT_BASE.ok"; mkdir -p "$PLANT_BASE"
  bash "$PLANT_SEED_ROOT/install.sh" "$1" --project-dir "$PLANT_BASE" ${flags[@]+"${flags[@]}"} \
    >"$PLANT_BASE.out" 2>"$PLANT_BASE.err" \
    || { echo "plant_base: install.sh $* failed: $(tail -3 "$PLANT_BASE.err" | tr '\n' ' ')" >&2; return 1; }
  cat "$PLANT_BASE.out" "$PLANT_BASE.err" > "$PLANT_BASE.log"
  touch "$PLANT_BASE.ok"
}

plant_copy() {
  [ -n "$PLANT_BASE" ] || { echo "plant_copy: call plant_base first" >&2; return 1; }
  mkdir -p "$1" && cp -a "$PLANT_BASE/." "$1/"
}
