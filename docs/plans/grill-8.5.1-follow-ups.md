# grill.md: Plan of Record: point release 8.5.1, the five follow-ups of 8.5.0

## 0. Metadata
- Project: CYPRESS seed
- Feature or goal: point release 8.5.1, the owner's five follow-ups of 2026-11-11: the worth check spares by declaration and not by vocabulary (SPEC-0009); the surviving contradictions of the 8.5.0 rule leave the composed prompts and a check keeps them out; `legal` becomes launchable on opencode and a lint keeps every roster agent launchable; the opencode plugin's behaviour cases run in CI and the gate summary names a skipped part; the token ledger's transcript reader is verified against real subagent transcripts
- Date: 2026-11-11
- Owner: the steward
- Tier: T3. Protocol: `protocol.grill` for the increments; this plan is the record of what lands and why
- Current phase: increments 1 to 18 are the 8.5.0 record carried as it landed; increments 19 to 23 are the point release and are done; the version and changelog are written by the release pass
- Related files: `install.sh`, `integrations/opencode/`, `tools/agent_compose.py`, `tools/graft-audit.py`, `tools/growth-audit.py`, `tools/brief.py`, `tests/seed-lint.py`, `tests/test-full-install.sh`, `tests/test-opencode-plugin.sh`, `tests/test-prompt-hooks.sh`, `tests/test-bound-hook.sh`, `tests/test-brief.sh`, `tests/test-seed-lint.sh`, `tests/run.sh`
- Related documentation: `docs/plans/grill-8.3.2-review-fixes.md` (the previous plan the gate linted); `docs/skills/seed-release.md` (the release pass that follows this plan); `docs/skills/opencode-live-verification.md` (the repeatable live procedure)
- Related ADRs: [ADR-0033](../decisions/adr-0033-opencode-first-class-on-opencode-2.md) (supersedes the opencode row of [ADR-0009](../decisions/adr-0009-host-support-tiers.md)); [ADR-0022](../decisions/adr-0022-the-plant-model-map.md); [ADR-0024](../decisions/adr-0024-one-hook-core-per-session-residency.md)
- Related specs: [SPEC-0001](../specs/SPEC-0001-install-placement.md) (the projections, the placement, `--check`); [SPEC-0003](../specs/SPEC-0003-per-prompt-injection.md) (the plugin envelope); [SPEC-0004](../specs/SPEC-0004-front-door.md); [SPEC-0005](../specs/SPEC-0005-cycle-economy.md); [SPEC-0007](../specs/SPEC-0007-source-index.md)
- Related libraries: none (stdlib Python, bash, and a TypeScript file the host loads with no build step)
- Baseline: 8.5.0 (`99bde6d`), the published release this point release builds on. Increments 1 to 18 are carried so the gate keeps linting every contract against a plan

## 1. Artifact Discovery
Every line cites the paths it rests on. Each owner decision is stated in words with its date.
- Existing files inspected: `install.sh` (`render_opencode_agents`, `render_claude_agents`, `install_opencode`, `check_opencode_projections`, `check_wired_hooks`, the tier arrays); `integrations/opencode/` (`README.md`, `opencode.json`); `integrations/prime-agent/route-extension.ts` and `status-extension.ts` (the envelopes the plugin follows); `integrations/claude-code/{route,status,bound,resume}-hook.py`; `tools/brief.py`; `tools/graft-audit.py`; `tests/seed-lint.py`
- Existing docs inspected: `docs/decisions/adr-0009-host-support-tiers.md`; `documentation/host-capability-matrix.md`; `core/method/delegation-model-classes.md`; `docs/plans/owner-decisions-8.3.2-review-fixes.md` (the shape of the decision notes)
- Existing tests inspected: `tests/test-full-install.sh` (E8 to E11); `tests/test-prompt-hooks.sh`; `tests/test-bound-hook.sh`; `tests/test-brief.sh`; `tests/test-seed-lint.sh`
- Existing specs inspected: SPEC-0001, SPEC-0003, SPEC-0005 (each one's `### Contract:` list)
- Existing architecture signals: the always-loaded budget is a ratchet; the shared hook core decides and a host envelope composes nothing (ADR-0024)
- Libraries already wikified: none
- External sources downloaded: none
- Constraints discovered: the installed host at the verified version is OpenCode 2; the file name is the host's agent id; a frontmatter `tools:` list voids the agent file; the top-level `subagent_depth` is an unsupported legacy setting and the key is `experimental.subagent_depth`; a plugin imports the host's bundled package with no install; a hook edits by mutating its argument; a synthetic message starts a model call unless given `resume: false`

## 2. Shared Understanding
The owner decided on 2026-11-10 that opencode becomes a first-class host at parity with Claude Code, and that the seed supports OpenCode 2 only.

| Requirement | What it settles | Where it lands |
|---|---|---|
| O1 | the ADR, the tier arrays, the lint and the documents that state the tiers agree | increment 2 |
| O2, O3, O4 | native agent files with the tool bound and delegation list as host permissions, composed from the always-loaded nodes; the OpenCode 2 config; a re-install over the earlier shape | increment 3 |
| O5, O6 | one plugin over the shared cores: route, status, no routing of a child, bounded execution | increment 4 |
| O10, O11 | `--check` names each opencode surface; the gate covers them | increment 5 |
| O9 | the brief composer refuses `--charter` on an opencode plant | increment 6 |
| O8 | the orchestrator is the default agent; its charter is the main session's system prompt; the exemption is recorded (owner decisions D1 and D2, 2026-11-10) | increment 7 |
| O7 | not landed: recorded as an open defect | the host matrix |

Success means: each requirement that lands has a test seen red first and green, the full gate passes on the floor interpreter without OpenCode 2 or a network, and live verification is recorded with the host version. Out of scope: any change to Claude Code, Prime Agent, Codex or GitHub Copilot; tagging and pushing.

## 3. User Goal
- Primary user: an owner running a plant on OpenCode 2
- Primary outcome: the specialists register with their models, tool bounds and delegation lists held by the host, the session receives the route suggestion and status register, and an unbounded shell command is refused with its reason
- Job to be done: run `install.sh opencode` and `install.sh opencode --check` and know every opencode surface works or is named
- Acceptance criteria (link to spec §9): the SPEC-0001 and SPEC-0003 rows the 2026-11-10 changelog entries add
- Non-goals: OpenCode 1; a redesign of the hook core; Prime Agent (set aside by the owner on 2026-11-10)

## 4. Operating Constraints
- Runtime constraints: bash 3.2 syntax in `install.sh`; stdlib Python at the 3.14 floor; no new dependency; a placed TypeScript file loads with no build step
- Security constraints: a missing or failing guard allows the command and is reported; a refusal carries the core's reason; the read-only roles keep their bound
- Privacy constraints: no project, host-machine or path name from the working environment in any tracked file; fixtures and live prompts are synthetic
- Data constraints: none
- Cost constraints: the batch sizes of `delegation.effort-scale`; no two writers of one file in one wave
  - Plan approval (`grill.plan-approval`), skipped: the owner's brief of 2026-11-10 is the approved scope. Levers this plan uses: none defined (default)
  - Owner-only prerequisites: the release and its tag push wait for the owner's explicit go-ahead (`vcs-posture.publish-authorization`); D1 and D2 were the owner's and are decided; D3 did not arise and D4 is set aside
  - Scoped standing grant: none asked
- Latency constraints: none
- Compliance constraints: none
- Maintenance constraints: one home per fact; the always-loaded surface and `EAGER_BUDGET` do not move

## 5. Research Summary
no external dependency — the seed's code gains no library, and no §9 row depends on a `docs/graph/libraries/` page. The host facts were observed on a running OpenCode 2 and are recorded in `docs/skills/opencode-live-verification.md` and the host matrix, with the version in `integrations/opencode/verified-version`.

## 6. Decisions Made
| Decision | Rationale | Evidence | Reversibility | ADR | Date |
|---|---|---|---|---|---|
| Tier T3 | the installer, a new envelope, three specs | kernel §0 | not applicable | none | 2026-11-10 |
| opencode is first-class and the seed targets OpenCode 2 only | the owner's decision of 2026-11-10 | ADR-0033 | reversible | ADR-0033 | 2026-11-10 |
| An agent is transformed into the host's native file, named by its callable name | the host drops a file with a `tools:` list and reads the file name as the id | SPEC-0001 `OPENCODE_AGENT_IS_NATIVE` | reversible | ADR-0033 | 2026-11-10 |
| The tool map has one home, a JSON table, and an unknown tool stops the render | an unknown name must never read as allowed | SPEC-0001 `OPENCODE_TOOL_BOUND_IS_HOST_PERMISSIONS` | reversible | none | 2026-11-10 |
| One composer serves both hosts, in `tools/agent_compose.py` | the two hosts cannot diverge in which nodes ride along | SPEC-0001 `OPENCODE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES` | reversible | none | 2026-11-10 |
| The route and status text travel as synthetic messages with `resume: false` | the prompt edit has no effect, a keyed entry sits in the system section, a synthetic message is appended history | SPEC-0003 `OPENCODE_PLUGIN_INJECTS_THE_CORES_TEXT_ONCE` | reversible | none | 2026-11-10 |
| The guard refuses through the permission hook's `deny` and message | the reason reaches the model | SPEC-0003 `OPENCODE_SHELL_GUARD_REFUSES_WITH_THE_CORES_REASON` | reversible | none | 2026-11-10 |
| The version is 8.4.0 | a behaviour change for existing opencode plants | `docs/skills/seed-release.md` | reversible | none | 2026-11-10 |
| Interface quality is required completeness; design latitude bounds scope, not visual quality | the owner's decision of 2026-12-03 | ADR-0036; SPEC-0005 `CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES` | reversible | ADR-0036 | 2026-12-03 |

## 7. Options Considered
| Option | Benefits | Costs | Risks | Outcome |
|---|---|---|---|---|
| Edit the user's prompt to carry the route text | one mechanism | rewrites the user's input | the host ignores the edit | Rejected |
| Add a keyed instruction entry per turn | persists in the session | sits in the system section | a changed value breaks the provider's cached prefix | Rejected |
| Make the orchestrator the default agent | the lead plays the charter with no plugin delivery | replaces the host's base prompt and changes the user's default | owner decision D2 | Taken on 2026-11-10 |
| Deliver the charter to the main session while the host's agent stays | the host's base prompt stays | the always-loaded surface rises past `EAGER_BUDGET` all the same, plus a delivery duty in the plugin | owner decision D1 | Not taken |

## 8. Architecture Plan
- System boundary: unchanged
- Main components: `render_opencode_agents` and `tools/agent_compose.py`; `integrations/opencode/tool-permissions.json`; `integrations/opencode/cypress-plugin.ts`; the three cores placed under `.opencode/hooks/`
- Interfaces: `.opencode/agents/<callable name>.md` in the host's own fields; `.opencode/plugins/cypress.ts`; `install.sh opencode --check` and `--recompose-agents`
- Data flow: charter and always-loaded nodes, to the agent file; prompt, to the core, to a synthetic message; shell command, to the core, to the permission verdict
- Error handling: any failure of the plugin or a core injects nothing and refuses nothing; a tool the table lacks stops the render
- Observability: the `--check` lines; the installer's OpenCode 2 line
- Security posture: unchanged for the other hosts; the opencode bound is held by the host
- Deployment model: new plants at install; existing plants at their next install or graft
- Environment parity: the gate runs without OpenCode 2 and without a network; the plugin's fixture half skips with a printed reason without `bun`

## 9. Implementation Plan

Increments are inline; numbers are dependency order. Increment 1 carries the contracts of SPEC-0001, SPEC-0003, SPEC-0004, SPEC-0005 and SPEC-0007 this round leaves as they were. Rolling back the round is reverting its commits on the work branch; an increment's own rollback restores its files from the baseline commit.

| # | Subject | Status |
|---|---|---|
| 1 | carried | done |
| 2 | O1 the ADR and the tier | done |
| 3 | O2, O3, O4 native agents, config, composition, re-install | done |
| 4 | O5, O6 the plugin over the shared cores | done |
| 5 | O10, O11 `--check` and the gate | done |
| 6 | O9 the brief composer | done |
| 7 | O8 the lead plays the orchestrator | done |
| 8 | T1, T2, T3 the restraint rule reaches the roles that decide | done |
| 9 | T4, T5, T6 the authoring surfaces teach the contract kinds | done |
| 10 | T7 the spec lint reads evidence by kind | done |
| 11 | T8 code can be authorized without a test | done |
| 12 | T9 who writes the test | done |
| 13 | T10 the worth check | done |
| 14 | T11 removal of a test that catches nothing | done |
| 15 | T13 session metrics counts | done |
| 16 | F3, F4 the landed capabilities travel and are grown | done |
| 17 | T12 graft and grow are safe | done |
| 18 | D6, D7, D8 the installer names what it drops and denies what it does not know | done |
| 19 | Follow-up 1: the worth check spares by declaration | done |
| 20 | Follow-up 2: the surviving contradictions leave the composed prompts | done |
| 21 | Follow-up 3: legal is launchable and every roster agent is launchable | done |
| 22 | Follow-up 4: CI runs the plugin cases and the gate names a skipped part | done |
| 23 | Follow-up 5: the token ledger's reader is verified on real transcripts | done |
| 24 | Harvest: the source index reads the stack languages | done |

**Role adaptation ledger (increment 36, 10.0.0).** One row per requirement. Status reads "written" once a lane landed the change and "gate passed" once a recorded gate run passed; lane evidence is named as lane evidence. Live-host runs on Claude Code, OpenCode and Prime Agent are `not run`: no live session carrying an adaptation has been run, so agent-behavior outcomes are unmeasured, and no gate step executes the Prime extension (`status-extension.ts` is read as text).

| RA | Surface | Canonical owner | Affected consumers | Decision | Check | Status | Blocker |
|---|---|---|---|---|---|---|---|
| RA1 | node shape and binding | `_schema.md` "Role adaptations"; `tools/agent_compose.py` | graph-lint, install.sh, brief.py, status-hook, graft-audit, growth-audit | ADR-0039 decision 1 | SPEC-0001 ROLE_ADAPTATION_BINDING_IS_VALIDATED (M35) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent) | none for the gate; the live-host runs stay open |
| RA2 | composer and CLI | `tools/agent_compose.py` (placed as `docs/graph/agent_compose.py`) | install.sh, brief.py, status-hook, graft, growth audit | ADR-0039 decision 2 | SPEC-0001 ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS (M36, E24) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent) | none for the gate; the live-host runs stay open |
| RA3 | routing | `graph-lint.py` `resolve()`, `check_role_adaptations` | `--plan`, `--plan-json`, `--show`, brief.py step 1 | ADR-0039 decision 3 | SPEC-0002 ROLE_ADAPTATION_IS_NEVER_ROUTED, PARTIAL_ALWAYS_LOADS_KEEPS_THE_REMAINDER_ROUTABLE (`RoleAdaptationRoutingTests`, `PartialAlwaysLoadsTests`) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent) | none for the gate; the live-host runs stay open |
| RA4 | host projections | `install.sh` `render_claude_agents`, `render_opencode_agents`, `--check`, `--recompose-agents` | `.claude/agents/`, the orchestrator output style, `.opencode/agents/` | ADR-0039 decision 2 | SPEC-0001 ROLE_ADAPTATION_IS_COMPOSED_ONCE, ROLE_PROJECTION_STALENESS_IS_NAMED, ROLE_ADAPTATION_RETIREMENT_RESTORES_THE_PROJECTION (M33, M34) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent); live Claude Code and OpenCode sessions not run | none for the gate; the live-host runs stay open |
| RA5 | Prime child brief | `tools/brief.py` `effective_charter` | Prime children | ADR-0039 decision 4 | SPEC-0003 PRIME_CHILD_BRIEF_CARRIES_THE_EFFECTIVE_CHARTER (X990) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent); live Prime sessions not run | none for the gate; the live-host runs stay open |
| RA6 | Prime parent context | `status-hook.py` `role_context`; `status-extension.ts` | the Prime parent session | ADR-0039 decision 5 | SPEC-0003 PRIME_PARENT_RECEIVES_ROLE_CONTEXT_ONCE_PER_RESET, UNOPTED_STATUS_HOOK_OUTPUT_IS_UNCHANGED (X182 to X186) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent); live Prime sessions not run | none for the gate; the live-host runs stay open |
| RA7 | graft and downgrade | `graft-audit.py --harness`, `graft-run.py` routes row; `graft.reversibility` (e) | a plant's graft | ADR-0039 decision 6 | SPEC-0012 GRAFT_PRESERVES_ROLE_ADAPTATIONS (RA-G1), ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED (RA-G2) | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent); lane evidence: `bash tests/test-graft-tools.sh` PASS 69/69, run by lane G1 | none for the gate; the live-host runs stay open |
| RA8 | growth audit, doctrine, front door | `growth-audit.py`; `delegation.gap-remedy`; `DOCUMENTATION.md` §15 and §17 | grow, canonize, harvest; readers | ADR-0039 decision 7 and Consequences | SPEC-0013 GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY (`scn_role_adaptation`); `tests/seed-lint.py` | gate passed 2026-12-13 (remote host, 58 steps; test-opencode-plugin.sh fixture half skipped, bun absent) | none for the gate; the live-host runs stay open |

### Increment 1: Carried: the contracts this round leaves as they were
- Spec contracts: SPEC-0001/SINGLE_WRITER, SPEC-0001/BACKUP_BEFORE_REPLACE, SPEC-0001/FORCE_SUPPRESSES_WARNING_NOT_BACKUP, SPEC-0001/SYMLINK_IS_REPLACED_NOT_FOLLOWED, SPEC-0001/IDENTICAL_RERUN_IS_INERT, SPEC-0001/EVERY_BACKUP_IS_CLASSIFIABLE, SPEC-0001/SYMLINK_MODE_IS_UNIFORM, SPEC-0001/COPY_MODE_ISOLATES, SPEC-0001/ONE_KERNEL_BODY, SPEC-0001/DECISIONS_SURVIVE_SILENCE, SPEC-0001/ADAPTERS_ACCUMULATE, SPEC-0001/RECORD_AGREES_WITH_DISK, SPEC-0001/CORPUS_IS_WHOLE_OR_ABSENT, SPEC-0001/PREFLIGHT_REFUSES_BEFORE_WRITING, SPEC-0001/PREFLIGHT_SCOPED_TO_WRITTEN_TREES, SPEC-0001/ALL_EXCLUDES_LEGACY_HOSTS, SPEC-0001/LEGACY_INSTALL_PRINTS_DEPRECATED, SPEC-0001/LEGACY_INSTALL_STILL_SUCCEEDS, SPEC-0001/ALL_NAMES_SKIPPED_FROZEN_HOSTS, SPEC-0001/CHECK_WITHOUT_COPILOT_SAYS_SO, SPEC-0001/ALL_CHECK_INCLUDES_RECORDED_COPILOT, SPEC-0001/HOST_TIERS_AGREE, SPEC-0001/SESSION_RECORD_FORM_IS_PLACED, SPEC-0001/HARVEST_CANDIDATE_FORM_IS_PLACED, SPEC-0001/ENGINE_RECONCILE_PICKS_CONFIG_BY_ENGINE, SPEC-0001/ENGINE_AUDIT_CHECKS_EVERY_PAIR, SPEC-0001/EXISTING_PLANT_RECEIVES_CURRENT_ENGINES, SPEC-0001/PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION, SPEC-0001/RECREATED_LIST_IS_COMPLETE, SPEC-0001/UNKNOWN_STAMP_KEYS_SURVIVE, SPEC-0001/RETIRED_STAMP_KEYS_NAMED_AND_KEPT, SPEC-0001/LEAD_CACHE_TTL_IS_PLACED_ONLY_ON_OPT_IN, SPEC-0001/HOOKS_RUN_ON_THE_FLOOR_INTERPRETER, SPEC-0001/STAMP_TRACKING_LINES_PRINTED, SPEC-0001/BACKUPS_LISTED_BY_DATE, SPEC-0001/HUB_KEPT_CANONICAL_IN_COMPOSE_MODE, SPEC-0001/PRE_GROWTH_POINTER_LIVES_IN_THE_PLACEHOLDER_INDEX, SPEC-0001/CODE_ANCHOR_TOOL_IS_PLACED, SPEC-0001/MODEL_MAP_TEMPLATE_IS_PLACED, SPEC-0001/OPENCODE_MODEL_FROM_MAP, SPEC-0001/OPENCODE_NO_MAP_ROW_NO_MODEL_LINE, SPEC-0001/OPENCODE_MAP_UNREADABLE_FAILS_CLOSED, SPEC-0001/OPENCODE_CHECK_DETECTS_DRIFT, SPEC-0001/PRIME_HOOK_SCRIPTS_ARE_PLACED, SPEC-0001/REINSTALL_ENGINE_SERVES_THE_HOOKS, SPEC-0001/SEED_ONLY_FILES_NEVER_PLACED, SPEC-0001/EXPERTISE_PROPOSAL_WRITES_NOTHING, SPEC-0001/LANGUAGE_DECLARATION_PROPOSES_ITS_PAGE, SPEC-0001/OWN_PACKAGE_LIST_PROPOSES_ITS_PAGE, SPEC-0001/CITED_PACKAGE_PROPOSES_NOTHING, SPEC-0001/PACKAGELESS_PAGE_PROPOSED_BY_ITS_TRIGGER, SPEC-0001/EXPERTISE_PLACES_ONLY_THE_CONFIRMED_LIST, SPEC-0001/UNKNOWN_EXPERTISE_ID_REFUSED_BEFORE_WRITING, SPEC-0001/PLACED_PAGE_CARRIES_ITS_PROVENANCE, SPEC-0001/PLACED_SKILL_IS_A_ROUTABLE_NODE, SPEC-0001/PLACED_CORPUS_PAGE_IS_REACHABLE, SPEC-0001/EXPERTISE_IS_RECORDED_IN_THE_STAMP, SPEC-0001/EXPERTISE_SURVIVES_SILENCE, SPEC-0001/PLANT_EDITED_PAGE_IS_LEFT_AND_NAMED, SPEC-0001/PLANT_OWNED_PAGE_IS_NEVER_REPLACED, SPEC-0001/EXPERTISE_CHECK_NAMES_MISSING_OR_STALE, SPEC-0001/JURISDICTION_RESOLVED_ONCE, SPEC-0001/CHECK_EXECUTES_EACH_WIRED_HOOK, SPEC-0001/BLOCKING_HOOK_WIRING_FAILS_OPEN_ON_A_MISSING_SCRIPT, SPEC-0001/CHECK_REPORTS_A_MISSING_BLOCKING_HOOK_SCRIPT, SPEC-0001/CHECK_FLAGS_A_DRIFTED_SKILL_PROJECTION, SPEC-0001/CHECK_FLAGS_RETIRED_HARNESS_ENTRY, SPEC-0001/CHECK_FLAGS_ORPHAN_HARNESS_ENTRY, SPEC-0001/CHECK_FLAGS_RETIRED_GRAPH_NODE, SPEC-0001/GRAFT_RUN_NAMES_PLAN_DEFECTS_THE_UPGRADE_RAISES, SPEC-0001/GRAFT_RUN_TIES_LINT_ERRORS_TO_RETIRED_NODES, SPEC-0001/INSTALL_KEEPS_DIVERGED_MACHINERY, SPEC-0001/GRAFT_RUN_RECREATED_LEAVES_OUT_SEED_NEW, SPEC-0003/ROUTE_HOOK_STRIPS_MULTILINE_PROMPT_ECHO, SPEC-0003/ROUTE_HOOK_PASSES_PROMPT_AS_ONE_OPTION_VALUE, SPEC-0003/ROUTE_HOOK_UNPASSABLE_PROMPT_FAILS_OPEN, SPEC-0003/ROUTE_HOOK_POINTS_AT_KERNEL, SPEC-0003/HOOK_TEXT_RESTATES_NO_KERNEL_RULE, SPEC-0003/LEDGER_FIRST_PROMPT_FULL, SPEC-0003/LEDGER_LATER_PROMPT_REMINDER, SPEC-0003/REMINDER_KEEPS_NOTICE_LINES, SPEC-0003/REMINDER_SAYS_SURFACED_NEVER_LOADED, SPEC-0003/LEDGER_NEW_IDS_LISTED, SPEC-0003/REMINDER_DROPS_PEERS_ALREADY_SHOWN, SPEC-0003/LEDGER_EVERY_LOAD_ID_NAMED, SPEC-0003/LEDGER_REFRESH_EVERY_N, SPEC-0003/LEDGER_TRIVIAL_PROMPT_UNTOUCHED, SPEC-0003/LEDGER_UNUSED_WITHOUT_GRAPH, SPEC-0003/LEDGER_NEVER_EMITS_UNROUTED_ID, SPEC-0003/LEDGER_ABSENT_SESSION_ID_FULL, SPEC-0003/LEDGER_INVALID_SESSION_ID_FULL, SPEC-0003/LEDGER_CORRUPT_FULL, SPEC-0003/LEDGER_UNKNOWN_VERSION_FULL, SPEC-0003/LEDGER_EXPIRED_FULL, SPEC-0003/STATUS_HOOK_RESETS_LEDGER, SPEC-0003/STATUS_HOOK_NO_LEDGER_WRITES_NOTHING, SPEC-0003/STATUS_HOOK_RESETS_WITHOUT_REGISTER, SPEC-0003/STATUS_HOOK_WITHOUT_SIBLING_LEAVES_LEDGER, SPEC-0003/LEDGER_GITIGNORED, SPEC-0003/LEDGER_WRITE_IS_ATOMIC, SPEC-0003/LEDGER_SYMLINK_REFUSED, SPEC-0003/LEDGER_FOREIGN_OR_WRITABLE_REFUSED, SPEC-0003/LEDGER_NO_CYPRESS_DIR_NO_WRITE, SPEC-0003/LEDGER_WRITE_FAILURE_FAILS_OPEN, SPEC-0003/LEDGER_GC_BOUNDED, SPEC-0003/BRIEF_TEMPLATES_BYTE_IDENTICAL, SPEC-0003/HOOK_ARGV_ENVELOPE_EQUALS_STDIN_ENVELOPE, SPEC-0003/CHILD_SESSION_GETS_NO_INJECTION, SPEC-0003/NON_HUMAN_TURN_NOT_ROUTED, SPEC-0003/SESSION_INJECTION_WITHIN_BUDGET, SPEC-0003/ROUTE_EXTENSION_PASSES_PROMPT_AS_ONE_OPTION_VALUE, SPEC-0003/PRIME_SESSION_ID_PASSED, SPEC-0003/PRIME_RESET_ON_EVENTS, SPEC-0003/STATUS_ONCE_PER_SESSION, SPEC-0003/EVERY_RESOLVER_PATH_IS_INSTALLED, SPEC-0003/PRIME_EAGER_SURFACE_WITHIN_BUDGET, SPEC-0003/PLAN_ENTRY_NAMES_THE_NODE_FILE, SPEC-0003/PLAN_PRINTS_PLANT_BLOCK, SPEC-0003/PLAN_JSON_SCHEMA, SPEC-0003/PLAN_JSON_CARRIES_NO_PROMPT, SPEC-0003/PLAN_JSON_HASH_BINDS_TASK, SPEC-0003/PLAN_JSON_EQUALS_PLAN, SPEC-0003/ROUTE_HOOK_READS_PLAN_JSON, SPEC-0003/ROUTE_FULL_TEXT_EQUALS_PLAN, SPEC-0003/ROUTE_HOOK_KEEPS_THE_PATH, SPEC-0003/SHOW_KEEPS_EVERY_POINTER, SPEC-0003/SHOW_DROPS_ROUTER_AND_SPAWN_KEYS, SPEC-0003/SHOW_BODY_VERBATIM, SPEC-0003/SHOW_UNKNOWN_ID_FAILS, SPEC-0003/ANCHOR_RECORD_NAMES_EVERY_REPOSITORY, SPEC-0003/ANCHOR_QUIET_WHEN_NOTHING_MOVED, SPEC-0003/ANCHOR_NAMES_PATHS_WHEN_THE_COMMIT_MOVED, SPEC-0003/ANCHOR_NAMES_BOTH_BRANCHES_WHEN_THE_BRANCH_MOVED, SPEC-0003/ANCHOR_NAMES_NEW_UNCOMMITTED_WORK, SPEC-0003/ANCHOR_ABSENT_FAILS_TOWARD_INCLUSION, SPEC-0003/ANCHOR_OUTPUT_WITHIN_BUDGET, SPEC-0003/ANCHOR_COMPARE_WRITES_NOTHING, SPEC-0003/ANCHOR_RECORD_REFUSES_A_SYMLINK, SPEC-0003/ANCHOR_IGNORES_BUILD_AND_BACKUP_NOISE, SPEC-0003/STATUS_HOOK_INJECTS_THE_ANCHOR_LINE, SPEC-0003/STATUS_HOOK_ANCHOR_FAILURE_FAILS_TOWARD_INCLUSION, SPEC-0003/MISSING_HOOK_SCRIPT_WARNS_AND_PASSES, SPEC-0004/INSTALL_SECTION_NAMES_TARGET_PATHS, SPEC-0004/GLOSSARY_PATHS_EXIST, SPEC-0004/MECHANISM_CLAIMS_TRACED, SPEC-0004/EAGER_FIGURES_CHECKED_WHEREVER_PUBLISHED, SPEC-0004/BODY_FIGURES_HAVE_A_REQUIRED_HOME, SPEC-0004/COST_ROW_REPORTS_THE_WHOLE_MEASUREMENT, SPEC-0004/FRONT_DOOR_ANCHORS_RESOLVE, SPEC-0004/PROSE_FLOOR_HELD_PER_FILE, SPEC-0007/BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY, SPEC-0007/SEED_PLACED_FILES_ARE_NOT_THE_PLANTS_CODE, SPEC-0007/BUILD_IS_DETERMINISTIC, SPEC-0007/CACHE_WRITTEN_SELF_IGNORED, SPEC-0007/CACHE_REUSED_WHILE_THE_KEY_HOLDS, SPEC-0007/CACHE_REBUILT_WHEN_THE_KEY_CHANGES, SPEC-0007/GRAFT_REBUILDS_THE_CACHE, SPEC-0007/LINK_PYTHON_IMPORT_CERTAIN, SPEC-0007/LINK_SHELL_INVOCATION_CERTAIN, SPEC-0007/LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE, SPEC-0007/LINK_TS_SPECIFIER_CERTAIN, SPEC-0007/UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON, SPEC-0007/TESTS_ARE_THE_PLANTS_TEST_GLOBS, SPEC-0007/PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY, SPEC-0007/WALK_NEAREST_FIRST_ONCE, SPEC-0007/WALK_CHAIN_IS_ITS_WEAKEST_LINK, SPEC-0007/WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS, SPEC-0007/WALK_DELETED_INPUT_REACHES_ITS_NAMERS, SPEC-0007/INPUT_FORMS_RESOLVED, SPEC-0007/WALK_INCOMPLETE_NAMES_REASON_AND_ACTION, SPEC-0007/INPUT_IN_AN_UNREAD_LANGUAGE_IS_INCOMPLETE, SPEC-0007/ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS, SPEC-0007/AFFECTED_TESTS_ARE_THE_WALK_FILTERED, SPEC-0007/AFFECTED_ALWAYS_RUN_LISTED_APART, SPEC-0007/TEST_REACHING_CODE_OVER_HTTP_IS_INCOMPLETE, SPEC-0007/ANCHORS_NAME_CITING_PAGES_OR_UNCITED, SPEC-0007/ANCHORS_BASENAME_IS_MAYBE_AMBIGUOUS_IS_INCOMPLETE, SPEC-0007/OUTPUT_CARRIES_NO_RAW_CONTROL, SPEC-0007/SOURCE_INDEX_IS_PLACED, SPEC-0007/SYMBOLS_PYTHON_DEFINITIONS_CERTAIN, SPEC-0007/SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE, SPEC-0007/SYMBOLS_LIST_EVERY_DEFINITION, SPEC-0007/SYMBOLS_UNREADABLE_FILE_MAKES_IT_INCOMPLETE, SPEC-0007/HISTORY_ROWS_ARE_MAYBE_WITH_THEIR_COUNT, SPEC-0007/HISTORY_ONLY_ADDS, SPEC-0007/HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE, SPEC-0007/ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS, SPEC-0007/ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE, SPEC-0007/ANCHORS_MOVED_SKIPS_A_NESTED_WORK_TREE, SPEC-0007/REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS, SPEC-0007/SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS, SPEC-0007/BUILD_REPORTS_ITS_TIME_AND_COUNTS, SPEC-0007/BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING, SPEC-0007/BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS, SPEC-0007/BUILD_HINTS_EXCLUDE_FOR_NON_TEST_FILES, SPEC-0007/BUILD_RECORDS_NAME_THEIR_FIX, SPEC-0007/BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING, SPEC-0007/KERNEL_NAMES_THE_SOURCE_INDEX, SPEC-0007/INSTALL_RUNS_THE_BUILD, SPEC-0007/GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT, SPEC-0005/PLAN_INFERS_EXPERTISE_FROM_NAMED_FILES, SPEC-0005/LISTED_NODE_EDGES_REACH, SPEC-0005/AGENT_DECLARES_EFFORT, SPEC-0005/AGENT_DECLARES_MODEL_CLASS, SPEC-0005/LEAF_BODY_CEILING_HELD, SPEC-0005/DELEGATION_SPLIT_INTO_SIBLINGS, SPEC-0005/DELEGATION_LEAVES_ROUTE, SPEC-0005/ADOPTED_RULE_HOMES, SPEC-0005/HANDBACK_STARTS_AT_STATUS, SPEC-0005/SPAWN_LOG_RECORDS_THE_ATTRIBUTION, SPEC-0005/TRUST_PATH_TAKES_THE_SECURITY_PASS, SPEC-0005/BRIEF_DERIVES_THE_SPAWN_EFFORT, SPEC-0005/BRIEF_DERIVES_THE_MODEL_CLASS, SPEC-0005/TOKEN_LEDGER_RECORDS_HOST_USAGE, SPEC-0005/TOKEN_LEDGER_READS_A_CLAUDE_CODE_TRANSCRIPT, SPEC-0005/BRIEF_LOG_PRINTS_THE_DERIVABLE_METRICS, SPEC-0005/BRIEF_NOTICES_AN_UNDERSIZED_BATCH, SPEC-0005/RESUME_GUARD_FOLLOWS_THE_CONFIGURED_CACHE_LIFETIME, SPEC-0005/REVIEW_BRIEF_NAMES_THE_SECURITY_PASS, SPEC-0005/IMPLEMENTER_WRITES_A_DESIGN_NOTE, SPEC-0005/RED_TEST_HOLDS_ITS_EVIDENCE, SPEC-0005/REVIEWER_CHECKS_STATE_AND_PLATFORM, SPEC-0005/SECURITY_CONTRACTS_CARRY_ADVERSARIAL_RED_CONTROLS, SPEC-0005/ROLE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES, SPEC-0005/AGENTS_RECOMPOSE_FROM_THE_NODES_ON_DISK, SPEC-0005/PLAN_ROLE_LEAVES_OUT_THE_ROLES_OWN_PROMPT, SPEC-0005/BRIEF_WARNS_ON_A_ROUTE_WITHOUT_EXPERTISE, SPEC-0005/REVIEWER_RUNS_NO_BUILD, SPEC-0005/SLOW_COMMAND_LEAVES_THE_WORKER_TURN, SPEC-0005/GATE_OUTPUT_KEEPS_STATUS_AND_LOG, SPEC-0005/ALWAYS_LOADS_COMPOSES_ONLY_WHAT_THE_ROLE_NEEDS, SPEC-0005/MAIN_SESSION_PLAYS_THE_ORCHESTRATOR, SPEC-0005/TRUST_MARKER_IS_SETTLED, SPEC-0005/BOOTSTRAP_STEP2_LOADS_A_MENU, SPEC-0005/ADOPTED_RULES_NOT_PENDING, SPEC-0005/KERNEL_POINTS_AT_THE_SESSION_RECORD, SPEC-0005/SESSION_RECORD_FORM_IS_NOT_A_SCAFFOLD, SPEC-0005/GRILL_WAVES_LEVELS_FROM_DEPENDS_ON, SPEC-0005/GRILL_WAVES_OVERLAP_IS_A_WARNING, SPEC-0005/GRILL_WAVES_UNSCHEDULED_WITHOUT_PHASE, SPEC-0005/GRILL_WAVES_NOT_COMPUTED_ON_DEPENDENCY_DEFECT, SPEC-0005/GRILL_WAVES_LEAVES_THE_GATE_UNCHANGED, SPEC-0005/GRILL_BATCHES_FOLLOW_THE_EFFORT_TABLE, SPEC-0005/CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE, SPEC-0005/CYCLE_DRIVER_NAMES_THE_HOLD_CONDITION, SPEC-0005/CYCLE_DRIVER_CHECKS_THE_RED_HASHES, SPEC-0005/CYCLE_DRIVER_REFUSES_MALFORMED_INPUT, SPEC-0005/CYCLE_DRIVER_IS_DETERMINISTIC_AND_READ_ONLY, SPEC-0005/CYCLE_DRIVER_RECORDS_ATOMICALLY, SPEC-0005/CYCLE_DRIVER_RUNS_IN_A_FRESH_PLANT
- Files touched: none
- Tests to write (RED): none: implemented and green at the baseline under earlier plans
- Behavior added: none
- Gate: their §10 rows stay green in the round's full gate
- Rollback path: none needed
- Effort: low
- Phase: GREEN
- Depends on: none

### Increment 2: O1 the ADR and the tier
- Spec contracts: SPEC-0001/OPENCODE_VERSION_HAS_ONE_HOME
- Files touched: `docs/decisions/adr-0033-opencode-first-class-on-opencode-2.md`, `docs/decisions/index.md`, `install.sh`, `tests/test-seed-lint.sh`, `tests/seed-lint.py`, `integrations/opencode/verified-version`, `documentation/host-capability-matrix.md`
- Tests to write (RED): E4 mutates the first-class array; E22 holds the verified version to its citations
- Behavior added: opencode sits in the first-class array; `all` keeps its expansion and order
- Gate: `python3 tests/seed-lint.py`, `bash tests/test-seed-lint.sh`
- Rollback path: revert the increment's commit
- Effort: low
- Phase: GREEN
- Depends on: increment 1

### Increment 3: O2, O3, O4 native agents, config, composition, re-install
- Spec contracts: SPEC-0001/OPENCODE_AGENT_IS_NATIVE, SPEC-0001/OPENCODE_TOOL_BOUND_IS_HOST_PERMISSIONS, SPEC-0001/OPENCODE_AGENT_COMPOSES_ITS_ALWAYS_LOADED_NODES, SPEC-0001/OPENCODE_CONFIG_IS_OPENCODE_2, SPEC-0001/OPENCODE_REINSTALL_RETIRES_OLD_SHAPE
- Files touched: `install.sh`, `tools/agent_compose.py`, `tools/graft-audit.py`, `tools/growth-audit.py`, `integrations/opencode/opencode.json`, `integrations/opencode/tool-permissions.json`, `tests/test-full-install.sh`, `tests/seed-lint.py`, `tests/test-seed-lint.sh`, `tests/test-unified-graph-install.sh`, `docs/specs/SPEC-0001-install-placement.md`
- Tests to write (RED): E19 and E20 in `tests/test-full-install.sh`, seen red on the baseline tree; E21 rows in `tests/test-seed-lint.sh`
- Behavior added: each agent is a native OpenCode 2 file named by its callable name with its permissions and composition; an unknown tool stops the render; the config carries `experimental.subagent_depth`; a re-install retires the earlier shape to backups
- Gate: `bash tests/test-full-install.sh`, `bash tests/test-install-placement.sh`, `bash tests/test-install-adoption.sh`, `bash tests/test-seed-lint.sh`
- Rollback path: revert the increment's commit
- Effort: high
- Phase: GREEN
- Depends on: increment 2

### Increment 4: O5, O6 the plugin over the shared cores
- Spec contracts: SPEC-0003/OPENCODE_PLUGIN_IS_A_THIN_ENVELOPE, SPEC-0003/OPENCODE_PLUGIN_INJECTS_THE_CORES_TEXT_ONCE, SPEC-0003/OPENCODE_SHELL_GUARD_REFUSES_WITH_THE_CORES_REASON, SPEC-0001/OPENCODE_HOOK_CORE_AND_PLUGIN_ARE_PLACED
- Files touched: `integrations/opencode/cypress-plugin.ts`, `install.sh`, `tests/test-opencode-plugin.sh`, `tests/test-prompt-hooks.sh`, `tests/test-bound-hook.sh`, `tests/run.sh`, `tools/gate-registry.py`, `docs/specs/SPEC-0003-per-prompt-injection.md`
- Tests to write (RED): X520 to X522 in `tests/test-opencode-plugin.sh`, each seen red against a deliberately broken copy; OC1 in `tests/test-prompt-hooks.sh`; five `opencode:` cases in `tests/test-bound-hook.sh`
- Behavior added: the plugin injects the cores' text once per the cores' rules, none in a child, and refuses a listed shell command with the core's reason
- Gate: `bash tests/test-opencode-plugin.sh`, `bash tests/test-prompt-hooks.sh`, `bash tests/test-bound-hook.sh`
- Rollback path: revert the increment's commit
- Effort: high
- Phase: GREEN
- Depends on: increment 3

### Increment 5: O10, O11 `--check` and the gate
- Spec contracts: SPEC-0001/OPENCODE_CHECK_NAMES_THE_EARLIER_SHAPE
- Files touched: `install.sh`, `tests/test-full-install.sh`, `docs/specs/SPEC-0001-install-placement.md`
- Tests to write (RED): E20 arms (a) to (g)
- Behavior added: `--check` names an old-shape agent or config, a missing plugin and a missing core, each with a remedy and a non-zero exit, and `--recompose-agents` covers opencode
- Gate: `bash tests/test-full-install.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 4

### Increment 6: O9 the brief composer
- Spec contracts: SPEC-0005/CHARTER_FLAG_ONLY_FOR_PRIME_AGENT
- Files touched: `tools/brief.py`, `tests/test-brief.sh`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): X502 in `tests/test-brief.sh`, seen red on the baseline tree
- Behavior added: `brief.py --charter` is refused on an opencode plant
- Gate: `bash tests/test-brief.sh`
- Rollback path: revert the increment's commit
- Effort: low
- Phase: GREEN
- Depends on: increment 3

**Delegation and parallelism.** The static schedule is `python3 templates/knowledge-graph/grill-lint.py --plan docs/plans/grill-8.4.0-opencode-2.md --specs docs/specs --decisions docs/decisions --waves`. A file two increments write (`install.sh`, `docs/specs/SPEC-0001-install-placement.md`, `tests/test-full-install.sh`) is ordered by `Depends on:`.

### Increment 7: O8 the lead plays the orchestrator
- Spec contracts: SPEC-0001/OPENCODE_LEAD_PLAYS_THE_ORCHESTRATOR
- Files touched: `integrations/opencode/opencode.json`, `tests/seed-lint.py`, `tests/test-seed-lint.sh`, `tests/test-full-install.sh`, `tools/ratchet-lint.py` lock, `docs/specs/SPEC-0001-install-placement.md`
- Tests to write (RED): E23 in `case_opencode`; the opencode-default-agent row of `tests/test-seed-lint.sh`; the ratchet refusing a new exemption until the owner's decision is blessed
- Behavior added: `default_agent` names the orchestrator; opencode's modelled surface includes its charter; the exemption records 67,131 bytes by owner decision
- Gate: `bash tests/test-full-install.sh`, `bash tests/test-seed-lint.sh`, `python3 tests/seed-lint.py`, `python3 tools/ratchet-lint.py`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 3

### Increment 8: T1, T2, T3 the restraint rule reaches the roles that decide
- Spec contracts: SPEC-0005/COMPOSER_SELECTS_A_SECTION_BY_SLUG, SPEC-0005/MUST_REACH_RULE_IS_IN_EACH_NAMED_ROLE_PROMPT
- Files touched: `skills/test-first/SKILL.md`, `agents/{00-orchestrator,01-architect,03-reviewer,04-tester}.md` (the lead a pointer), `core/AGENTS.md`, `tools/agent_compose.py`, `tools/delivery_rules.py`, `install.sh`, `tests/test-delivery-rules.sh`, `tests/test-install-placement.sh`, `tests/seed-lint.py`, `tests/run.sh`, `tools/gate-registry.py`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): X523 and X524 in `tests/test-delivery-rules.sh`, seen red by removing the rule from each of three roles
- Behavior added: the rule is the first section of its node and rides each deciding role's `always_loads:` by slug; `install.sh --check` names a role whose prompt lacks it
- Gate: `bash tests/test-delivery-rules.sh`, `bash tests/test-install-placement.sh`, `python3 tests/seed-lint.py`, `python3 tools/ratchet-lint.py`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 7

### Increment 9: T4, T5, T6 the authoring surfaces teach the contract kinds
- Spec contracts: SPEC-0005/SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS, SPEC-0005/ARCHITECT_SETS_EACH_CONTRACT_KIND, SPEC-0005/TESTS_COME_FROM_EVENTS_NOT_CONTRACTS, SPEC-0005/NO_SURFACE_OWES_EVERY_CONTRACT_A_TEST
- Files touched: `templates/spec.template.md`, `skills/spec-author/SKILL.md`, `protocols/specify.md`, `agents/{01-architect,03-reviewer,04-tester}.md`, `skills/test-first/SKILL.md`, `protocols/grill.md`, `documentation/*`, `DOCUMENTATION.md`, `tests/seed-lint.py`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): seven `TEXT_RULES` rows in `tests/seed-lint.py`, seen red (23 findings) before the text
- Behavior added: the template, the spec-author skill and the charters carry the four kinds, the declared-values table, the risk-based §10 and the tester's challenge; a RED writer may drop or merge a designed case with a recorded reason
- Gate: `python3 tests/seed-lint.py`, the routing evaluations
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: prose
- Depends on: increment 8

### Increment 10: T7 the spec lint reads evidence by kind
- Spec contracts: SPEC-0005/SPEC_LINT_READS_THE_CONTRACT_FORM, SPEC-0005/SPEC_LINT_HOLDS_EACH_KIND_TO_ITS_EVIDENCE, SPEC-0005/SPEC_LINT_LINKS_A_TEST_CONTRACT_BY_ITS_COVERS_CELL, SPEC-0005/SPEC_LINT_ACCEPTS_A_SPEC_WITH_NOTHING_TO_TEST, SPEC-0005/SPEC_LINT_COUNTS_CONTRACTS_BY_KIND, SPEC-0005/SPEC_LINT_SLICES_A_NEW_FORM_SPEC
- Files touched: `templates/knowledge-graph/spec-lint.py`, `tests/test-spec-lint.sh`, `tests/fixtures/spec-forms/`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): X560 to X565 in `tests/test-spec-lint.sh`, each seen red against the old lint
- Behavior added: the lint reads `Contract form: kinds` and per-contract `Check:` labels, holds each kind to its evidence, links a test by the §10 Covers cell in new-form specs, accepts a spec with nothing to test, counts contracts by kind, and slices new-form specs; specs without a Check line lint byte for byte as before
- Gate: `bash tests/test-spec-lint.sh`, the gate's spec-lint step
- Rollback path: revert the increment's commit
- Effort: hard
- Phase: GREEN
- Depends on: increment 9

### Increment 11: T8 code can be authorized without a test
- Spec contracts: SPEC-0005/GRILL_TEST_KIND_CITES_A_RISK_ROW, SPEC-0005/GRILL_NO_TEST_KIND_SCHEDULES_NO_RED, SPEC-0005/GRILL_RUN_AND_REVIEW_NEED_THEIR_FIELDS, SPEC-0005/GRILL_READS_A_CHECK_LABEL_IN_A_LEGACY_SPEC, SPEC-0005/GRILL_LEGACY_PLAN_LINTS_UNCHANGED, SPEC-0005/BRIEF_NAMES_THE_EVIDENCE_A_RUN_OR_REVIEW_OWES
- Files touched: `templates/knowledge-graph/grill-lint.py`, `tools/brief.py`, `templates/prompts/handback-payload.md`, `protocols/grill.md`, `protocols/test-first.md`, `core/AGENTS.md`, `agents/02-implementer.md`, `agents/00-orchestrator.md`, `templates/grill.template.md`, `tests/test-grill-lint.sh`, `tests/test-brief.sh`
- Tests to write (RED): X540 to X545 in `tests/test-grill-lint.sh` and `tests/test-brief.sh`, each seen red first; X543 is a guard that passes before and after
- Behavior added: the plan lint resolves each contract's kind from its spec and checks the increment's fields against it; the implementer's precondition, the kernel line and the protocols accept a declared run or review; a brief names the evidence a run or review increment owes
- Gate: `bash tests/test-grill-lint.sh`, `bash tests/test-brief.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 10

### Increment 12: T9 who writes the test
- Spec contracts: SPEC-0008/LOW_BAND_INCREMENT_COMPOSES_ONE_IMPLEMENTER_BRIEF, SPEC-0008/TRUST_PATH_INCREMENT_OWES_A_TESTER, SPEC-0008/HARD_CONCURRENT_AND_BUG_WORK_NEEDS_A_TESTER, SPEC-0008/LOW_BAND_IS_READ_FROM_THE_EFFORT_SCALE_NODE, SPEC-0008/TESTER_BRIEF_NAMES_THE_MERGED_PATH, SPEC-0008/CONTAINED_LANE_DEFECT_NEEDS_A_TESTER, SPEC-0008/CONTAINED_LANE_DEFECT_KEEPS_THE_OTHER_REASONS, SPEC-0008/BAND_UNREADABLE_REFUSES_THE_MERGED_BRIEF, SPEC-0008/TRUST_CLAIMS_UNREADABLE_REFUSES_THE_MERGED_BRIEF
- Files touched: `core/method/{delegation-cycle-economy,tiers,delegation-sequencing}.md`, `protocols/test-first.md`, `agents/{02-implementer,04-tester}.md`, `tools/brief.py`, `tests/test-brief.sh`, `docs/specs/SPEC-0008-who-writes-the-test.md`
- Tests to write (RED): X570 to X575 in `tests/test-brief.sh`, each seen red first
- Behavior added: a low-band increment off trust paths composes one implementer brief (the merged kind); a trust-path, above-band, stateful, concurrent or bug-reproduction increment still owes a tester; the band is defined once in the effort-scale node
- Gate: `bash tests/test-brief.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 11

### Increment 13: T10 the worth check
- Spec contracts: SPEC-0009/WORTH_FLAGS_A_READ_BACK_TEST, SPEC-0009/WORTH_SPARES_LOGIC_TESTS, SPEC-0009/WORTH_SPARES_BUG_REGRESSIONS, SPEC-0009/WORTH_SPARES_SECURITY_CONTROLS, SPEC-0009/WORTH_NEVER_FLAGS_BY_NAME_OR_LENGTH, SPEC-0009/WORTH_UNREAD_FILE_IS_NOT_CHECKED, SPEC-0009/WORTH_UNCONFIGURED_PLANT_IS_NAMED, SPEC-0009/WORTH_KEEP_MARKER_KEEPS_WITH_REASON, SPEC-0009/WORTH_NEW_FLAG_OUTSIDE_BASELINE_FAILS, SPEC-0009/WORTH_BASELINE_ONLY_SHRINKS, SPEC-0009/WORTH_BAD_INPUT_EXITS_2, SPEC-0009/WORTH_NEVER_EDITS_A_TEST, SPEC-0009/WORTH_CHECK_IS_PLACED, SPEC-0009/WORTH_GUARD_DOES_NOT_SPARE_A_READ_BACK, SPEC-0009/WORTH_IMPORTED_CALL_IS_CODE_UNDER_TEST, SPEC-0009/WORTH_LITERAL_BUILT_FROM_LITERALS_IS_A_LITERAL, SPEC-0009/WORTH_SETUP_OUTPUT_IS_NOT_A_LITERAL, SPEC-0009/WORTH_SPARING_READS_DECLARATIONS_NOT_CONTENT, SPEC-0009/WORTH_UNREAD_TEST_IS_NOT_CHECKED, SPEC-0009/WORTH_SECURITY_KEY_IS_A_DECLARATION, SPEC-0009/WORTH_SETUP_THAT_ONLY_READS_IS_A_READ, SPEC-0009/WORTH_DESCRIBE_BODY_READ_IS_A_READ, SPEC-0009/WORTH_HEADER_NAME_KEY_IS_A_SECURITY_DECLARATION
- Files touched: `tools/worth-check.py`, `tests/test-worth-check.sh`, `tests/fixtures/worth/`, `install.sh`, `manifest.json`, `tests/run.sh`, `tools/gate-registry.py`, `tools/graft-audit.py`, `tools/graft-run.py`, `protocols/graft.md`, `protocols/grow.md`, the verification runbook template, `docs/specs/SPEC-0009-worth-check.md`
- Tests to write (RED): X580 to X592 in `tests/test-worth-check.sh`, each seen red against a tool that did not exist
- Behavior added: a plant tool that flags a test whose only assertions read back a literal the same change adds, spares logic tests, regressions and security controls, reports unread files as not checked, keeps a marked test with its reason, and holds a shrink-only baseline
- Gate: `bash tests/test-worth-check.sh`
- Rollback path: revert the increment's commit
- Effort: hard
- Phase: GREEN
- Depends on: increment 12

### Increment 14: T11 removal of a test that catches nothing
- Spec contracts: SPEC-0009/WORTH_REMOVAL_LIST_NAMES_EACH_TEST, SPEC-0009/WORTH_REMOVAL_LIST_HOLDS_BACK_THE_NEVER_AUTOMATIC_KINDS, SPEC-0009/WORTH_REMOVAL_LIST_FOR_A_REOPENED_SPEC, SPEC-0008/WRITER_REMOVES_A_TEST_THAT_CATCHES_NOTHING, SPEC-0008/MUTATION_PASS_REPORTS_EACH_TEST
- Files touched: `tools/worth-check.py`, `tests/test-worth-check.sh`, `protocols/test-first.md`, `protocols/verify.md`, `core/method/delegation-cycle-economy.md`, `agents/{02-implementer,04-tester}.md`, `templates/spec.template.md`, `templates/knowledge-graph/spec-lint.py`
- Tests to write (RED): X600 to X604 in `tests/test-worth-check.sh`, seen red first; the removed-row case of X562 in `tests/test-spec-lint.sh`
- Behavior added: the removal list names each test, why it was flagged and what it leaves without evidence, holds back bug reproductions, security controls and rowless tests, and removes nothing; the writer removes a test that catches nothing inside its unit of work; the mutation pass reports each test
- Gate: `bash tests/test-worth-check.sh`, `bash tests/test-spec-lint.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 13

### Increment 15: T13 session metrics counts
- Spec contracts: SPEC-0006/METRICS_FILLED_ENTRY_PASSES, SPEC-0006/METRICS_NOT_RECORDED_WITH_REASON_IS_FILLED, SPEC-0006/METRICS_BLOCK_MISSING_FAILS, SPEC-0006/METRICS_LINE_MISSING_FAILS, SPEC-0006/METRICS_LINE_EMPTY_FAILS, SPEC-0006/METRICS_NOT_RECORDED_WITHOUT_REASON_FAILS, SPEC-0006/METRICS_LOW_TIER_EXEMPT, SPEC-0006/METRICS_COMPACT_ENTRY_EXEMPT, SPEC-0006/METRICS_ENTRIES_BEFORE_SINCE_NOT_JUDGED, SPEC-0006/METRICS_OTHER_ENTRY_DEFECT_IS_A_NOTE, SPEC-0006/METRICS_NO_ENTRY_SINCE_FAILS, SPEC-0006/METRICS_MISSING_CHANGELOG_FAILS, SPEC-0006/METRICS_SINCE_REQUIRED, SPEC-0006/METRICS_ENTRY_HEADINGS_RECOGNIZED, SPEC-0006/METRICS_DATED_HEADING_ENDS_ENTRY, SPEC-0006/METRICS_SECTION_HEADINGS_STAY_IN_ENTRY, SPEC-0006/METRICS_LINES_COUNTED_AS_GREP_DOES, SPEC-0006/METRICS_LEADING_BOM_IGNORED, SPEC-0006/METRICS_LABELS_FROM_DELIVER_NODE, SPEC-0006/METRICS_SHIPPED_DELIVER_NODE_PARSES, SPEC-0006/METRICS_OPTIONAL_LINE_MAY_BE_ABSENT, SPEC-0006/METRICS_TOKENS_LINE_READ, SPEC-0006/METRICS_TEST_COUNTS_MAY_BE_ABSENT, SPEC-0006/METRICS_TEST_COUNTS_READ, SPEC-0006/METRICS_NOT_CHECKED_COUNT_READ, SPEC-0006/METRICS_DELIVER_NODE_UNPARSEABLE_FAILS_LOUD, SPEC-0006/METRICS_UNREADABLE_CHANGELOG_FAILS_LOUD, SPEC-0006/METRICS_ALL_REPORTS_EVERY_ENTRY, SPEC-0006/METRICS_ZERO_ENTRIES_ARE_NAMED, SPEC-0006/METRICS_READER_RUNS_IN_A_FRESH_PLANT
- Files touched: `protocols/deliver.md`, `tools/session-metrics.py`, `tests/test-session-metrics.sh`, `docs/specs/SPEC-0006-session-metrics.md`
- Tests to write (RED): X620 in `tests/test-session-metrics.sh`, seen red first
- Behavior added: a delivery may record tests written by origin, cases dropped at RED, tests refused by the worth check and tests removed; a delivery without them still passes the reader
- Gate: `bash tests/test-session-metrics.sh`
- Rollback path: revert the increment's commit
- Effort: low
- Phase: GREEN
- Depends on: increment 14

### Increment 16: F3, F4 the landed capabilities travel and are grown
- Spec contracts: SPEC-0001/OPENCODE_CHECK_NAMES_BOTH_REMEDIES_FOR_THE_EARLIER_CONFIG, SPEC-0001/CHECK_SAYS_AN_UNGUARDED_WIRING_BLOCKS_THE_TOOL, SPEC-0001/OPENCODE_CHECK_HOLDS_THE_MUST_REACH_RULES, SPEC-0011/PLAN_OWES_A_ROW_PER_PLANT_NEED, SPEC-0011/UNCONFIGURED_NEED_IS_NAMED_AND_NEVER_BLOCKS, SPEC-0011/NEED_CLOSES_WHEN_THE_PLANT_SUPPLIES_IT, SPEC-0011/OWNER_DECLINED_NEED_IS_CARRIED_AS_NOT_CONFIGURED, SPEC-0011/MODEL_MAP_NEED_READS_THE_CELLS_NOT_THE_BYTES, SPEC-0011/HOST_NEEDS_FOLLOW_THE_STAMPED_HOSTS, SPEC-0011/LANGUAGE_EXPERTISE_OWNS_ITS_TESTING_IDIOM, SPEC-0011/CYCLE_DRIVER_NAMES_A_PLAN_WITHOUT_INCREMENTS, SPEC-0011/CYCLE_DRIVER_FALLS_BACK_TO_THE_TEMPLATE_ENGINE, SPEC-0011/OPEN_NEED_BLOCKS_A_FRESH_GROWTH, SPEC-0011/PLAN_SAYS_WHERE_AN_OPEN_NEED_GOES, SPEC-0011/TESTING_IDIOM_IS_A_NOTE_AFTER_A_GRAFT, SPEC-0011/GRAFT_AUDITS_AS_AFTER_A_GRAFT, SPEC-0011/NEED_BLOCKS_NO_DAILY_WORK
- Files touched: `install.sh`, `tools/growth-audit.py`, `tools/cycle.py`, `tools/delivery_rules.py`, `protocols/grow.md`, `templates/docs/`, `tests/test-{growth-audit,cycle,delivery-rules,full-install,install-placement}.sh`, `docs/specs/SPEC-0001-install-placement.md`, `docs/specs/SPEC-0011-grown-not-carried.md`
- Tests to write (RED): X660 to X671 in the files above, each seen red first
- Behavior added: an upgraded plant owes a row for each capability that needs its own facts and the row closes when the plant answers; the must-reach check covers opencode; the cycle driver, `--check` and the model-map note say what is true
- Gate: `bash tests/test-growth-audit.sh`, `bash tests/test-cycle.sh`, `bash tests/test-full-install.sh`
- Rollback path: revert the increment's commit
- Effort: hard
- Phase: GREEN
- Depends on: increment 15

### Increment 17: T12 graft and grow are safe
- Spec contracts: SPEC-0010/SPEC_CONVERT_DRY_RUN_PRINTS_THE_MECHANICAL_PART, SPEC-0010/SPEC_CONVERT_WRITE_NEEDS_THE_STEWARD, SPEC-0010/SPEC_CONVERT_WRITES_ONLY_THE_MECHANICAL_PART, SPEC-0010/SPEC_CONVERT_NAMES_AN_UNRECOGNISED_SHAPE, SPEC-0010/SPEC_CONVERT_BACKUP_IS_AUDITED, SPEC-0010/GRAFT_ENGINE_KEEPS_THE_PLANT_TEST_LAYOUT, SPEC-0010/GRAFTED_ENGINES_LINT_AS_A_FRESH_INSTALL, SPEC-0010/NEW_ENGINES_LINT_EXISTING_RECORDS_UNCHANGED, SPEC-0010/GRAFT_RECORDS_THE_FIRST_WORTH_BASELINE
- Files touched: `tools/spec-convert.py`, `tests/test-spec-convert.sh`, `tests/fixtures/spec-convert/`, `tools/graft-graph-engine.py`, `tools/graft-audit.py`, `tools/graft-run.py`, `protocols/graft.md`, `tests/test-graft-tools.sh`, `tests/run.sh`, `tools/gate-registry.py`, `templates/knowledge-graph/spec-lint.py`, `docs/specs/SPEC-0010-spec-conversion.md`
- Tests to write (RED): X640 to X649 in `tests/test-spec-convert.sh` and `tests/test-graft-tools.sh`, each seen red first; the converted-spec lint case of X642
- Behavior added: a dry run shows the mechanical conversion of one spec; a write needs the steward's ratification and keeps a backup; the changed engines reconcile onto a plant that keeps its own configuration and lint as a fresh install does; graft records the worth-check baseline once and removes nothing; a converted spec keeps linting
- Gate: `bash tests/test-spec-convert.sh`, `bash tests/test-graft-tools.sh`
- Rollback path: revert the increment's commit
- Effort: hard
- Phase: GREEN
- Depends on: increment 16

### Increment 18: D6, D7, D8 the installer names what it drops and denies what it does not know
- Spec contracts: SPEC-0001/REINSTALL_NAMES_DROPPED_HOST_SETTINGS_KEYS, SPEC-0001/OPENCODE_LEAD_LAUNCHES_THE_PLANTS_LINT_CLEAN_AGENTS, SPEC-0001/OPENCODE_CHECK_NAMES_A_STALE_LEAD_LIST, SPEC-0001/OPENCODE_PLANT_AGENT_UNKNOWN_TOOL_IS_DENIED_AND_NAMED, SPEC-0001/SEED_CHARTER_TOOLS_ARE_IN_THE_PERMISSION_TABLE
- Files touched: `install.sh`, `tests/test-full-install.sh`, `tests/seed-lint.py`, `tests/test-seed-lint.sh`, `docs/specs/SPEC-0001-install-placement.md`, `INSTALL.md`, `integrations/opencode/`
- Tests to write (RED): X700 to X704, each seen red first
- Behavior added: a re-install names each key it drops from an edited host settings file; the opencode lead's launch list follows the plant's lint-clean roster and `--check` reports a stale list; a plant agent's unknown tool is denied and named, the rest installs, and `--check` fails until it is fixed; a seed charter's unknown tool fails the seed's gate
- Gate: `bash tests/test-full-install.sh`, `python3 tests/seed-lint.py`
- Rollback path: revert the increment's commit
- Effort: hard
- Phase: GREEN
- Depends on: increment 17

### Increment 19: Follow-up 1: the worth check spares by declaration
- Spec contracts: SPEC-0009/WORTH_SPARES_BY_SECTION_10_ORIGIN, SPEC-0009/WORTH_SPARES_A_TEST_ON_A_TRUST_PATH, SPEC-0009/WORTH_VOCABULARY_ONLY_WITHOUT_A_DECLARATION, SPEC-0009/WORTH_TRUST_PATHS_NOT_CONSULTED_ARE_NAMED, SPEC-0009/WORTH_FAILURE_NEVER_LEADS_WITH_REMOVAL, SPEC-0009/WORTH_UNSEEN_ASSERTION_IS_NOT_JUDGED, SPEC-0009/WORTH_REMOVAL_LIST_HOLDS_BACK_WHEN_THE_TRUST_PATHS_WERE_NOT_READ, SPEC-0009/WORTH_FAILURE_NAMES_THE_DECLARATIONS_THAT_SPARE, SPEC-0005/SPEC_LINT_READS_A_TEST_CELL_AS_THE_WORTH_CHECK_DOES, SPEC-0009/WORTH_REMOVAL_LIST_HOLDS_BACK_WHEN_A_SPEC_WAS_NOT_READ
- Files touched: `tools/worth-check.py`, `tests/test-worth-check.sh`, `tests/fixtures/worth/`, `docs/specs/SPEC-0009-worth-check.md`
- Tests to write (RED): X900 to X906 in `tests/test-worth-check.sh`, each seen red against the 8.5.0 tool; the owner's check (X900 to X902) on a plant with an installed tool
- Behavior added: a test is spared by its §10 row's origin, by reaching a marked trust path through the source index, and by the word list only when neither exists; the failure message never leads with removal; helper, golden-file and snapshot assertions are reported not judged and counted with not checked
- Gate: `bash tests/test-worth-check.sh`
- Rollback path: revert the increment's commit
- Effort: hard
- Phase: GREEN
- Depends on: increment 18

### Increment 20: Follow-up 2: the surviving contradictions leave the composed prompts
- Spec contracts: SPEC-0005/FORBIDDEN_SENTENCE_IS_IN_NO_COMPOSED_PROMPT, SPEC-0005/FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE
- Files touched: `core/method/engineering-posture.md`, `core/method/delegation-cycle-economy.md`, `agents/04-tester.md`, `agents/03-reviewer.md`, `tools/delivery_rules.py`, `tests/test-delivery-rules.sh`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): X910 and X911 in `tests/test-delivery-rules.sh`, seen red first
- Behavior added: the old sentences are rewritten and a forbidden-sentence table, read by the delivery check, `install.sh --check` and the seed gate, keeps them out of every composed prompt and the method source
- Gate: `bash tests/test-delivery-rules.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 19

### Increment 21: Follow-up 3: legal is launchable and every roster agent is launchable
- Spec contracts: SPEC-0001/EVERY_ROSTER_AGENT_IS_LAUNCHABLE, SPEC-0001/UNLAUNCHABLE_ROSTER_AGENT_FAILS_THE_ROSTER_GATE
- Files touched: `agents/01-architect.md`, `tools/roster-justification.py`, `templates/agent.template.md`, `tests/test-full-install.sh`, `docs/specs/SPEC-0001-install-placement.md`, `documentation/agents-reference.md`
- Tests to write (RED): X920 and X921, each seen red first
- Behavior added: the architect's launch list names `legal`; the roster gate fails an agent no list names unless it is marked `launched_by: none` with a reason
- Gate: `bash tests/test-full-install.sh`, the roster gate step
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 20

### Increment 22: Follow-up 4: CI runs the plugin cases and the gate names a skipped part
- Spec contracts: SPEC-0003/OPENCODE_PLUGIN_CASES_RUN_IN_CI, SPEC-0003/GATE_SUMMARY_NAMES_A_SKIPPED_PART
- Files touched: .github/workflows/gate.yml, `tests/test-opencode-plugin.sh`, `tests/gate_pool.py`, `tests/run-parallel.py`, `tests/test_run_parallel.py`, `tests/seed-lint.py`, `docs/specs/SPEC-0003-per-prompt-injection.md`
- Tests to write (RED): X930 and X931, each seen red first
- Behavior added: a CI job installs a checksum-pinned bun and runs the plugin cases, failing when the fixture half would skip; the gate summary names a partly skipped step
- Gate: `bash tests/test-opencode-plugin.sh`, `python3 tests/test_run_parallel.py`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 21

### Increment 23: Follow-up 5: the token ledger's reader is verified on real transcripts
- Spec contracts: SPEC-0005/TOKEN_LEDGER_READS_A_REAL_SUBAGENT_TRANSCRIPT
- Files touched: `tests/test-brief.sh`, `tests/fixtures/brief-log/real-subagent-transcript.jsonl`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): X950, seen red against a reader that counts every record
- Behavior added: a redacted real subagent transcript pins the reader's sums to the independently computed totals
- Gate: `bash tests/test-brief.sh`
- Rollback path: revert the increment's commit
- Effort: low
- Phase: GREEN
- Depends on: increment 22

### Increment 24: Harvest: the source index reads the stack languages
- Spec contracts: SPEC-0007/JAVA_IMPORTS_AND_SAME_PACKAGE_REFERENCES_ARE_LINKS, SPEC-0007/CLASSPATH_RESOURCES_NAMED_IN_JAVA_ARE_LINKS, SPEC-0007/SYMBOLS_READ_JAVA_TYPES_AND_SQL_CREATE_STATEMENTS_AS_MAYBE, SPEC-0007/THYMELEAF_FRAGMENTS_AND_VIEW_NAMES_ARE_LINKS, SPEC-0007/YAML_AND_COMPOSE_PATHS_ARE_LINKS, SPEC-0007/DOCKERFILE_COPY_SOURCES_ARE_LINKS, SPEC-0007/NGINX_INCLUDES_MAP_THROUGH_COMPOSE_MOUNTS, SPEC-0007/STACK_READERS_LEAVE_THE_EARLIER_LANGUAGES_UNCHANGED
- Files touched: `tools/source_readers.py` (new), `tools/source-index.py`, `install.sh`, `tools/graft-audit.py`, `tools/graft-run.py` (the stage copy retries when Git's detached maintenance repacks `.git/objects` mid-copy, found by X723), `manifest.json`, `tests/test-source-index.sh`, `tests/test-full-install.sh`, `docs/specs/SPEC-0007-source-index.md`, `skills/source-index/SKILL.md`, `documentation/source-index.md`
- Tests to write (RED): X960 to X967, each seen red with the module absent
- Behavior added: the owner decided on 2026-11-11 that the stack readers a grown plant built (Java, Thymeleaf templates, YAML and Compose, SQL, Dockerfile, nginx) ship in the seed as one stack-keyed sibling module; a language with no reader still answers `language-not-read`
- Gate: `bash tests/test-source-index.sh`, `bash tests/test-install-placement.sh`, `bash tests/run.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 23

### Increment 25: Evidence-first: evidence authorizes a change, a test only where one is owed
- Spec contracts: SPEC-0008/NO_TEST_INCREMENT_OWES_NO_TESTER, SPEC-0005/TRUST_PATH_TAKES_THE_SECURITY_PASS, SPEC-0005/BRIEF_DERIVES_THE_SPAWN_EFFORT, SPEC-0005/SPEC_TEMPLATE_TEACHES_CONTRACT_KINDS, SPEC-0005/CYCLE_DRIVER_PRINTS_THE_CYCLE_STATE
- Files touched: `core/AGENTS.md`, `core/method/{engineering-posture,tiers,delegation,delegation-cycle-economy,security-controls,incident-posture}.md`, `core/method/mutation-economy.md` (new, moved verbatim), `skills/test-first/SKILL.md`, `skills/suite-design/SKILL.md` (new, moved verbatim), `skills/{spec-author,holistic-editing,adopt-existing}/SKILL.md`, `protocols/{test-first,verify,verify-new-gates,verify-disagreement,specify,grill,canonize}.md`, `agents/{00-orchestrator,01-architect,02-implementer,03-reviewer,04-tester,05-security,08-product,14-legal}.md`, `templates/{spec,adr,threat-model}.template.md`, the `templates/docs/` incident-response runbook, `skill-corpus/{mutation-verify,review-rendered-ui}.md`, `tools/{brief,cycle,delivery_rules,source_paths}.py`, `templates/knowledge-graph/source_paths.py`, `manifest.json`, `tests/{seed-lint.py,test-brief.sh,test-cycle.sh,test-worth-check.sh}`, `docs/specs/SPEC-000{5,8}-*.md`, `docs/decisions/adr-0035-evidence-authorizes-a-change.md`
- Tests to write (RED): X749 (SPEC-0008 §10), seen red against the composer that weighed the tester reasons first; X508 extended with a `fixes SPEC-NNNN` subject (SPEC-0005 §10), seen red against the old subject pattern. The other four contracts keep the seed-lint rows that held them, their wording moved with the nodes
- Behavior added: the owner decided on 2026-11-30 that evidence, not a new test, authorizes a change in the doctrine the seed ships, the default being no new test (ADR-0035): one decision procedure (`test-first.proportionate-checks`), three evidence paths (`test-first.cycle`), bug and characterization rules made conditional, mutation as discrimination with classified survivors, and the composer, the cycle driver and the delivery rules aligned with it
- Gate: `bash tests/test-brief.sh`, `bash tests/test-cycle.sh`, `bash tests/test-delivery-rules.sh`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set; plants' records are untouched
- Effort: hard
- Phase: GREEN
- Depends on: increment 24

### Increment 26: Evidence-first conversion for plants grown before 8.7.0
- Spec contracts: SPEC-0005/FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE
- Files touched: `skill-corpus/evidence-first-conversion.md` (new), `skill-corpus/README.md`, `protocols/graft.md`, `tools/delivery_rules.py`, `tests/test-delivery-rules.sh`, `docs/specs/SPEC-0005-cycle-economy.md`
- Tests to write (RED): X911 extended with `--scan` over a plant tree (SPEC-0005 §10), seen red against the tool with no `--scan` arm
- Behavior added: the owner decided on 2026-11-30 that a plant grown before 8.7.0 is converted to evidence-first as part of its growth, only where its base needs it: the graft's evidence-first migration (pre-8.7.0 → 8.7.0) lists the plant pages that still carry the retired rule and proposes the conversion skill, which the owner starts; a plant at 8.7.0 or later owes nothing
- Gate: `bash tests/test-delivery-rules.sh`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 25

### Increment 27: The seed's own suite converted to evidence-first, and its spec debt paid
- Spec contracts: SPEC-0005/REGISTRATION_POINTER, SPEC-0005/HOOK_REACH, SPEC-0005/KNOWLEDGE_PATHS
- Files touched: `tests/` (the shrink: 37 owner-confirmed removals and merges, with item 8 reverted because it would have left a SPEC-0007 clause with no evidence; the instrument fixes: X499 never ran, the gate-pool concurrency count saw nothing, the K2 tar pipe raced on macOS and two siblings shared it, the resume-hook traversal case and the nested-checkout `--route` and `--lint` arms could not fail), `tools/gate-registry.py`, `tests/run.sh`, `tests/seed-lint.py`, `tests/helpers/plant.sh`, `integrations/claude-code/{bound-hook.py,README.md}` (documentation only), `docs/specs/SPEC-0012` to `SPEC-0014`, `SPEC-0016` to `SPEC-0018`, `SPEC-0023` and `SPEC-0026` (new, back-written), and amendments to `SPEC-0001`, `SPEC-0002`, `SPEC-0003`, `SPEC-0005`, `SPEC-0006`, `SPEC-0008`, `docs/decisions/adr-0006-t2-contained-lane.md` (amendment)
- Tests to write (RED): none — every removal named its survivor and was shown by a mutant or a tree diff; every new contract is covered by a test the suite already had; the instrument fixes each failed against a mutant the old test passed
- Behavior added: none in the shipped doctrine. The owner decided on 2026-11-30 to apply `skill-corpus/evidence-first-conversion` to the seed's own suite: one survey, two numbered lists confirmed by the owner, the confirmed removals and merges, and the spec debt it found paid as back-written specs covered by existing tests. The gate fell from 59 steps to 57; base installs per gate from 16 to 9. What each new spec could not cover is recorded in its §11 as owed a decision
- Gate: `python3 tests/seed-lint.py`, `python3 templates/knowledge-graph/spec-lint.py --specs docs/specs --root . --uncovered-budget 1 --comment-only-budget 20`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: hard
- Phase: GREEN
- Depends on: increment 26

### Increment 28: First-pass correctness: design readiness, self-review and review outcomes
- Spec contracts: SPEC-0005/CYCLE_DRIVER_HOLDS_AN_UNREADY_DESIGN, SPEC-0005/CYCLE_DRIVER_RECORDS_DESIGN_READINESS, SPEC-0005/CYCLE_DRIVER_KEEPS_A_DESIGN_UNTIL_IT_CHANGES, SPEC-0005/CYCLE_DRIVER_RECORDS_REVIEW_OUTCOMES, SPEC-0005/CYCLE_DRIVER_REOPENS_A_RECURRING_CAUSE, SPEC-0005/BRIEF_HOLDS_AN_UNREADY_GOVERNED_INCREMENT, SPEC-0005/BRIEF_RECORDS_THE_REVIEWED_REVISION, SPEC-0005/BRIEF_DERIVES_THE_SPAWN_EFFORT
- Files touched: `tools/cycle.py`, `tools/brief.py`, `tools/delivery_rules.py`, `protocols/{specify,specify-joint-pass,grill,recover,test-first}.md`, `agents/{00-orchestrator,01-architect,02-implementer,03-reviewer,05-security}.md`, `core/method/{engineering-posture,delegation-cycle-economy,delegation-model-classes}.md`, `templates/{grill,spec}.template.md`, `templates/prompts/handback-payload.md`, `tests/{test-cycle,test-brief,test-delivery-rules}.sh`, `tests/fixtures/brief-class/before.sha256`, `docs/specs/SPEC-0005-cycle-economy.md`, `DOCUMENTATION.md`, `documentation/{protocols-reference,skills-and-templates-reference}.md`
- Tests to write (RED): X968 to X974 in `tests/test-cycle.sh`, each shown by a mutant of `cycle.py` or `brief.py` it kills; X502 and X517's expectations move with the owner's effort decision
- Behavior added: the owner decided on 2026-12-01 to take first-pass correctness into the seed from an outside patch, reworked to the seed's own homes. A plan with a readiness floor holds each RED and GREEN increment until its reconciled design is recorded; review outcomes are recorded against the revision reviewed, and a recurring or upstream cause reopens its decision; the implementer reviews its own diff against the reviewer's checklist before handback; implementer effort is medium for consequential work
- Gate: `python3 tests/seed-lint.py`, `python3 templates/knowledge-graph/spec-lint.py --specs docs/specs --root . --uncovered-budget 1 --comment-only-budget 20`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: hard
- Phase: GREEN
- Depends on: increment 27

### Increment 29: Reading scope, slicing by behavior, out-of-scope siblings and what the review ratios leave out
- Spec contracts: SPEC-0005/BRIEF_SEPARATES_READING_FROM_WRITING, SPEC-0005/PLAN_SLICES_BY_COHERENT_BEHAVIOR, SPEC-0005/SIBLING_OUTSIDE_THE_WRITE_SCOPE_IS_RECORDED, SPEC-0005/CYCLE_DRIVER_NAMES_WHAT_THE_RATIOS_LEAVE_OUT
- Files touched: `core/method/delegation-briefs.md`, `agents/02-implementer.md`, `protocols/{grill,recover}.md`, `tools/cycle.py`, `tests/{seed-lint.py,test-cycle.sh}`, `docs/specs/SPEC-0005-cycle-economy.md`, `DOCUMENTATION.md`
- Tests to write (RED): six `TEXT_RULES` rows in `tests/seed-lint.py` across the three prose contracts, seen red (seven findings) before the text; X975 in `tests/test-cycle.sh`, shown by four mutants of `cycle.py` it kills
- Behavior added: the owner decided on 2026-12-01 to close two gaps the first-pass correctness work left. A brief names what its worker must read (contracts, callers, consumers, state owner, enforcement point) apart from the paths it may write, and a dependency found mid-task widens reading, never the write list; a plan's increment is one coherent behavior, the last of several parts checks the composed behavior at its integration boundary, and a transitional state names the increment that completes it; a finding's sibling outside the write scope is recorded for its owner, not edited; the cycle report names landed GREEN increments no recorded review covers, counts blocking passes per increment and flags a cause first named after a fix
- Gate: `python3 tests/seed-lint.py`, `python3 templates/knowledge-graph/spec-lint.py --specs docs/specs --root . --uncovered-budget 1 --comment-only-budget 20`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 28

### Increment 30: Interface quality is required completeness, and a visual design joins the design fingerprint
- Spec contracts: SPEC-0005/CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN, SPEC-0005/CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES, SPEC-0005/CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES
- Files touched: `docs/decisions/adr-0036-interface-quality-is-required-completeness.md` (new), `docs/decisions/index.md`, `core/method/{minimum-sufficient-work,delegation,delegation-briefs,delegation-cycle-economy,delegation-model-classes}.md`, `agents/{00-orchestrator,02-implementer,03-reviewer,08-product,13-ui-ux-designer}.md`, `agents/_routes.golden.tsv`, `protocols/{grill,specify,specify-joint-pass}.md`, `templates/grill.template.md`, `templates/docs/design/README.md`, `tools/{cycle,brief}.py`, `tests/test-cycle.sh`, `tests/fixtures/brief-class/before.sha256`, `docs/specs/SPEC-0005-cycle-economy.md`, `manifest.json`, `README.md`, `DOCUMENTATION.md`, `documentation/{README,agents-reference,host-capability-matrix,protocols-reference}.md`
- Tests to write (RED): X976 to X978 in `tests/test-cycle.sh`; X977 and X978 seen red first, X976 a guard that holds the digest the release before recorded; each killed a mutant of `cycle.py` (one that hashes every leaf, one that always appends the leaf marker, one without the containment check). All three pass
- Behavior added: the owner decided on 2026-12-03 that interface quality is required completeness and that design latitude bounds functional scope, not visual quality (ADR-0036). The required result, its quality included, is fixed before the work is sized; reversible visual decisions inside the approved scope belong to the designer and, where the design leaves them open, to the implementer; the orchestrator routes a missing visual direction to `ui-ux-designer`, and an original design or substantial redesign spawns it at high effort (`--kind visual-original`), a policy change by owner decision, not yet measured. A §9 row's optional `Visual design:` line names the `docs/graph/design/` leaves that govern its interface; they join that increment's design fingerprint, so a changed leaf holds the increment until record-design runs again, a row without the line keeps the digest the release before recorded, and a path outside the design leaves is refused
- Gate: `bash tests/test-cycle.sh`, `python3 tests/seed-lint.py`, `python3 templates/knowledge-graph/spec-lint.py --specs docs/specs --root . --uncovered-budget 1 --comment-only-budget 20`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 29

### Increment 31: Execution economy: a narrower design fingerprint, a one-call token ledger, direct execution, and a close-out that scales with what the work found
- Spec contracts: SPEC-0005/CYCLE_DRIVER_IGNORES_VERDICT_AND_DATE_CELLS, SPEC-0005/TOKEN_LEDGER_RECORDS_A_UNIT_IN_ONE_CALL, SPEC-0005/BRIEF_RECORDS_DIRECT_EXECUTION_AS_THE_SESSION, SPEC-0005/BRIEF_BINDS_A_PRECOMPUTED_ROUTE, SPEC-0005/CYCLE_DRIVER_NAMES_THE_NEXT_SPAWN, SPEC-0005/CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS, SPEC-0005/CYCLE_DRIVER_PACKS_BY_SPEC_AFFINITY_ONLY_WHEN_ASKED, SPEC-0005/TOKEN_LEDGER_RECORDS_WORKER_TIME_FROM_HOST_TIMESTAMPS, SPEC-0005/BRIEF_POINTS_A_WORKER_AT_THE_EVIDENCE_CHECK, SPEC-0005/TRUST_REVIEW_KEEPS_ITS_DEFINITION_CLASS, SPEC-0005/BRIEF_LISTS_THE_CHANGED_FILES_FROM_GIT
- Files touched: `docs/decisions/adr-0037-execution-economy-without-weaker-assurance.md` (new), `docs/decisions/index.md`, `core/AGENTS.md`, `core/method/{tiers,delegation-light-variants}.md`, `agents/00-orchestrator.md`, `protocols/{canonize,deliver}.md`, `tools/{cycle,brief}.py`, `tests/{test-cycle,test-brief}.sh`, `docs/specs/SPEC-0005-cycle-economy.md`, `manifest.json`, `CHANGELOG.md`, `README.md`, `DOCUMENTATION.md`, `documentation/{README,host-capability-matrix,protocols-reference}.md`
- Tests to write (RED): X979 to X982 in `tests/test-cycle.sh`, X951 to X955, X957 and X958 in `tests/test-brief.sh` (the X517 golden for reviewer `recheck` re-pinned); X976 re-pinned so a row recorded with the 8.8.1 digest stays ready. All pass
- Behavior added: the owner's brief of 2026-12-04 asked for the execution economy of the early generations without their weaknesses. The design digest ignores the Refutation and Date columns of §6 and §11 (design-v2) and accepts a design-v1 record; `brief.py --tokens-all DIR` records every unrecorded spawn's usage from its transcript in one call; `brief.py --direct` attributes in-session work to `session`; `brief.py` binds a precomputed route to the task line, role and graph; `cycle.py --next` prints each ready batch's spawn and `cycle.py evidence` reuses a check result on identical inputs; the contained lane's evidence for a non-defect is the state, the target and a check run after; `canonize.depth` sets a mechanical, targeted or specialist close-out from five probes; the orchestrator's text and the always-loaded surface shrank by more than the new rules added
- Gate: `bash tests/test-cycle.sh`, `bash tests/test-brief.sh`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 30

### Increment 32: Do each increment once: build sheets, a quiet gate, the author's precheck and per-increment records
- Spec contracts: SPEC-0005/CYCLE_DRIVER_RUNS_A_GATE_QUIETLY, SPEC-0005/CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET, SPEC-0005/CYCLE_DRIVER_PRECHECKS_A_HANDBACK, SPEC-0005/GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS, SPEC-0008/TESTER_BRIEF_NAMES_THE_MERGED_PATH
- Files touched: `tools/{cycle,brief}.py`, `tests/{test-cycle,test-brief}.sh`, `protocols/specify-joint-pass.md`, `agents/{02-implementer,03-reviewer,04-tester}.md`, `templates/grill.template.md`, `docs/specs/{SPEC-0005-cycle-economy,SPEC-0008-who-writes-the-test}.md`, `documentation/protocols-reference.md`, `docs/plans/plan-9.1-worker-economy.md`, `manifest.json`, `CHANGELOG.md`
- Tests to write (RED): X983 to X985 in `tests/test-cycle.sh`, X959 in `tests/test-brief.sh`; X575, X730, X973 and X980 amended to the new refusals and the merged proposal
- Behavior added: the owner's plan of 2026-12-04 (`docs/plans/plan-9.1-worker-economy.md`), after a devil's-advocate press that changed its design (Part H): a plan with `Build sheets: from N` holds a consequential or split increment until its authored build sheet is complete; `cycle.py sheet` projects the contracts, change map, evidence and gate at brief time; `cycle.py gate` and `precheck` run the gate quietly and the author's check in one call; governed briefs name their increments and `brief.py --log --per-increment` reads cost and rework per increment; a tester brief that owes no tester is refused without a reason; the reviewer reads the contracts from the spec and judges the sheet's fidelity; the tester pins only contract-fixed values
- Gate: `bash tests/test-cycle.sh`, `bash tests/test-brief.sh`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 31

### Increment 33: Complete the mechanisms of 9.1: one evidence lifecycle, interpreted gates, substantive sheets, one test-owner decision, scoped precheck and recorded acceptance
- Spec contracts: SPEC-0005/CYCLE_DRIVER_RUNS_A_GATE_QUIETLY, SPEC-0005/CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET, SPEC-0005/CYCLE_DRIVER_PRECHECKS_A_HANDBACK, SPEC-0005/CYCLE_DRIVER_DECIDES_THE_TEST_OWNER_ONCE, SPEC-0005/CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION, SPEC-0005/CYCLE_DRIVER_PRECHECK_ATTRIBUTES_ITS_SCOPE, SPEC-0005/CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME, SPEC-0005/GOVERNED_BRIEFS_NAME_THEIR_INCREMENTS
- Files touched: `tools/{cycle,brief}.py`, `templates/knowledge-graph/spec-lint.py`, `tests/{test-cycle,test-brief,test-spec-lint}.sh`, `protocols/{specify-joint-pass,deliver,recover}.md`, `agents/{02-implementer,03-reviewer,04-tester}.md`, `core/method/{delegation-wave-integrity,delegation-cycle-economy}.md`, `docs/specs/SPEC-0005-cycle-economy.md`, `CHANGELOG.md`, `manifest.json`
- Tests to write (RED): X986 to X989 in `tests/test-cycle.sh`; X984, X749 and X959 extended; the `--body` slice case in `tests/test-spec-lint.sh`
- Behavior added: the owner's consolidation brief of 2026-12-04 over 9.1.0: `cycle.py gate` and `precheck` share the evidence ledger and read exit 0 as verification only where a test run is shown; build sheets are checked for substance and owed by the one test-owner determination; a legacy digest no longer authorizes a row whose sheet exists; precheck scope is bounded by the brief's recorded HEAD; a governed GREEN is accepted by its recorded current outcome (`--accepted`); the slice reader can print the cited sections (`--body`); per-increment tokens say unavailable, not zero. Efficiency effects are expected, not measured.
- Gate: `bash tests/test-cycle.sh`, `bash tests/test-brief.sh`, `bash tests/test-spec-lint.sh`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 32

### Increment 34: The conversion tool reads the plan and the plant's engines around a write
- Spec contracts: SPEC-0010/SPEC_CONVERT_REPORTS_THE_PLAN_IMPACT, SPEC-0010/SPEC_CONVERT_READS_THE_PLANT_ENGINES_AROUND_A_WRITE
- Files touched: `tools/spec-convert.py`, `tests/test-spec-convert.sh`, `docs/specs/SPEC-0010-spec-conversion.md`, `skill-corpus/evidence-first-conversion.md`, `CHANGELOG.md`, `manifest.json`
- Tests to write (RED): X650 and X651 in `tests/test-spec-convert.sh`, each seen red first (X650 for the missing plan line, X651 for exit 0 where 3 is owed)
- Behavior added: a plant converted six legacy specs on dry runs that said nothing about their plan or its own engines, and was left with a plan lint of 1,044 defects and a spec lint of 7 shape defects; the tool now prints a plan line in both modes (how many increments cite a contract the write gives the test kind) and, on a write, runs the plant's spec-lint and grill-lint before and after and exits 3 when one that passed now fails, naming the engine and the backup; it names no plant's own rule
- Gate: `bash tests/test-spec-convert.sh`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 33

### Increment 35: The humanizer corpus skills supersede the humanizer and reach a plant with their folders
- Spec contracts: SPEC-0001/EXPERTISE_PLACES_A_SKILLS_COMPANION_FOLDER, SPEC-0001/SEED_SKILL_PLACES_ITS_COMPANION_FOLDER, SPEC-0001/EXPERTISE_PROPOSES_BY_DELIVERABLE_LANGUAGE
- Files touched: `install.sh`, `tools/corpus-match.py`, `tools/graft-audit.py`, `tools/source_paths.py`, `templates/knowledge-graph/source_paths.py`, `tests/seed-lint.py`, `tests/test-install-placement.sh`, `tests/test_corpus_match.py`, `docs/specs/SPEC-0001-install-placement.md`, `skill-corpus/README.md`, `skill-corpus/humanizer-corpus-it.md`, `skills/humanizer/SKILL.md`, `skills/humanizer/humanizer/`, `documentation/corpora-and-integrations-reference.md`, `documentation/skills-and-templates-reference.md`, `core/method/prose-posture.md`, `CHANGELOG.md`, `manifest.json`
- Tests to write (RED): M29 `case_expertise_companion` and M30 `case_seed_skill_companion` in `tests/test-install-placement.sh` (red on arrival: only the page or `SKILL.md` was placed) and `test_deliverable_language_proposes_its_corpus_skill` in `tests/test_corpus_match.py` (red on arrival: no language match)
- Behavior added: the owner's two corpus skills, imported on 2026-12-12, supersede the earlier humanizer; the English one is merged into `skill.humanizer`, its text a section of the node and its folder `skills/humanizer/humanizer/`, placed on every install beside the node less the `seed_only:` excerpts file; the Italian one is placed by `--expertise` with its companion folder, each companion file recorded, refreshed, left when edited and checked like its page, and projected beside the harness skill; a page that declares `language:` is proposed to a plant whose `deliverable_language` has that subtag
- Gate: `bash tests/test-install-placement.sh`, `python3 -m unittest tests/test_corpus_match.py`, `python3 tests/seed-lint.py`, `bash tests/run.sh`
- Rollback path: revert the increment's change set
- Effort: medium
- Phase: GREEN
- Depends on: increment 34

### Increment 36: Plant-owned role adaptation
- Spec contracts: SPEC-0001/ROLE_ADAPTATION_IS_COMPOSED_ONCE, SPEC-0001/ROLE_ADAPTATION_BINDING_IS_VALIDATED, SPEC-0001/ROLE_PROJECTION_STALENESS_IS_NAMED, SPEC-0001/ROLE_ADAPTATION_RETIREMENT_RESTORES_THE_PROJECTION, SPEC-0001/ROLE_COMPOSER_IS_PLACED_BESIDE_THE_GRAPH_TOOLS, SPEC-0002/ROLE_ADAPTATION_IS_NEVER_ROUTED, SPEC-0002/PARTIAL_ALWAYS_LOADS_KEEPS_THE_REMAINDER_ROUTABLE, SPEC-0003/PRIME_PARENT_RECEIVES_ROLE_CONTEXT_ONCE_PER_RESET, SPEC-0003/PRIME_CHILD_BRIEF_CARRIES_THE_EFFECTIVE_CHARTER, SPEC-0003/UNOPTED_STATUS_HOOK_OUTPUT_IS_UNCHANGED, SPEC-0012/GRAFT_PRESERVES_ROLE_ADAPTATIONS, SPEC-0012/ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED, SPEC-0013/GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY; carried unchanged, because this increment is the first of this plan to cite their specs: SPEC-0002/EVERY_NUMBER_NAMES_ITS_CORPUS, SPEC-0002/OVERLAP_IS_PUBLISHED_BESIDE_ACCURACY, SPEC-0002/HELD_OUT_STAYS_HELD_OUT, SPEC-0002/HELD_OUT_SET_MAY_NOT_BE_EMPTIED, SPEC-0002/CONFIDENT_WRONG_IS_THE_GATE, SPEC-0002/NEITHER_HELD_OUT_SET_MAY_BE_THINNED, SPEC-0002/THE_ADVERSARIAL_BUDGET_IS_RATCHETED, SPEC-0002/A_PLANT_ROSTER_IS_GATED_ON_ITS_OWN_ADVERSARIAL_BASELINE, SPEC-0002/ABSTENTION_IS_A_CORRECT_OUTCOME, SPEC-0002/AN_ABSOLUTE_FLOOR_IS_KEYED_TO_ITS_ROSTER, SPEC-0002/CONTRACT_ROW_ABSTENTION_IS_A_DEFECT, SPEC-0002/A_CONTRACT_ROW_RANKS_ITS_AGENT_FIRST, SPEC-0002/UNKNOWN_DOMAIN_MUST_ABSTAIN, SPEC-0002/COMPOUND_FRAGMENT_IS_WEAK_EVIDENCE, SPEC-0002/RARITY_AMPLIFIES_ONLY_A_CONFIDENT_MATCH, SPEC-0002/AN_INFLECTION_MATCHES_THE_WORD_IT_INFLECTS, SPEC-0002/A_WORD_EVERY_TASK_WRITES_CANNOT_SELECT_AN_AGENT, SPEC-0002/VACUOUS_CORPUS_IS_REFUSED, SPEC-0002/GRAPH_ROUTE_NAMED_ID_LOADS_IT, SPEC-0002/GRAPH_ROUTE_NAMED_PATH_LOADS_ITS_OWNER, SPEC-0002/PATH_ROUTE_ADDS_SEED_SKILL_PHRASES, SPEC-0002/PATH_ROUTE_SKILL_ADDITION_IS_CAPPED, SPEC-0002/GRAPH_ROUTE_PHRASE_LOADS_ITS_NODE, SPEC-0002/PATH_OR_IDENTIFIER_DOES_NOT_BREAK_A_PHRASE, SPEC-0002/PATH_OR_IDENTIFIER_FILLS_A_SLOT_WORD, SPEC-0002/STRONG_TIER_OVER_CAP_FALLS_THROUGH, SPEC-0002/PROMOTION_NEEDS_A_CONTIGUOUS_PHRASE, SPEC-0002/COMPOSED_CHILD_NEEDS_ITS_OWN_PHRASE, SPEC-0002/PUNCTUATION_DOES_NOT_CHANGE_A_TERM, SPEC-0002/IDS_AND_PATHS_ARE_NOT_LEXICAL_TERMS, SPEC-0002/ONE_TERM_CANNOT_SEED_A_NODE, SPEC-0002/NO_SIGNAL_LOADS_NOTHING, SPEC-0002/LONG_TASK_ABSTAINS_WITH_NOTICE, SPEC-0002/GRAPH_EVAL_GATES_PER_CLASS, SPEC-0002/GRAPH_RATCHETS_ARE_KEYED_TO_THEIR_GRAPH, SPEC-0012/AUDIT_GATES_A_BURIED_CUSTOMIZATION, SPEC-0012/AUDIT_PASSES_A_CLEAN_FAST_FORWARD, SPEC-0012/AUDIT_GATES_A_PLANT_KNOWLEDGE_OVERWRITE, SPEC-0012/AUDIT_REFUSES_A_ROOT_WITH_NO_GRAPH, SPEC-0012/AUDIT_REFUSES_A_DATE_THAT_AUDITS_NOTHING, SPEC-0012/AUDIT_DATE_IS_A_STAMP_PREFIX, SPEC-0012/AUDIT_READS_SPACE_FORM_OPTIONS_AND_REFUSES_A_STRAY_ARGUMENT, SPEC-0012/AUDIT_REFUSES_A_FLAG_TAKEN_AS_A_VALUE, SPEC-0012/AUDIT_MAPS_A_DELIVERED_TOOL_TO_ITS_SEED_SOURCE, SPEC-0012/AUDIT_IGNORES_A_GENERIC_PHRASE_THE_SEED_SHIPS, SPEC-0012/AUDIT_REPORTS_A_TOKEN_OR_A_PHRASE_THE_SEED_LACKS, SPEC-0012/AUDIT_MATCHES_A_TOKEN_AT_WORD_EDGES, SPEC-0012/AUDIT_READS_A_BASE_IDENTICAL_BACKUP_AS_DELTA, SPEC-0012/AUDIT_READS_AN_ENGINE_LINE_THE_ENGINE_KEPT_AS_NOT_LOST, SPEC-0012/AUDIT_SKIPS_A_NESTED_PLANT_COPY, SPEC-0012/AUDIT_SKIPS_A_VENDORED_SEED_CHECKOUT, SPEC-0012/AUDIT_GATES_A_STALE_OR_EXTENDED_KERNEL, SPEC-0012/STANDING_KERNEL_DEVIATION_CLEARS_AN_EXTENDED_KERNEL, SPEC-0012/ENGINE_CURRENCY_SKIPS_CONFIG_ASSIGNMENTS, SPEC-0012/AUDIT_WITHOUT_ENGINE_PAIRS_PRINTS_NO_ENGINE_VERDICT, SPEC-0012/SCHEMA_CURRENCY_IS_REPORTED_NOT_GATED, SPEC-0012/SCHEMA_CURRENCY_COMPARES_CONTRACT_TERMS, SPEC-0012/UNFILLED_REPORTS_EACH_TEMPLATE_IDENTICAL_LEAF, SPEC-0012/UNFILLED_RENAME_KEEPS_THE_BODY, SPEC-0012/UNFILLED_PRUNE_REMOVES_ONLY_THE_SCAFFOLD, SPEC-0012/UNFILLED_MODEL_MAP_IS_DISCLOSED, SPEC-0012/EXECUTED_VERIFICATION_RUNBOOK_IS_FILLED, SPEC-0012/UNFILLED_MIRRORS_THE_SEED_TEMPLATE_TREE, SPEC-0012/UNFILLED_REMEDIES_NEED_UNFILLED_AND_EXCLUDE_EACH_OTHER, SPEC-0012/RECORD_GATES_A_LOST_DELTA, SPEC-0012/RECORD_READS_THE_LATEST_DATED_GRAFT_HEADING, SPEC-0012/RECORD_READS_EVERY_PATH_OF_A_BOLD_LABEL_BULLET, SPEC-0012/RECORD_WITH_NO_READABLE_FILE_FAILS_CLOSED, SPEC-0012/LEDGER_CLASSIFIES_EACH_MACHINERY_FILE, SPEC-0012/LEDGER_BASE_IS_THE_STAMPED_TAG, SPEC-0012/LEDGER_INFERS_THE_BASE_BY_CONTENT_LINEAGE, SPEC-0012/LEDGER_NAMES_A_BASE_OLDER_THAN_HISTORY_A_LOWER_BOUND, SPEC-0012/LEDGER_ROWS_A_NEW_ADAPTER_FILE_SEED_NEW, SPEC-0012/GRAFT_RUN_REFUSES_A_STAGE_INSIDE_THE_PLANT, SPEC-0012/GRAFT_RUN_LEAVES_THE_PLANT_BYTE_IDENTICAL, SPEC-0012/GRAFT_RUN_INSTALLS_INTO_A_STAGE_COPY_AND_KEEPS_THE_LOG, SPEC-0012/GRAFT_RUN_RECONCILES_THE_THREE_ENGINES, SPEC-0012/GRAFT_RUN_DERIVES_TOKENS_FROM_THE_PLANT, SPEC-0012/GRAFT_RUN_ENDS_WITH_THE_GATE_TABLE, SPEC-0012/GRAFT_RUN_EXITS_1_ON_A_BLOCK, SPEC-0012/GRAFT_RUN_PASSES_THE_INFERRED_BASE_TO_THE_AUDIT, SPEC-0012/GRAFT_RUN_INFERS_ADAPTERS_FOR_A_STAMP_WITHOUT_TOOLS, SPEC-0012/GRAFT_RUN_ROUTES_ROW_REPORTS_THE_HOOK_CHECK, SPEC-0013/GROWTH_NO_RECORD_IS_NOT_GROWN, SPEC-0013/GROWTH_PLAN_DERIVES_REQUIRED_ROWS_FROM_THE_SEED, SPEC-0013/GROWTH_EMPTY_INVENTORY_FAILS, SPEC-0013/GROWTH_MALFORMED_RECORD_EXITS_2, SPEC-0013/GROWTH_OLDER_SEED_RECORD_IS_STALE, SPEC-0013/GROWTH_STAMP_WITHOUT_PROJECTIONS_IS_STALE, SPEC-0013/GROWTH_FULLY_GROWN_PLANT_PASSES, SPEC-0013/GROWTH_AGENTS_MODE_REPORTS_AGENT_AND_EXPERT_ROWS_ONLY, SPEC-0013/GROWTH_PLACEHOLDER_PAGE_IS_HOLLOW, SPEC-0013/GROWTH_ABSENCE_NEEDS_A_REASON, SPEC-0013/GROWTH_COVERED_COLLECTION_NEEDS_AN_AUTHORED_LEAF, SPEC-0013/GROWTH_ABSENT_OVER_A_SEED_SCAFFOLD_NAMES_THE_RENAME, SPEC-0013/GROWTH_AUTHORED_ABSENCE_STATEMENT_IS_NOT_A_SCAFFOLD, SPEC-0013/GROWTH_WALK_STAYS_INSIDE_THE_PLANT, SPEC-0013/GROWTH_MODEL_MAP_IS_DISCLOSED_NOT_REQUIRED, SPEC-0013/GROWTH_PLANNED_ARTIFACT_MUST_EXIST, SPEC-0013/GROWTH_PLANNED_ARTIFACT_WITHOUT_A_PATH_IS_NAMED, SPEC-0013/GROWTH_ABSENT_INVENTORY_ROW_OWES_WHAT_IT_DECLARES, SPEC-0013/GROWTH_GROUNDING_RESOLVES_TO_A_FILLED_SOURCE, SPEC-0013/GROWTH_UNAVAILABLE_GROUNDING_IS_DECLARED_AND_DISCLOSED, SPEC-0013/GROWTH_EXPERTISE_NODE_OWED_BY_SIGNIFICANCE, SPEC-0013/GROWTH_PLANT_OWING_NO_EXPERTISE_GOES_GREEN, SPEC-0013/GROWTH_INCIDENTAL_ITEM_OWES_AN_INDEX_ROW, SPEC-0013/GROWTH_FILLED_IN_EXPERTISE_FORM_IS_NOT_A_NODE, SPEC-0013/GROWTH_PINNED_EXPERTISE_NODE_ROUTES_TO_ITS_LIBRARY, SPEC-0013/GROWTH_TWO_MAJORS_COMPOSE_A_CHILD_PER_MAJOR, SPEC-0013/GROWTH_UNOWED_EXPERTISE_NODE_IS_OVER_GROWTH, SPEC-0013/GROWTH_PLAN_MIGRATES_ONE_WAY, SPEC-0013/GROWTH_DOMAIN_OWES_A_GROUNDED_PAGE_AND_ITS_NODE, SPEC-0013/GROWTH_OBJECTIVE_ARTIFACT_NAMES_ITS_ROW, SPEC-0013/GROWTH_GROUNDED_BY_NAMES_A_GROUNDED_DOMAIN, SPEC-0013/GROWTH_OBJECTIVE_PLANT_GOES_GREEN_UNSTAFFED, SPEC-0013/GROWTH_STALE_PLAN_OMITTING_AN_OWED_PATH_IS_BLANK, SPEC-0013/GROWTH_ABSOLUTE_PATH_IS_NOT_EVIDENCE, SPEC-0013/GROWTH_CITED_LINE_MUST_EXIST, SPEC-0013/GROWTH_MALFORMED_CITATION_IS_NAMED_AS_MALFORMED, SPEC-0013/GROWTH_SYMLINK_ESCAPING_CITATION_IS_DANGLING, SPEC-0013/GROWTH_NORMALIZED_SOURCE_KEEPS_RAW_PROVENANCE, SPEC-0013/GROWTH_RAW_LINE_IS_RESOLVED_TOKEN_BY_TOKEN, SPEC-0013/GROWTH_AGENT_COVERAGE_IS_ALL_OF, SPEC-0013/GROWTH_AGENT_COLLECTIONS_ARE_ANSWERED_SEVERALLY, SPEC-0013/GROWTH_ABSENCE_THAT_FOUND_A_FILLED_LEAF_IS_CONTRADICTED, SPEC-0013/GROWTH_UNPROJECTED_EXPERT_IS_UNGROWN, SPEC-0013/GROWTH_PROJECTION_IS_A_VERBATIM_COPY, SPEC-0013/GROWTH_PAPER_STAFFING_IS_UNSTAFFED, SPEC-0013/GROWTH_EXPERT_IS_A_PLANT_NODE, SPEC-0013/GROWTH_EXPERT_ROW_KEEPS_ITS_PROMISES, SPEC-0013/GROWTH_STAFFING_DECISION_IS_A_REASONED_BOOLEAN, SPEC-0013/GROWTH_WARRANTED_AGENT_NAMES_ITS_SPAWN_TRIGGER, SPEC-0013/GROWTH_TEMPLATE_OR_SEED_COPY_IS_NOT_AN_EXPERT, SPEC-0013/GROWTH_SEED_ORIGIN_IS_DERIVED_NOT_DECLARED, SPEC-0013/GROWTH_EXPERT_NAME_MATCHES_ITS_FILE, SPEC-0013/GROWTH_EXPERT_DECLARED_READS_MUST_RESOLVE, SPEC-0013/GROWTH_UNDISCLOSED_UNKNOWN_IS_SILENT, SPEC-0013/GROWTH_DISCLOSED_UNKNOWN_IS_CARRIED_AND_COUNTED
- Files touched: `tools/agent_compose.py`, `templates/knowledge-graph/graph-lint.py`, `templates/knowledge-graph/_schema.md`, `templates/role-adaptation.template.md`, `install.sh`, `manifest.json`, `tools/brief.py`, `integrations/claude-code/status-hook.py`, `integrations/prime-agent/status-extension.ts`, `tools/graft-audit.py`, `tools/graft-run.py`, `tools/graft-graph-engine.py`, `tools/growth-audit.py`, `core/method/delegation.md`, `protocols/{grow,canonize,graft,harvest}.md`, the growth briefs and agents, `tests/seed-lint.py`, `tests/test-seed-lint.sh`, `tests/test_graph_lint.py`, `tests/test-install-placement.sh`, `tests/test-full-install.sh`, `tests/test-brief.sh`, `tests/test-prompt-hooks.sh`, `tests/test-graft-tools.sh`, `tests/test-growth-audit.sh`, the five specs, `docs/decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md`, `DOCUMENTATION.md`, `documentation/*.md`, `integrations/*/README.md`
- Tests to write (RED): M33, M34, M35 and M36 in `tests/test-install-placement.sh`; E24 in `tests/test-full-install.sh`; `RoleAdaptationRoutingTests` and `PartialAlwaysLoadsTests` in `tests/test_graph_lint.py`; X182 to X186 in `tests/test-prompt-hooks.sh`; X990 in `tests/test-brief.sh`; RA-G1 `case_graft_preserves_role_adaptations` and RA-G2 `case_role_adaptation_downgrade_is_coordinated` in `tests/test-graft-tools.sh`; `scn_role_adaptation` in `tests/test-growth-audit.sh`
- Behavior added: a plant attaches one behavioral delta to one existing agent role as a `docs/graph/method/` node bound by `adapts:` ([ADR-0039](../decisions/adr-0039-role-adaptation-is-a-plant-owned-method-node.md)); `tools/agent_compose.py`, placed as `docs/graph/agent_compose.py`, composes and validates it; routing never selects it; Claude Code and opencode compose it and name staleness; Prime's child brief carries the effective prompt (the declared baseline correction) and its parent receives the orchestrator's by the opt-in `--role-context=orchestrator`; graft keeps it and blocks on what it cannot compose; a downgrade is coordinated; the growth audit claims structure, not suitability; Codex and GitHub Copilot stay outside the support boundary. The ledger above §9's increments records each surface
- Gate: the suites named under Tests, `python3 tests/seed-lint.py`, `python3 templates/knowledge-graph/spec-lint.py` with the gate's budgets, `bash tests/run.sh`; the zero-adaptation Claude Code and opencode outputs against the 9.4.0 baseline hashes
- Rollback path: revert the increment's change set and recompose the hosts; a plant that authored adaptations takes `graft.reversibility` (e) first
- Effort: high
- Phase: GREEN
- Depends on: increment 35

### Increment 37: Role adaptation repaired: ambiguous bindings, Prime isolation, host checks and graft recovery
- Spec contracts: SPEC-0001/ROLE_ADAPTATION_BINDING_IS_VALIDATED, SPEC-0001/RECOMPOSE_VALIDATES_EVERY_HOST_FIRST, SPEC-0001/CHECK_PRIME_DELIVERS_THE_ORCHESTRATOR_PROMPT, SPEC-0002/ROLE_ADAPTATION_IS_NEVER_ROUTED, SPEC-0003/PRIME_PARENT_DELIVERY_IS_BOUND_TO_A_VERIFIED_SESSION, SPEC-0003/PRIME_CHILD_BRIEF_READS_THE_CHARTER_THE_COMPOSER_READS, SPEC-0012/GRAFT_AUDIT_FINDS_SOURCE_LOSS_AT_ITS_OWNER, SPEC-0012/GRAFT_NAMES_EACH_ADAPTATION_DEFECT_AND_CLEARS_ON_REPAIR, SPEC-0012/ROLE_ADAPTATION_DOWNGRADE_IS_COORDINATED, SPEC-0013/GROWTH_AUDIT_CLAIMS_STRUCTURE_NOT_SUITABILITY
- Files touched: `templates/knowledge-graph/frontmatter.py` and its two byte copies, `tools/agent_compose.py`, `templates/knowledge-graph/graph-lint.py`, `templates/knowledge-graph/_schema.md`, `install.sh`, `tools/brief.py`, `integrations/prime-agent/status-extension.ts`, `tools/growth-audit.py`, `tools/graft-audit.py`, `tools/graft-run.py`, `protocols/graft.md`, `tools/gate-registry.py`, `.github/workflows/gate.yml`, the tests named below, `tests/helpers/prime-status-extension.mjs`, SPEC-0001, SPEC-0002, SPEC-0003, SPEC-0012, SPEC-0013, `manifest.json`, `CHANGELOG.md`, `DOCUMENTATION.md`, `documentation/README.md`
- Tests to write (RED): M35 rows and M37 in `tests/test-install-placement.sh`; E25 in `tests/test-full-install.sh`; the repeated-occurrence cases in `tests/test_frontmatter_contract.py` and `tests/test_graph_lint.py`; X187 in `tests/test-prompt-hooks.sh`; X991 in `tests/test-brief.sh`; `case_audit_source_loss_is_found_at_its_owner`, `case_run_names_each_adaptation_defect_and_clears_on_repair` and `case_role_adaptation_downgrade_is_coordinated` in `tests/test-graft-tools.sh`; `scn_role_adaptation` in `tests/test-growth-audit.sh`
- Behavior added: a repeated binding field, a competing owner of the target id and a body with no instruction are named errors before anything publishes; Prime parent delivery is bound to a verified session and a child brief reads the charter the composer reads; a combined recomposition validates every selected host before it places any; the Prime readiness check runs the installed startup response; graft finds a lost source line at its owner and names each adaptation defect on the routes row; the downgrade test separates a fact from an obligation. No new mechanism, role, registry or schema version
- Gate: the suites named under Tests, `python3 tests/seed-lint.py`, `python3 templates/knowledge-graph/spec-lint.py` with the gate's budgets, `bash tests/run.sh`
- Rollback path: revert the increment's change set and recompose the hosts
- Effort: high
- Phase: GREEN
- Depends on: increment 36

### Increment 38: Share contract reads and coordinate repairs
- Spec contracts: SPEC-0003/BRIEF_TEMPLATES_BYTE_IDENTICAL, SPEC-0005/BRIEF_BINDS_A_PRECOMPUTED_ROUTE, SPEC-0005/CYCLE_DRIVER_HOLDS_AN_INCREMENT_FOR_ITS_BUILD_SHEET, SPEC-0005/CYCLE_DRIVER_REUSES_A_CHECK_ONLY_ON_THE_SAME_INPUTS, SPEC-0005/CYCLE_DRIVER_GATE_DOES_NOT_MISTAKE_EXIT_ZERO_FOR_VERIFICATION, SPEC-0005/CYCLE_DRIVER_ACCEPTANCE_FOLLOWS_THE_RECORDED_OUTCOME
- Files touched: `tools/brief.py`, `tools/cycle.py`, `tools/source-index.py`, `templates/knowledge-graph/spec-lint.py`, `templates/prompts/`, `core/method/delegation-cycle-economy.md`, `core/method/delegation-wave-integrity.md`, `protocols/specify-joint-pass.md`, corresponding specs and tests including the existing reader contract `SPEC_LINT_SLICE_PRINTS_THE_ROWS_AND_POINTERS` in SPEC-0023 and the private change maps in SPEC-0007
- Tests to write (RED): batch reads, approved examples, stale reviews, interrupted checks and missing execution proof in `tests/test-brief.sh`, `tests/test-cycle.sh` and `tests/test-spec-lint.sh`
- Behavior added: give authors the settled example and one batch inventory. Collect the required independent assessments on one revision before repairing shared findings. Recheck after changes.
- Gate: the named suites and `bash tests/run.sh`
- Rollback path: revert the coordinated changes to readers and instructions and refresh the host projections
- Effort: high
- Phase: GREEN
- Depends on: increment 37

### Increment 39: Verify the installed workflow before handoff
- Spec contracts: SPEC-0012/GRAFT_ADOPTS_THE_INSTALLED_WORKFLOW, SPEC-0013/GROWTH_HANDOFF_REQUIRES_READINESS
- Files touched: `tools/graft-ready.py`, `tools/graft-run.py`, `tools/growth-audit.py`, `install.sh`, `GRAFT_PROMPT.md`, `INSTALL_PROMPT.md`, `protocols/graft.md`, `protocols/grow.md`, corresponding specs and tests
- Tests to write (RED): GR-ready in `tests/test-graft-tools.sh::case_graft_adopts_workflow` and `tests/test-growth-audit.sh::scn_handoff` cover a current stamp over an old reader and green coverage with a missing cycle driver
- Behavior added: reconcile configured engines against the pre-install base. Check the applied plant separately from rehearsal and coverage. Keep the handoff open on drift.
- Gate: the named suites and `bash tests/run.sh`
- Rollback path: revert the adoption changes together and restore any affected plant from its own baseline and dated backups under the graft protocol's reversibility rules
- Effort: high
- Phase: GREEN
- Depends on: increment 38

### Increment 40: Recover active Claude Code instructions after compaction
- Spec contracts: SPEC-0003/CLAUDE_COMPACT_RECOVERS_CURRENT_RULES, SPEC-0001/CHECK_EXECUTES_EACH_WIRED_HOOK
- Files touched: `integrations/claude-code/`, `install.sh`, `tools/graft-audit.py`, both copies of `source_paths.py`, the hook and installation tests, specs and adapter documentation
- Tests to write (RED): `tests/helpers/compact.py` via `tests/test-prompt-hooks.sh` exercises the installed commands with repeat compaction, scoped instructions, child isolation, an invalid adaptation and missing wiring
- Behavior added: request a handoff, track observed file references separately from route suggestions and restore current role sources and scoped rules within the host limit. Name files still needed.
- Gate: the hook and placement suites and `bash tests/run.sh`
- Rollback path: revert the recovery hook, its settings entries and installation checks together. Preserve plant rules and any unrelated host settings.
- Effort: medium
- Phase: GREEN
- Depends on: increment 39

### Increment 41: Reconcile project records across a graft
- Spec contracts: SPEC-0012/GRAFT_RECONCILES_RECORD_SHAPES
- Files touched: `tools/graft-shapes.py`, `tools/graft-ready.py`, `tools/graft-run.py`, `tools/status-migrate.py`, graft instructions, specs and tests
- Tests to write (RED): GR-shapes in `tests/test-graft-tools.sh::case_graft_record_shapes` and GR-ready in `tests/test-graft-tools.sh::case_graft_adopts_workflow`. Challenge a current stamp over a legacy ADR, an ambiguous spec and a failed plan reader.
- Behavior added: inventory project records before and after placement. Show the exact proposed changes. Apply only ratified, dated migrations with backups and preserve decisions and evidence.
- Gate: the graft, status and growth suites and `bash tests/run.sh`
- Rollback path: restore changed records from the external backup with their original engines. Check for intervening edits before restoring any file.
- Effort: medium
- Phase: GREEN
- Depends on: increment 39

### Increment 42: Protect project work across restarts
- Spec contracts: SPEC-0003/DURABLE_WORK_PATHS
- Files touched: `core/AGENTS.md`, `integrations/`, `install.sh`, graft checks, hook fixtures, specs and documentation
- Tests to write (RED): DURABLE_WORK_PATHS in `tests/test-bound-hook.sh` and the OpenCode permission fixture. Exercise the missing guard, volatile outputs, recovery reads and an old kernel with one project instruction.
- Behavior added: require persistent work files. Refuse exposed temporary destinations before writing. Check installation and preserve local guard settings. Distinguish unchanged seed kernel backups from unfiled plant instructions.
- Gate: the hook, installation and graft suites and `bash tests/run.sh`
- Rollback path: restore the previous settings and guards together with the kernel from the pre-graft snapshot, retaining all local rules and saved work
- Effort: medium
- Phase: GREEN
- Depends on: increment 41

### Increment 43: Harvest: graft and install read what a grown plant kept
- Spec contracts: SPEC-0001/KEPT_KERNEL_IS_NOT_ANNOUNCED_AS_PLACED, SPEC-0001/KEPT_KERNEL_PAIR_STAYS_TWO_FILES, SPEC-0012/ADOPTED_INSTRUCTIONS_ACCEPTS_ANY_EARLIER_SEED_KERNEL, SPEC-0012/AUDIT_READS_A_GENERATED_VIEW_ON_ITS_ADDED_LINES, SPEC-0012/AUDIT_READS_A_SEED_TEMPLATE_BACKUP_AS_MACHINERY, SPEC-0012/GRAFT_READY_READS_A_REVIEWED_COMPANION, SPEC-0012/GRAFT_RUN_EXCLUDES_ONLY_WHAT_IS_NAMED, SPEC-0012/LEDGER_CLASSES_A_LACKED_FILE_ABSENT, SPEC-0012/RECORD_BEFORE_NAMES_A_TRUNCATED_RECORD, SPEC-0012/RECORD_READS_A_PROSE_BULLET_AS_PROSE, SPEC-0012/UNFILLED_MATCHES_EARLIER_TEMPLATE_REVISIONS
- Files touched: `install.sh`, `tools/graft-*.py`, `protocols/graft.md`, `docs/specs/SPEC-0001-install-placement.md`, `docs/specs/SPEC-0012-graft-tools.md`, `tests/test-install-kernel-modes.sh`, `tests/test-graft-tools.sh`
- Tests to write (RED): the kept-kernel cases in `tests/test-install-kernel-modes.sh` and the graft cases in `tests/test-graft-tools.sh`
- Behavior added: a kept kernel is reported as kept, and a second real kernel stays a file of its own. The graft tools read truncated records, prose bullets, generated views, template backups and earlier template revisions for what they are, and leave out only what the caller names.
- Gate: the install and graft suites and `bash tests/run.sh`
- Rollback path: revert the increment's commit
- Effort: medium
- Phase: GREEN
- Depends on: increment 42

### Increment 44: The owner decides once, and process starts low
- Spec contracts: SPEC-0005/CYCLE_DRIVER_KEEPS_A_DESIGN_WHEN_ANOTHER_CONTRACT_MOVES, SPEC-0005/CYCLE_DRIVER_MEASURES_THE_TEST_BUDGET, SPEC-0005/TESTS_COME_FROM_EVENTS_NOT_CONTRACTS, SPEC-0008/HARD_CONCURRENT_AND_BUG_WORK_NEEDS_A_TESTER
- Files touched: `core/AGENTS.md`, `core/method/`, `protocols/`, `agents/`, `skills/adr-writer/SKILL.md`, `skills/spec-author/SKILL.md`, `tools/cycle.py`, `tools/brief.py`, `templates/knowledge-graph/grill-lint.py`, `templates/knowledge-graph/spec-lint.py`, `docs/specs/SPEC-0005-cycle-economy.md`, `docs/decisions/adr-0041-the-owner-decides-once-and-process-starts-low.md`, `tests/test-cycle.sh`, `tests/test-brief.sh`
- Tests to write (RED): X992 to X994 in `tests/test-cycle.sh`; the owner-order case of X952 in `tests/test-brief.sh`
- Behavior added: a change starts at the lowest tier that fits, the owner's word settles process and is asked for once, a permission lasts for its unit of work, a design is held only by its own inputs, and one owner runs the full suite once per batch (ADR-0041). Graft moves a grown plant's waiting decisions and contradicting text once.
- Gate: the cycle, brief and plan-lint suites and `bash tests/run.sh`
- Rollback path: revert the increment's commit; a design recorded under the earlier digest stays valid
- Effort: medium-hard
- Phase: GREEN
- Depends on: increment 43

### Increment 45: Separate the requested work from its subject
- Spec contracts: SPEC-0002/REQUESTED_WORK_HAS_ONE_TRIGGER_OWNER
- Files touched: `integrations/claude-code/agent-lint.py`, `tests/test_router_reach.py`, `tests/test_agent_lint.py`, `tests/ratchets.json`, `docs/specs/SPEC-0002-routing-contract.md`, `DOCUMENTATION.md`, `documentation/README.md`, `CHANGELOG.md`, `manifest.json`
- Tests to write (RED): `test_owner_follows_the_requested_work` in `tests/test_router_reach.py`. Change the subject, add a competing owner and distinguish a missing record from an open decision.
- Behavior added: for unassigned work, rank the requested deliverable when a single charter supports it and wins outright. Use the complete task when the request is unclear. Keep protocol assignments and project routing baselines.
- Gate: `python3 integrations/claude-code/agent-lint.py --eval --dir agents`, the router suites and `bash tests/run.sh`
- Rollback path: restore the prior router, test, contract, plan and evaluation budget together. Keep the existing triggers and cases.
- Effort: medium
- Phase: GREEN
- Depends on: increment 36

## 10. Verification Plan
The standard gate holds (`CLAUDE.md` Gates: `bash tests/run.sh`), on an interpreter at the 3.14 floor, with no OpenCode 2 installed and no network. The live checks of `docs/skills/opencode-live-verification.md` are recorded separately with the host version.

## 11. Risks and Mitigations
| Risk | Probability | Impact | Mitigation | Owner | Verification | Refutation |
|---|---:|---:|---|---|---|---|
| A later OpenCode 2 release changes a plugin hook | medium | medium | every registration is guarded; the live procedure repeats the checks | steward | `docs/skills/opencode-live-verification.md` | not pressed |
| A role keeps a permission its charter does not grant | low | high | the rules deny all first and allow by the table; E19 evaluates every agent's rules | tester | E19 | `could-not-refute`, press note below |
| The shared `brief.py` change reaches Claude Code plants | low | low | the change only widens a refusal on a plant with `.opencode/agents/` | tester | X501, X502 | not pressed |

**Press note (2026-11-10).** The press took row 2, the top risk by probability × impact, and tried to find an agent holding an action its charter does not grant. It read the effective rules of all 20 projected agents from the running host's own listing (OpenCode 2.2.6, `opencode2 debug agents`, no model call), evaluated each action under the host's last-match-wins rule, and compared it with the charter's `tools:` and `delegates_to:`: no discrepancy, including the subagent allowlists. Live, a read-only agent with neither edit nor shell had its write tool removed by the host, a coordinator's launch of an agent outside its list was refused by the host ("Permission denied: subagent") and a launch inside it ran. Verdict `could-not-refute`. Blind spots: the press ran one model for the live runs, and `external_directory` is allowed for every agent that has a tool, as the host's own read-only agent has it.

## 12. Open Questions
| # | Question | Why it matters | Current assumption | How to resolve | Owner | Pinned by |
|---:|---|---|---|---|---|---|
| 1 | D1 to D4 of the decision notes | D1 and D2 are decided on 2026-11-10; D3 did not arise; D4 is set aside | the decisions stand | the notes in [`owner-decisions-8.4.0-opencode-2.md`](owner-decisions-8.4.0-opencode-2.md) | owner | none |

Row 1 is closed for this round.

## 13. Done Criteria
- Every increment in §9 is done; each new contract has a `green` §10 row in its spec.
- `grill-lint.py` lints this plan from `tests/run.sh` and passes.
- `bash tests/run.sh` is green on the floor interpreter.

## 14. Recommended Next Step
Run the release pass, `docs/skills/seed-release.md`; the tag push waits for the owner's explicit go-ahead.

## 15. Changelog
- 2026-11-10: plan opened as the record of round 8.4.0, built on 8.3.2. `tests/run.sh` `ACTIVE_PLAN` moves here from the 8.3.2 plan, so the gate holds the contracts this round adds.
- 2026-11-10: plan opened as the record of round 8.5.0 (the tester surfaces), built on 8.4.0. Increments 1 to 7 are carried from the 8.4.0 plan; increment 8 is phase 1. `tests/run.sh` `ACTIVE_PLAN` moves here.
- 2026-11-11: plan opened as the record of point release 8.5.1, built on the published 8.5.0. Increments 1 to 18 are carried from the 8.5.0 plan; increments 19 to 23 are the owner's five follow-ups. `tests/run.sh` `ACTIVE_PLAN` moves here.
- 2026-11-11: increment 24 appended for a harvest from a grown plant: the owner decided that the plant's stack readers ship in the seed's source index. The harvest's prose and corpus fold-backs carry no spec contract and are not increments here.
- 2026-11-30: increment 25 appended for the owner's instruction of 2026-11-30 that evidence authorizes a change and the default is no new test (ADR-0035). It changes the doctrine the seed ships into a plant; the seed's own gate changes only where a shipped node or tool moved and its existing check followed.
- 2026-11-30: increment 26 appended for point release 8.7.1: the evidence-first conversion for plants grown before 8.7.0, proposed by the graft only where the base needs it.
- 2026-11-30: increment 27 appended: the seed's own suite converted with the evidence-first conversion skill, by the owner's two confirmed lists, and the spec debt it found paid as eight back-written specs (SPEC-0012 to SPEC-0014, SPEC-0016 to SPEC-0018, SPEC-0023, SPEC-0026).
- 2026-12-01: increment 28 appended: first-pass correctness (design readiness, implementer self-review, review outcomes, implementer effort for consequential work), by the owner's decision of 2026-12-01.
- 2026-12-01: increment 29 appended: a worker's reading scope apart from its write list, slicing by coherent behavior, out-of-scope siblings recorded for their owner, and the review ratios naming what they leave out, by the owner's decision of 2026-12-01.
- 2026-12-03: increment 30 appended: interface quality is required completeness, design latitude bounds scope and not visual quality (ADR-0036), the `visual-original` effort kind for `ui-ux-designer` (a policy change by owner decision, not yet measured), and a §9 row's optional `Visual design:` leaves joining its design fingerprint, by the owner's decision of 2026-12-03. Contracts covered: SPEC-0005 CYCLE_DRIVER_KEEPS_A_DESIGN_WITHOUT_A_VISUAL_DESIGN, CYCLE_DRIVER_KEEPS_A_VISUAL_DESIGN_UNTIL_ITS_LEAF_CHANGES and CYCLE_DRIVER_REFUSES_A_VISUAL_DESIGN_OUTSIDE_THE_DESIGN_LEAVES; files touched as listed in the increment. Gates run: `bash tests/test-cycle.sh` PASS (X976 to X978 OK), `grill-lint.py` on this plan PASS, `python3 tests/seed-lint.py` PASS. A §6 row records the decision against ADR-0036.
- 2026-12-04: increment 31 appended: execution economy (narrower design fingerprint, one-call token ledger, direct execution, close-out depth), by the owner's brief of 2026-12-04 (ADR-0037).
- 2026-12-04: increment 32 appended: build sheets, quiet gate, precheck and per-increment records (plan 9.1).
- 2026-12-04: increment 33 appended: the 9.2.0 consolidation of the 9.1 mechanisms, by the owner's brief of 2026-12-04.
- 2026-12-12: increment 35 appended: the humanizer corpus skills and the companion-folder placement, by the owner's decisions of 2026-12-12 that they supersede the earlier humanizer (the English one merged into `skill.humanizer` and placed on every install, the Italian one through `--expertise`, proposed by language), whole folder, with the excerpts files kept in the seed.
- 2026-12-13: increment 36 appended: plant-owned role adaptation (ADR-0039, accepted), with its ledger above the increments. It is the first increment of this plan to cite SPEC-0002, SPEC-0012 and SPEC-0013, so it also carries their other contracts unchanged. Every row reads "written; gate not run" until the round's gate passes; no live-host session was run.
- 2026-12-13: increment 36's ledger records gate run 2: `bash tests/run.sh` passed on the remote host (58 steps, 57 ok and 1 partial: the fixture half of `test-opencode-plugin.sh` skipped because `bun` is absent there; no lane changed that plugin). Live-host runs stay `not run`, agent-behavior outcomes are unmeasured, and no gate step executes the Prime extension.
- 2026-12-13: increment 37 appended: the 10.0.1 repair round for role adaptation. It carries the contracts the round added or widened. Live-host runs stay `not run` and agent-behavior outcomes are unmeasured.
- 2026-12-13: increments 38 and 39 appended for the shared reads, review sequence and installation checks. Synthetic fixtures exercise the handoff. Live prompt use, quality, elapsed work and billing remain unmeasured.
- 2026-12-13: increment 40 covers Claude Code session recovery with synthetic events. Live retention and adherence remain unverified.
- 2026-12-17. Increment 41 checks existing project records at graft and growth handoff.
- 2026-12-17. Increment 42 guards explicit writes to temporary storage and reconciles older seed kernels.
- 2026-12-21. Increment 43 records the harvest from grown plants: the install and graft contracts it added.
- 2026-12-22. Increment 44 changes tiering, owner asks, design holds and test cadence (ADR-0041), from a reading of the plants' session records. Two small requests on a sample plant were done in the session with no worker. A full feature on this release is not run.
- 2026-12-22. SPEC-0008 retired four contracts; the row that named them names their successor, HARD_CONCURRENT_AND_BUG_WORK_KEEPS_ONE_WRITER.
- 2026-12-22. SPEC-0005 retired four contracts; rows that named them name TESTS_COME_FROM_EVENTS_NOT_CONTRACTS.
- 2026-12-22. For v14, the SPEC-0008 links now name HARD_CONCURRENT_AND_BUG_WORK_NEEDS_A_TESTER and CONTAINED_LANE_DEFECT_NEEDS_A_TESTER. The original implementation history remains above.
- 2026-12-27. Increment 45 covers requests that name both work and a subject. Increment 36 now links to the renamed SPEC-0002 ratchet contract. The original cases remain in the corpus.
