# Tool: container-deploy-pipeline

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool, NOT a project
> runbook — the adopting plant re-authors the blueprint sections against its own
> container tool and host layout, test-first.

## 0. Identity

- **Category:** ops
- **Name:** container-deploy-pipeline
- **Language / runtime:** bash (host needs only a container/orchestration CLI —
  **no language toolchains**, since building happens inside the builder)
- **Stability:** portable surface + **blueprint** implementation (the remote/host
  and container-tool steps are filled against the adopting stack)

## 1. What it does

A single staged, verbose driver for the whole lifecycle of a remotely-deployed
container image: **preflight → build → deploy → healthcheck → containment →
smoke → report**, plus `release`, `rollback` and a read-only `doctor` as
first-class stages. It exists to stop every project
from re-growing the same brittle "ssh in, docker build, hope it came up" script,
and to encode one hard discipline: **the released bits are the tested bits**.
Every deploy and rollback pins an **immutable tag + digest**, never a floating
ref (`latest`, a branch name), so what runs is exactly what was built and
verified.

## 2. Interface & invocation

The stable contract is a subcommand + flags surface. Names are illustrative; the
shape is the durable part.

```sh
deploy.sh <stage> [flags]
#   stages:  doctor | preflight | build | deploy | containment | release
#            | rollback | smoke | report | up (all)
#   flags:   --no-build        reuse the current image, skip the build stage
#            --partial         rebuild only changed layers (no --no-cache)
#            --no-smoke        deploy without running the smoke gate
#            --tag <ref>       operate on a specific immutable tag (deploy/rollback)
#            --service <svc>   rollback: only this service, its dependencies untouched
#            --down            GRANT: stop/remove the running container(s)
#            --remove-orphans  GRANT: remove containers the file set no longer names
#            --dry-run         print the exact argv each step would run, run nothing
```

- **Inputs:** a stage selector; optional flags; deploy target + registry
  coordinates supplied by **config/env**, never baked into the script.
- **Outputs:** per-stage banners to stdout; a non-zero exit on the **first**
  failing stage (fail-fast); the deployed image's resolved tag+digest echoed so
  it can be recorded; a before/after estate report per deploy (§3, "Deploy
  scope report and destructive grants"); the `report` stage prints the image
  IDs actually running.
- **Exit codes:** 0 clean; 1 a finding (an unhealthy or missing container, a
  leak, a failed smoke or doctor check); 2 the declaration is invalid (missing
  configuration, a bad version argument, an unknown stage); 3 could not run (a
  build or transport command failed, state unreadable, xtrace); 130 cancelled.
- **Preconditions:** the container CLI is present on the invoking host; the
  registry is reachable and authenticated; the deploy target answers preflight.

Key semantic distinctions that must survive re-authoring:

- **`build`** produces an artifact tagged with an **immutable** id (e.g. a
  content or commit-derived tag) and pushes it.
- **`release`** only **re-tags and re-pushes an already-built artifact**; it
  **never rebuilds**. Promotion moves the exact bytes that passed the gates;
  rebuilding at release time would ship untested bits. It validates the version
  argument before tagging anything (`[[ "$v" =~ ^v?[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || die "invalid semver"`)
  and promotes ONE tested image to `:<version>` and to a moving human-facing
  alias. `build` may move `:latest`; nothing that deploys reads a moving alias.
- **`deploy` / `rollback`** always pull a specific **tag + digest**. Rollback is
  just a deploy of a previously-good immutable ref: no rebuild, no guesswork.
  Rolling back one service exports that service's tag variable to the previous
  tag, pulls only it, then `up -d --no-deps <svc>` and `ps <svc>`.
- **`doctor`** is read-only and changes nothing: one `[ok]`, `[warn]` or
  `[FAIL]` line per check, names only, never a value, exit 1 on any FAIL.

## 3. Approach / algorithm

1. **Preflight** — cheap reachability and precondition checks first (target
   answers, registry auth valid, required config present). Fail here before
   spending a build.
2. **Build** — build inside the builder using **BuildKit cache mounts** so
   dependency layers and package caches persist across builds; tag with an
   immutable id and push. `--partial` skips `--no-cache`; the default is a clean
   build for release candidates.
3. **Deploy** — pull the pinned tag+digest on the target and start the
   container(s). Never deploy a floating ref.
4. **Healthcheck** — poll the **container's own healthcheck** (the orchestrator's
   health status / the image's declared `HEALTHCHECK`), **not a host-side port
   probe**. A port probe **false-fails** whenever the service is healthy but its
   port is not published to the host (internal-only networks, reverse-proxy
   fronting, sidecars). An image with no `HEALTHCHECK` (and no compose
   `healthcheck:`) has no health status at all: the engine omits `State.Health`,
   so `docker inspect -f '{{.State.Health.Status}}'` fails with
   `map has no entry for key "Health"`, and a script that discards stderr reads
   an empty string, which proves nothing while looking like a check. Read it
   guarded: `{{if .State.Health}}{{.State.Health.Status}}{{else}}nohc:{{.State.Status}}{{end}}`.
   `nohc:running` is its own outcome, reported as "no healthcheck declared,
   running", never as healthy; whether it passes the gate is a stated policy.
   Inventing a probe the image may not ship is the wrong fix: it marks a healthy
   service unhealthy. Classify `unhealthy`, `exited` and `dead` as bad and fail
   at once; anything else is pending. Poll with a bounded timeout, print the
   pending set every Nth poll, and carry each container's `RestartCount` in the
   status line (a crash loop reads as `starting` forever otherwise). On failure
   or timeout print the orchestrator's `ps` and the last 40 to 80 log lines of
   each pending service.
5. **Containment** — where loopback binding is the containment and no
   firewall is applied, this check IS the containment. After deploy, list the
   target's listeners (`ss -ltnH` over ssh); any listener not on loopback (the whole
   IPv4 loopback block, and `[::1]`) and not in an explicit allowlist (`:443`, `:80`,
   `:22`, …) is `LEAK`, exit 1. A listing that
   fails or returns no line is exit 3, never clean. For a local target, read
   `docker ps --filter label=com.docker.compose.project=<p>` for ports published
   on `0.0.0.0:` or `[::]:`. An exposure the owner accepted is a named
   allowlist entry that cites its deviation record and carries a review
   trigger: a gate that is red on every run hides the next real failure.
6. **Smoke** — run the post-deploy smoke gate (see the http-smoke-suite tool);
   `--no-smoke` opts out explicitly for emergency pushes.
7. **Report** — print the image IDs running now, and the estate report below.
8. **Fail-fast throughout** — any stage's failure aborts the pipeline with a
   non-zero exit and a labelled banner; `up` runs the stages in order and stops
   at the first failure.

`doctor` runs on its own, before a first deploy or when one fails for no
visible reason. It checks: the tools are present; the source repositories are
present; the env file is present, holds no unresolved placeholder, and has the
expected mode; no script or env file carries CRLF line endings; the target is
reachable. Observed in practice: a secret value containing `$` breaks when the
env file leaves it unquoted, so the check greps that such values are
single-quoted (`library-corpus/container/docker-compose.md` owns how compose
interpolates an env file).

### Deploy scope report and destructive grants

- **A destructive option is a grant.** Removing orphans, or `down`, is threaded
  as a parameter from the pipeline definition to the template parameter, the
  exported environment and the CLI flag, default off at every layer; no layer
  below re-decides it. A grant that reaches a layer mis-modelled (a string where
  a boolean belongs, an unknown value) is refused hard before the first
  removal: a quiet downgrade to the safe behaviour teaches nothing.
- **Hoist a grant out of a per-file loop.** Inside a loop that brings up one
  compose file at a time under one project name, `--remove-orphans` on each
  iteration evicts the stacks the earlier iterations just built. Run one
  invocation over the whole ordered file set instead.
- **The dry run prints the argv it would run.** A dry run that drops
  `--remove-orphans` from its printout reports the safe version of a dangerous
  command.
- **The estate decides, not the exit code.** Every deploy writes a before/after
  report of the estate (containers, networks, volumes in scope and out of it)
  with a finding code per difference, and fails on any non-pass. The `down`
  step's `exit_code` is null, not 0, when no `down` ran. An estate that cannot
  be enumerated is `uncomputable` and fails: a re-run cannot reconstruct the
  inventory from before the deploy.
- **A scoped deploy can cut an out-of-scope container off.** Removing a network
  that a container outside the deploy's scope uses leaves that container
  running without the network, while health checks that do not cross it stay
  green. The estate report is where it shows.
- **One estate assertion, shared.** The exit contract lives on a single
  assertion that every path reuses (the shell driver and any script twin); a
  copy per path is how one home swallows it with `|| true` and the other with a
  caught exception.

## 4. Portable vs blueprint

- **Portable:** the stage decomposition, the immutable-tag discipline, the
  build-once/release-promotes rule, the "poll the container's own health, not a
  host port" rule with its no-healthcheck outcome, the containment allowlist,
  the grant threading and estate report, the fail-fast + per-stage-banner
  control flow, the flag surface. These are stack-neutral and should be preserved verbatim in intent.
- **Blueprint (fill against your stack):** the actual container/orchestration
  commands (single-container CLI vs a compose/orchestrator up), how you reach the
  remote host (ssh, an agent, a control-plane API), how you read the health
  status, and how the registry is authenticated. Present these as slots the
  adopting project wires to its own tooling.

Blueprint skeleton (stack-neutral scaffolding; container/remote commands are
placeholders to fill):

```bash
#!/usr/bin/env bash
set -euo pipefail
case "$-" in *x*) echo "refusing to run under xtrace: it prints secrets" >&2; exit 3;; esac
cd "$(dirname "${BASH_SOURCE[0]}")"   # agent and CI shells reset the cwd

banner() { printf '\n=== %s ===\n' "$1"; }
# 0 clean, 1 finding, 2 declaration invalid, 3 could not run, 130 cancelled
stop() { local rc="$1"; shift; echo "$*" >&2; exit "$rc"; }
need() { [ -n "${!1:-}" ] || stop 2 "set $1"; }
trap 'exit 130' INT TERM

# --- config comes from env / a config file, never baked in ---
need DEPLOY_TARGET
need REGISTRY
IMAGE="$REGISTRY/<name>"

preflight() {
  banner "preflight"
  # reachability + auth + required-config checks; fail here, cheaply
  : # <fill: ping target, verify registry login, assert config present>
}

build() {
  banner "build"
  local tag="$1"                       # immutable id (content/commit-derived)
  local cache=--no-cache; [ -z "${PARTIAL:-}" ] || cache=""
  # BuildKit cache mounts keep dependency layers warm across builds
  DOCKER_BUILDKIT=1 <build-cmd> \
    ${cache:+"$cache"} \
    -t "$IMAGE:$tag" . || stop 3 "build failed"    # <fill: your builder>
  <push-cmd> "$IMAGE:$tag" || stop 3 "push failed"     # <fill>
}

release() {                            # promote ONLY — never rebuild
  banner "release"
  local from="$1" to="$2"
  [[ "$to" =~ ^v?[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || stop 2 "invalid semver: $to"
  <pull-cmd> "$IMAGE:$from" || stop 3 "pull failed"   # the already-built, already-tested bytes
  <retag-cmd> "$IMAGE:$from" "$IMAGE:$to" || stop 3 "retag failed"
  <push-cmd> "$IMAGE:$to" || stop 3 "push failed"
}

deploy() {                             # always pin tag + digest
  banner "deploy"
  local ref="$1"                       # tag@digest
  # <fill: on DEPLOY_TARGET, pull $IMAGE:$ref and (re)start container(s);
  #  each command ends in `|| stop 3 "..."`>
}

healthcheck() {                        # poll the CONTAINER's own health
  banner "healthcheck"
  local fmt='{{.Name}} {{if .State.Health}}{{.State.Health.Status}}{{else}}nohc:{{.State.Status}}{{end}} restarts={{.RestartCount}}'
  local deadline=$(( SECONDS + ${HEALTH_TIMEOUT:-120} )) n=0 line pending bad states
  while :; do
    states=$(docker inspect -f "$fmt" <container-ids>) || { echo "cannot read container state"; return 3; }
    [ -n "$states" ] || { echo "no container to check"; return 1; }
    pending=() bad=()
    while read -r line; do             # <fill: the container ids of this deploy>
      case "$line" in
        *" healthy "*|*" nohc:running "*) ;;   # nohc: reported apart, never "healthy"
        *" unhealthy "*|*" nohc:exited "*|*" nohc:dead "*) bad+=("$line") ;;
        *) pending+=("$line") ;;
      esac
    done <<< "$states"
    (( ${#bad[@]} == 0 )) || { printf 'BAD: %s\n' "${bad[@]}"; <ps-and-tail-logs>; return 1; }
    (( ${#pending[@]} == 0 )) && return 0
    (( ++n % 10 )) || printf 'pending: %s\n' "${pending[@]}"
    (( SECONDS < deadline )) || { printf 'timed out: %s\n' "${pending[@]}"; <ps-and-tail-logs>; return 1; }
    sleep 3
  done
}

rollback() { deploy "$1"; }           # deploy a known-good immutable ref
# one service: export <SVC>_TAG=<previous>; pull <svc>; up -d --no-deps <svc>; ps <svc>

smoke() {
  banner "smoke"; [ -n "${NO_SMOKE:-}" ] && return 0
  [ -x ./smoke.sh ] || { echo "no runnable ./smoke.sh" >&2; return 3; }
  local rc=0; ./smoke.sh || rc=$?
  case $rc in 0|1|2|3|130) return "$rc" ;; *) echo "smoke could not run (exit $rc)" >&2; return 3 ;; esac
}

case "${1:-up}" in
  preflight) preflight ;;
  build)     need TAG; build "$TAG" ;;
  release)   need FROM; need TO; release "$FROM" "$TO" ;;
  deploy)    need TAG; deploy "$TAG" ;;
  rollback)  need TAG; rollback "$TAG" ;;
  smoke)     smoke ;;
  up)        need TAG; preflight; [ -n "${NO_BUILD:-}" ] || build "$TAG"; \
             deploy "$TAG"; healthcheck; smoke ;;
  *) echo "unknown stage: $1" >&2; exit 2 ;;
esac
```

## 5. Pitfalls and sharp edges

- **Host-side port probes false-fail.** The most common bug this tool prevents:
  a healthy container whose port is not published to the host reads as "down" to
  a `curl localhost:PORT` probe. Poll the container's own health status, and
  for an image that declares no healthcheck that status does not exist: read it
  through the guarded template of §3 step 4 and report the outcome as its own,
  never as healthy.
- **Sourcing the env file reverses precedence.** `set -a; . .env` overrides
  values already exported in the caller's shell, while compose interpolation
  lets the shell win. Per-machine overrides for a local target (edge ports, bind
  address, base URL) are supplied in the caller's shell and never written into
  the shipped env file.
- **xtrace prints every secret the script expands.** Refuse to run when `-x` is
  set (`case "$-" in *x*)`).
- **Agent and CI shells reset the working directory.** Resolve every path from
  the script's own location.
- **A small host without swap runs out of memory building in parallel.** Build
  serially, the most memory-hungry service first while memory is free, and
  print free memory after each service.
- **A fingerprint tag needs a source that has one.** A tag built from the
  repositories' commit SHAs gets a constant for a checkout without git, so the
  same tag can name different source: refuse, or mark the tag.
- **Unconditional cleanup removes the rollback target.** A reclaim-disk step
  running `docker container prune -f` then `docker image prune -af` on
  `always()` removes every stopped hand-started container and then its image,
  also after a failed run, while a rollback by re-queue needs the old image on
  the host. Check inline copies, not only the template flag.
- **Protect host data by naming every path that destroys it** (`rsync
  --delete`, `compose down -v`, a volume or system prune, the agent's
  work-folder cleanup), and keep host preparation create-only: never re-own or
  re-mode an existing folder.
- **Rebuilding at release time ships untested bits.** If `release` rebuilds, the
  promoted image is not the one the gates passed. Promotion must re-tag an
  existing artifact only.
- **Floating tags erase reproducibility.** Deploying/rolling back to `latest` or
  a branch name means "what runs" drifts. Always pin tag + digest.
- **Silent partial builds.** `--partial` reusing a stale cached layer can hide a
  dependency change; use clean builds for release candidates, partial only for
  fast local iteration.
- **A deploy record states intent, not outcome.** A green pipeline log, a
  recorded tag and a successful promotion all describe what was *asked for*;
  what is running is a property of the runtime, and it is one command away:
  read the artifact's own identity from inside the running container and compare
  it to the digest the deploy pinned. A rollback that repointed a tag without
  restarting, a stale layer, and a hand-patched host all look identical in the
  log and different in the container. (`protocols/verify.md` owns the general
  rule this is an instance of: evidence is what was observed *this run*.)
- **Every stage must address the same engine.** If `build` and `release` act
  on the local engine while `deploy` and `rollback` address the remote one,
  the deploy asks for a tag the remote never received. Either build on the
  target, or push from where you build and authenticate the pull where it is
  issued: a pull sent to a remote engine carries the client's registry login,
  and a deploy run on the target's own engine needs the login there. Without
  it the failure shows up only at the pull. A bind-mount source follows the
  same rule: with a remote engine it is a path on the engine's host, and a
  relative source is a trap there (`library-corpus/container/docker-compose.md`,
  General pitfalls). Give bind sources as absolute paths that exist on the
  target.

## 6. Tests that cover it

A durable version is authorized by tests before cataloging in a plant. Cover at
minimum: each stage fails fast on an injected precondition failure; `release`
never invokes the build path; deploy/rollback reject a non-immutable ref; the
healthcheck loop times out (not hangs) when health never turns green.

- **How to run the tests:** `<the plant's test command for shell tooling>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/testing/http-smoke-suite.md` (the smoke gate
  this pipeline runs); `tool-corpus/ops/self-signed-tls-cert.md` (cert material a
  deployed TLS endpoint may need).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-07-16 — created by docs-librarian.
- 2026-09-22 — folded in the deploy-provenance pitfall: a deploy record states
  intent, and what is running is read from the running artifact (§5), by
  docs-librarian.
- 2026-10-05: folded in the one-engine pitfall: every stage addresses the
  engine that runs the container, and bind sources are absolute paths on that
  engine's host (§5), by docs-librarian.
- 2026-11-20: corrected the health poll (an image without a healthcheck has
  no health status; guarded template, its own outcome, immediate failure on
  unhealthy/exited/dead, diagnostics on timeout); added the `doctor` and
  `containment` stages, release version validation, single-service rollback,
  the destructive-grant and estate-report rules, and the precedence, xtrace,
  cwd, memory and fingerprint pitfalls.
- 2026-12-21: the skeleton exits by one grammar (missing configuration and bad
  arguments 2, a failed build or transport command 3, cancel 130); pitfalls on
  unconditional cleanup and host data. By harvest.
