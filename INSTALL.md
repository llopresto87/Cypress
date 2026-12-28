# INSTALL.md

How to put CYPRESS into a project, keep it up to date, and take it out again.

There is one entry point: [`INSTALL_PROMPT.md`](INSTALL_PROMPT.md). Paste it
into an agent-capable chat, meaning a coding tool's chat that can run commands
in your repository, and it does the whole job in two parts. First it *places*
every seed file (the files this repository ships) into your project; then it
*grows* your project's `docs/graph/` into a complete, full-depth knowledge
graph. `install.sh`, documented below, is only the placement step that prompt
runs. The growth follows `docs/graph/protocols/grow.md`, including its
**completeness contract** (`grow.completeness-contract`), which binds the model
running the growth to write every node and leaf your code gives evidence for,
to full depth. This page is the reference for the shell installer and for the
housekeeping around that one flow: upgrade, uninstall and troubleshooting.

## Prerequisites

- **bash** 3.2 or newer (macOS/Linux/WSL; Git Bash on Windows). Not any
  POSIX shell: `install.sh` declares `#!/usr/bin/env bash` on its first line
  and runs `set -euo pipefail`, an option POSIX's `set` does not define, so
  `dash` and other strict `/bin/sh` implementations fail. The 3.2 floor is
  what the script holds itself to: its comments name the bash 4+ constructs
  it avoids for macOS.
- **Python 3.14** or newer. The installer runs short Python snippets to read
  an existing install stamp, fill the `plant:` entries of
  `docs/graph/index.md`, and write the Codex and GitHub Copilot files, and
  every script it places and every hook it wires runs on Python too; the seed's spec SPEC-0005 §5 is the one home of that
  floor. The installer uses `python3` when it is at the floor, else the first
  `python3.<n>` at or above it on `PATH`, and writes that interpreter's name
  into every hook command.
  With none on `PATH` it refuses before writing anything. When it ran on a
  `python3.<n>` because `python3` is older, it says so as a NEXT STEP: agent
  sessions run the graph tools as `python3 docs/graph/<tool>.py`, so put a
  `python3` at the floor first on `PATH` for them.
- The seed system unzipped or cloned somewhere stable. In the default
  copy mode the seed path is only read at install time; in `--symlink`
  mode the placed files reference the seed, so keep it at the path you
  installed from.

## One-shot install and grow

The main way to install and grow the seed, whichever coding tool you use,
is to paste [`INSTALL_PROMPT.md`](INSTALL_PROMPT.md) into an agent-capable chat.
That prompt runs one flow in three phases:

- **PLACE**: it runs `install.sh` to copy every seed file into your project.
  This phase may run from a chat rooted at the seed.
- **HAND OFF**: the prompt is entered again in a fresh session rooted at your
  project, because on a first install the session that placed the agents may
  not have registered them; see `docs/graph/method/delegation-bounds.md`,
  `delegation.harness-registration`.
- **GROW IN FULL**: the session carries out `docs/graph/protocols/grow.md` end
  to end, honoring its completeness contract so that every collection your code
  gives evidence for is covered.

The chat stays where the work is planned and coordinated, and it starts
investigation-class scouts and authoring-class authors to do it. The shell installer below
is the PLACE-phase mechanism, and you rarely call it directly.

From the seed system directory:

```sh
./install.sh <tool> [--project-dir PATH] [--symlink|--copy] [--force]
             [--environment-class CLASS] [--commit-attribution none|TRAILER]
             [--deliverable-language BCP47] [--comment-language BCP47]
             [--legal-corpus yes|no] [--legal-jurisdiction CC] [--print-config]
             [--expertise propose|<corpus-id>[,<corpus-id>...]]
             [--kernel-mode replace|compose] [--prompt-cache-ttl 1h|default]
```

`<tool>` is one of the list below. Every tool gets the kernel under both
names, `CLAUDE.md` and `AGENTS.md`: the first one placed holds it, and the
other is a symlink to it.
- `claude-code`: drops `CLAUDE.md` + `.claude/`. A charter that names
  `always_loads:` is composed into `.claude/agents/` with those nodes, and
  with the plant's [role adaptation](DOCUMENTATION.md#term-role-adaptation)
  of that role where one exists; after editing one of them, `install.sh claude-code --recompose-agents` rewrites
  `.claude/agents/` and `.claude/skills/` from the nodes on disk and no node. The
  [hooks](integrations/claude-code/README.md#hooks) include `.claude/resume-hook.py`
  and `.claude/compact-hook.py` for [recovery after compaction](integrations/claude-code/README.md#recovery-after-compaction).
  Delegated work is logged beside the selected plan, by default in
  `docs/graph/plans/spawns.jsonl`.
- `opencode`: for OpenCode 2, run as `opencode2` (OpenCode 1 is not
  supported). Drops `AGENTS.md` + `.opencode/` + `opencode.json`: each agent
  rendered in the host's own fields, its permissions from its tools and
  `delegates_to`, its `model:` line from the plant's model map,
  `docs/graph/models.md`; the hook core in `.opencode/hooks/` and the plugin
  that runs it, `.opencode/plugins/cypress.ts`
  ([opencode integration](integrations/opencode/README.md)). The lead may
  launch the seed's roster and each lint-clean agent your plant authored; the
  installer prints the added ones. A re-install over an earlier opencode plant
  moves the old agent files and config to backups.
- `codex`: installs `AGENTS.md`, composed roles in
  `.codex/agents/<role>.toml`, native skills in `.agents/skills/<name>/SKILL.md`
  and hooks for routing, status, compaction recovery and bounded Bash
  execution in `.codex/`. See
  [Codex post-install](#codex-post-install).
- `github-copilot`: deprecated, a frozen host
  ([ADR-0009](docs/decisions/adr-0009-host-support-tiers.md)); generates
  `.github/` from sources (transformed, not symlinked).
- `prime-agent`: drops `AGENTS.md` + `.prime/agent/` (skills, prompts,
  agents, the hook core in `hooks/` and the two extensions that run it,
  `settings.json`).
- `all`: runs `claude-code opencode prime-agent codex` in that order. Name
  `github-copilot` as well to install the frozen adapter.

### Examples

```sh
# Claude Code, current directory
./install.sh claude-code

# The first-class tools, explicit target
./install.sh all --project-dir ~/code/my-project

# Replace without the per-file warning (the backup is still made)
./install.sh opencode --force

# Opt into symlink mode (edits to placed files write back into the seed)
./install.sh claude-code --symlink
```

## What the installer does

Keep this seed checkout available through the final growth checks. After
placement open a fresh session in the project. Its installed entry prompt
guides growth, including the final installed workflow check.

For each tool:
1. Drops the bootstrap kernel (see above). The kernel is small by design,
   and everything else activates progressively through the graph.
2. Installs the entire method surface into the graph (protocols, skills
   flattened to `<name>.md`, agents, `method/` posture nodes and the Tier-3
   template artifacts) as seed-owned nodes the router can reach, under
   `docs/graph/{protocols,skills,agents,method,templates}/`.
3. Copies (or, with `--symlink`, links) harness projections where the
   tool expects a fixed location, for agents and skills only, plus
   tool-specific files (slash commands, settings, config).
4. Places in `docs/graph/` the schema, the linter (whose `--plan` is the
   router), the `index.md` map, the nodes directory,
   and every missing leaf collection from `templates/docs/`, among them the
   model map `docs/graph/models.md`, which you fill once with the model each
   host runs for each class and effort. Codex uses the map at dispatch
   when a selector is available and otherwise uses its inherited configuration.
   Existing files are preserved ([plant files kept](DOCUMENTATION.md#enf-plant-files-kept)). `INSTALL_PROMPT.md` then orchestrates source-grounded
   growth. `/initialize` is the entry fork behind it: grow when there is
   source to scout, from-scratch when the repository is empty.
5. Installs the canonical prompt as `EXPERT_SEED_INSTALL_PROMPT.md` at the
   target root so later growth/refresh sessions remain tool-neutral.
6. Last, once per run, builds the source index: it runs the placed
   `docs/graph/source-index.py build` from the target root and prints the
   build report under `source index build (advice, never a failure of the
   install; ...)`. The report gives the counts and the build time, then
   each setup gap with a `fix:` line, such as a `TEST_GLOBS` still unset in
   `docs/graph/spec-lint.py` or a `repo:` value that names nothing, and hints
   about the test class and `docs/graph/source-index.json`. An install never
   fails on the build; when it does not finish, one line names the command
   to run by hand ([source index guide](documentation/source-index.md#the-build-report)).

For `github-copilot` specifically, files are *transformed* (not
symlinked) because Copilot expects different frontmatter shapes. Each
generated file carries a "GENERATED — do not edit" banner. For `opencode`,
each agent is rendered in the host's own fields, with its `model:` line from
the model map; after you edit the map, re-run `install.sh opencode`. Re-run the installer after
editing any source file to regenerate these views, and use `--check` to
detect drift without writing:

```sh
# CI drift gate: exits non-zero if the generated views are stale
./install.sh github-copilot --check
./install.sh opencode --check
./install.sh codex --check
```

## The plant facts are yours to state

`docs/graph/index.md` carries a `plant:` section with four facts only the owner can
assert: `environment_class` (ephemeral-test, staging, real-production or mixed; it
decides what the release posture tolerates, build-on-host included), `commit_attribution`
(`none` or the trailer text), `deliverable_language` and `comment_language`. Pass them at
install time with those four flags, or fill the section by hand before grow or graft.
When those flags or a missing key change an existing index, the installer saves
its original bytes in `index.md.bak-<timestamp>`. A `FACTS-FILLED` audit result
means the facts edit alone accounts for the change. Review the values with
the owner. Lines the installer does not recognise under `plant:` stay as they
are. If it reports `plant facts not written`, the map was too ambiguous to edit
(two `plant:` blocks, a repeated fact, a list or an inline map) and the index is
unchanged: keep one `plant:` block with one line per fact and rerun.

Two more decisions are the owner's, asked before a run, not settled during
one: `--legal-corpus yes|no`, which places the whole legal corpus or
records that this plant carries none, and `--legal-jurisdiction CC`, which names
the national layer. `agent.legal` can do exactly one thing until the first is
answered, which is to decline the work
([charter duties](DOCUMENTATION.md#enf-charter-duties)), and the installer says
so at the end of every run that leaves it undecided.
The installer keeps any value the plant already declares and names each
remaining placeholder as a NEXT STEP.

Corpus pages are placed only when you name them. `--expertise propose`
prints the library, tool and stack-keyed skill pages your manifests match
and writes nothing. `--expertise <id>[,<id>...]` places exactly those pages
and records them in `.cypress/seed.json`, so a later install refreshes the
ones nobody edited. An id is the page's seed path without `.md`: a generic
skill page is `skill-corpus/<name>`, placed as the routable node
`docs/graph/skills/<name>.md` ([corpus placement](documentation/corpus-placement.md)) ([corpora reference, A.4.1a](documentation/corpora-and-integrations-reference.md#a41a-agnosticism-the-machinery-is-the-shipped-corpus-is-not)).

The model map, `docs/graph/models.md`, is the third owner decision: which
model each host runs for each class and effort. For Codex, fill the
`Class | Effort | Codex` table under `## Codex`, before
`## Billing and cache lifetime`. Use a model ID offered by your Codex
session. The caller passes the mapped model and effort at spawn time.
An unusable filled selector stops the spawn. An unfilled Codex row leaves model
selection to Codex's configured defaults and inheritance. Graft reports
an unfilled map
([ADR-0022](docs/decisions/adr-0022-the-plant-model-map.md)).

## An instruction hub your team already keeps

By default the seed kernel owns the root instruction files: `CLAUDE.md` and
`AGENTS.md` hold one shared kernel body, and a body your team wrote there is
backed up and filed for migration. When your team keeps its own rules in
`AGENTS.md` and wants that file to stay canonical, pass
`--kernel-mode compose`. The installer then never writes `AGENTS.md`;
`CLAUDE.md` imports it on its first line and carries the seed kernel after
it, so a Claude Code session reads your rules first and the seed's after
them. The Codex `SessionStart` hook reads `.codex/cypress-kernel.md`. The
OpenCode 2 plugin reads `.opencode/hooks/cypress-kernel.md` during startup
delivery to a parent session. Both use the recorded compose mode. Codex
hook trust still applies. Prime Agent and Copilot read the team's
`AGENTS.md` in this mode and receive no separate seed kernel.
The installer records the choice in `.cypress/seed.json` (`kernel_mode`)
and honors it on later runs. `--kernel-mode replace` returns to one shared kernel body. The installer
refuses compose before writing when `AGENTS.md` is missing, is a symbolic
link, or holds a body the seed wrote rather than your team's rules.

## Copy mode vs symlink mode

| Mode    | When                 | Pros                                                          | Cons                                                        |
|---------|----------------------|--------------------------------------------------------------|------------------------------------------------------------|
| copy    | Default (all OS)     | Project stays isolated; project edits do not write back into the seed | Must re-run the installer to pull seed updates             |
| symlink | Opt-in (`--symlink`) | Edits to the seed propagate instantly                        | Seed path must stay stable; project edits write back into the seed |

Copy is the default so a project can customize its placed agents,
protocols, and commands without mutating the shared seed. Pass
`--symlink` to opt into live-linked files; `--copy` is accepted
explicitly but is already the default.

## What gets backed up

If a target file already exists and differs from what is being placed,
the installer renames it to `<path>.bak-<timestamp>` and writes the new
body. A file that already matches is left alone, with no backup and no rewrite,
so re-installing over an unchanged project creates nothing.

This holds for seed-owned agent charters and host settings too
(`.claude/settings.json`, `opencode.json`): a plain re-install replaces a copy
you edited and keeps your version only in the backup, so carry your keys over
from it by hand. A graft keeps the edited file instead and names the lines it
lacks. The re-install names each key path your file had and the new one lacks
(`theme`, `permissions.deny[2]`) with the backup that holds it, so upgrade
edited host settings by graft, which keeps the edited file.

`--force` suppresses the per-file warning, never the backup
([backup before replace](DOCUMENTATION.md#enf-backup-before-replace)). The
backup is graft Phase 7's safety net and the input `tools/graft-audit.py`
reads, so a flag that discarded it would leave a graft with nothing to audit
and no way back. No mode overwrites without a recovery copy. Two files are
replaced without a copy, by design: the install stamp `.cypress/seed.json`,
which keeps every key the installer does not own, and
`.cypress/recreated-nodes.txt`, the whole list of seed nodes the last run
re-created. Both are derived, never authored, so a copy would carry no
recovery value.

A run that made backups ends with a BACKUPS block: every installer backup in
the plant, one line per date with its count, so the owner can decide which
runs' backups to keep. The backups sit in the working tree, so stage by
explicit path (`git add <path>`), never with `git add -A` or `git add .`,
or they are committed with the change.

If the destination is a symlink, the link is moved aside, not followed, so an
install does not modify a file outside the target directory
([backup before replace](DOCUMENTATION.md#enf-backup-before-replace)).

The installer never deletes files outside of `.claude/`,
`.opencode/`, `.codex/`, or `.github/`, with one exception: a second kernel
file identical to the seed kernel is removed and replaced by the symlink to
the first. In `docs/graph/` it adds
missing scaffold and template leaves only and never touches
plant-authored content (`nodes/`, `specs/`, and the rest of the
graph you grow); the seed-owned machinery subtrees (`protocols/`,
`skills/`, `agents/`, `method/`, `templates/`) are fast-forwarded
to the current seed: byte-identical files are left untouched, and
anything that differs is backed up first, so
`tools/graft-audit.py` can prove no customization was buried
([plant files kept](DOCUMENTATION.md#enf-plant-files-kept),
[graft audit](DOCUMENTATION.md#enf-graft-audit)).

## Verifying the install

After installing:

```sh
# Confirm the kernel is in place
head -3 CLAUDE.md      # for Claude Code
head -3 AGENTS.md      # for opencode / codex / copilot

# List projected agents
ls .claude/agents/     # or .opencode/agents/  or .codex/agents/

# For Claude Code, list the slash commands inside the tool
# In a Claude Code session, run: /help

# For Copilot, in VS Code:
# - Verify .github/copilot-instructions.md exists
# - Open the Copilot Chat agent picker and confirm the custom agents
#   appear
```

The head command prints the start of the kernel, whose title names CYPRESS, and
`ls` lists the placed agent files. That shows the files are placed; it does not show that the tool can start
them. When a host picks up agent files placed during a running session is
host-dependent (the [host capability matrix](documentation/host-capability-matrix.md)
records it per host), and a session rooted at the seed does not hold the
project's roster at all. **Start a new session rooted at the project**
before running `grow` / `graft` or dispatching a specialist by name. The
installer prints this as its NEXT STEP
([registration notice](DOCUMENTATION.md#enf-registration-notice)); the full rule, including the
role-emulation fallback for when a restart is impossible, lives in
`docs/graph/method/delegation-bounds.md` (`delegation.harness-registration`).

When the project is its own Git repository and its ignore rules cover
`.cypress/seed.json`, the installer prints the `.gitignore` lines that keep
the stamp and the coverage record tracked while the rest of `.cypress/`
stays ignored (`.cypress/*`, `!.cypress/seed.json`,
`!.cypress/coverage.json`). It does not edit `.gitignore` itself. A key in
the stamp that an earlier seed wrote and this one no longer reads is named
and kept.

## Codex post-install

Open a fresh Codex CLI session rooted at the plant. Trust the project
and use `/hooks` to review and trust the Cypress hook definitions. Codex
discovers project agents and skills from their native directories.
Codex skill entry files are materialized even under `--symlink` because
CLI 0.174.0 skips linked `SKILL.md` files. Invoke a
protocol marked `command: true` as a native skill, for example
`$cypress-initialize`. The optional `.codex/codex-config-snippet.toml` lists the base skill paths
for manual overrides. Add `--print-config` to the Codex install command to
emit the snippet on stdout. CYPRESS leaves user configuration untouched. See the
[Codex integration](integrations/codex/README.md) and
[OpenAI hook documentation](https://developers.openai.com/codex/hooks).

Run `install.sh codex --check` to check the installed projections and hook
wiring without changing the plant. After editing a graph charter, a node it
always loads, a role adaptation or a graph skill, run
`install.sh codex --recompose-agents` to refresh both the agents and skills,
then start a fresh session. The check uses synthetic events. Project
discovery, hook trust and subagent execution are verified separately in the host.

A successful `install.sh --check` covers the selected installation checks.
Use `python3 tools/graft-ready.py "$PLANT" .` for workflow files and engines.
Finish the separate Phase 7 plan, migration and project checks before handoff.
On Claude Code the question reminder is disabled unless the launching
environment sets `CYPRESS_ASK_CHECK=1`. Its wording checks can misfire.

## Upgrading

For an established plant, start with the new seed's
[`GRAFT_PROMPT.md`](GRAFT_PROMPT.md). A reinstall can replace local edits
and leaves configured engines in place. A symlink updates only linked files.
Neither proves the plant can use the new workflow.

Set `PLANT` to the project's root and `STAGE` to a separate directory on
persistent storage outside the plant. Keep the rehearsal logs until you have
verified the upgrade. Rehearse with `python3 tools/graft-run.py "$PLANT" . --stage "$STAGE"`
from the seed. Keep the pre-install ledger base. Review
`python3 tools/graft-shapes.py "$PLANT"` even if the stamp is current.
Resolve required changes under [record migration](protocols/graft.md#shape-migration-plant-authored-artifacts-whose-form-the-seed-has-changed).
Include the [v14 plan review](#upgrading-to-v14) in the proposal,
including on plants already running 14.0.
After the owner ratifies it, follow [Phase 7](protocols/graft.md#phase-7-apply-verify-and-stamp-graftintegrity-gates-authoring-class-authors-session-gates)
for placement with `--keep-diverged`, engine adoption and the remaining gates.
On the applied plant, as on a new plant at the end of growth, check

```sh
python3 tools/graft-ready.py "$PLANT" .
```

A failure leaves the handoff open. Once the gates pass, start a new session
rooted at the plant. A running session may still have the old instructions.

For a plant with the former Codex adapter, review the old Markdown agent
views alongside their native TOML replacements. Carry local instructions
into the graph before retiring a customized view. During placement, the
installer moves a duplicate legacy skill to a timestamped backup only when the
stamp records Codex and that file matches the old graph skill. If a duplicate
differs or Codex ownership is unrecorded, reconcile it, move the old entry
aside, then rerun the install. Existing unrelated project hooks are
preserved when the CYPRESS definitions are merged. If you copied the former
config snippet, review its old skill paths in your Codex config and remove
or update them yourself.

### Upgrading to v14

Review the rehearsal copy first. In the private `graft-shapes.py` report,
check the proposed changes against the plan and the specifications.

- In §0, graft proposes missing `Design readiness` and `Build sheets`
  lines from the next whole number after the largest existing increment.
  For example, after `12b` the proposal starts at `13`. At the next
  planning pass, confirm the first new or reopened row. If you reopen
  `12b`, include it explicitly. Review the affected rows and complete
  required sheets and design records before dispatch. Split mixed phases
  into separate rows with `Phase: RED`, `Phase: GREEN` or `Phase: prose`.
- In `docs/graph/specs/index.md`, check each proposed status against its
  specification. The index follows the canonical file. Graft cannot
  promote a draft or supply missing evidence. Resolve ambiguous IDs or
  annotated status cells by hand.
- Use `python3 tools/graft-shapes.py "$PLANT" --json` to locate duplicate
  dispatch IDs and older task references by row. Compare them with the
  actual handbacks and commits. Graft leaves reservations and logs intact.

Apply a migration only after the steward ratifies the exact diff. Use the
reviewed digest with `--apply "$DIGEST" --steward-ratified --backup-dir "$BACKUP"`
as described in [record migration](protocols/graft.md#shape-migration-plant-authored-artifacts-whose-form-the-seed-has-changed).
Choose a new backup directory outside both trees. If the digest changes,
review the new proposal. Survey again after applying it.

For Claude Code, the survey can propose changing the original compact
recovery matcher from `Read|Skill` to `Read|Skill|Bash` on `PostToolUse`.
Review customized entries by hand and preserve local hooks. Follow the
[recovery instructions](integrations/claude-code/README.md#recovery-after-compaction)
when a required source changed or the hook could not check its revision.

Check [test ownership and prior decisions](protocols/graft.md#decision-flow-migration-and-test-ownership)
even if the plant already runs v13.

1. Match pending tests in each specification's §10 to the plan's §9 rows.
   Keep tests that protect real behavior. If a single test covers several
   requirements, check them all before replacing it.
2. Give the tester the failing test (RED) and the implementer the fix
   (GREEN). Wait for active workers to return their work before changing
   assignments. Update dependencies, file lists and checks together. Keep
   completed records intact.
3. For each planned edit made directly by the session, give the reviewer its
   log ID. For example, add `--reviews-direct direct.1,direct.2` to the
   reviewer brief when it covers both edits. Check each verdict separately.
4. Keep a past decision open unless you can cite the original choice.
   Check the target, expiry and any withdrawal of a recorded permission
   before carrying it forward.

Run the following from the rehearsal project's root, then again from the
applied plant. Replace `UNIT` with each affected unit of work in turn.

```sh
python3 docs/graph/spec-lint.py
python3 docs/graph/grill-lint.py
python3 docs/graph/cycle.py lanes --unit UNIT
python3 docs/graph/cycle.py --unit UNIT --next
```

Check the proposed workers against the updated plan. [Close a reservation](DOCUMENTATION.md#the-cycle-driver-reads-the-cycles-state)
only with evidence that its writer stopped. Before implementing an approved
[whole spec](DOCUMENTATION.md#checking-a-whole-specification), record the
scope and integration command with `start-spec`. A shipped bug needs
independent regression coverage even if the fix takes a single edit.
The [manual](DOCUMENTATION.md#green-runs-its-own-tests) explains the narrow
exception for mechanical work. If your CI uses copies of optional tools,
check the [exit code table](tool-corpus/README.md#exit-code-changes-since-v11)
before replacing them.

## Uninstalling

The installer doesn't ship an uninstall command because the
paths are known. Check each path for project-owned files before removing it.

```sh
# Claude Code
rm -rf CLAUDE.md AGENTS.md .claude/

# opencode
rm -rf AGENTS.md CLAUDE.md .opencode/ opencode.json

# GitHub Copilot
rm -rf AGENTS.md CLAUDE.md .github/copilot-instructions.md .github/agents \
        .github/prompts .github/instructions .github/hooks
```

For Codex, remove the CYPRESS role TOMLs, skill projections and hook files
listed in the
[Codex integration](integrations/codex/README.md). Preserve any other agents,
skills and hooks in those shared directories. If you copied the optional
configuration snippet, remove its entries from the config you edited.

`CLAUDE.md` and `AGENTS.md` are the kernel pair every tool shares, so keep
them while another tool stays installed. The lines above leave `.cypress/`
(the install stamp and the files beside it), `EXPERT_SEED_INSTALL_PROMPT.md`
and everything under
`docs/graph/` in place, your knowledge files included.

## Multi-tool projects

Installing multiple tools is supported and common. They share the
same kernel (`AGENTS.md` / `CLAUDE.md`) and unified graph.

**Claude Code + Prime Agent, interchangeably.** One plant can run either
harness. Install both.

```sh
./install.sh claude-code prime-agent
```

The installer collapses `CLAUDE.md` (Claude Code) and `AGENTS.md`
(Prime Agent) into a **single shared kernel file**, one the real file and the
other a project-local symlink to it, so editing the kernel
updates both harnesses and the two do not drift apart; where symlinks are
unavailable, the second kernel is a copy you keep in sync by hand.
`.claude/` and `.prime/agent/` sit side by side; `docs/graph/` is shared.
Switching harness is just opening the plant in the other tool.

Recommended order if installing all five:

```sh
./install.sh claude-code      # CLAUDE.md, with AGENTS.md as a symlink to it
./install.sh opencode         # kernel pair already current, left untouched
./install.sh prime-agent      # kernel pair left untouched; adds .prime/agent/
./install.sh codex            # native agents, skills and hooks
./install.sh github-copilot   # frozen host; adds .github/copilot-instructions.md
```

`./install.sh all` covers the first-class tools.
`./install.sh all github-copilot` also installs the frozen adapter.

## Troubleshooting

**`refusing to install the seed system into itself`**
You ran the installer from inside the seed directory with no
`--project-dir`. Pass `--project-dir` to a target project.

**`no Python 3.14 or newer on PATH`**
Install Python 3.14 or newer, put it on `PATH` as `python3` or
`python3.14`, and re-run. Nothing has been written.

**Symlinks don't work on my system**
Use `--copy`. Common on Windows without developer mode or admin
rights.

**Copilot doesn't see the custom agents**
Verify `.github/agents/<name>.agent.md` exists (post-rename from
the legacy `.chatmode.md`). In VS Code, run the
`Chat: Configure Custom Agents` command to confirm discovery.

**Codex truncates AGENTS.md**
Check the combined instruction chain against `project_doc_max_bytes` in
your Codex configuration. Codex's default is 32 KiB. See
[OpenAI's AGENTS.md guide](https://developers.openai.com/codex/guides/agents-md).

**Agents not triggering in opencode**
Run the host as `opencode2`: the adapter targets OpenCode 2 only. OpenCode 2
discovers `.opencode/agents/<name>.md` by convention and drops a file whose
frontmatter it cannot read without a word, so run `install.sh opencode
--check`: it names a file still in the earlier numbered shape, an
`opencode.json` with the earlier top-level `subagent_depth` (with the remedy
for a graft, which keeps your file, beside the re-install), a missing plugin or
hook core, and an agent whose loaded prompt lacks a rule that must reach its
role or still carries a sentence that rule retired; a re-install fixes each. It also names a lead whose launch list no longer
matches your roster (run `install.sh opencode --recompose-agents`) and an agent
of yours whose `tools:` names a tool the opencode permission table lacks, which
the install denies to that agent; remove the name from the charter. `opencode2 debug agents`
lists the agents the host registered. Then confirm the session started
*after* the files were placed
(`docs/graph/method/delegation-bounds.md`, `delegation.harness-registration`).
An agent whose `model:` line is missing runs on its caller's model, because
the model map names no opencode model for its class and effort.
