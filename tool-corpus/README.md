# Tool corpus

**Project-agnostic, durable** reusable tools. `install.sh <host> --expertise propose`
lists a page when its `stack:` matches the plant's manifests, and
`install.sh <host> --expertise <id>` places it; new pages enter through the **harvest** protocol
(`protocols/harvest.md`). The artifact mirror of `agent-corpus/` (roles) and
`skill-corpus/` (procedures), and the cross-project mirror of a plant's tool
catalog exactly as `library-corpus/` mirrors its library wiki and
`legal-corpus/` its legal leaves.

## Purpose

A plant builds durable tools during its life (kernel §3.8, `toolcraft`). Most of
the value worth keeping lies in the **capability and the approach** (what the tool
does, its interface shape, the algorithm behind it); the one project's wiring is
the plant's. When that capability is genuinely stack-neutral, this corpus
holds it, so the next plant starts from a working tool (or a clear blueprint) instead
of rebuilding it.

The next plant's `toolcraft` and `grow` **check this corpus first**: if a
matching tool exists, it seeds the project's `docs/graph/tools/<name>.md` from
it as the orientation layer, adopting the portable implementation when the stack
matches, or re-authoring against the project's own stack (test-first) when it
does not.

## Exit code changes since v11

Project copies keep their old behaviour until replaced. Check CI wrappers,
retry rules and warning-only gates when adopting these pages. Exercise each
changed failure path. In particular, exit 3 means the tool could not answer.
Confirm the operation is safe to repeat before retrying it. Cancelling a
local driver can leave work running remotely.

| Page | Condition | v11 | Current |
|---|---|---|---|
| [Pipeline driver](ops/chained-pipeline-run-driver.md) | Cannot run or read outcome / cancelled | Unspecified | 3 / 130 |
| [Azure DevOps driver](ops/chained-pipeline-run-driver-azure-devops.md) | Cannot run or read outcome / missing credential variable / cancelled | 1 / 2 / unspecified | 3 / 3 / 130 |
| [Container deploy](ops/container-deploy-pipeline.md) | Invalid declaration / command or transport failure / cancelled | Stage-dependent | 2 / 3 / 130 |
| [Container scan and aggregation](ops/container-vuln-scan-and-aggregate.md) | Failed target or missing, stale, malformed or incomplete reports | 2 | 3 |
| [Disposable test identity](ops/disposable-test-identity-provisioner.md) | Invalid invocation | 1 | 2 |
| [Environment secret rotation](ops/env-secret-rotation.md) | Usage error / Git unavailable | 1 / 2 | 2 / 3 |
| [Hashed lock closure](ops/hashed-lock-closure-check.md) | Resolver cannot run | 2 | 3 |
| [Outgoing tree secret gate](ops/outgoing-tree-secret-gate.md) | Cannot read a commit candidate file | Unspecified | 3 |
| [Owner-scoped seed](ops/owner-scoped-idempotent-seed.md) | Required environment variable missing | 2 | 3 |
| [Registry digest resolver](ops/registry-digest-resolver.md) | Network, authentication or unsupported media type prevents resolution / cancelled | 2 / unspecified | 3 / 130 |
| [Resolved dependency gate](ops/resolved-dependency-gate.md) | Unreadable capture, failed build or no resolved node | 2 | 3 |
| [Self-signed certificate](ops/self-signed-tls-cert.md) | Existing pair refused / invalid host or SAN input / generation or mode failure | 1 for mismatched names, otherwise tool-dependent | 1 / 2 / 3 |
| [Session cost profiler](ops/session-cost-profiler.md) | Unreadable transcripts / cancelled | 1 / unspecified | 3 / 130 |
| [Local CI simulator](testing/ci-runner-local-simulator.md) | Job failure / invalid configuration / tool or connection failure / cancelled | Unspecified | 1 / 2 / 3 / 130 |

## What belongs here (surface + portable implementation, durable)

- The capability the tool provides and the recurring operation it exists for.
- Its interface shape: invocation, inputs, outputs, in general form and never
  one project's paths or arguments.
- The portable implementation, **when the tool is genuinely stack-neutral** (a
  self-contained script with no third-party or project dependencies, like the
  seed's own `graph-lint.py` and `agent-lint.py`).
- The approach or algorithm, and the idioms for using it that hold over time.
- Pitfalls inherent to the tool.

## What stays OUT (project-bound, ephemeral)

These are the *plant's* concern and belong in its `docs/graph/tools/<name>.md`,
never here:

- Project names, domain nouns, paths, credentials, or dataset shapes.
- Plant-bound specifics: a dependency locked to one project's pin, a call-site
  bound to one repo's layout, an environment only this project has. A version
  fact about what the tool drives (the minimum version of a CLI it calls, a flag
  that changed) is admissible when that tool's release notes or docs state it; a
  security fact and a calendar date are not (`library-corpus/README.md`, "What
  stays OUT").
- Anything that reads like this project's operations instead of a reusable tool.

## The withdraw-ready bar for a procedure or a tool

The corpora share one admission bar, the withdraw-ready bar
(`library-corpus/README.md`): a page lands only when a new plant could adopt it
instead of rediscovering its subject. For a library that means the plant need
not run a research-scout on its surface. For a tool page, and for a
`skill-corpus/` page, it means a plant can **build the tool, or run the
procedure, from the page alone**: every input, step, default and failure it
needs is on the page or on a page it names, and nothing is left for the reader
to work out from the source plant. The library bar's provenance rule holds here
too: a fact a plant observed, which upstream contradicts or is silent on, stays,
labelled as observed with its conditions and what the docs say.

## The stack field

A tool page may carry a `stack:` field, the same field a stack-keyed skill page
carries (`skill-corpus/README.md`, "Stack-keyed pages"), in a frontmatter block
that opens the page:

```yaml
---
stack:
  - library-corpus/<key>/<library>
---
```

Each entry is a library-corpus id. The selective placement (SPEC-0001 §6)
proposes a tool page only through this field, when the plant's manifests match
a library it names; a page without it is never proposed, and whether a plant
adopts it stays `grow`'s judgment. A stack-neutral tool carries no `stack:`.
`python3 tests/seed-lint.py` fails a `stack:` entry that names no library-corpus
page.

## Layout

```
tool-corpus/<category>/<name>.md
```

- Keyed by **category, not project**: one page per tool.
- `<category>`: the kind of work the tool does. Currently populated:
  - `ops`:
    - delivery: deploy pipelines, chained pipeline-run driving (with an Azure
      DevOps arm), large-artifact staging, registry digest resolution, image
      pin linting, syncing a generated published branch from a maintainer
      branch;
    - secrets and certificates: secret rotation, cert generation,
      structured-secret field detection, source-default credential gating,
      outgoing-tree secret gating at publication and staging;
    - configuration: layered-config merge verification, declared-variable
      existence auditing, renamed-config-key auditing, orphaned scoped-config
      auditing, live-state probing into declared config, declared-consumer
      link generation, config-driven server response harnessing,
      structure-only reduction of a secret-bearing configuration export;
    - dependencies and vulnerabilities: hashed-lock closure checking, resolved
      dependency gating with its version matrix, container vulnerability scan
      aggregation, not-affected statement generation;
    - test identities and data: disposable test-identity provisioning,
      owner-scoped data seeding;
    - device and API adapters: lenient response parsing;
    - scheduled work: the two guards a sweep needs across replicas;
    - agent sessions and graphs: destructive-command guarding, session cost
      profiling, bounded source-packet routing for small-context models,
      citation-anchor resolution, agent-guidance layer linting, spec scope
      tripwires;
    - gates: aggregating independent gates under one runner, with the record
      grammar a multi-step gate reports in;
    - documents: self-contained HTML reports generated from hand-written CSV,
      Markdown-to-word document chains.
  - `testing`: smoke suites, behavior-baseline capture, in-network end-to-end
    driving, fire-and-forget command observation, live contract checking,
    CI-runner simulation, remote-host stub fixtures, failure-signature
    triage, working-tree snapshots, authentication-parity oracles, parallel
    suite running, tiered validation ladders, staged-index commit gating,
    long-stage progress running, batched mutant running, sandboxed browser
    test running, static config-contract gating, cross-implementation parity
    verification, test-hygiene linting, touched-file lint hooks.

  Further categories such as `scaffolding`, `codegen`, `data`, and `analysis`
  are added as they are harvested.
- `<name>`: the canonical id, lowercased, kebab-case.

## Rules

- **Agnostic or it does not belong here.** No project name, domain noun, path,
  credential, or dataset shape. If you cannot describe the tool without naming
  the plant, it is not ready to harvest.
- **Durable or it does not belong here.** A tool bound to one project's pin or
  one repo's layout is the plant's, not the seed's. A tool that serves one stack
  belongs here with a `stack:` field (above). A corpus page reads like a
  general-purpose utility's own README, not one project's runbook step.
- **Orientation, not gospel.** Adopt the portable implementation only when the
  stack matches; otherwise treat the page as a blueprint and re-author against
  the project's real stack, test-first. Confirm the tool still fits before use.
- **A portability claim is a gate, not an adjective.** `tests/test-tool-corpus.sh`
  compiles every shell and Python implementation on a page declaring
  `Stability: portable`, exercises the behaviour of the pages that ship a
  runnable one, and fails a run whose selector matched almost nothing. Code an
  adopting project is invited to run as-is, that nobody has run, is the same
  green lie a gate that asserts nothing is. So a page either earns the word or
  says `blueprint`, which is an honest and common answer.
