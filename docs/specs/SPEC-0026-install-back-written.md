---
status: back-written
status_date: 2026-11-30
owner: architect
status_evidence: tests/test-full-install.sh, tests/test-install-adoption.sh, tests/test-plant-state.sh and tests/test-graft-tools.sh, each contract's Check line naming the case that asserts it
---

# SPEC-0026: install behavior back-written from its tests

## 0. Metadata

- **Identifier:** SPEC-0026-install-back-written
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-11-30
- **Contract form:** kinds
- **Trust path:** no
- **Related specs:** SPEC-0001-install-placement (the installer's placement contracts; its §2 points here for these behaviors), SPEC-0012-graft-tools
- **Sign-offs:** none (back-written: no promotion was signed)

## 1. Summary

`install.sh` and the graft engine reconciler already did what these contracts
state, and the seed's tests already asserted it, but no spec said so. The owner
decided on 2026-11-30 to pay that spec debt. These contracts were first written
into SPEC-0001; they live here because SPEC-0001 is a legacy-form spec, where a
per-contract `Check:` line changes how the plan lint reads every other contract.

## 2. Scope

In scope:
- the plant facts the
    installer writes into `docs/graph/index.md`; what it does with a
    project's own kernel files, its backups of them and the Copilot hooks
    Claude Code's settings supersede; the Copilot `--check` verdicts; the
    command roster each host carries and the Prime Agent settings shape;
    the refusal of a bad legal flag value; the corpus restored to a
    recorded `yes`

Out of scope: everything SPEC-0001 already contracts (placement, backups,
symlinks, the kernel, the stamp, `--check`), and graft-audit, graft-ledger and
graft-run (SPEC-0012).

## 4. Functional contracts

The contracts below were written on 2026-11-30 over behavior `install.sh`
already had and tests already asserted (§12). Each one's Check line names the
case that asserts it, so it owes no §10 row; a row follows once the case
carries a label and the slug (§11).

### Contract: PLANT_FACTS_WRITTEN_FROM_FLAGS
- **Given:** an empty target
- **When:** `install.sh claude-code --copy --force` runs with
  `--environment-class staging --commit-attribution none
  --deliverable-language en --comment-language en`
- **Then:** the `plant:` block of `docs/graph/index.md` reads
  `environment_class: staging`, `commit_attribution: none` and
  `comment_language: en`
- **And:** a first install that passes none of the four flags leaves
  `environment_class` a `<...>` placeholder, and its output names every
  unset fact on one line: `plant facts still unset in docs/graph/index.md:
  environment_class commit_attribution deliverable_language comment_language`
- **Check:** covered — tests/test-full-install.sh::case_plant_facts_flags

### Contract: INVALID_ENVIRONMENT_CLASS_REFUSED
- **Given:** a plant whose `plant:` block reads `environment_class: staging`
- **When:** `install.sh claude-code --environment-class production` runs over
  it (`production` is not one of `ephemeral-test`, `staging`,
  `real-production`, `mixed`)
- **Then:** it exits non-zero, and `environment_class` still reads `staging`
- **Check:** covered — tests/test-full-install.sh::case_plant_facts_flags

### Contract: ABSENT_PLANT_BLOCK_IS_CREATED
- **Given:** a `docs/graph/index.md` with no frontmatter
- **When:** `install.sh claude-code` runs with the four plant-fact flags
- **Then:** the index gains a frontmatter whose `plant:` block holds each of
  the four values passed, and the index's body is kept
- **And:** the output does not say `already declared`: an absent block is not
  a declared one
- **Check:** covered — tests/test-full-install.sh::case_plant_facts_index_no_fm

### Contract: DECLARED_PLANT_FACT_IS_KEPT
- **Given:** an index whose `plant:` block declares
  `environment_class: real-production`
- **When:** `install.sh claude-code --environment-class staging` runs over it,
  and then runs again
- **Then:** the value still reads `real-production`, and the first run's
  output says `already declared as real-production`
- **And:** after the second run the index holds one `plant:` line and one
  frontmatter, two `---` fences
- **Check:** covered — tests/test-full-install.sh::case_plant_facts_declared

### Contract: MISSING_PLANT_FACT_KEY_IS_ADDED_IN_ORDER
- **Given:** a `plant:` block that holds `environment_class` and
  `commit_attribution` only
- **When:** `install.sh claude-code --deliverable-language en` runs
- **Then:** the block holds the four keys in the template's order,
  `environment_class`, `commit_attribution`, `deliverable_language`,
  `comment_language`
- **And:** `comment_language`, given no flag, reads the template's
  placeholder `<bcp47>`
- **And:** matching keys in other maps stay untouched. Keep owner comments.
  Save the existing index before changing it. Ambiguous maps stop the edit.
- **And:** an ambiguous map stops the edit and not the install: the index keeps
  its bytes and the output says `plant facts not written`. Lines the installer
  does not recognise, such as other keys, lists and folded or nested values,
  stay byte for byte, and a fact with a nested value counts as declared.
- **Check:** covered — tests/test-full-install.sh::case_plant_facts_partial
- **Check:** covered — tests/test-full-install.sh::case_plant_facts_unrecognised_lines

### Contract: BOTH_HAND_WRITTEN_KERNELS_RECOVERABLE
- **Given:** a target holding a `CLAUDE.md` and an `AGENTS.md` with two
  different hand-written bodies
- **When:** `install.sh claude-code --copy` runs
- **Then:** it exits 0, each body is in a `.bak-*` backup of its own file, and
  the output names each backup's path
- **And:** `CLAUDE.md` and `AGENTS.md` both read byte-identical to the seed's
  `core/AGENTS.md`
- **Check:** covered — tests/test-install-adoption.sh::case_both

### Contract: UNENUMERATED_BLOCKED_PATH_REFUSES_BY_NAME
- **Given:** a regular file at `.claude/skills/adopt-existing`, a depth the
  preflight does not enumerate (PREFLIGHT_REFUSES_BEFORE_WRITING's Except)
- **When:** `install.sh claude-code` runs
- **Then:** it exits non-zero with a line beginning `ERROR:`, the tool's own
  message and not a raw shell error, that names
  `.claude/skills/adopt-existing`
- **And:** the target is not promised unchanged: the refusal comes when
  `ensure_dir` meets the file, after earlier writes
- **Check:** covered — tests/test-install-adoption.sh::case_block_deep

### Contract: REPLACED_INSTRUCTIONS_FILED_FOR_MIGRATION
- **Given:** a project carrying its own `AGENTS.md`
- **When:** `install.sh claude-code` installs over it
- **Then:** `docs/graph/plans/adopted-instructions.md` exists, names
  `docs-librarian` as its owner and holds exactly one unchecked entry
  (`- [ ]`); the install's output names that file; and the original body is
  in a `.bak-*` backup in the target
- **And:** a later `install.sh opencode` adds no second entry, and a fresh
  install into an empty target writes no such note
- **Check:** covered — tests/test-install-adoption.sh::case_adopted

### Contract: REFILED_BACKUP_KEEPS_ITS_OWN_DATE
- **Given:** an adopted plant (REPLACED_INSTRUCTIONS_FILED_FOR_MIGRATION)
  beside which lies an orphaned `AGENTS.md.bak-20240102-030405` that no row
  of the note names
- **When:** a later install runs over it (`install.sh opencode`)
- **Then:** the note gains a row for that backup reading `on 2024-01-02`, the
  date in the backup's name
- **And:** the row does not carry the date of the run that re-filed it
- **Check:** covered — tests/test-install-adoption.sh::case_migration_date

### Contract: ADAPTER_DIRS_ARE_CREATED_BY_THEIR_ADAPTER
- **Given:** each of the five hosts `install.sh` can place
- **When:** that host alone is installed into an empty target
- **Then:** every directory `adapter_dirs()` declares for it, apart from
  `docs`, `docs/graph` and `.cypress`, exists afterwards, so the preflight
  never refuses over a path the adapter does not touch
- **Check:** covered — tests/test-install-adoption.sh::case_adapter_dirs

### Contract: COPILOT_CHECK_NAMES_A_BROKEN_GENERATOR
- **Given:** a github-copilot plant holding a graph agent file that is not
  UTF-8
- **When:** `install.sh github-copilot --check` runs
- **Then:** it exits non-zero, says it `could not regenerate` the views, and
  names the cause, `UnicodeDecodeError`
- **Check:** covered — tests/test-install-adoption.sh::check_broken

### Contract: COPILOT_CHECK_CALLS_DRIFT_STALE
- **Given:** a github-copilot plant whose `.github/copilot-instructions.md`
  was edited after the install
- **When:** `install.sh github-copilot --check` runs
- **Then:** the output says `STALE` and does not say `could not regenerate`
- **Check:** covered — tests/test-install-adoption.sh::check_stale

### Contract: COPILOT_CHECK_IGNORES_ITS_OWN_BACKUPS
- **Given:** a github-copilot plant where `install.sh github-copilot --force`
  replaced a hand-edited generated prompt, leaving at least one `.bak-*`
  under `.github/`
- **When:** `install.sh github-copilot --check` runs
- **Then:** it exits 0 and says `up to date`
- **Check:** covered — tests/test-install-adoption.sh::check_backups

### Contract: STRAY_PROMPT_NAMED_NOT_DELETED
- **Given:** a `.github/prompts/retired-command.prompt.md` that no command
  protocol generates
- **When:** `install.sh github-copilot` runs
- **Then:** the file is still there, and the output names it
- **And:** on a re-install, no prompt the run generated is named among those
  `not generated by this seed`
- **Check:** covered — tests/test-install-adoption.sh::case_stray_prompt

### Contract: COPILOT_HOOKS_NOT_WIRED_BESIDE_CLAUDE_SETTINGS
- **Given:** github-copilot and claude-code installed into one target, in
  either order
- **When:** the second install completes
- **Then:** `.claude/settings.json` exists and none of
  `.github/hooks/route-hook.py`, `route.json`, `status-hook.py` and
  `status.json` does, so VS Code, which reads both, fires no hook twice
- **Check:** covered — tests/test-install-adoption.sh::case_hook_order

### Contract: RETIRED_COPILOT_HOOK_ANNOUNCED_AND_RECOVERABLE
- **Given:** a github-copilot plant whose `.github/hooks/route-hook.py`
  carries a plant edit
- **When:** `install.sh claude-code` runs over it
- **Then:** the output says `retired .github/hooks/route-hook.py`, and a
  `route-hook.py.bak-*` beside it holds the edit
- **Check:** covered — tests/test-install-adoption.sh::case_hook_retire

### Contract: STAMPLESS_PLANT_IS_A_PLANT
- **Given:** a claude-code plant whose `.cypress/seed.json` and
  `docs/graph/protocols/grill.md` were deleted
- **When:** `install.sh claude-code` runs again
- **Then:** `grill.md` is restored, and the output announces the restore
  (`RE-CREATED`) and says there is `no .cypress/seed.json`
- **Check:** covered — tests/test-install-adoption.sh::case_nostamp

### Contract: FIRST_INSTALL_ANNOUNCES_NO_RECREATION
- **Given:** an empty target
- **When:** `install.sh claude-code` installs into it
- **Then:** the output says neither `RE-CREATED` nor `no .cypress/seed.json`
- **Check:** covered — tests/test-install-adoption.sh::case_freshquiet

### Contract: COMMAND_ROSTER_IS_THE_COMMAND_PROTOCOLS
- **Given:** the seed's protocols whose frontmatter reads `command: true`
- **When:** a fresh install of claude-code, prime-agent, codex or
  github-copilot completes
- **Then:** the files in the host's command directory
  (`.claude/commands/*.md`, `.prime/agent/prompts/*.md`,
  `.github/prompts/*.prompt.md`), named without their suffix, are exactly
  those protocols. Codex represents the same roster as
  `.agents/skills/cypress-<name>/SKILL.md` (SPEC-0001 §6).
- **And:** none is `graft`, `grow` or `harvest`, the user-sovereign flows
- **Check:** covered — tests/test-full-install.sh::case_claude_code (the Prime Agent arm is
  `case_prime_agent`, the Codex arm `case_codex`, the Copilot arm `case_github_copilot`)

### Contract: PRIME_AGENT_SETTINGS_NAME_BARE_RESOURCES
- **Given:** an empty target
- **When:** `install.sh prime-agent --copy` completes
- **Then:** `.prime/agent/extensions/route-extension.ts` and
  `.prime/agent/APPEND_SYSTEM.md` exist, and no entry under `extensions`,
  `skills` or `prompts` in `.prime/agent/settings.json` begins `.prime/`:
  Prime Agent resolves those entries against `.prime/agent/`, so a prefixed
  one nests twice
- **And:** the settings hold no `rlmMaxDepth`, which Prime Agent ignores in a
  project's settings
- **Check:** covered — tests/test-full-install.sh::case_prime_agent

### Contract: BAD_LEGAL_FLAG_VALUE_REFUSED
- **Given:** an empty target
- **When:** `install.sh claude-code` runs with `--legal-corpus foo`, or with
  `--legal-jurisdiction italy`
- **Then:** it exits non-zero, and stderr names the rule and the value it
  got: `--legal-corpus must be yes or no (got: foo)`, and
  `--legal-jurisdiction must be a two-letter country code (got: italy)`
- **Check:** covered — tests/test-plant-state.sh::case_s6

### Contract: RECORDED_CORPUS_RESTORED_AND_ANNOUNCED
- **Given:** a plant installed with `--legal-corpus yes`, whose
  `docs/graph/legal/corpus/` was then removed outside the installer
- **When:** a later install passes no corpus flag (`install.sh opencode`)
- **Then:** it exits 0, `legal_corpus` still reads `yes`, the corpus is back
  with as many pages as the seed ships, and the output announces the restore
  (the warning that the plant `records` `legal_corpus: yes`)
- **Check:** covered — tests/test-plant-state.sh::case_drift

### Contract: CORPUS_LANDS_WHOLE_UNDER_SYMLINK
- **Given:** an empty target
- **When:** `install.sh claude-code --legal-corpus yes --symlink` runs
- **Then:** it exits 0, and `docs/graph/legal/corpus/` holds no fewer `.md`
  pages than the seed's `legal-corpus/` holds files, a page counting whether
  it is a file or a link, a backup not counting
- **And:** whether each page is a link is SYMLINK_MODE_IS_UNIFORM's Then,
  which this contract does not restate
- **Check:** covered — tests/test-plant-state.sh::case_corpus_linkmodes

### Contract: ENGINE_RECONCILE_UNIONS_AN_EXTENDED_SET
- **Given:** a plant engine under a name none of the three engines has, so it
  takes the `graph-lint.py` set (ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE); its
  body lacks a function the seed's engine has, its `KINDS` holds a member the
  seed's lacks (`devops`) and lacks one the seed's holds (`stack`), and it has
  no `KIND_PREFIX`
- **When:** `tools/graft-graph-engine.py <plant-file> <seed-file>` runs with no
  `--preserve`
- **Then:** it exits 0, and the plant file carries the seed's body, a `KINDS`
  that is the union, the seed's members first and then the plant's own
  (`KINDS = {"root", "subsystem", "stack", "devops"}`), and the seed's default
  `KIND_PREFIX = {}` for the knob the plant predated
- **Check:** covered — tests/test-graft-tools.sh::case_engine_merge_adopts_body_unions_kinds

### Contract: ENGINE_RECONCILE_KEEPS_A_PLANT_AHEAD
- **Given:** a plant engine that holds every non-config line of the seed's
  engine and one function more
- **When:** `tools/graft-graph-engine.py <plant-file> <seed-file>` runs
- **Then:** it reports `KEEP-PLANT`, and the plant's extra function is still in
  its file
- **Check:** covered — tests/test-graft-tools.sh::case_engine_merge_superset_keep_plant

### Contract: ENGINE_RECONCILE_KEPT_VALUE_KEEPS_ITS_COMMENT
- **Given:** a plant engine under another name whose `ROOT_ID = "app"` and
  whose `KINDS` (holding its own `operator`) each sit under a comment of the
  plant's explaining the value, below a module comment that a blank line
  separates from them and that the seed's engine carries too
- **When:** `tools/graft-graph-engine.py <plant-file> <seed-file>` runs
- **Then:** it exits 0, the seed's body is adopted, the kept `ROOT_ID = "app"`
  sits on the line under its comment, the unioned
  `KINDS = {"root", "subsystem", "stack", "operator"}` sits on the line under
  its comment, and the module comment occurs once
- **And:** a second run reports `already current` and leaves the file byte for
  byte as it was
- **Check:** covered — tests/test-graft-tools.sh::case_engine_merge_config_keeps_its_comment

## 7. Failure modes

### Failure: BLOCKED_BELOW_PREFLIGHT
- **Trigger:** a regular file occupies a directory below the level the
  installer checked before writing.
- **Response:** stop at that path and name it. Inspect the work already
  placed before clearing the obstruction and rerunning the installer.
  See UNENUMERATED_BLOCKED_PATH_REFUSES_BY_NAME.

## 9. Acceptance criteria

- [x] AC-1: the plant facts are written from the flags, a bad environment
      class is refused, and a declared value is never overwritten; maps to
      PLANT_FACTS_WRITTEN_FROM_FLAGS, INVALID_ENVIRONMENT_CLASS_REFUSED,
      ABSENT_PLANT_BLOCK_IS_CREATED, DECLARED_PLANT_FACT_IS_KEPT,
      MISSING_PLANT_FACT_KEY_IS_ADDED_IN_ORDER
- [x] AC-2: a project's own instruction files are kept recoverable and
      filed for migration, and a plant without its record is still a plant;
      maps to BOTH_HAND_WRITTEN_KERNELS_RECOVERABLE,
      UNENUMERATED_BLOCKED_PATH_REFUSES_BY_NAME,
      REPLACED_INSTRUCTIONS_FILED_FOR_MIGRATION,
      REFILED_BACKUP_KEEPS_ITS_OWN_DATE, STAMPLESS_PLANT_IS_A_PLANT,
      FIRST_INSTALL_ANNOUNCES_NO_RECREATION
- [x] AC-3: the frozen Copilot host's views, prompts and hooks are checked
      and retired without loss; maps to COPILOT_CHECK_NAMES_A_BROKEN_GENERATOR,
      COPILOT_CHECK_CALLS_DRIFT_STALE, COPILOT_CHECK_IGNORES_ITS_OWN_BACKUPS,
      STRAY_PROMPT_NAMED_NOT_DELETED,
      COPILOT_HOOKS_NOT_WIRED_BESIDE_CLAUDE_SETTINGS,
      RETIRED_COPILOT_HOOK_ANNOUNCED_AND_RECOVERABLE
- [x] AC-4: each host carries the command roster and the directories its
      adapter declares, and Prime Agent's settings name bare resources;
      maps to COMMAND_ROSTER_IS_THE_COMMAND_PROTOCOLS,
      PRIME_AGENT_SETTINGS_NAME_BARE_RESOURCES,
      ADAPTER_DIRS_ARE_CREATED_BY_THEIR_ADAPTER
- [x] AC-5: a bad legal flag value is refused by name, a recorded `yes`
      brings a lost corpus back and says so, and the whole corpus lands under
      `--symlink`; maps to BAD_LEGAL_FLAG_VALUE_REFUSED,
      RECORDED_CORPUS_RESTORED_AND_ANNOUNCED, CORPUS_LANDS_WHOLE_UNDER_SYMLINK
- [x] AC-6: the engine reconciliation unions an extended set, keeps a plant
      engine that is ahead, and keeps the comment that explains a kept value;
      maps to ENGINE_RECONCILE_UNIONS_AN_EXTENDED_SET,
      ENGINE_RECONCILE_KEEPS_A_PLANT_AHEAD,
      ENGINE_RECONCILE_KEPT_VALUE_KEEPS_ITS_COMMENT

## 10. Test mapping

None: every contract is `covered` by an existing test, named on its Check line.

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|
| Which spec owns that a host's placed tools run in its plant? | `case_claude_code` also asserts that the placed status-register, agnosticism-lint, prose-lint, agent-lint and graph-lint run in the plant, that `.claude/settings.json` registers `SessionStart`, that the projection matches the roster, four routing arms, and that two retired nodes are absent; this spec contracts only the command roster from it, since what a placed file means is out of scope (§2) | Uncovered by any contract, owed a decision; the router's arms belong with SPEC-0002 | owner | the owner naming a home, or recording that the case is a smoke check no contract owns |
| Should the language plant facts be checked? | `--environment-class` is refused outside its four values (INVALID_ENVIRONMENT_CLASS_REFUSED), but `--commit-attribution`, `--deliverable-language` and `--comment-language` are written as given, and no test passes them a bad value | Written as given; the owner asserts them | seed-installer | the first plant that records a value its agents cannot read |

## 12. Changelog

- 2026-11-30 — created back-written from the existing tests by the owner's
  decision of 2026-11-30 to pay the spec debt found by the evidence-first
  conversion of the seed's suite; the contracts were written into SPEC-0001 the
  same day and moved here, text unchanged. No behavior changed.
- 2026-12-26. Document the tested boundary of preflight and the risk of a partial install.
- 2026-12-28. An unrecognised or ambiguous `plant:` map no longer stops the install (case_plant_facts_unrecognised_lines).
