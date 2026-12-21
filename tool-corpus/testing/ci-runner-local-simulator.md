# Tool: ci-runner-local-simulator

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). This page is a **BLUEPRINT**: a stack-neutral
> *pattern*, not a portable script. The adopting plant builds it against its own
> CI system, infrastructure API, and repo layout.

## 0. Identity

- **Category:** testing
- **Name:** ci-runner-local-simulator
- **Language / runtime:** any (the pattern is language-agnostic; typically a
  bash/script driver plus a query against the CI/infra API)
- **Stability:** **blueprint only**: no portable implementation; the value is
  the two-tier reconstruction pattern and its hard rules

## 1. What it does

Reconstructs the CI agent's environment **locally** so a developer can run any
repo command exactly as the real runner would, without pushing a commit and
waiting for the pipeline. It exists to collapse the edit → push → wait → read-log
loop into a local run, and to stop each project from re-inventing a fragile,
hand-maintained "fake CI env" that drifts from the real one.

## 2. Interface & invocation

```sh
ci-local.sh [--project <id>] -- <command to run as the runner would>
#   --project: which project/pipeline to simulate (required if ambiguous)
#   everything after -- : the repo command to execute in the reconstructed env
```

- **Inputs:** a project/pipeline selector; the command to run; a **declarative
  project-manifest block** that names the infra source and variable sets (no
  target/host literals baked into the script).
- **Outputs:** the command's own output, run in an environment populated as CI
  would populate it; a clear failure if the target is ambiguous (see §3).
- **Preconditions:** access to the live infrastructure/CI API for the portable
  values; the machine-local file for host-only values.

In **pipeline mode** (§3) the tool runs a whole hosted pipeline definition
instead of one command:

```sh
ci-local.sh pipeline <definition> [--compile-only] [--preflight] [--fetch] \
  [--options <tool-only options file>]
```

| Exit | Meaning |
|---|---|
| 0 | the run succeeded, or a compile-only run or a preflight was clean |
| 1 | the pipeline failed (a job timeout included) |
| 2 | refused before any step ran (the definition or the options are invalid) |
| 3 | tool or connection error: the controller lost the host (ssh exit 255, or no end frame), the host-side runner crashed (its own non-255 exit, no end frame), the host key is not pinned, the workspace is busy |
| 130 | cancelled by the operator |

The host runner that loses its controller records the run as cancelled and a
crashed host runner as an error, because they are different faults with
different remedies. A failure to fetch the run record keeps the run's own
status and prints the record path.

## 3. Approach / algorithm

**Two-tier environment reconstruction**, the core durable idea:

1. **Portable / project-level tier:** values that are the same for any agent
   running this project (variable groups, non-secret config, service coordinates)
   are **queried live from the infrastructure/CI API** at run time, so they never
   go stale in a checked-in copy.
2. **Machine-local / host-only tier:** values that are specific to *this*
   developer's machine (local paths, local credentials, a personal token) live in
   a **separate local file** that is never committed and never queried from
   shared infra.

   The two tiers are merged into the process environment, then the requested repo
   command runs as if the real runner had populated it.

**Config is fully declarative.** All target/infra coordinates come from a
**project-manifest block**, not baked-in literals, so the same simulator serves
**many projects unchanged**; adding a project is a manifest entry, not a code
edit.

**Hard rule: fail loud on ambiguity.** If the target is ambiguous (multiple
candidate projects, pipelines, or hosts match), the tool **must FAIL and
enumerate every candidate by name**; it must **never silently guess** one.
Silently picking a candidate reconstructs the wrong environment and produces
confidently-wrong local results, which is worse than not running.

### Pipeline mode

A pipeline interpreter compiles the hosted pipeline definition (templates,
parameters, conditions) the way the CI service would, then runs every step on
a remote host, or builds locally and ships the images. The definition's schema
is the CI platform's (for example `library-corpus/platform/azure-pipelines-yaml.md`).

- **Three ways to run less than everything:** compile-only prints the expanded
  plan; preflight only reads, and states every known difference from the real
  service before anything runs; a tool-only options file holds what differs
  from the pipeline's defaults, so the definition itself stays the one the
  service runs.
- **One option builder for every ssh call:** a pinned host key, no agent, X11
  or port forwarding, batch mode, identities-only. An interactive exception is
  named where it is made.
- **Secrets travel over the control channel's stdin** into a tmpfs runtime
  directory on the host, never as shipped files.
- **Platform identities default to `https://<tool>.invalid/`** (the collection
  URI, the server URL a step reads), and preflight names each step that
  references one, so a step that would call the real service is visible
  before it runs.
- **Each step in its own session:** `setsid`, stdin from `/dev/null`,
  `GIT_TERMINAL_PROMPT=0`, so no step can wait on a prompt.
- **Job-scoped cleanup:** background processes a step leaves live until the
  job ends, as on the real service; then every step's process group is
  killed. Record output still held open after the step's script is gone.
  Containers the engine started belong to no process group and are found
  through the engine.
- **Clones are read-only unless `--fetch`,** and every git call passes
  `--no-optional-locks`, so a simulated run never changes the checkout it
  reads.
- **Every ending writes a run record:** the engine objects present after the
  run against those present before, and every absolute path a non-secret
  value names. The last output line is `record: <path>`.
- **Masking:** each non-empty line of a multi-line secret is masked, and so are
  its base64, percent-encoded and JSON-escaped forms. A secret a step sets
  joins the mask set before anything reads the line that set it. Masking keeps
  state across read-buffer boundaries and decodes UTF-8 incrementally, so a
  secret split across two reads is still masked. A log fetched without a run
  ending is cut to its structural fields.
- **Credentials in remote URLs:** a persisted token is written only for an
  https origin whose host equals the supplied collection URI's host. An
  http(s) URL loses its whole userinfo; an ssh URL keeps its user. Every
  derived form joins the mask set.
- **State that outlives the run stays outside the workspace.** A run counter
  inside a disposable workspace restarts, so image tags collide and overwrite
  the rollback images.
- **Expand macros in artifact names,** as the service does: a literal
  `name.$(System.JobAttempt)` makes consumers report every step as not
  reached.
- **A pipeline resource alias binds the newest succeeded local run** unless
  `pipelineRuns.<alias>` pins one.
- **Follow the platform's current behaviour,** even where it is inefficient.
  Improving on it is a separate change.
- **Keep the tool's working copies outside every tree a gate scans,** or a
  repository gate reads the simulator's clones as the project's files.

## 4. Portable vs blueprint

- **Blueprint (the whole page):** there is no stack-neutral implementation to
  copy. The adopting project builds the driver against its own CI system's API,
  its own secret store, and its own manifest format.
- **Durable across every implementation:** (a) the two-tier split: live-queried
  project values vs a local host-only file; (b) declarative manifest config with
  no baked-in target literals; (c) fail-loud-and-enumerate on ambiguity; (d) in
  pipeline mode, the exit table, the single ssh option builder, secrets over
  stdin, session-per-step and job-scoped cleanup, the run record, and masking
  of every derived form of a secret.

## 5. Pitfalls and sharp edges

- **Silently guessing the target** is the cardinal sin: it yields a plausible
  but wrong environment. Enumerate and stop.
- **Baking target/host literals into the script** couples it to one project and
  defeats reuse; keep everything in the manifest.
- **Committing the host-only tier** leaks local credentials and makes the "local"
  file drift into a shared fiction; keep it out of version control.
- **Trusting a stale checked-in copy of project values** reintroduces the drift
  the live query exists to prevent.
- **Simulation is not the pipeline.** A local run approximates the runner; it
  does not replace a real CI run for the gate of record.
- **Push containment by URL rewrite is escapable.** A `url.<mirror>.insteadOf`
  rule handed in through `GIT_CONFIG_GLOBAL` is gone for any step that sets
  `GIT_CONFIG_GLOBAL=/dev/null` (by reading, not by an executed push): run a
  simulation with no write-capable token and skip push, PR and publish steps.
- **`{{.State.Health.Status}}` errors on a container without a healthcheck:**
  read it guarded (`tool-corpus/ops/container-deploy-pipeline.md` §3).
- **A git call that sets a work-tree variable must also pin its cwd.** With
  the work tree set and the cwd elsewhere, only the subtree under the cwd was
  staged (observed in practice on a live run).
- **A runner that tightens its umask for secrets restores the inherited umask
  for child steps.** Otherwise every file a step writes comes out 0600, and a
  second container user cannot read it (observed in practice).

## 6. Tests that cover it

Cover: an ambiguous target produces a non-zero exit that lists all candidates by
name; a fully-specified target reconstructs the expected variable set; host-only
values come from the local file, not the shared query; adding a project is a
manifest-only change.

- **How to run the tests:** `<the plant's test command for its implementation>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/ops/container-deploy-pipeline.md` (the pipeline
  whose runner environment this simulates); `tool-corpus/ops/env-secret-rotation.md`
  (the secret file the host-only tier may read from);
  `tool-corpus/testing/failure-signature-triage.md` (consumes the result files
  the runs reconstructed here produce, so N baseline runs are cheap);
  `tool-corpus/testing/remote-stub-fixture.md` (the opposite direction: fakes
  the remote tools so a script that drives a remote host can be unit-tested).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-07-16: created by docs-librarian.
- 2026-11-20: pipeline mode (§2, §3): compile-only and preflight, the
  0/1/2/3/130 exit table, one ssh option builder, secrets over stdin,
  session-per-step and job-scoped cleanup, the run record, masking of derived
  secret forms, and two live-run pitfalls (§5). By harvest.
- 2026-12-21: pipeline-mode fidelity (run counter, artifact-name macros, resource
  pinning) and containment pitfalls. By harvest.
