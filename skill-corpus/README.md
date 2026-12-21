# Skill corpus: suggested skills

**Project-agnostic, durable, optional procedures**, the procedure mirror of
`agent-corpus/` (roles) and `tool-corpus/` (artifacts), and of the reference
corpora `library-corpus/` and `legal-corpus/`. A procedure here is withdrawn by `grow` and
`toolcraft` when a project needs it. Every page carries node frontmatter
(below), so any of them can also be placed with
`install.sh <host> --expertise <id>`. New pages enter through the **harvest**
protocol (`protocols/harvest.md`).

## Purpose

A skill is a **procedure**: the disciplined sequence for doing a recurring kind
of work well. An *agent* is a role (who does the work) and a *tool* is an
artifact (code that runs). The seed's `skills/` holds the fixed **core
methodology** every plant inherits (planning, spec-authoring, test-first,
ADR-writing, and the rest). This corpus holds the **optional** procedures a
project may or may not need (a migration recipe, a data-reset dance, a release
choreography), so the next plant instantiates a ready sequence instead of
rediscovering it.

## What belongs here (procedure, durable)

- A procedure statable with **no plant identity** (no project name, domain
  noun, path, host, or credential) whose steps each name the gate they clear.
  Naming a widely portable substrate is fine when that substrate *is* the
  procedure's subject (a container runtime, an SSH transport); what disqualifies
  a page is binding to one repo's layout or one project's pins. (A *role* is
  held to the stricter bar of `agent-corpus/README.md`.)
- A **stack-bound** procedure, at a stack key (below): one that only makes
  sense on a given library, framework or platform, such as an upgrade across a
  framework's major lines, provided it still holds no plant identity.
- Stated by **composing** the protocols, skills and agents it runs under, by
  reference, so each discipline, and the rules of the agent a procedure runs
  under, keep their one home. A page names what it composes and states only its
  own steps.
- Recurring across **independent** project lineages.
- Complete: a page lands only when a plant can run the procedure from the page
  alone, the procedure form of the withdraw-ready bar (`tool-corpus/README.md`,
  "The withdraw-ready bar for a procedure or a tool"; the bar itself is
  `library-corpus/README.md`'s).

## What stays OUT

- A procedure bound to one repo's layout or one project's pins: the plant's
  own, authored fresh.
- A security fact (a CVE id, an advisory, an exposure warning), a calendar date,
  or a project's own version. A version fact the library's release notes or docs
  state, written with the step it qualifies (the minimum version a step needs,
  the line an upgrade page carries its subject across, a version where a step's
  behaviour changes), is admissible, as in the library corpus
  (`library-corpus/README.md`, "What stays OUT" and "A major line is not a
  pin").

## Layout

```
skill-corpus/<name>.md          a generic procedure
skill-corpus/<key>/<name>.md    a stack-keyed procedure
skill-corpus/<name>/            its companion folder, when it has one
```

One page per suggested procedure, kebab-case id, describing the skill in
general (orientation to instantiate, not the plant's copy). `<name>` is unique
across the whole corpus, keys included, because a placed page lands at
`docs/graph/skills/<name>.md`, whichever form its id takes: `skill-corpus/<name>`
for a generic page, `skill-corpus/<key>/<name>` for a stack-keyed one. Each page
opens with its node frontmatter (below), then an optional-procedure
blockquote naming what it composes and its parameters, then `When to apply`,
the procedure itself, and `Reference files`. Each step names the move it
replaces, and a hard boundary sits, paired with its right move, in the step
that owns it.

Currently populated:

- Flat, by the kind of work:
  - Test-first and verification: `deploy-gated-red-green`,
    `mutation-verify`, `prove-red-after-green`, `evidence-first-conversion`
    (seed-authored by the owner's decision of 2026-11-30: the one-time
    conversion of a plant grown before 8.7.0, proposed by the graft's
    evidence-first migration).
  - Sessions and continuity: none here; the save before a compaction is the
    core skill `skill.baton-pass`, installed in every plant.
  - Performance: `judge-a-speedup-by-ab` (accept or refuse a speed-up by
    measurement).
  - Migration and legacy recovery: `framework-version-migration`,
    `vendor-dependency-from-dead-registry`, `specify-from-existing-code`
    (rebuilding a whole system's contracts from its code).
  - Delivery and hosts: `deploy-fleet-on-remote-docker-host`,
    `harden-docker-host`, `same-origin-web-edge`, `drive-hosted-cicd-cli`,
    `live-patch-stopgap`, `release`, `operator-compressed-fix-path`,
    `triage-unresolved-required-variable`, `dead-hostname-audit`,
    `third-party-handover`, `deploy-disposable-target-stack` (a throwaway
    live instance for a smoke run, a pentest or a demo).
  - Declarative infrastructure and devices: `add-infrastructure-object-safely`,
    `provision-records-from-unstructured-input`,
    `characterize-undocumented-device-protocol`, `recover-a-headless-device`,
    `genericize-config-to-examples`, `agent-operable-operations-repo` (the
    agent-facing layer of a repository that operates live systems).
  - Security: `fleet-security-review`, `adversarial-pentest-passes`,
    `vulnerability-reduction-by-version-bumps`,
    `residual-finding-exploitability-judgment`,
    `close-a-cross-owner-exposure`.
  - Personal data and audit: `erase-a-subject-across-stores`,
    `tamper-evident-audit-register`.
  - Review reports: `change-review-report` (the self-contained report a
    reviewer accepts or rejects a substantial change from without reading the
    diff, discarded on acceptance unless the plant must keep review evidence).
  - Data for review and rendering: `seed-demo-world-for-manual-ui-review`,
    `review-rendered-ui`.
  - Agents and process: `evolve-agent-charter`, `unit-of-work-retrospective`.
  - Writing in a language: `humanizer-corpus-it` (the owner's corpus
    skill for composing and revising Italian prose, imported on 2026-12-12
    with its companion folder; its English counterpart is merged into
    `skills/humanizer`, which every plant gets).
- Stack-keyed:
  - `maven`: `spring-boot-major-line-upgrade`, `offline-legacy-build-harness`.
  - `npm`: `angular-major-upgrade`.
  - `nuget`: `dotnet-integration-test-harness`.
  - `pub`: `local-android-demo-build`.
  - `pypi`: `converge-records-over-http-api`, `ansible-change-apply-loop`.
  - `platform`: `drive-azure-pipelines-cli`.
  - `galaxy`: `managed-edge-read-only-triage`, `shared-line-qos-design`,
    `network-device-change-operating-protocol`.

## Node frontmatter

Every page, generic or stack-keyed, opens with this block, so the selective
placement (SPEC-0001 §6) can place it as a routable skill node at
`docs/graph/skills/<name>.md`. The installer refuses a page without it by
name, before it writes anything:

```yaml
---
name: <name>
description: <one line: the procedure, and the exact triggers that invoke it>
id: skill.<name>
tier: 2
kind: skill
title: <name>, <one-line description>
owns:
  - <name>.<fact>
requires:
load_when:
  - "<the phrase a developer would type>"
prevents: <the failure a plant meets without the procedure>
stack:
  - library-corpus/<key>/<library>
est_tokens: <measured: the file's bytes over four>
---
```

- `owns:` keys are unique across the seed and every corpus, so a placed page
  never contests a fact another node owns.
- `load_when:` holds the phrases a plant session types when it needs the
  procedure, with no plant name in them; the plant's router matches a task
  against them.
- `prevents:` names the failure its absence produces, not the title again.
- `est_tokens:` is measured, not guessed: a placed node whose figure is not
  within twice the plant's own word count measure fails its `graph-lint.py`.
- `stack:` is a stack-keyed page's alone (below); a generic page omits it.
- A page the owner must start by name, because a router that selected it
  would start a gated change from a passing phrase, says so in its
  `description`, holds its own name in every `load_when:` phrase, and adds
  `disable-model-invocation: true`, the manual-only flag Claude Code reads.
  The flag stops only the harness's own selection: a graph router can still
  load the node, and in the main session that load counts as an opening only
  when the operator asked. A worker that loads such a page never applies it;
  it returns the decision or request in its handback, and the session acts
  when the operator asks.
- A worked example in a page is titled as an illustration of shape: its facts
  are not evidence after the date they were read.

The page carries no `origin:`; the installer writes `origin: corpus@<seed
version>` when it places the page, generic or keyed.

- `language:` (optional, flat pages only) is the primary subtag of the
  language the procedure writes in (`en`, `it`). `--expertise propose` offers
  the page to a plant whose `deliverable_language` has that subtag.
- `seed_only:` (optional) lists companion files, by their path inside the
  folder, that the seed keeps and never places.

## Companion folder

A page whose body links to material a single page cannot hold, such as
references and scripts, keeps it in the directory beside it with the page's
own name:
`skill-corpus/<name>/` for `skill-corpus/<name>.md`. The page links into it by
that relative path (`<name>/references/x.md`), so the link resolves in the
seed and, after placement, in the plant: `--expertise` places the folder at
`docs/graph/skills/<name>/`, each file recorded with its own hash and kept
through the same refresh, edit and `--check` rules as the page, and each
harness projection carries it one level down, at `<host>/skills/<name>/<name>/`
(SPEC-0001 EXPERTISE_PLACES_A_SKILLS_COMPANION_FOLDER). A file listed in
`seed_only:` stays in the seed: `humanizer-corpus-it` keeps its 950 KB
historical excerpts file there, and the two scripts that read it say how
they fall back without it. A seed skill keeps its companion folder the same
way, at `skills/<name>/<name>/`, placed on every install
(SEED_SKILL_PLACES_ITS_COMPANION_FOLDER). No `.md` inside the folder is a corpus page;
`python3 tests/seed-lint.py` reads the folder as the page's.

## Stack-keyed pages

A stack-keyed page lives at `skill-corpus/<key>/<name>.md`, where `<key>` is a
`library-corpus/` key (`maven`, `npm`, `pub`, `galaxy`, `platform`, and the rest
that README lists). Three things hold for it:

- **It specializes by reference.** When a generic page covers the procedure in
  general (`framework-version-migration.md` for an upgrade), the keyed page
  names it and adds only the steps the stack needs; it never restates the
  generic page.
- **It holds no plant identity.** The stack is its subject; a project, a host,
  a path or a pin is not.
- **It names its stack.** Its node frontmatter adds `stack:`, one or more
  library-corpus ids, and the presence of any of them in a plant's inventory
  is what makes the page a candidate to withdraw. `python3 tests/seed-lint.py`
  fails a keyed page whose key the library corpus does not define, a keyed
  page with no `stack:`, a flat page with one, and a `stack:` entry that names
  no library-corpus page.

## The withdraw contract (consumed by `grow`, `toolcraft` and commission)

`protocols/harvest.md` ("The suggested-skill corpus") owns this contract: when
a project hits a repeatable procedure the core `skills/` don't cover, check
this corpus first, and instantiate a match into the project's
`docs/graph/skills/<name>.md` (its home) from
`docs/graph/templates/skill.template.md`. A stack-keyed page is a match only
when the plant's inventory declares a library its `stack:` names. If none
matches, author it fresh as a project skill; its durable, agnostic form becomes
a harvest candidate. No manifest proposes a generic page: grow and graft place
one when the plant's work needs the procedure, by listing its id
(`--expertise skill-corpus/<name>`), and the stamp's `expertise` record then
keeps it refreshed like a keyed page.
