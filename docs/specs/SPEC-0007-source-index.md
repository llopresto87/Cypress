---
status: implemented
status_date: 2026-10-09
owner: architect
status_evidence: tests/test-source-index.sh, tests/test_graph_lint.py, tests/test-code-anchor.sh, tests/test-prompt-hooks.sh, tests/seed-lint.py, tests/test-full-install.sh E15 (every §10 row green at seed main b628cf4, slice 1 and slice 2 with option D, including the 8.1.2 row ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS; all wired into tests/run.sh, 51/51)
---

# SPEC-0007: source-index

## 0. Metadata

- **Identifier:** SPEC-0007-source-index
- **Status:** see frontmatter (single home)
- **Owner:** architect
- **Date:** 2026-10-07
- **Last reviewed:** 2026-10-07 (review `reviewer-spec`, amended by `architect-amend`; joint-pass step-3 returns applied by `architect-fix`; devils-advocate verdicts applied by `architect-da`; the load by file path made `certain` by `architect-q5`; the code-review fixes stated in §6 and §7 by `architect-review-fixes`; the slice-1 final decisions after the measurement, path joins, the floor's depth and the unmapped specifier, by `architect-final`; slice 2, §1, §2 and §4 to §8, by `architect-slice2`; the slice-2 tester, security and devils-advocate findings by `architect-slice2-fix`; the slice-2 code review `reviewer-slice2` (fixes 5 and 6) and the measurement-2 decisions M2-1, M2-3 and M2-6 by `architect-slice2-m2`; the owner's `repo:` ruling, option D, by `architect-D`; the option-D stat path's security lines D1 to D3 of `security-D` by `architect-D2`; every §10 row green at 68c970e by `tester-final`; the 8.1.2 surfacing contracts, §2, §4, §6, §7, §8 and §10, by `architect-8.1.2`, with §3 and §9 left to product; the owner's rulings on plan §12 questions 2 and 3, the installer and graft running the build and growth-audit printing its report, by `architect-8.1.2b`; the `security-8.1.2` lines S1 to S4 and arms A1 to A4 and the `devils-advocate-8.1.2` changes that need no owner ruling, by `architect-8.1.2d`, with the three owner questions left pending, §11; the owner's rulings of plan §12 questions 12 to 14, the kernel line and the cache bound, by `architect-8.1.2e`; the 8.1.2 test-graft findings F2 and F3, `ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS` and the measured cache bound, by `architect-8.1.2j`, 2026-10-09)
- **Related grill section:** docs/plans/grill-8.1.2-tool-surfacing.md (the 8.1.2 surfacing contracts); docs/plans/grill-8.1.0-source-index.md §6 (the owner's rulings of 2026-10-07: one walk with three link kinds; the helper's scope; test roots and plant config; graph-lint keeps its tier-2 rule in slice 1; "slice 2 ok", with the slice-2 rows)
- **Related ADRs:** adr-0029-source-index-is-derived-scratch (accepted): the index is derived scratch, self-ignored, rebuilt on any key change, never committed and never canonical; adr-0029 amended for 8.1.2 (the installer runs `build` as its last step, so an install writes the cache through the tool's own atomic write); adr-0030-a-seed-tool-is-surfaced-by-a-seed-skill (accepted, 8.1.2): a placed seed tool reaches sessions through a seed skill node, and a plant's `docs/graph/tools/` stays the plant's catalog
- **Related specs:** SPEC-0001-install-placement (placement), SPEC-0003-per-prompt-injection (code anchor)
- **Related wiki pages:** none (stdlib Python and git only)
- **Design latitude:** balanced. The owner approved on 2026-10-07: "implement the plan so that it's integrated organically into the cypress seed and installed/grafted into the plants correctly." New structure is allowed where the change needs it (one shared helper module, one derived cache); no concept the plan did not name.
- **Supersedes:** none
- **Superseded by:** none
- **Sign-offs:** 8.1.2 surfacing: architect [x] (2026-10-07, `architect-8.1.2`: §4 to §8 coherent with slices 1 and 2; `architect-8.1.2b`: rewritten on the owner's rulings, coherent again) · product [x] (2026-10-07, `product-8.1.2`: §3 "Surfacing (8.1.2)" states the owner's ready-after-the-protocol outcome; §9 AC-23 to AC-29 map every 8.1.2 contract; AC-9 names the install's build; 2026-10-09, `product-8.1.2c`: §3 re-read for the owner's rulings applied by `architect-8.1.2e`, the path route that loads the skill beside the owning node (option (a), ratified), the kernel line and the config hint; AC-23 gains the owned-path arm, AC-30 maps KERNEL_NAMES_THE_SOURCE_INDEX, AC-31 maps BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING; AC-24 to AC-29 re-read, unchanged by the router change; 2026-10-09, `product-8.1.2d`: AC-23 gains the `SKILL_ROUTE_PHRASINGS` arm, the owner's everyday wording loading the skill in a fresh install and beside a node owning `src/`, read by SPEC-0002 AC-12; §3 re-read, unchanged; 2026-10-09, `product-8.1.2e`: AC-32 maps ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS, the action line cut where its record list is cut; §3 not touched) · tester [x] (2026-10-09, `tester-R3-8.1.2`: the 8.1.2 §4 contracts encode as written; X460 to X468 hold them, and X470 holds ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS, red on arrival: the impact action line names all 41 records and the build line all 42, no ACTION_MORE) · security [x] (2026-10-07, `security-8.1.2`: no finding, no block; signed on the condition that spec lines S1 to S4 and test arms A1 to A4 are applied, applied by `architect-8.1.2d`: S1 the isolated run in §5 and §6 "Build report", S2 stdout only on exit 0 and never stderr, S3 the guarded run, S4 the skill's limit line in §2, A1 to A4 in the §10 rows of INSTALL_RUNS_THE_BUILD, INSTALL_BUILD_FAILED and SOURCE_INDEX_REPORT_UNAVAILABLE; the optional S5, the build in its own process group, not applied); the owner ruled plan §12 questions 2 and 3 on 2026-10-07; question 1 is taken as yes until the owner ratifies or vetoes ADR-0030. Slices 1 and 2: product [x] (2026-10-07: slice 1 signed, §3 and §9 reflect the owner's outcome; 2026-10-07, `product-slice2-fix`: slice 2, REPO_CLAIM pending owner ruling; 2026-10-07, `product-D`: the owner's option D, §3 states the `repo:` claim, §9 AC-22 holds REPO_CLAIM and the missing helper) · architect [x] (2026-10-07, `architect-da`: §4 to §8 coherent after the devils-advocate verdicts; the floor, the helper interface, the interpreter in the key and the TS/JS line join applied; 2026-10-07, `architect-slice2`: the slice-2 §4 to §8 coherent with slice 1; 2026-10-07, `architect-slice2-fix`: the slice-2 review findings applied, `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS` left pending the owner's `repo:` ruling, grill §12 question 6; 2026-10-07, `architect-D`: that contract, `ANCHORS_NAME_CITING_PAGES_OR_UNCITED`, §6 "Helper" and §7 rewritten on the owner's option D, §4 to §8 coherent) · tester [x] (2026-10-07: slice 1 signed; `tester-slice2-fix`: slice 2, REPO_CLAIM pending owner ruling; 2026-10-07, `tester-final`: slice 2 and option D, every §10 row green at 68c970e) · security [x] (2026-10-07, `security-slice2-sign`: slice 2 signed; S1 to S8 and P1 to P10 applied in §5, §6, §7, §10 and the plan; accepted deviations: the `/%P` history marker that also skips a parentless commit, the depth-2 `file://` shallow clone, and a missing helper beside graph-lint degrading tier 2 with the `inference_skipped` notice instead of failing the route; REPO_CLAIM pending owner ruling; 2026-10-07, `security-D`: option D's stat path signed; no finding, no block; apply spec lines D1 to D3 and arms D4 to D6 on X459. Slice 1 signed by `security-s5s7`: §5 Security requirements and seven §7 abuse cases added; four §6 constants, `FILE_MAX_BYTES`, `DIR_LINK_MAX`, `EXTENDS_MAX` and `CACHE_MAX_BYTES`, and the `outside-repository` `base` value are left to the architect)

## 1. Summary

A stdlib Python seed tool, `tools/source-index.py`, placed in every plant as `docs/graph/source-index.py`, derives the structure of a project's code, the code that does things and the tests that check it, without a model. It builds a file inventory (path, content hash, language, test class) and file-to-file links from Python imports (`ast`), shell and Python invocations, quoted path and directory literals (whole, or joined from segments as in `ROOT / "tools" / "x.py"`), and TypeScript/JavaScript import and require specifiers resolved through `tsconfig` paths. One reverse walk over those links answers three queries: `impact` (the files that depend on the inputs, `certain` rows first, each class nearest first), `affected-tests` (the same walk filtered to the test class, plus the always-run set) and `anchors` (graph pages that cite the inputs). Every row is `certain` or `maybe` (with the reason and line of its weakest link); the `maybe` rows every input reaches alike, the opaque holders and their dependents, are the floor, listed once and apart after the input's own rows; what the tool cannot answer makes the answer `incomplete`, with a reason and one action per query: "check by hand", "run the full suite", "review by hand". The index is derived, safe to delete, never committed, and rebuilt whenever its key changes, a graft or another Python version included (ADR-0029). The rules for "what is code", "where does the plant end" and "how a page cites a path" have one home each, shared with `code-anchor.py` and `growth-audit.py`. The tool recommends; verify, tiering and canonize keep every decision. Slice 2 adds a `symbols` query that says where a name is defined (a Python definition read by `ast` is `certain`, a shell function or a top-level or exported TS/JS declaration read a line at a time is `maybe`), Git change history as an opt-in `maybe` link source (`--history`), `anchors --moved` over code-anchor's moved list, the `repo:` claim and path-pattern rules in the helper that `graph-lint.py` now loads too, and protocol steps that call the tool on demand at verify, canonize, grow and adopt. Since 8.1.2 a plant finds the tool by topic and sees what to set before trusting it: the seed skill `skill.source-index`, placed and refreshed with the other seed skills, routes the four questions to the tool, and `build` reports its time and counts, every `repo:` value that names nothing, each setup gap with the exact fix, and hints about the test class and the config. When a task names a file a plant node owns, the router loads the seed skill beside that node, and the kernel names the tool in one line. The installer runs that build as its last step, on every install and so on every graft, and prints the report, never failing on it; `growth-audit.py` prints it again after its verdicts at every grow and graft. A plant is ready to answer once a protocol has run, with nothing to do by hand that the report does not name.

## 2. Scope

- **In scope:**
  - The seed tool and its placement by `install.sh` and `manifest.json`; graft rebuilds the cache through its key and never carries a stale one over.
  - One shared helper module, `tools/source_paths.py`, holding the code-path rule, governed repositories, the Git boundary, blob hashing, the clean-relative predicate `relative` and the atomic write (today in `code-anchor.py`, which moves onto the helper's interface of §6 "Helper"), and the citation grammar with the one citation-resolution function whose strict plant-relative mode is `cite_problem` (today in `growth-audit.py`); `plant_walk.py` stays the plant-edge owner. `graph-lint.py` kept its own tier-2 path rule in slice 1 (accepted debt, grill §6); slice 2 moves it onto the helper (below).
  - File inventory from `git ls-files` plus untracked non-ignored files, per governed repository, across repositories.
  - Links: Python `ast` imports and loads by file path anchored at `__file__`; `python3|python|bash|sh <path>`, `python3 -m <module>` and `source <path>` invocations; quoted path literals and directory literals, whole or joined from segments (a `/` chain, `os.path.join`, `path.join`, `path.resolve`), resolved by suffix; TS/JS `import`/`export from`/`require()`/`import()` with relative and `tsconfig` `paths`/`baseUrl` resolution (comment-tolerant JSON reader) and workspace package names. Each link is `certain` or `maybe` with its reason; files whose references cannot be pinned (non-literal dynamic paths, tree walks, unreadable files) are opaque. Markdown mentions are not dependency links; page citations are a separate relation read only by `anchors`.
  - Test class from the plant's `TEST_GLOBS` in `docs/graph/spec-lint.py`; an optional plant config `docs/graph/source-index.json` holding `exclude` (out of the test class), `always_run` and `global_inputs`, with seed defaults; a file may be both a test and a tool.
  - One walk and queries `impact`, `affected-tests` (default depth 3, cap 5), `anchors`, plus `build`; the floor listed apart; text and `--json`; the `incomplete` list with per-query actions.
  - A derived cache at `.cypress/source-index/` with an inner `.gitignore` of `*`, keyed as ADR-0029 decides (schema; the Python major.minor; digests of the tool and every sibling it loads; digest of the config and `TEST_GLOBS`; each governed repository's HEAD and uncommitted-code digest), written atomically.
  - Stack readers (the owner decided on 2026-11-11 to port a plant's language readers into the seed's index, and amended this spec's earlier "never other languages"): a reader is a stack-keyed module added on its own, `tools/source_readers.py`, which `source-index.py` loads by file path from beside itself and the installer places there. The readers that ship are Java, Thymeleaf templates, YAML (with Compose), SQL, Dockerfile and nginx (§6 "Stack readers"). A language with no reader stays in `UNREAD_LANGUAGES` and answers `language-not-read`; the next reader is a new module or a new section of that one, on the owner's decision.
  - Slice 2 (owner, 2026-10-07: "slice 2 ok"):
    - Definitions, built with the links into the cache, and the query `symbols`: Python functions, classes, module and class assignments and `type` aliases read by `ast` (`certain`); shell functions and top-level or exported TS/JS declarations read a line at a time after comments are blanked (`maybe`, reason `line-reading`); every definition of a name listed; a file the index could not read makes the answer incomplete.
    - Git change history as an opt-in link source for `impact` and `affected-tests` (`--history`): read per query from `git log` and never cached; its rows are `maybe`, labelled `history`, with how often each file changed together with an input, and listed apart; history only adds files no other list holds; shallow or missing history makes the answer incomplete.
    - `anchors --moved`: the moved list of `code-anchor.py`, read through the one function its `--compare` prints from, each repository-relative path joined to its repository (grill §12 question 3).
    - The `repo:` claim rule and the path-pattern rule move into the helper; `graph-lint.py` loads the helper from beside itself and its tier 2 calls both, with its messages unchanged (grill §12 question 2); `anchors` and the plant config call the same functions. What a `repo:` value names on disk decides whether it claims paths (the owner's ruling on grill §12 question 6, option D): a repository or the plant root claims nothing, a folder or a file claims, slash or not, and a value that names nothing is read as before and reported by `anchors`. Graph-lint's verdicts are unchanged on the seed's suites and change in a plant that holds a folder or file value without `/`, at its next graft.
    - Protocol wiring, on demand and never per prompt or per file access (ADR-0018 withdrew a freshness tool called at each file access), as prose in the protocol and skill nodes: verify takes `affected-tests` as the recommended floor of its focused gates; canonize runs `anchors --moved` before the code anchor is recorded again; grow and adopt-existing give scouts the `build` inventory as their file list. The wiring adds no tool contract.
  - 8.1.2, surfacing (owner, 2026-10-07: "go do it. update graft and install/growth"):
    - The seed skill `skills/source-index/SKILL.md`, placed as `docs/graph/skills/source-index.md` and projected into each harness's skills by the existing placement and projection, whose `load_when` routes the four questions (`impact`, `affected-tests`, `anchors`, `symbols`) to it; it is the tool's one seed-owned page in a plant (ADR-0030). It states §5's limit in one line: an answer is a recommendation over cooperative code, and a file's absence from `dependents` or `tests` is never proof that it is unaffected.
    - The `build` report (§6 "Build report"): the build's time; the `repo-unresolved`, `repository-unnamed`, `no-test-declaration` and `no-test-files` records; one fix line under each record a `build` gives (`BUILD_FIX`); a hint for test-named files outside `TEST_GLOBS` and a hint for non-test files inside it while the plant config sets no `exclude`.
    - The installer running the placed `build` as its last step, after every file and the stamp are placed, on every install that places files (owner, 2026-10-07: "ACTUALLY BUILD IT ... the plant needs to be ready to go from te get-go after executing the protocols"): it runs it in isolated mode, prints the report's stdout only when the build exits 0, bounded by `INSTALL_BUILD_TIMEOUT`, and an install never fails on it. Graft applies the seed with the installer, so every graft runs it too.
    - `growth-audit.py` printing the seed copy's `build` report after its verdicts, never as a verdict (owner, 2026-10-07, plan §12 question 3: "yes").
    - Protocol wiring as prose, no tool contract: graft corrects each `repo:` value the report names (Phase 6) and records the report (Phase 7, the graft record); grow records it in its delivery; canonize corrects a `repo:` value `anchors --moved` names.
    - The router adds a seed skill beside the node that owns a path a task names, when the task holds the skill's phrase (owner, 2026-10-07, plan §12 question 12, option (a)); SPEC-0002 owns the rule (`PATH_ROUTE_ADDS_SEED_SKILL_PHRASES`) and this spec its use for `skill.source-index` (SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS).
    - One line in the kernel's §5 "Where to look next" naming `python3 docs/graph/source-index.py --help` and `skill.source-index`, within `KERNEL_BUDGET`, which the owner raised for it (2026-10-07: "1 yes add it"; `KERNEL_NAMES_THE_SOURCE_INDEX`).
    - A build hint for each pattern the plant config sets that matches no inventory file, with its fix (owner, 2026-10-07, plan §12 question 14; `BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING`).
    - `CACHE_MAX_BYTES` raised from 64 MiB to 196 MiB (owner, 2026-10-07).
- **Out of scope:**
  - Later work, not slice 2: who references a name (a call graph stays out, below); TS/JS class members and indented declarations that are not exported (function locals), definitions inside shell here-documents and strings, and definitions in a language with no reader (§6 "Stack readers" lists those with one); history across renames (`git log --follow`), history as a walk step, and a cached history; a text inventory view (`build --json` carries the inventory).
  - A separate later spec: read deduplication, symbol excerpts and context pointers (overlaps adr-0010).
  - This slice: commands written in host settings files, such as a hook entry in `.claude/settings.json` (`"command": "python3 \".../.claude/route-hook.py\""`). A `json` file is a link target only (§6 "Inventory record"), so such a hook script has no dependent in any answer. Reading them needs one parser per host settings shape, and links come from code by one rule; a later slice may add host settings readers (measurement D3, grill §10).
  - 8.1.2: a seed-placed card or catalog row in a plant's `docs/graph/tools/`, which stays the catalog the plant's toolcraft keeps (ADR-0030); a growth-audit verdict on a report line; an install or graft that fails, stops or asks because of the build; a flag to skip the build; seed skills for the other placed tools; any write of the plant config or of `TEST_GLOBS` by a tool; any edit of a plant's `repo:` values by a tool, which graft authors make with understanding. A config key that narrows the inventory itself (for example `inventory_exclude`) is slice-3 work (owner, 2026-10-07, plan §12 question 13), recorded and not specified here.
  - Never: tree-sitter, SQLite, a daemon, MCP, a CodeGraph integration, Svelte, Vue, a language reader that is not its own stack-keyed module, a call graph, per-prompt hook use (ADR-0018), any automatic tier decision, test omission or knowledge rewrite.

## 3. User-facing behavior

Three people use the tool: an orchestrating session that plans and
verifies a change, a worker that edits code inside a brief, and a plant
owner who runs it by hand. Each calls `source-index.py` from a shell and
reads plain text, or JSON with `--json`. The tool is about the project's
code that does things, not only its tests: it says what depends on what,
which tests a change reaches, and which knowledge notes cite a file. It
writes nothing outside its own cache and makes no decision for the user.

**Ask what depends on these files.** The user names changed files, or
pipes in `git diff --name-only`, and asks `impact`. They see the code that
depends on those files, nearest first, each row with its depth, the
nearer file it was reached from, and how that last link was found. Links
come from Python imports, shell and Python invocations, quoted paths (whole
or joined from segments), and TS/JS imports resolved through `tsconfig` or `jsconfig` aliases. Each row
is `certain` or `maybe`; a `maybe` row names the reason, holder and line
of its weakest link. A file whose references cannot be pinned (a dynamic
import, a whole-tree walk) is opaque and appears as a `maybe` row in every
answer. A deleted file that some reference still names is walked: its
namers are its dependents. An input under `docs/graph/` or `.cypress/` is
answered (no code depends on it) and does not make the answer incomplete.

**Ask which tests a change reaches.** `affected-tests` is the same walk
filtered to the plant's test class, plus the always-run set. Each test is
listed once, with its `via` path from an input; a changed test is listed
at depth 0. The walk never stops at a test, so a suite runner that
matches `TEST_GLOBS` (such as `run.sh`) is reached whenever any test is;
the plant moves it out of the test class with `exclude`. The always-run
set holds the tests the plant declares and the tests with no link to
code. The list is a recommendation; the session decides what runs.

**See which knowledge notes cite a file.** `anchors` lists, for each
input, the graph pages that cite it, so the user knows which facts to
re-check; a file no page cites is listed as uncited. `code-anchor.py`
prints repository-relative paths: such an input resolves under each
governed repository, or the user prefixes the repository path; one that
two repositories hold makes the answer incomplete. A citation by bare
name, and a `repo:` prefix claim, are `maybe` facts; an ambiguous bare
name makes the answer incomplete. A `repo:` value claims by what it names
on disk: a file, a folder or a nested repository claims the paths under
it, the plant root claims nothing, and a value that names nothing makes
every answer incomplete, telling the user to correct the node's `repo:`. Plans, specs and decisions are counted
as history and named with `--all`. The `--moved` input is in Slice 2 below.

**Configure the plant.** The optional `docs/graph/source-index.json`
sets `exclude` (out of the test class only), `always_run`, and
`global_inputs`. A change to a global input, such as `package.json` or
`tsconfig.json`, may affect every file, so every query is incomplete.

**Rebuild the index.** The user builds nothing first. Since 8.1.2 the
install, and so every graft, builds the cache as its last step; any query
also builds it under `.cypress/source-index/` when it is missing, corrupt or
stale, and says so. It is rebuilt whenever its key changes: a commit, an
uncommitted code edit, a config or `TEST_GLOBS` edit, or a graft that
changes the tool. `build` forces a rebuild; deleting the cache is safe.

**When the tool cannot decide.** The tool never shows a missing link as
a missing dependency. Each answer lists its `incomplete` records (reason
and subject), for example no Git, an unknown input, or a depth cap that
cut the walk short. Then the text ends with one action: `impact` "check
by hand", `affected-tests` "run the full suite", `anchors` "review by
hand". The tool still exits normally, so a hook or brief that calls it
does not break.

### Slice 2

Slice 2 adds one query, one optional link source and the protocol
wiring. Every slice-2 answer keeps the three kinds: `certain` rows,
`maybe` rows with reason and line, and `incomplete` records with a reason
and the query's one action. Nothing is dropped without a record.

**Ask where a name is defined.** A worker that needs a function, class
or constant asks `symbols` for it by name instead of searching the tree.
The answer lists every definition of the name, each with path, line and
kind; a name defined in several files lists each one, and the tool never
chooses one for the user. A Python definition read by `ast` is
`certain`. A shell function, or a TS/JS declaration at the top level of
its file or exported, is `maybe`, found by line-reading, with that reason.
A function's local variables are not definitions; a nested Python
function is, qualified (`run.inner`); a nested TS/JS function is not. A
name with no definition gives an empty answer, and the answer names what
the tool does not read: files under `docs/graph/` and `.cypress/`, which
are not code, so a name defined only in a seed tool placed in
`docs/graph/` is `undefined` and the worker learns where else to look. A file the tool could not read makes the answer `incomplete`
with the action "search by hand", because that file may define the name.
The query says where a name is defined, not who uses it.

**Add change history as a link source.** With `--history`, `impact` and
`affected-tests` also use files that changed together in past commits.
Each such row is `maybe`, labelled as history, and says the two files
changed together in `count` of `of` commits (`of` is the number of read
commits that changed the input). History rows are listed apart, in their
own `history` list, never mixed with the code-linked rows. A history row
is never `certain`. History only adds rows; it never removes or moves a
row the code links give. If Git history is missing or shallow, the
answer is `incomplete` with that reason. In a shallow clone the oldest
commit it holds is not read, because Git shows that commit as changing
every file. A CI checkout that holds one commit therefore gives no
history rows, and every `--history` answer there is `incomplete` ("run
the full suite"). Without `--history`, no history is read.

**Take code-anchor's moved list.** `anchors --moved` reads the files
that `code-anchor.py` reports as moved since the anchor was recorded, so
the user copies no paths. The answer is the same as when the user names
those files. A missing anchor (or no `code-anchor.py`) gives an
`incomplete` answer with "review by hand"; so does a repository
code-anchor cannot verify, while the other repositories' moved files
are still answered. When nothing moved, the answer is empty and
complete.

**The protocols call the tool on demand.** The tool is never run per
prompt or per file access (ADR-0018); a protocol step runs it once, when
the step needs it.
- At verify, after GREEN and before it chooses its gates, the
  orchestrating session takes `affected-tests` as the recommended floor.
  It may run more tests, never fewer. An `incomplete` answer means it runs
  the full suite.
- At canonize, in flow step 1 and before `code-anchor.py --record`, the
  session runs `anchors --moved` and hands its pages to the docs-librarian
  as the pages whose facts it must re-check. Recording the anchor first
  would empty the list.
- At grow and adopt, before the scouts are briefed, the session gives them
  the `build` inventory (path, language, test class) as the mechanical
  file list, instead of walking the tree.
The tool recommends; the protocol rules decide.

**One citation rule for graph-lint and anchors.** `graph-lint.py` reads
page citations through the same helper as `anchors`. A plant owner sees
both tools agree on which file a page cites. graph-lint's messages and
verdicts do not change. If the helper is missing beside `graph-lint.py`,
the route does not fail: it skips the inferred tier and the session sees
the notice `inference skipped: HelperUnavailable`.

### Surfacing (8.1.2)

The owner's outcome (2026-10-07): "a user cannot be expected to know that
it needs to do things if it executes a graft/install/growth. the plant
needs to be ready to go from te get-go after executing the protocols." So
the person who runs install, grow or graft learns nothing in advance and
types no extra command. When the protocol ends, the tool is placed, found
by topic, built, and every setup item still missing is named with its exact
fix.

**A session finds the tool by its question.** In any plant, a session that
asks what depends on a file, which tests a change reaches, which graph pages
cite a file, or where a name is defined is routed to the seed skill
`skill.source-index`, which tells it which query to run. When the question
names a path a node owns, the router loads the owning node and the skill
beside it (the owner's ruling of 2026-10-07, plan §12 question 12, option
(a), ratified in ADR-0026; SPEC-0002 owns the rule and its cap). So "what
depends on src/app.py" in a grown plant loads the node that owns
`src/app.py` and `skill.source-index`, not the node alone. Every session
also reads, before any routing, one line in the kernel's "Where to look
next" that names the tool's command (`python3 docs/graph/source-index.py
--help`) and the skill, so every agent in every plant knows the tool exists
even when its task line holds no phrase that routes to it (the owner: "1 yes
add it"). The session needs no plant-written card and no prior
knowledge of the tool. A plant installed
before 8.1.2 gets the skill at its next install or graft. A card or catalog
row the plant wrote itself in `docs/graph/tools/` stays as the plant wrote
it.

**Install and graft end with the build report.** Every install that places
files runs the placed `build` as its last step, after every file and the
stamp, and prints its report under one heading line, so a graft (which
applies with the installer) prints it too. The person reads it where the
install ends, before the usual `NEXT STEP` notices and the closing banner.
The report says how long the build took and what it counted. In a plant
with at least one governed repository (the plant root when it is a Git work
tree, or a nested work tree a node's `repo:` names) the cache is then built,
and the first query reuses it.

**Every finding comes with its fix.** Each problem the report names, such as
no repository, no Git, a `repo:` value that names nothing, a nested
repository no `repo:` names, no `TEST_GLOBS`,
a `TEST_GLOBS` that matches no file, or a refused config, is followed at
once by a `fix:` line that states the exact edit or command. Each hint about
the test class (test-named files outside `TEST_GLOBS`, non-test files inside
it) names the files, up to five, and the file the owner edits. A hint is
advice the owner rules on. It never makes an answer incomplete. Every setup
gap the build can detect is named with its fix. The build does not judge
whether `TEST_GLOBS` is right, only whether it matches. A pattern the
plant config sets that matches no file, such as the typo `tests/smoek/**`
in `always_run`, is named in one hint with its key and then a `fix:` line;
the seed's default patterns are never named, because most plants lack most
of the files they list. Below a plant root that is not a Git work tree it looks for no
repository a node does not name. The tool never edits a `repo:` value, `TEST_GLOBS` or the config
itself, because each needs the owner's choice. The graft and grow protocols
tell their authors to correct what the report names and to record the
report.

**Growth-audit repeats the report as advice.** After its verdicts at every
grow and graft, `growth-audit.py` prints the same report under its own
heading. The heading says it is advice, not a verdict. A report finding
never changes a verdict or the exit code, so a hint can never block a
graft.

**A failed build never fails the protocol.** If the build cannot start,
exits non-zero or runs past its time limit, the installer prints one line
that names why (`exit <code>`, `timeout`, or the error), says the install is
complete, and gives the command to rerun. Then it ends as usual, with the
exit code it had before the build. Growth-audit does the same with its own
line. The report is plain text, readable in any terminal and log, with no
colour and no control characters (OUTPUT_CARRIES_NO_RAW_CONTROL), so a
screen reader or a saved `install.log` gets all of it.

## 4. Functional contracts

(Authored by `architect`. Reviewed by `tester` for testability.)

Every contract runs `python3 docs/graph/source-index.py` from the root of a
synthetic plant: a Git work tree built from synthetic files, with the tool and
the files the installer places beside it (`source_paths.py`, `plant_walk.py`,
`frontmatter.py`) in `docs/graph/`, and a `docs/graph/spec-lint.py` whose only
content of interest is its `TEST_GLOBS` list. Paths in every answer are
plant-relative, as §6 "Inputs" normalizes them. "The answer" is the
`--json` document of §6; the text view renders the same document. A row is
`certain` or `maybe` and an answer is complete or `incomplete` by §6 "Walk".
Every query exits 0 (`USAGE_REFUSED` is the one exit 2).

### Index and cache

### Contract: BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY
- **Given:** a plant work tree holding a tracked file, an untracked file that
  is not ignored, an ignored file, a node under `docs/graph/`, a file under
  `.cypress/`, a `__pycache__/x.pyc` and a `y.py.bak-20261001-091322`, a
  directory holding its own `.cypress/seed.json` (a nested plant) with a file
  in it, and a nested Git work tree that one node names in `repo:`
- **When:** `source-index.py build --json` runs
- **Then:** the inventory lists exactly the tracked and the untracked
  non-ignored code files of both repositories, as plant-relative paths, each
  with its Git blob hash, its language and its test class (§6)
- **And:** no ignored file, no path under `docs/graph/` or `.cypress/`, no
  build or backup file and no file of the nested plant is listed, because the
  code-path rule is the one `code-anchor.py` applies and the plant edge is the
  one `plant_walk.py` applies

### Contract: SEED_PLACED_FILES_ARE_NOT_THE_PLANTS_CODE
- **Given:** a plant work tree after a fresh `install.sh` of every host
  (`claude-code`, `opencode`, `prime-agent`, `github-copilot`, `codex`), with
  two code files and a test file of its own, and plant-authored files in the
  directories the installer writes: a script under `.claude/`, an agent under
  `.claude/agents/` and one under `.github/agents/`
- **When:** `source-index.py build --json`, `impact` and `symbols` run
- **Then:** the inventory lists the plant's own files and those plant-authored
  files, and no file the installer placed as seed machinery: the hook scripts,
  settings, agents, skills, commands, prompts, instructions and output style
  of every host directory, the kernel files at the plant root
  (`AGENTS.md`, `CLAUDE.md`, `opencode.json`) and `EXPERT_SEED_INSTALL_PROMPT.md`
- **And:** the build report counts exactly the plant's files, `impact` of a
  plant file returns no placed file, and `symbols` finds no definition in one
- **And:** the rule is a list of exact paths beside `NOT_CODE` in
  `source_paths.py` (`SEED_PLACED`), not a directory prefix, so a file the
  plant authored in the same directory stays inventoried; the installer's
  stamp does not enumerate placed paths, so nothing can be derived from it
- **And:** the case installs every host and fails when a placed file is not
  covered by the list, which is how a path the installer gains later is caught

### Contract: BUILD_IS_DETERMINISTIC
- **Given:** the plant of the contract above
- **When:** `source-index.py build` runs twice, with the cache removed between
  the runs
- **Then:** the two `.cypress/source-index/index.json` files are byte-identical
- **And:** neither holds the absolute path of the plant root, so a copy of the
  plant in another directory answers from the copied cache unchanged: its
  cache status is `reused`, because the key names no absolute path

### Contract: CACHE_WRITTEN_SELF_IGNORED
- **Given:** a plant that holds `.cypress/` and no `.cypress/source-index/`,
  and whose `.gitignore` does not name `.cypress/`
- **When:** any query runs
- **Then:** `.cypress/source-index/index.json` exists, and
  `.cypress/source-index/.gitignore` holds exactly `*` and a newline
- **And:** `git status --porcelain` shows nothing under `.cypress/source-index/`,
  and the answer's cache status is `built`

### Contract: CACHE_REUSED_WHILE_THE_KEY_HOLDS
- **Given:** a cache built by a query, and no commit, checkout, file edit or
  config edit since
- **When:** a second query runs
- **Then:** the answer's cache status is `reused`, and the cache file's bytes
  and modification time are unchanged

### Contract: CACHE_REBUILT_WHEN_THE_KEY_CHANGES
- **Given:** a cache built by a query, then one of: a new commit in a governed
  repository; an edit to an uncommitted code file; an edit to
  `docs/graph/source-index.json`; an edit to the `TEST_GLOBS` list of
  `docs/graph/spec-lint.py`; a cache whose key names another Python
  major.minor than the interpreter that runs the query
- **When:** the next query runs
- **Then:** the answer's cache status is `rebuilt`, and its result equals the
  result a query gives after the cache directory is deleted

### Contract: GRAFT_REBUILDS_THE_CACHE
- **Given:** a plant whose cache was built by a `docs/graph/source-index.py`
  holding other bytes than the seed's `tools/source-index.py` (an older seed)
- **When:** `install.sh` runs over the plant, as graft runs it in its copy
  and at its apply, and then a query runs
- **Then:** the install's report shows the cache line `Cache: rebuilt (build
  forced)` and the query's cache status is `reused`: the build the installer
  runs (INSTALL_RUNS_THE_BUILD) replaced the older tool's cache with one keyed
  on the placed tool's digest
- **And:** the installer itself deletes and writes no cache file: the
  replacement is the tool's atomic write, and had the build not run, the key,
  which holds the digest of the tool and every sibling it loads, would rebuild
  the cache at the first query (CACHE_REBUILT_WHEN_THE_KEY_CHANGES)

### Links

### Contract: LINK_PYTHON_IMPORT_CERTAIN
- **Given:** `pkg/a.py` holding `from . import b`, `from .sub import c`,
  `import pkg.d`, `import json`, `importlib.import_module("pkg.e")`, and three
  loads by file path (§6 "Links"): `_ilu.spec_from_file_location("f",
  Path(__file__).resolve().parent / "f.py")` after `import importlib.util as
  _ilu`, `importlib.util.spec_from_file_location("h", Path(__file__).parent.parent
  / "tools" / "h.py")`, and `runpy.run_path(os.path.join(os.path.dirname(
  os.path.abspath(__file__)), "g.py"))`, with `pkg/b.py`, `pkg/sub/c.py`,
  `pkg/d.py`, `pkg/e.py`, `pkg/f.py`, `pkg/g.py` and `tools/h.py` in the
  inventory
- **When:** `build --json` runs
- **Then:** the links held by `pkg/a.py` are exactly seven `certain` `import`
  links, found `exact` to `pkg/b.py`, `pkg/sub/c.py`, `pkg/f.py`, `pkg/g.py`
  and `tools/h.py` and `resolved` to `pkg/d.py` and `pkg/e.py`, each with its
  line
- **And:** `json` yields no link and no record (an import that names no
  inventory file is external), and no load argument's string yields a second,
  `path-literal` link

### Contract: LINK_SHELL_INVOCATION_CERTAIN
- **Given:** `tests/test-x.sh` holding `python3 -B "$ROOT/tools/x.py"`,
  `bash tests/helpers/plant.sh`, `source "$ROOT/tests/lib.sh"`,
  `. ./common.sh` and `python3 -m pkg.mod`, each target in the inventory; and,
  in a plant whose root repository holds `run.sh` and whose nested governed
  repository `Cypress/` holds `Cypress/tools/y.py`, `run.sh` holding
  `python3 Cypress/tools/y.py`
- **When:** `build --json` runs
- **Then:** `tests/test-x.sh` holds one `certain` `invoke` link to each of
  the five targets (`pkg.mod` resolved as a Python module), and `run.sh` holds
  one to `Cypress/tools/y.py`, found by the order of §6 "Resolution"

### Contract: LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE
- **Given:** `tools/t.py` holding `(Path(__file__).resolve().parent /
  "frontmatter.py").read_text()` beside `tools/frontmatter.py` (an anchored
  path that no load call takes), the string
  `"$SEED_ROOT/templates/k/lint.py"` with `templates/k/lint.py` in the
  inventory, and the string `"templates/k/"` with `templates/k/lint.py` and
  `templates/k/a.json` the inventory files under it; and a Markdown file
  outside `docs/graph/` that names `tools/t.py` in backticks. And path joins
  (§6 "Links"), with `tools/u.py`, `tools/v.py` and `src/hooks/h.py` in the
  inventory: `tools/j.py` holding `ROOT / "tools" / "u.py"`,
  `os.path.join(ROOT, "tools", "v.py")` and `ROOT / "templates" / "k" / name`
  over a variable `name`; `tools/w.py` holding
  `(ROOT / "templates" / "k").glob("*.json")`; `tests/j.sh` holding the
  here-document line `TOOL = SEED / "tools" / "u.py"` and the command
  `cp "$SEED"/tools/v.py "$TMP"`; and `src/ext/e.ts` holding
  `path.join(__dirname, "..", "hooks")` and `path.resolve(root, "tools", "u.py")`
- **When:** `build --json` runs
- **Then:** `tools/t.py` holds `maybe` `path-literal` links with reason
  `path-literal` to `tools/frontmatter.py` and `templates/k/lint.py`, and
  `maybe` `path-literal` links with reason `directory` to `templates/k/lint.py`
  and `templates/k/a.json`, each with its line
- **And:** `tools/j.py` and `tests/j.sh` each hold exactly two `maybe`
  `path-literal` links with reason `path-literal`, to `tools/u.py` and
  `tools/v.py`, and `tools/j.py` also the two with reason `directory` to
  `templates/k/lint.py` and `templates/k/a.json` (the literal segments before
  `name`); `tools/w.py` holds those two `directory` links and no `opaque`
  record (a walk whose root is a join that names a directory); `src/ext/e.ts`
  holds one with reason `directory` to `src/hooks/h.py` and one with reason
  `path-literal` to `tools/u.py`; each link's line is the line where its join
  starts
- **And:** the Markdown file holds no link

### Contract: LINK_TS_SPECIFIER_CERTAIN
- **Given:** a `tsconfig.json` holding `//` and `/* */` comments, a trailing
  comma and `"paths": {"@/*": ["./src/*"]}`, and `src/app/x.ts` holding
  `import { a } from "./a"`, `import type { D } from "@/lib/db"`,
  `export * from "../util/u.js"`, `const r = require("./r")`,
  `await import("./lazy")`, an `await import(` that ends its line with the
  specifier `"@/lib/late"` on the next line and `)` on the line after,
  `import "node:fs"` and `import React from "react"`, with `src/app/a.ts`,
  `src/lib/db/index.ts`, `src/util/u.ts`, `src/app/r.js`, `src/app/lazy.tsx`
  and `src/lib/late.ts` in the inventory
- **When:** `build --json` runs
- **Then:** `src/app/x.ts` holds one `certain` `import` link, found
  `resolved`, to each of the six files, and no `opaque` record (the line join
  of §6 "Links")
- **And:** `node:fs` and `react` yield no link and no record (a bare package
  specifier that names no workspace package is external)

### Contract: UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON
- **Given:** source files holding, one each: `import(name)` with a non-literal
  argument; `os.walk(root)` over a variable; a `.py` file that does not parse;
  an alias import under a tsconfig whose `extends` names a file the inventory
  lacks; `import "~/x"` under the paths of the contract above, which map no
  `~`, with no `baseUrl`; `import "./missing"`; `import "@/nope"` under the
  paths of the contract above; `import "./.next/types/routes.d.ts"` where Git
  ignores `.next/`; `import css from "./a.css?raw"`; a Python
  `import app.main` where two inventory files end in `/app/main.py`; and, in
  a file of their own, `import { test } from "bun:test"` and the Python join
  `WORK / "scratch" / name` over a variable `name`, with no `scratch`
  directory in the inventory
- **When:** `build --json` runs
- **Then:** the first five holders are `opaque` records with the reasons
  `dynamic-nonliteral`, `walks-tree`, `unreadable`,
  `alias-config-unavailable` and `unmapped-specifier`; the next four references are `unresolved`
  records with the reasons `relative-no-file`, `alias-no-file`, `generated`
  and `asset`, each with the base path it names; and the ambiguous import is
  two `maybe` links with reason `ambiguous`, one to each candidate
- **And:** none of them is a `certain` link, and the file of their own holds
  no link and no record (a scheme-led specifier is external; a join whose
  literal segments name nothing is no reference)

### Test class

### Contract: TESTS_ARE_THE_PLANTS_TEST_GLOBS
- **Given:** a plant whose `docs/graph/spec-lint.py` sets `TEST_GLOBS =
  ["checks/**/*.*"]` and that holds `checks/c.sh`, `tests/t_test.py` and
  `src/s.py`
- **When:** `build --json` runs
- **Then:** `checks/c.sh` is the one inventory record whose test class is
  `test`, because the plant's `TEST_GLOBS` (the owner fact spec-lint already
  reads) is the one declaration of where tests are

### Contract: PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY
- **Given:** `docs/graph/source-index.json` holding `exclude:
  ["tests/experimental/**"]` and `always_run: ["checks/walk-*.sh"]` and no
  `global_inputs` key, under `TEST_GLOBS = ["tests/**/*.*", "checks/**/*.*"]`,
  and a plant holding `tests/experimental/e.ts`, `checks/walk-tree.sh` and
  `package.json`
- **When:** `affected-tests package.json --json` runs
- **Then:** `tests/experimental/e.ts` is in the inventory with test class
  `code`, `checks/walk-tree.sh` is in `always_run` with reason `declared`, and
  `incomplete` holds a `global-input` record for `package.json`, because a key
  the file sets replaces that key's default and a key it omits keeps it

### Walk

### Contract: WALK_NEAREST_FIRST_ONCE
- **Given:** `a.py` imported by `b.py` and by `c.py`, `b.py` imported by `c.py`
  and invoked by `d.sh` (`python3 b.py`), and `e.py` holding the path literal
  `"a.py"`
- **When:** `impact a.py --json` runs
- **Then:** `dependents` lists `b.py` and `c.py` at depth 1 and `d.sh` at
  depth 2, in that order, each `certain`, with the nearer file it was reached
  from and that link's kind, how it was found and its line (`import a` found
  `resolved` by the Python module search, `python3 b.py` found `exact`, §6
  "Links"), then `e.py` at depth 1, `maybe`, because `certain` rows come first
- **And:** `c.py` appears once, at its nearest depth, and the answer is
  complete (`incomplete` is empty)

### Contract: WALK_CHAIN_IS_ITS_WEAKEST_LINK
- **Given:** `a.py`; `b.py` holding the path literal `"a.py"`; and `c.py`
  importing `b.py`
- **When:** `impact a.py --json` runs
- **Then:** `b.py` is a depth-1 `maybe` row with reason `path-literal` at
  `b.py` and its line, and `c.py` a depth-2 `maybe` row carrying that same
  reason, holder and line
- **And:** no row is `certain`, because a chain is as strong as its weakest
  link

### Contract: WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS
- **Given:** `a.py` imported by `b.py` and named by the path literal `"a.py"`
  in `c.py`, with `d.py` importing `b.py`; `o.py` holding `os.walk(root)` over
  a variable, imported by `p.py`; `q.py` holding `import_module(name)` over a
  variable and itself importing `a.py`; and `z.py`, which no file depends on
- **When:** `impact a.py --json` runs, then `impact z.py --json`
- **Then:** for `a.py`, `dependents` lists `b.py` and `q.py` (depth 1) and
  `d.py` (depth 2), each `certain`, then `c.py` (depth 1), `maybe`; and
  `floor` lists `o.py` at depth 1, `maybe` with reason `walks-tree` at
  `o.py` and its line, then `p.py` at depth 2 carrying that same reason,
  holder and line
- **And:** `q.py` is in `dependents` only, because a file the input part of the
  walk reaches is never a floor row; the `floor` of `z.py` equals the `floor`
  of `a.py` with `q.py` added and `dependents` empty; and the text view prints
  the `dependents` rows, then `FLOOR_LINE`, then the `floor` rows
- **And:** `impact a.py --depth 1` lists the same `floor`, `o.py` and `p.py`,
  and its `incomplete` holds exactly one record, `depth-cap` naming `b.py`
  (whose dependent `d.py` the input part did not reach), because the floor
  part has no depth bound and only a cut in the input part makes an answer
  incomplete

### Contract: WALK_DELETED_INPUT_REACHES_ITS_NAMERS
- **Given:** `src/x.ts` holding `import { v } from "@/lib/gone"` under
  `"paths": {"@/*": ["./src/*"]}`, no `src/lib/gone.ts` in the plant, and a
  test `tests/x.test.ts` importing `src/x.ts`
- **When:** `affected-tests src/lib/gone.ts --json` runs
- **Then:** `tests` lists `tests/x.test.ts` at depth 2, `certain`, via
  `src/lib/gone.ts`, `src/x.ts`, because the stored `alias-no-file` reference
  of `src/x.ts` names the input
- **And:** `incomplete` is empty

### Contract: INPUT_FORMS_RESOLVED
- **Given:** a plant whose nested governed repository `Cypress/` holds
  `Cypress/tools/x.py`, imported by `Cypress/tools/y.py`; and the inputs
  `tools/x.py` (repository-relative), `<plant root>/Cypress/tools/x.py`
  (absolute), `./Cypress/tools/x.py` and `docs/graph/nodes/n.md`
- **When:** `impact <those four> --json` runs
- **Then:** `inputs` lists `Cypress/tools/x.py` and `docs/graph/nodes/n.md`,
  the first with status `walked`, the second with status `not-code`;
  `dependents` lists `Cypress/tools/y.py`; and `incomplete` is empty, because a
  `not-code` input is answered (no code depends on it) and a
  repository-relative input that one governed repository holds is that file

### Contract: WALK_INCOMPLETE_NAMES_REASON_AND_ACTION
- **Given:** one of: an input matching `global_inputs` (§6 default or the
  plant's); an input that no repository holds and no stored reference names; a
  repository-relative input that two governed repositories hold; a chain of
  five files queried with `--depth 3`; a plant config the tool refused; no
  `git` on PATH; and, for `affected-tests` only, a `TEST_GLOBS` that is absent
  or matches no inventory file
- **When:** each query that §6 "Incomplete" lists for that reason runs on it
- **Then:** `incomplete` holds one record whose reason is the one §6
  "Incomplete" assigns (`global-input`, `input-not-found`, `ambiguous-input`,
  `depth-cap`, `config-refused`, `git-unavailable`, `no-test-declaration`,
  `no-test-files`), naming the subject §6 "Incomplete" gives that reason; the rows the walk did reach are still
  listed; and the text view ends with that query's action line (`impact`
  "check by hand", `affected-tests` "run the full suite", `anchors` "review by
  hand")
- **And:** the depth-cap record names the file at depth 3 whose dependent the
  input part did not reach, and the same chain with `--depth 5` is complete

### Contract: INPUT_IN_AN_UNREAD_LANGUAGE_IS_INCOMPLETE
- **Given:** a plant holding `svc/store.go`, `svc/handler.go` that imports its
  package, a Go test beside them, and two Python files, `tools/b.py`
  importing `tools/a.py`
- **When:** `impact svc/store.go --json` and `affected-tests svc/store.go
  --json` run, then `impact tools/a.py --json`
- **Then:** each Go answer holds one `language-not-read` record naming
  `svc/store.go`, whose detail names the language (`go`), and its text view
  ends with the query's action line: the tool inventories a file of a
  language in `UNREAD_LANGUAGES` and reads none of its links, so an empty list
  of dependents is not an answer
- **And:** the Python answer holds no `language-not-read` record

### Contract: ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS
- **Given:** a plant whose one governed repository holds `a.py`, and 41
  inputs that no repository holds and no stored reference names,
  `gone/f01.py` to `gone/f41.py`, so `incomplete` holds 41 `input-not-found`
  records (`TEXT_MAX_ROWS` + 1)
- **When:** `impact gone/f01.py ... gone/f41.py` runs, then the same with
  `--all`, then with `--json`
- **Then:** the text view's closing `ACTION_LINE` names inside its
  parentheses the first `TEXT_MAX_ROWS` records, `input-not-found:
  gone/f01.py` to `input-not-found: gone/f40.py`, then `ACTION_MORE` with
  `{k}` 1, so the line is cut where the record list above it is cut
- **And:** with `--all` the line names all 41 records and no `ACTION_MORE`;
  `--json`'s `incomplete` holds all 41 records, with `--all` or without
- **And:** the `build` `ACTION_LINE` keeps `{n}` the count of every record
  when its `{reasons}` is cut, so a plant with more setup items than
  `TEXT_MAX_ROWS` is told their whole count

### Affected tests

### Contract: AFFECTED_TESTS_ARE_THE_WALK_FILTERED
- **Given:** `lib.py` imported by `tool.py`, invoked by the test `tests/t.sh`;
  the test `tests/lint.py` importing `lib.py`, itself invoked by the test
  `tests/test-lint.sh`; the test `tests/u_test.py` named as an input beside
  `lib.py`; the test `tests/p_test.py` holding the path literal `"lib.py"`
- **When:** `affected-tests lib.py tests/u_test.py --json` runs
- **Then:** `tests` lists `tests/u_test.py` at depth 0, `tests/lint.py` at
  depth 1, `tests/t.sh` and `tests/test-lint.sh` at depth 2, each `certain`
  with its `via` path from an input, then `tests/p_test.py` at depth 1,
  `maybe`, and no non-test file
- **And:** the text view ends with the recommendation line of §6, never a
  claim that only these tests are affected

### Contract: AFFECTED_ALWAYS_RUN_LISTED_APART
- **Given:** a shell test with no link to any `code` file, a test matched by
  the plant's `always_run`, a test holding a `dynamic-nonliteral` reference
  and no other link, a JSON fixture and a Markdown fixture in the test class,
  and an input that no link of the first two reaches
- **When:** `affected-tests <input> --json` runs
- **Then:** the first two tests are in `always_run` with the reasons
  `no-code-edge` and `declared`, the opaque test is in `floor` as a depth-1
  `maybe` row with reason `dynamic-nonliteral`, and neither fixture is in any
  list, because `no-code-edge` takes only files of a link-bearing language
- **And:** a test that is both reached and declared is in `tests` only

### Contract: TEST_REACHING_CODE_OVER_HTTP_IS_INCOMPLETE
- **Given:** a TypeScript plant whose `src/server.ts` imports
  `src/routes/posts.ts`, a unit test importing `src/server.ts`, and an
  end-to-end test that imports only a test helper and fetches
  `http://localhost:3000/api/posts`
- **When:** `affected-tests src/routes/posts.ts --json` runs, and `build
  --json`
- **Then:** `tests` lists the unit test; `incomplete` holds one
  `reached-over-http` record naming the end-to-end test, its detail the URL
  as written; the end-to-end test is a `floor` row, never an `always_run`
  `no-code-edge` row; and the text view ends with "run the full suite"
- **And:** the build lists the end-to-end test as `opaque` with reason
  `reached-over-http`: what a started application serves is not named in the
  test's text, so no list of the answer may read as the tests that reach the
  input

### Stack readers

Fixtures are synthetic Git plants whose files are invented; the tool reads
each as a stack reader (§6 "Stack readers") and a reference that names no
inventory file records nothing.

### Contract: JAVA_IMPORTS_AND_SAME_PACKAGE_REFERENCES_ARE_LINKS
- **Given:** a plant of `.java` files under `src/main/java` and
  `src/test/java`: a type imported from a package in the inventory, a static
  import of a member, a wildcard import of a package with a subpackage, a type
  that two files of different modules both end in, a JDK and a library import,
  a type a body names that is a file of its own package, and a name that
  appears only in a `//` comment, a `/* */` comment (one never closed), a
  string literal, a char literal and a text block holding an escaped `"""`
- **When:** `build --json` runs, then `affected-tests` over the imported type
  at the default depth and at `--depth 1`
- **Then:** each in-inventory type import is a `certain` `resolved` link on the
  import's line, from any source root; the static import links the class file;
  the ambiguous import is a `maybe` `ambiguous` link to each candidate; the
  wildcard import is a `maybe` `directory` link to each file directly in the
  package, none in its subpackage; a same-package name is a `maybe`
  `same-package` link; the JDK and library imports make no link and no
  `unresolved` record; a name in a comment, a string, a char literal or a text
  block makes no link and the code after it is still read, an unclosed comment
  blanks to the end of the file without an `opaque` record; and the answer
  lists the Java test that imports the type, the one in its package, and the
  one reached through a dependent only within the depth

### Contract: SYMBOLS_READ_JAVA_TYPES_AND_SQL_CREATE_STATEMENTS_AS_MAYBE
- **Given:** a Java file with a class holding a nested class and a nested enum,
  an interface, a record and an annotation type, and SQL migrations holding
  `CREATE SCHEMA`, `FUNCTION` (also `OR REPLACE`), `CONSTRAINT TRIGGER`,
  `TABLE`, `UNIQUE INDEX` and `TRIGGER` statements
- **When:** `symbols` runs over their names, and `build --json` runs
- **Then:** each Java type is one `maybe` definition found `line-reading`
  (a nested one qualified by its enclosing types), each SQL name one `maybe`
  definition on its statement's line (schema-qualified names whole, a bare
  name also by its last segment), and the SQL file is language `sql` with no
  outbound link

### Contract: THYMELEAF_FRAGMENTS_AND_VIEW_NAMES_ARE_LINKS
- **Given:** `.html` files under `src/main/resources/templates/` whose
  `th:replace`, `th:insert` and `th:include` expressions name fragments of
  other templates (and one of the template itself), a Java file whose strings
  name templates (one with `:: fragment`) and one that names none, and an
  `.html` file under a `templates/` directory outside `resources`
- **When:** `build --json` runs
- **Then:** each named template is a `certain` `exact` `import` link from the
  page, a fragment of the page itself makes no link or record, a Java string
  that names a template is a `maybe` `view-name` link, and the `.html` file
  outside `*/resources/templates/` is language `other` and neither holds nor
  receives such links

### Contract: YAML_AND_COMPOSE_PATHS_ARE_LINKS
- **Given:** a Compose file with `build:` and `build: context:` keys, a
  bind-mounted file and directory, a named volume, an `image:` tag, a
  `configtree:` scalar, a quoted `file:` secret whose name holds ` #`, a
  secret whose host file is not committed and a path inside a comment, and a
  Spring-style file whose `classpath:` scalar names a resources directory
- **When:** `build --json` runs
- **Then:** the context's `Dockerfile` is a `certain` `exact` link, the mounted
  file is `certain` and each file of the mounted directory a `maybe`
  `directory` link, the quoted secret with its ` #` is linked whole, each file
  of the classpath directory is a `maybe` link; the named volume, the image
  tag, the scheme-led scalar, the uncommitted secret, the comment and a
  scalar naming no inventory path make no link and no `unresolved` record

### Contract: CLASSPATH_RESOURCES_NAMED_IN_JAVA_ARE_LINKS
- **Given:** a test-side Java file whose strings name resources (`/a/x.yaml`,
  `db/x.sql`) and a directory by its repository path, resources under
  `src/main/resources` and `src/test/resources`, a test that uses the file, an
  unrelated test, a web class holding the route string `"/orders"` beside an
  `orders` package directory, a YAML fixture, a test template and a Python test
  with no edge to code
- **When:** `build --json` runs, then `affected-tests` over the YAML fixture and
  over a main-side class
- **Then:** each resource name is a `maybe` link to the file under a resources
  root, the directory string a `maybe` `directory` link to its files, the route
  string links nothing beside it; the answer for the fixture lists the test
  that loads it and not the unrelated one; and `always_run` holds the Python
  test as `no-code-edge`, neither the YAML fixture nor the template

### Contract: DOCKERFILE_COPY_SOURCES_ARE_LINKS
- **Given:** a `Dockerfile` with `COPY` sources that are files and
  directories (one directory of more than `DIR_LINK_MAX` files), a
  `COPY --from=<stage>`, a glob, a variable, a URL `ADD` and a destination
- **When:** `build --json` runs
- **Then:** the file source is `certain` `exact`, each file below a directory
  source a `maybe` `directory` link with no `walks-tree` record however many
  there are, and the stage, glob, variable, URL and destination name no file
  and make no record

### Contract: NGINX_INCLUDES_MAP_THROUGH_COMPOSE_MOUNTS
- **Given:** a Compose file mounting `./deploy/nginx/snippets` at
  `/etc/nginx/snippets`, nginx files (`.conf`, `.conf.template`) under
  `deploy/nginx/` one of which includes a file by its container path, and
  includes of an image file, a `conf.d/*.conf` glob and a secrets path
- **When:** `build --json` runs
- **Then:** those files are language `nginx`, the mounted include is a `maybe`
  link to the host file, and the unmapped includes make no link and no record

### Contract: STACK_READERS_LEAVE_THE_EARLIER_LANGUAGES_UNCHANGED
- **Given:** Python, shell and TypeScript files that link one another, a Java
  file, a Kotlin file, an `.html` file outside a templates root and a YAML file
  naming no path
- **When:** `build --json` and `impact` over the Java and over the Kotlin file
  run
- **Then:** the Python, shell and TypeScript links are as without the readers,
  the Java answer holds no `language-not-read` record, the Kotlin answer holds
  one naming `kotlin`, and the `.html` file is `other` and the YAML file `yaml`,
  each with no link

### Anchors

### Contract: ANCHORS_NAME_CITING_PAGES_OR_UNCITED
- **Given:** a node `docs/graph/nodes/n.md` citing `` `src/a.py:12` `` and
  `` `src/a.py#run` ``, a leaf citing `` `../../src/a.py` `` page-relatively,
  a node with `repo: src/a.py`, a node with `repo: src/` and one with
  `repo: src` (`src` a plain folder), a plan, a spec and a decision page
  each citing `` `src/a.py` ``, and a file `lib/b.py` no page cites
- **When:** `anchors src/a.py lib/b.py --json` runs
- **Then:** `src/a.py` lists in `facts` the node (with line 12 and with no
  line) and the leaf as `certain` `backtick` facts, the `repo: src/a.py`
  node as a `certain` `repo` fact and the `repo: src/` and `repo: src` nodes
  as `maybe` `repo` facts found `repo-prefix` (a folder claims, slash or not:
  the kinds are `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS`'s); it counts
  the plan, spec and decision pages in `history` without naming them
- **And:** `lib/b.py` is listed as `uncited`
- **And:** with `--all`, `history` names its three pages

### Contract: ANCHORS_BASENAME_IS_MAYBE_AMBIGUOUS_IS_INCOMPLETE
- **Given:** a node citing the bare name `` `run.py` `` with `a/run.py` the one
  inventory file of that name, and a node citing the bare name `` `lint.py` ``
  with `a/lint.py` and `b/lint.py` in the inventory
- **When:** `anchors a/run.py a/lint.py --json` runs
- **Then:** `a/run.py` lists the first node as a `maybe` fact with reason
  `basename`; `a/lint.py` does not list the second node; and `incomplete`
  holds one `ambiguous-citation` record naming the page, the citation and
  both candidates

### Output

### Contract: OUTPUT_CARRIES_NO_RAW_CONTROL
- **Given:** `a.py` and three tracked Python files that each hold `import a`,
  whose names hold, one each, an ESC character (U+001B), a U+202E right-to-left
  override and the byte 0xFF (not valid UTF-8)
- **When:** `impact a.py` runs, once as text and once with `--json`
- **Then:** the exit is 0 both times, and every byte of the text view is
  printable ASCII or a newline, each of the three characters shown as `?`
- **And:** the `--json` document is ASCII, and its `dependents` list the three
  files, whose paths decode to the names Git reports (0xFF as the
  `surrogateescape` code point U+DCFF), because the text view replaces and the
  JSON view escapes every character outside printable ASCII (§5 Security)

### Integration

### Contract: SOURCE_INDEX_IS_PLACED
- **Given:** a fresh target directory
- **When:** `install.sh all --project-dir <target>` runs
- **Then:** `docs/graph/source-index.py`, `docs/graph/source_paths.py`,
  `docs/graph/plant_walk.py` and `docs/graph/source_readers.py` exist, each
  byte-identical to its seed source in `tools/`
- **And:** `docs/graph/source-index.json` does not exist, because only the
  plant writes its config; the cache is the one the installer's own run of
  the placed tool writes (INSTALL_RUNS_THE_BUILD), never a file the installer
  places
- **And:** `python3 docs/graph/source-index.py build` then exits 0 in the fresh
  plant

### Slice 2

Slice-2 contracts run in the same synthetic plant. A `--history` fixture
commits with Git's author and committer dates fixed, so the order of its
commits is the order the fixture writes them; a `--moved` fixture records the
anchor with the placed `docs/graph/code-anchor.py`.

### Definitions

### Contract: SYMBOLS_PYTHON_DEFINITIONS_CERTAIN
- **Given:** `pkg/a.py` holding `TIMEOUT = 5`, `A, B = 1, 2`,
  `type Alias = int`, `from os import path`, `def run():` whose body holds a
  local `x = 1` and a nested `def inner():`, `async def fetch():`, and
  `class Store:` whose body holds `LIMIT = 3` and `def save(self):`; and
  `docs/graph/tool.py` holding `GRAPH_ONLY = 1`
- **When:** `symbols TIMEOUT A Alias run inner fetch Store LIMIT save Store.save x path GRAPH_ONLY --json` runs
- **Then:** each of the first ten names lists one `certain` definition, found
  `ast`, in `pkg/a.py` with its line, its kind (`variable` for `TIMEOUT`, `A`
  and `LIMIT`; `type` for `Alias`; `function` for `run`, `inner`, `fetch` and
  `save`; `class` for `Store`) and its qualified name (`run.inner`,
  `Store.LIMIT`, `Store.save`); `Store.save` lists the definition `save` lists
- **And:** `x` and `path` list no definition and are `undefined`, because a
  local binding and an import define nothing; `incomplete` is empty
- **And:** `GRAPH_ONLY` lists no definition and is `undefined`, the answer's
  `not_read` is `["docs/graph/", ".cypress/"]`, and the text view of
  `symbols GRAPH_ONLY` prints `UNDEFINED_LINE` naming both, because the
  code-path rule makes those trees not code (§6 "Definitions"): the answer
  states its scope instead of reading as "no such name"

### Contract: SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE
- **Given:** `install.sh` holding `place_file() {`, `function helper {` and
  the comment `# fake() {`; and `src/m.ts` holding `export function a(`,
  `export default class B {`, `export const c =`, `let d =`,
  `export interface E {`, `type F =`, `export enum G {`,
  `export async function h(`, `function i(` whose indented body holds
  `const local =` and `function nested(`, `namespace N {` holding an
  indented `export function ns(`, the comment `// function z() {}` and a
  `/* */` block holding `function y() {}`, every other line at column 0
- **When:** `symbols place_file helper fake a B c d E F G h i ns local nested z y --json` runs
- **Then:** each of `place_file`, `helper`, `a`, `B`, `c`, `d`, `E`, `F`,
  `G`, `h`, `i` and `ns` lists one `maybe` definition found `line-reading`,
  with its line and kind (`function` for `place_file`, `helper`, `a`, `h`,
  `i` and `ns`; `class` for `B`; `variable` for `c` and `d`; `type` for `E`,
  `F` and `G`)
- **And:** `local`, `nested`, `fake`, `z` and `y` are `undefined`, because a
  TS/JS declaration counts at column 0 or after `export`, so a function's
  locals define nothing, and the line reading skips comments as the slice-1
  readers do (§6 "Definitions")

### Contract: SYMBOLS_LIST_EVERY_DEFINITION
- **Given:** `def parse` in `tools/a.py` and in `tests/b.py`, `class Reader:`
  holding `def parse(self):` in `tools/c.py`, and `function parse(` in
  `src/p.ts`
- **When:** `symbols parse --json` runs, then `symbols Reader.parse --json`
- **Then:** `parse` lists four definitions, the three `certain` ones first by
  path, then the `maybe` one, and `incomplete` is empty, because a name
  defined in several places is answered by listing each, never by choosing one
- **And:** `Reader.parse` lists the method alone, because a dotted name
  matches a qualified name whole, and the text view of `symbols parse` prints
  one line per definition in the format of §6 "CLI"

### Contract: SYMBOLS_UNREADABLE_FILE_MAKES_IT_INCOMPLETE
- **Given:** `ok.py` holding `def run():`, `bad.py` holding a syntax error,
  and `big.js` larger than `FILE_MAX_BYTES`
- **When:** `symbols run --json` runs
- **Then:** `run` lists the definition in `ok.py`, and `incomplete` holds one
  `unreadable-file` record naming `bad.py` and one naming `big.js`, because a
  file the index could not read may define the name
- **And:** the text view ends with
  `Incomplete: search by hand (unreadable-file: bad.py, unreadable-file: big.js).`

### History

### Contract: HISTORY_ROWS_ARE_MAYBE_WITH_THEIR_COUNT
- **Given:** a plant whose commits, oldest first, change: `a.py` and
  `tests/t_b.sh`; `a.py`, `tests/t_b.sh` and `c.py`; `a.py` alone; and `a.py`
  with `HISTORY_MAX_FILES` other inventory files, `tests/t_wide.sh` among
  them; no link joins `a.py` to `tests/t_b.sh`, `c.py` or `tests/t_wide.sh`
- **When:** `affected-tests a.py --history --json` runs, then
  `impact a.py --history --json`
- **Then:** the first answer's `history` holds `tests/t_b.sh` at depth 1,
  `maybe`, kind `history`, found `history`, from `a.py`, with `together`
  `{count: 2, of: 3}`; the second's holds `tests/t_b.sh`, then `c.py` with
  `{count: 1, of: 3}`, the higher count first
- **And:** no history row is `certain`, and `tests/t_wide.sh` is in no list,
  because a commit that changes more than `HISTORY_MAX_FILES` inventory files
  is not read: it would pair every file it changed, and `of` does not count it

### Contract: HISTORY_ONLY_ADDS
- **Given:** `a.py` imported by `b.py`; `o.py` holding `os.walk(root)` over a
  variable; and commits that each change `a.py` together with `b.py`, `o.py`
  and `d.py`, where no link joins `d.py` to `a.py`
- **When:** `impact a.py --json` runs, then `impact a.py --history --json`
- **Then:** the second answer equals the first in every key but `history`
  and `cache` (the second query reuses the cache the first wrote), and
  the first holds no `history` key
- **And:** `history` holds `d.py` alone, because a file another list of the
  answer holds (`b.py` in `dependents`, `o.py` in `floor`) is never a history
  row: history adds files and never moves or removes a row

### Contract: HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE
- **Given:** one of: a plant whose root repository is a clone made with
  `git clone --depth 2 file://<origin>` of an origin whose last three
  commits change, oldest first, `a.py` and `tests/t_old.sh`; `a.py` alone;
  `a.py` and `tests/t_new.sh`; and a plant whose root repository has no
  commit and holds an untracked `a.py`
- **When:** `affected-tests a.py --history --json` runs, then
  `affected-tests a.py --json`
- **Then:** with `--history`, `incomplete` holds one record naming the
  repository `.`: `history-shallow` for the clone, whose `history` still
  holds `tests/t_new.sh` with `together` `{count: 1, of: 1}` and holds no
  `tests/t_old.sh`, because the clone's boundary commit (`a.py` alone) has
  no parent it holds, so Git lists every file it holds and the commit is
  not read; and `history-unavailable` for the plant with no commit; the
  text view ends with `Incomplete: run the full suite (...)`
- **And:** without `--history` neither answer holds such a record, because
  history is read only when asked

### Moved list

### Contract: ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS
- **Given:** a plant whose root repository holds `run.sh` and whose nested
  governed repository `Cypress/` holds `Cypress/tools/x.py`, with the anchor
  recorded by `docs/graph/code-anchor.py --record`; then a commit in
  `Cypress/` that changes `tools/x.py`, an uncommitted edit to `run.sh`, and
  a node citing each file
- **When:** `anchors --moved --json` runs, then
  `anchors Cypress/tools/x.py run.sh --json`
- **Then:** the two documents are equal in every key but `cache` (the second
  query reuses the cache the first wrote), and `inputs` lists
  `Cypress/tools/x.py` and `run.sh`, because each repository-relative path
  code-anchor reports is joined to its repository's plant-relative path
- **And:** after `code-anchor.py --record` runs again, `anchors --moved
  --json` lists no input and no file, `incomplete` is empty, and the text view
  prints `MOVED_NONE_LINE`

### Contract: ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE
- **Given:** the plant of the contract above, then one of: no
  `.cypress/anchor.json`; an anchor whose recorded commit for `Cypress/` the
  clone lacks, with `run.sh` edited; no `docs/graph/code-anchor.py`; a placed
  `code-anchor.py` whose `moved_list` returns a pair whose `paths` is a
  string; a placed `code-anchor.py` whose `moved_list` raises its
  `Unrecorded` and which defines no `ANCHOR_NAME`
- **When:** `anchors --moved --json` runs
- **Then:** `incomplete` holds, in turn: `moved-unavailable` naming
  `.cypress/anchor.json`, with code-anchor's not-recorded reason as detail;
  `moved-unverified` naming `Cypress`, with code-anchor's label as detail,
  while `run.sh` is still an input and answered; `moved-unavailable` naming
  `docs/graph/code-anchor.py`; `moved-unavailable` naming
  `docs/graph/code-anchor.py` and no input (a malformed result, never one
  input per character); `moved-unavailable` naming `.cypress/anchor.json`
  (the subject read inside the guard, with that fallback), never a traceback
- **And:** each text view ends with `Incomplete: review by hand (...)`

### Contract: ANCHORS_MOVED_SKIPS_A_NESTED_WORK_TREE
- **Given:** the plant of `ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS`, its anchor
  recorded; then `git worktree add wt/side` run in the plant root, which Git
  then lists as the one untracked directory `wt/side/`, and an uncommitted
  edit to `run.sh`
- **When:** `anchors --moved --json` runs
- **Then:** `inputs` is `run.sh` alone, answered, and `incomplete` holds one
  `repository-unnamed` record naming `wt/side`: a work tree nested in a
  governed repository is not code that moved, and one such entry never
  refuses the rest of the moved list

### One claim rule

### Contract: REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS
- **Given:** a plant (a Git work tree) whose `docs/graph/` holds the seed's
  `graph-lint.py` beside the tool and its siblings; on disk a plain folder
  `src/` holding `src/lib/a.py`, `src/lib/c.py` and `src/b.py`, a file
  `CMakeLists.txt` at the root, and a nested repository `vendor/x` (holding
  `.git`) with `vendor/x/y.py`; nodes, one value each, with `repo:` (path)
  `src/lib/a.py`, `src/lib/`, `src`, `CMakeLists.txt`; (root) `.`,
  `vendor/x`; (outside) `../elsewhere`; (unresolved) `old/lib`, `gone`; and
  (case) `Src`
- **When:** `anchors src/lib/a.py src/lib/c.py src/b.py CMakeLists.txt
  vendor/x/y.py --json` runs, and `graph-lint.py --plan-json` runs once per
  task, each task naming one path: the five inputs, `old/lib/z.py` and
  `SRC/b.py`
- **Then** (path: an existing regular file or a non-empty folder claims,
  slash or not): `anchors` lists for `src/lib/a.py` the `repo: src/lib/a.py`
  node as a `certain` `repo` fact, then the `repo: src/lib/` and `repo: src`
  nodes as `maybe` ones found `repo-prefix`; for `src/lib/c.py` the
  `repo: src/lib/` then the `repo: src` node, `maybe`; for `src/b.py` the
  `repo: src` node, `maybe`; for `CMakeLists.txt` the
  `repo: CMakeLists.txt` node, `certain`; `graph-lint.py` loads by
  `named_path` the `repo: src/lib/a.py`, `repo: src/lib/`, `repo: src` and
  `repo: CMakeLists.txt` node for those four tasks, one each
- **And** (root and outside: a directory holding `.git` claims its directory
  as a folder does; the plant root and a value outside the plant claim
  nothing): `anchors` lists for `vendor/x/y.py` the `repo: vendor/x` node,
  `maybe`, found `repo-prefix`, and its task loads that node by `named_path`;
  none of the three values adds an `incomplete` record
- **And** (unresolved: a value that names nothing on disk is read as before
  the ruling, a value holding a `/` once its leading and trailing `/` are cut
  is a string prefix, one holding none claims nothing): the `old/lib/z.py`
  task loads the `repo: old/lib` node by `named_path`, with no notice for any
  `repo:` value; the `anchors` answer holds one `repo-unresolved` record for
  each of the `old/lib`, `gone` and `Src` nodes, subject the node's page,
  detail `REPO_UNRESOLVED_DETAIL` naming the value (§6 "Incomplete"), and its
  text view ends with the `anchors` `ACTION_LINE`
- **And** (case: the kind is decided on the value as written, matching case
  is the caller's): `repo: Src`, whose case differs from the folder `src`,
  claims nothing in either tool; the `SRC/b.py` task loads the `repo: src`
  node by `named_path`, because the router folds case before it matches and
  `anchors` matches exactly
- **And:** both tools read each value through the helper's one `repo_kind`
  and one `repo_claim` (§6 "Helper"), so they differ only in that case fold

### Surfacing (8.1.2)

The 8.1.2 contracts make the placed tool found by topic, built and ready
after the protocols run, and make what a plant must set before trusting it
visible at install, grow and graft (owner, 2026-10-07: "go do it. update
graft and install/growth"; on the plan's questions: "ACTUALLY BUILD IT. a
user cannot be expected to know that it needs to do things if it executes a
graft/install/growth"). The `build` contracts run in the synthetic plant
above; the skill and install contracts run in a temp install; the
growth-audit contract runs the seed's `tools/growth-audit.py` over such an
install.

### Contract: SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS
- **Given:** a fresh target directory
- **When:** `install.sh claude-code --project-dir <target>` runs, then
  `python3 docs/graph/graph-lint.py --plan-json "<task>"` runs from the target
  once for each task of §6 "Build report" `SKILL_ROUTE_TASKS`, one task per
  query (`impact`, `affected-tests`, `anchors`, `symbols`)
- **Then:** `docs/graph/skills/source-index.md` exists, byte-identical to the
  seed's `skills/source-index/SKILL.md`, its frontmatter `id:
  skill.source-index` and `origin: seed`, and each of the four routes loads
  `skill.source-index`
- **And:** `.claude/skills/source-index/SKILL.md` exists, written by the
  existing skill projection, with no new projection code
- **And:** the installer writes nothing under `docs/graph/tools/` beyond the
  catalog `index.md` it places when missing: the seed skill is the tool's
  seed-owned page, and the plant's `docs/graph/tools/` stays the plant's
  catalog (ADR-0030). A re-install over the target after the plant wrote its
  own `docs/graph/tools/source-index.md` and a row naming it in
  `docs/graph/tools/index.md` leaves both byte-identical, with no backup
  beside either
- **And:** a re-install over a target from which
  `docs/graph/skills/source-index.md` and `.claude/skills/source-index/` were
  removed, as in a plant installed before 8.1.2, places both again: the skill
  reaches an existing plant at its next install or graft, with no hand step
- **And:** each task of §6 "Build report" `SKILL_ROUTE_PHRASINGS` loads
  `skill.source-index` with `how.kind` `phrase`
- **And** (the owner's option (a), plan §12 question 12): with a node
  `repo: src` over an existing folder `src/` added to that install, each
  task of `SKILL_ROUTE_TASKS` and `SKILL_ROUTE_PHRASINGS` that names
  `src/app.py` loads that node with `how.kind` `named_path` and
  `skill.source-index` with `how.kind` `phrase`, and each `symbols` task,
  which names no path, loads `skill.source-index` with `how.kind` `phrase`;
  the router rules are SPEC-0002 `PATH_ROUTE_ADDS_SEED_SKILL_PHRASES`,
  `PATH_OR_IDENTIFIER_DOES_NOT_BREAK_A_PHRASE` and
  `PATH_OR_IDENTIFIER_FILLS_A_SLOT_WORD`

### Contract: BUILD_REPORTS_ITS_TIME_AND_COUNTS
- **Given:** the plant of BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY
- **When:** `build` runs, then `build --json`
- **Then:** the text view prints the cache line, the count line, then
  `BUILD_TIME_LINE` with the seconds the build took, and the answer holds
  `seconds`, a non-negative number
- **And:** with no `incomplete` record and no hint, the time line is the last
  line of the text view
- **And:** the cache document holds no time, so
  BUILD_IS_DETERMINISTIC holds as before

### Contract: BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING
- **Given:** a plant (a Git work tree) holding a non-empty folder `src/` and
  three nodes, with `repo: old/lib` (no such folder), `repo: src/a.py,
  src/b.py` (a comma list) and `repo: src`
- **When:** `build --json` runs, then `build`
- **Then:** `incomplete` holds one `repo-unresolved` record for each of the
  first two nodes, subject the node's page and detail
  `REPO_UNRESOLVED_DETAIL` naming the value, and none for the `repo: src`
  node: the reading of every node's `repo:` through the helper's `repo_kind`
  that `anchors` makes (§6 "Citation reading for `anchors`")
- **And:** the text view lists both records after the time line, each
  followed by its `BUILD_FIX` line, and ends with the `build` `ACTION_LINE`;
  the exit code is 0 and the cache is written as for any build, because a
  record about a page says nothing about the code
- **And:** with a nested Git work tree `vendor/lib/` added (its own commit
  holding `x.py`) that no node names, `incomplete` also holds one
  `repository-unnamed` record, subject `vendor/lib`, followed in the text view
  by its `BUILD_FIX` line, and no inventory path lies under `vendor/lib/`;
  with `vendor/lib/` in the root's `.gitignore`, or with a node
  `repo: vendor/lib`, there is no such record
- **And:** with `exclude: ["vendor/lib"]` in the plant config there is no such
  record either, and the pattern is not reported `config-pattern-unmatched`:
  this is the remedy for a tracked gitlink, which `.gitignore` cannot hide

### Contract: BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS
- **Given,** in turn: (a) a plant whose `docs/graph/spec-lint.py` holds no
  `TEST_GLOBS`; (b) a plant whose `TEST_GLOBS = ["checks/**/*.*"]` matches no
  file; (c) a plant whose `TEST_GLOBS = ["tests/**/*.*"]`, holding
  `tests/t_test.py`, and outside that class `src/lib/test_a.py`,
  `web/a.spec.ts` and `src/b.py`; each plant holds `src/lib/test_a.py`
- **When:** `build --json` runs
- **Then:** (a) `incomplete` holds the `no-test-declaration` record and
  `hints` is empty; (b) `incomplete` holds the `no-test-files` record and
  `hints` one `tests-outside-class` hint naming `src/lib/test_a.py`; (c)
  `incomplete` is empty and `hints` holds one `tests-outside-class` hint,
  subject `docs/graph/spec-lint.py`, count 2, paths `src/lib/test_a.py` and
  `web/a.spec.ts`: the files named like a test (§6 "Build report"
  `TEST_NAME_PATTERNS`) whose test class is `code`
- **And:** (c)'s text view prints the hint's `HINT_LINE` after the time line
  and has no `ACTION_LINE`, because a hint is advice about the plant's
  declaration, never a gap in the answer
- **And:** a test-named file that the config's `exclude` takes out of the
  class is not counted: the owner put it there

### Contract: BUILD_HINTS_EXCLUDE_FOR_NON_TEST_FILES
- **Given:** a plant whose `TEST_GLOBS = ["tests/**/*.*"]`, holding
  `tests/t_test.py`, `tests/fixtures/data.json` and `tests/helpers/util.py`,
  in turn with no `docs/graph/source-index.json`, with one holding
  `{"exclude": []}`, and with one holding an unknown key
- **When:** `build --json` runs
- **Then:** with no config, `hints` holds one `class-holds-non-tests` hint,
  subject `docs/graph/source-index.json`, count 2, paths
  `tests/fixtures/data.json` and `tests/helpers/util.py`: the files of the
  test class not named like a test
- **And:** with `exclude` set, even to `[]`, no such hint: the owner has
  decided the class
- **And:** with the refused config, `incomplete` holds `config-refused` and no
  such hint, because the file's `exclude` is unknown

### Contract: BUILD_RECORDS_NAME_THEIR_FIX
- **Given,** in turn: (a) a plant that is not a Git work tree and whose nodes
  name no repository; (b) the plant of BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS
  (a); (c) that plant with a `docs/graph/source-index.json` holding an unknown
  key
- **When:** `build` runs
- **Then:** each `incomplete` record line is followed at once by one line,
  `  fix: ` and the record reason's `BUILD_FIX` text (§6 "Build report"): (a)
  the `no-repository` fix, (b) the `no-test-declaration` fix, (c) the
  `config-refused` fix; the exit code is 0
- **And:** the queries print no fix line: a query's records keep their
  `ACTION_LINE`, and the fix is setup advice that only the build report
  carries
- **And:** `build --json` is unchanged by the fix lines: the text is a view
  of the record's reason, and the reason is already in the answer

### Contract: BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING
- **Given:** a plant whose `TEST_GLOBS = ["tests/**/*.*"]`, holding
  `tests/t_test.py` and `src/a.py`, and a `docs/graph/source-index.json`
  holding `{"exclude": [], "always_run": ["tests/t_test.py",
  "tests/smoek/**"], "global_inputs": ["package.json"]}`
- **When:** `build --json` runs, then `build`
- **Then:** `hints` holds one `config-pattern-unmatched` hint, subject
  `docs/graph/source-index.json`, count 2, `patterns`
  `always_run: tests/smoek/**` and `global_inputs: package.json`: each
  pattern the file sets that matches no inventory path by the helper's
  `path_matches`, in the file's key order and then its list order
- **And:** the text view prints the hint's `HINT_LINE`, then at once its
  `HINT_FIX` line, `  fix: ` and the text; there is no `ACTION_LINE`, the
  exit code is 0, `incomplete` is empty and the cache is written
- **And:** a default pattern is never counted: with no
  `docs/graph/source-index.json`, or one that sets no `global_inputs`, the
  default `global_inputs` list, most of which names files a plant lacks,
  gives no such hint; with the file refused (`config-refused`) there is no
  such hint

### Contract: KERNEL_NAMES_THE_SOURCE_INDEX
- **Test file:** `tests/seed-lint.py` (two rows of its `TEXT_RULES`)
- **Given:** the seed's `core/AGENTS.md`
- **When:** seed-lint runs on the real tree
- **Then:** it fails, naming `core/AGENTS.md §5`, when the text from the
  `## 5. ` heading to the next `## ` heading does not hold the literal
  `docs/graph/source-index.py` or the literal `skill.source-index`, and it
  fails, as it does today, when the file is larger than `KERNEL_BUDGET`
- **And:** on the shipped tree it reports nothing. The plant copies of the
  kernel follow the seed's file by the placement SPEC-0001 holds
  (`ONE_KERNEL_BODY`, `PRISTINE_PRIOR_KERNEL_IS_NOT_MIGRATION`,
  `BACKUP_BEFORE_REPLACE`), with no new placement

### Contract: INSTALL_RUNS_THE_BUILD
- **Given:** a Git work tree holding `src/a.py` and a commit, never installed
- **When:** `install.sh claude-code --project-dir <target>` runs, then `impact
  src/a.py` runs from the target
- **Then:** after the stamp line and before the `NEXT STEP` notices and the
  closing banner, the install's output holds `INSTALL_BUILD_HEAD`, then each
  line `python3 docs/graph/source-index.py build` prints when run from the
  target, indented two spaces in the installer's log form, the cache line
  `Cache: built` and the time line among them; the query's cache status is
  `reused`
- **And:** the install exits 0 and writes no `docs/graph/source-index.json`
- **And:** over a target with no governed repository (a fresh directory),
  the report holds the `no-repository` record and its fix line, nothing is
  written under `.cypress/source-index/`, and the install exits 0
- **And:** the run imports no module the target holds: with
  `docs/graph/fnmatch.py` and `docs/graph/json.py` committed in the target,
  each writing a marker file when imported, no marker exists after the
  install and the report's lines are printed (§5 Security, the isolated run)
- **And:** a `repo:` value holding a terminal control sequence is shown with
  `?` in the printed report, and the install's output holds no byte 0x1b
- **And:** a build whose stdout is not UTF-8 (the bytes `\xff\xfe`, exit 0)
  neither stops the install nor changes its exit code: it exits 0 and
  prints the closing banner
- **And:** `install.sh claude-code --check`, `--expertise propose`, and a run
  refused before it writes print no `INSTALL_BUILD_HEAD` and run no build:
  each writes nothing, as SPEC-0001 holds

### Contract: GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT
- **Given:** a plant installed from the seed, a coverage record written by
  `growth-audit.py --plan`, and one node with `repo: old/lib` (no such
  folder)
- **When:** `python3 tools/growth-audit.py <plant> <seed>` runs (the lint)
- **Then:** after its verdicts it prints `GROWTH_REPORT_HEAD`, then each line
  the seed's `tools/source-index.py build` prints when run from the plant
  root, indented two spaces, the `repo-unresolved` record among them
- **And:** its exit code is the one its verdicts set, findings in the report
  or not, and `VERDICTS` is unchanged: the report is advice, never a verdict
- **And:** `--json` carries the same lines in `source_index_report`, a list of
  strings, and `--plan` and `--agents` run no build

## 5. Non-functional requirements

- **Performance:** a full build over a repository of 5,000 inventoried files
  finishes within 5 s and 64 MB peak RSS on the owner's development machine.
  Evidence (the gap scouts' throwaway builds, 2026-10-07): 0.15 s and 15 MB
  RSS on a TypeScript web plant; 3.8 s on a 4,865-file llama.cpp tree, with import extraction
  only. A query that reuses the cache answers within 1 s on the seed-sized
  plant. Measured once at verify, not gated (grill §10); the 2026-10-07
  measurement, every rule on: 0.67 s and 47 MB on a plant governing a seed
  clone (914 files), 0.66 s and 31 MB on the TypeScript plant (397), 3.19 s and 52 MB on a
  4,320-file llama.cpp clone; a cached query 0.10 s on the seed plant. The
  5,000-file figure, about 3.7 s and 55 MB, is inferred by linear scale.
  Slice 2, each measured once at verify (grill §10, increment 22): the build,
  definitions included, keeps the budgets above; a cached `symbols` query
  answers within 1 s on the seed-sized plant; `--history` adds at most 1 s
  there (one `git log` of at most `HISTORY_COMMITS` commits per repository
  holding an input); `graph-lint.py`'s load of the helper adds no measurable
  time to a `--plan` run, which the route hook makes on every prompt.
  Slice-2 measurement (grill §10, increment 22, spawn `measure-slice2`, seed
  `c456299`, Python 3.14): every time budget held (llama.cpp build 3.65 s,
  cached `symbols` 0.10 s on the seed plant, `--history` +0.01 s); peak RSS
  did not: 70 MB on the 4,320-file llama.cpp clone (M2-1). The cause,
  measured by `architect-slice2-m2` on the same clone: a cold build peaks at
  59 MB on 3.14 and 81 MB on 3.11, and a forced `build` over a usable cache at
  72 MB and 93 MB. Two holders, neither the definitions: the cache written
  with `indent` (on 3.11 Python's pure-Python encoder holds every chunk; the
  extract itself peaks at 42 MB on both), and `build` keeping the parsed old
  cache alive across the derive. The budget stays 64 MB, and the build must
  meet it on every supported Python by two reductions: the cache is written
  compact (§6 "Cache document"; the same extract then peaks at 44 MB on 3.14
  and 45 MB on 3.11), and `build` keeps no parsed cache while it derives (it
  needs only whether a cache existed, for the status `rebuilt`). File texts
  are already read one at a time and dropped; no streaming is needed. The
  5,000-file figure after the reductions is inferred at about 60 MB.
- **Cache bound (8.1.2):** `CACHE_MAX_BYTES` is 196 MiB (owner, 2026-10-07;
  64 MiB before). A query that reuses a cache reads the whole document and
  parses it in memory, so the bound is also the bound on that read.
  Measured once for 8.1.2 (plan increment 10, `tester-verify-8.1.2`, not
  gated) on a synthetic plant of 100,551 Python files (800,094 certain
  links, 700,000 definitions): its `index.json` is 201,905,735 bytes (98 %
  of the bound), `build` takes 31.0 s at 1,145,152 KB peak RSS, and a cached
  `impact` query takes 2.6 s at 1,336,296 KB peak RSS, about 6.6 times the
  cache size (`affected-tests` 2.8 s, 1,336,304 KB). The file count that
  fills the bound is therefore about 100,000 at this link density, not the
  200,000 the linear scale from the smaller caches inferred.
- **Kernel line (8.1.2):** the kernel's one line naming the tool stays inside
  `KERNEL_BUDGET` (`tests/seed-lint.py`, recorded in `tests/ratchets.json`),
  which the owner raised by 200 bytes for it on 2026-10-07; the eager-surface
  figures seed-lint holds in `README.md` and the host matrix move with the
  kernel's bytes and are set at the release's one documentation pass.
- **Security:** read-only over the repositories: the tool parses Python with
  `ast` and never imports, executes or `exec`s repository code; it reads a
  symlink as its link text, never its target; Git runs through the helper's
  one boundary (locator variables dropped, optional locks and fsmonitor off,
  no lazy fetch, a timeout per call). It writes only under
  `.cypress/source-index/`, relative to a descriptor opened without following
  a symlink, through an exclusive temp file and an atomic replace, and never
  creates `.cypress/`. The cache is untrusted input: a document that breaks
  the §6 shape is rebuilt, never trusted. The text view replaces every
  character outside printable ASCII and the path alphabet with `?`, so a path
  cannot inject terminal control sequences into a hook or brief.
  Added by `security` (2026-10-07), each tied to a §7 row:
  - Paths are text. A path from repository content (an import, invoke or
    path literal, a tsconfig `paths`, `baseUrl` or `extends` entry), from an
    input, a page citation or the cache is normalized lexically and matched
    against the inventory; `..` past a root makes it `outside-repository` or
    `outside-plant`. The tool never opens, stats or hands to Git a path built
    from such text, so none of them can make it read outside the governed
    repositories.
  - Reads are bounded. The tool reads only inventory files, `docs/graph/`
    pages, the plant config and `spec-lint.py`, each opened with
    `O_NOFOLLOW | O_NONBLOCK` and read only when `fstat` shows a regular file
    whose real path lies inside its repository (`FILE_NOT_REGULAR`). A
    link-bearing file above `FILE_MAX_BYTES` is not parsed, and every parse of
    untrusted bytes (`ast`, the JSONC reader, `json`, `ast.literal_eval`)
    treats `RecursionError`, `MemoryError` and `ValueError` as a named
    failure, never a crash (`INPUT_EXHAUSTS_A_PARSER`). Every extraction
    regex runs on one line at a time, or on one TS/JS line joined with at
    most `JOIN_MAX` following lines (§6 "Links"), and has no nested or
    overlapping quantifier, so its time is linear in the text it reads. Links stay linear in the
    references (`DIRECTORY_LITERAL_TOO_WIDE`); a tsconfig `extends` chain is
    bounded (`TSCONFIG_EXTENDS_CYCLE`).
  - Git gets no path in argv from file content. Paths go through
    `--stdin -z`, each written as `./<path>` so none reads as pathspec magic,
    or after `--`; a Git exit code that
    is an answer (`check-ignore` exits 1 when nothing is ignored) is not a
    failure (`GIT_PATH_ARGUMENT`). Git output is read with `-z` and decoded
    with `surrogateescape`.
  - The cache directory is created by `mkdir` relative to the `.cypress/`
    descriptor (`mkdir` joins the descriptor-relative calls the platform must
    offer) and opened `O_NOFOLLOW | O_DIRECTORY`; the inner `.gitignore` is
    written before `index.json` (`CACHE_IGNORE_ALTERED`).
  - The cache shape check covers content as well as form: every path a clean
    relative path with no NUL, every link and record endpoint an inventory
    path, every enum one §6 lists, and the file at most `CACHE_MAX_BYTES`.
    Whoever can write `.cypress/` can already change the code, so a forged
    cache that passes is an observation, not a finding; the cache is still
    never a path source.
  - Output carries no raw control. The `?` replacement covers every string
    the text view takes from repository content (paths, references,
    citation text, every record's `detail`, code-anchor's labels and reasons
    included), and `--json` is written with
    `ensure_ascii`, so neither view emits a raw control, bidi-override or
    lone-surrogate character (`NON_UTF8_PATH`).
  - No file content is echoed. A record's `reference` holds the specifier or
    the script argument only, never the rest of its line, so a token beside a
    reference (`--token "$T"`, a key in the same string list) never reaches
    the cache or an answer.
  - The answer is a recommendation over cooperative code. An author who
    wants to hide a link can (`getattr(importlib, "import_" + "module")`),
    so no gate may read a file's absence from `dependents` or `tests` as
    proof that it is unaffected.
  - The installer and `growth-audit.py` run the tool in isolated mode
    (`python3 -I -B`), so the only code they run is the seed's own: no file
    a plant holds in `docs/graph/` (or in the working directory) is imported
    in place of a standard module, and no bytecode is written beside the
    placed files. They print the build's stdout only when it exits 0, never
    its stderr, so a traceback that carries a path or a `repo:` value never
    reaches the install's output (8.1.2, `security-8.1.2` S1 and S2).
  Slice 2, held to the rules above:
  - A definition name is repository content: cut to `LITERAL_MAX`, shown
    with `?` in the text view and escaped in `--json`; a `symbols` input
    that `NAME_RE` does not match whole (`re.fullmatch`) is `USAGE_REFUSED`
    before anything is read. The text view shows an input name through the
    same `?` replacement. The definition reader walks statement bodies with
    an explicit stack and never descends into expressions, so a deep
    expression `ast` parses cannot exhaust it (§6 "Definitions").
  - History reads Git through the helper's one boundary: `git log` with
    `--no-merges`, `--no-renames`, `--no-show-signature`, `--no-color`,
    `-n HISTORY_COMMITS`, `--name-only -z`, a commit marker no Git path can
    equal and no path in argv, so no user or repository setting
    (`diff.renames`, `log.showSignature`, `color.ui`) changes what it reads;
    its output is decoded with `surrogateescape`; each path it names is text
    matched against the inventory, never opened. A `git log` that fails or
    passes `GIT_TIMEOUT` is `history-unavailable`, never a crash. Its output
    is buffered whole before the bulk-commit rule, so memory is bounded by
    `HISTORY_COMMITS` and `GIT_TIMEOUT` only (accepted).
  - `anchors --moved` loads `code-anchor.py` from beside the tool by file
    path, the seed's own placed tool, as the siblings are loaded; the load
    and the call run inside one guard (§6 "Moved list"), so no failure of
    code-anchor crashes the query; its moved list is data, each path joined
    to its repository and held to the helper's `relative` predicate before
    it becomes an input.
  - `graph-lint.py` loads the helper by file path from beside itself, as it
    loads `frontmatter.py`, with `sys.dont_write_bytecode` set first, so a
    routed prompt writes no `__pycache__` into `docs/graph/`; loading the
    helper runs no Git call and reads no file but `frontmatter.py`; its
    `repo_kind` stats each distinct `repo:` value once per run, opens no file
    (only a directory, read-only, for its one entry), runs no Git, writes
    nothing and expands no `~`, `$VAR` or glob; a value's only effect beyond a
    claim is slice 1's: a `root` value inside the resolved plant adds that
    repository to `governed_repositories`, where `build` runs Git through the
    helper's one boundary (§6 "Helper"); and its `repo_claim` and
    `path_matches` are string functions that open nothing.

- **Privacy:** the cache holds paths, hashes, link targets, reason codes and
  the names of definitions (identifiers), never a value or other file
  content: `TOKEN = "..."` stores the name `TOKEN` and its line, never the
  string. History is read per query and never stored.
- **Reliability:** every query and `build` exits 0 with an answer, including
  when Git is absent (`USAGE_REFUSED` excepted); a failed write leaves the old
  cache whole; a full rebuild is the oracle, so no incremental update exists.
- **Cost:** no model call. The text view lists at most `TEXT_MAX_ROWS` rows
  per list and counts the rest on a more-line, and its closing `ACTION_LINE`
  names at most `TEXT_MAX_ROWS` records; `--all` lifts both caps; `--json`
  lists every row.
- **Compatibility:** stdlib Python at the seed's floor (SPEC-0005 §5, its
  one home), and Git; no third-party package, no `sqlite3`, no
  tree-sitter. A platform without descriptor-relative file calls gets
  answers and no cache, never a path-string fallback.

Cross-link: the seed's operating constraints are grill §4 of
`docs/plans/grill-8.1.0-source-index.md`.

## 6. Data shapes

`tools/source-index.py` is the one home of every constant below except those
marked "helper", whose home is `tools/source_paths.py`.

```yaml
constants:
  INDEX_SCHEMA: "cypress.source-index/2"      # cache document; /2 adds `symbols` (slice 2)
  ANSWER_SCHEMA: "cypress.source-index.answer/1"   # slice 2 adds a query and keys, removes none
  DEFAULT_DEPTH: 3
  MAX_DEPTH: 5
  TEXT_MAX_ROWS: 40              # rows per list in the text view; --all lifts it
  LITERAL_MAX: 255               # longest string read as a path literal
  JOIN_MAX: 3                    # most following lines a TS/JS line ending in an open call takes (§6 "Links")
  FILE_MAX_BYTES: 1048576        # 1 MiB; a larger link-bearing file is not parsed (INPUT_EXHAUSTS_A_PARSER)
  DIR_LINK_MAX: 200              # most inventory files one directory literal links (DIRECTORY_LITERAL_TOO_WIDE)
  EXTENDS_MAX: 16                # longest tsconfig `extends` chain (TSCONFIG_EXTENDS_CYCLE)
  CACHE_MAX_BYTES: 205520896     # 196 MiB (8.1.2; 64 MiB before); a larger index.json is neither read nor written
  HISTORY_COMMITS: 500           # most recent non-merge commits --history reads per repository
  HISTORY_MAX_FILES: 40          # a commit changing more inventory files is not read (HISTORY_BULK_COMMIT)
  NAME_RE: '[A-Za-z_$][A-Za-z0-9_$-]*(\.[A-Za-z_$][A-Za-z0-9_$-]*)*'   # a `symbols` input, matched whole (re.fullmatch); else USAGE_REFUSED
  CODE_ANCHOR: "code-anchor.py"  # loaded by file path beside the tool by `anchors --moved` alone; no SIBLING, it shapes no index
  CACHE_DIR: ".cypress/source-index"
  CACHE_NAME: "index.json"
  CACHE_IGNORE: "*\n"            # the inner .gitignore, byte for byte
  CONFIG_PATH: "docs/graph/source-index.json"
  TEST_DECLARATION: "docs/graph/spec-lint.py: TEST_GLOBS"
  SIBLINGS: ["source_paths.py", "plant_walk.py", "frontmatter.py", "source_readers.py"]   # loaded by file path; digested in the key
  TEST_SKIP_DIRS: fallback       # spec-lint's SKIP_DIRS, read from the placed spec-lint.py; this copy only when absent (§6 "Plant test declaration")
  NOT_CODE, NOISE_DIR, NOISE_NAME, GIT_LOCATORS, GIT_TIMEOUT: helper   # moved from code-anchor.py, unchanged
  DIR_FD_CALLS: helper           # moved from code-anchor.py, with `mkdir` added: {open, stat, unlink, rename, mkdir}
  CITATION_RE, MISSING_CITATION, MALFORMED_CITATION: helper             # moved from growth-audit.py, unchanged
  repo_claim, path_matches: helper   # moved from graph-lint.py's tier 2 (slice 2); graph-lint, anchors and the config call them
  repo_kind: helper              # the owner's `repo:` ruling, option D; graph-lint, anchors and governed_repositories call it
  REPO_UNRESOLVED_DETAIL: "repo: {value} names nothing on disk; correct the node's repo:"   # the `repo-unresolved` detail; {value} through the `?` replacement
  TEMP_PREFIX: ".tmp-source-index-"   # the cache's exclusive temp files
  BUILD_TIME_LINE: "Built in {seconds:.2f} s."   # build's text view, after the count line (8.1.2)
  TEST_NAME_PATTERNS, HINT_LINE, HINT_MAX_PATHS, SKILL_ROUTE_TASKS, SKILL_ROUTE_PHRASINGS, BUILD_FIX: see §6 "Build report"   # 8.1.2
  FLOOR_LINE: "Floor: {n} maybe row(s) every input reaches (opaque holders and their dependents):"
  RECOMMEND_LINE: "Recommendation only: the tests above and the always-run set, never only these; verify decides what runs."
  HISTORY_LINE: "History: {n} maybe row(s), files that changed together with an input (--history):"
  MOVED_NONE_LINE: "Moved: no code moved since the code anchor."
  UNDEFINED_LINE: "{name}: no definition (read: Python definitions, shell functions, TS/JS declarations, Java types, SQL CREATE statements; not read: {not_read}, which are not code)"   # {not_read}: NOT_CODE joined by ", "
  ACTION_LINE:                   # the closing text line of an incomplete answer; {reasons}: `<reason>: <subject>` of each record in `incomplete` order, joined by ", ", at most TEXT_MAX_ROWS of them in the text view (then ACTION_MORE; --all lifts the cap)
    build: "Incomplete: {n} setup item(s) above, each with its fix ({reasons})."   # {n}: the count of every `incomplete` record, cut list or not
    impact: "Incomplete: check by hand ({reasons})."
    affected-tests: "Incomplete: run the full suite ({reasons})."
    anchors: "Incomplete: review by hand ({reasons})."
    symbols: "Incomplete: search by hand ({reasons})."
  ACTION_MORE: ", ... {k} more; --all lists every row"   # ends {reasons} when it names TEXT_MAX_ROWS of more records; {k}: the records it leaves out
```

### Helper

`tools/source_paths.py` is a library module with no CLI, loaded by file path
like `frontmatter.py`. It takes from `code-anchor.py` the Git boundary, the
code-path rule, governed repositories, `content_state`, the clean-relative
predicate `relative` and the atomic write, and from `growth-audit.py` the
citation grammar and its one resolution function (§2). The move changes the
interface in the four places below and moves `relative` unchanged (plan
increments 2, 8 and 9); each is proved by
`tests/test-code-anchor.sh` and `tests/test-growth-audit.sh` with no assertion
edited, because no code-anchor or growth-audit message or verdict changes (one
intended exception, a citation with trailing whitespace: §12, 2026-10-07 code review):
- `git(repo, *args, input=None, ok=(0,))` takes optional stdin bytes
  (`DEVNULL` when none) and the exit codes that are answers; any other exit
  raises as today. Code-anchor's calls keep the defaults.
- `content_state(repo, path)` still hashes a symlink's link text (`lstat`,
  `readlink`). Any other path is opened `O_RDONLY | O_NOFOLLOW | O_NONBLOCK`,
  nothing is read unless `fstat` shows a regular file, and the content is
  hashed as a stream under the blob header of the `fstat` size, so a file
  above `FILE_MAX_BYTES` is hashed without being held whole. The hashes equal
  those of today's whole-file read; a failed open, or a read whose length
  differs from that size, is None (cannot be hashed), which code-anchor
  already counts as moved. One hashing path serves both tools.
- The directory opener and the atomic write take the root, the directory
  parts, the target name, the temp prefix and the name a refusal shows as
  parameters. The opener opens each part `O_NOFOLLOW | O_DIRECTORY` relative
  to the one before and, when asked, creates the last with `mkdir`
  (`DIR_FD_CALLS` gains `mkdir`). Code-anchor passes `.cypress`,
  `anchor.json` and `.tmp-anchor-`, so its messages read as today; the tool
  passes `.cypress` then `source-index` (created), `.gitignore` or
  `index.json`, and `TEMP_PREFIX`.
- No helper function reads a module-global root; each takes the root as a
  parameter (code-anchor passes its `ROOT`, `Path.cwd()`).
- `relative(path) -> bool` moves unchanged: true for a clean path inside the
  directory it is relative to. Code-anchor's `anchor_problem` and the tool's
  cache shape check use it. The tool's input normalizer is another function,
  `plant_relative`, in `source-index.py` (§6 "Inputs").

Slice 2 moves graph-lint's tier-2 path rule onto the helper. What a `repo:`
value names on disk decides whether it claims paths (the owner's ruling on
grill §12 question 6, option D), so the rule is two functions, one that stats
and one on strings; `path_matches` moves from `graph-lint.py` unchanged:
- `repo_kind(plant, value) -> (kind, name)`: `kind` is one of `root`, `path`,
  `outside` and `unresolved`, decided on the value as written (case kept); an
  empty value is no value, and every caller skips it, as `repo_values` does.
  The value is joined to `plant` (an absolute value stands as it is). Before
  any system call, the joined value is normalized lexically
  (`posixpath.normpath`); one that then lies outside the plant root, compared
  both as given and resolved, is `outside` with no stat, so a value such as
  `../x`, `/proc/self` or `/net/host/x` makes no file-system call outside the
  plant; only a symlink inside the plant is followed past it. A value inside
  is then resolved, symlinks followed; a target outside the resolved plant is
  `outside`, and `name` is the target's plant-relative POSIX path, `.` for the
  plant root, so `./src/lib`, `src/lib/` and an absolute path to the folder
  are one name. Then, in order: the plant root, or a directory holding `.git`
  (a file or a directory), is `root`; a regular file, or a directory holding
  at least one entry, is `path`; anything else is `unresolved`, with `name`
  the value as written: nothing at the target (a deleted folder, a comma
  list), an empty directory (an uninitialized submodule or a clone not made
  yet, so a missing repository reads as a present one does), another file
  type, and any error the resolution, a stat or the one-entry read raises
  (`OSError`, `ValueError`, `RuntimeError`). It stats, then, for a directory
  without `.git`, reads at most one entry with `os.scandir` (`next(it, None)`
  inside `with`), never `os.listdir`, `Path.iterdir` or a glob, which read the
  whole directory first; it opens no file but that directory and runs no Git.
  On a case-sensitive file system (Linux, the seed's gate) a value whose case
  differs from disk names nothing, so it is `unresolved` and `anchors` reports
  it; a case-insensitive one finds it, and it reads as `path` under the
  value's own case.
- `repo_claim(name, path, kind) -> "exact" | "prefix" | None`: a string
  function that opens nothing. The plant root (`root` named `.`) and
  `outside` claim nothing; a `root` nested in the plant claims its directory
  as a `path` does. `path`
  is `exact` when `path` equals `name`, `prefix` when `path` begins with
  `name` and `/`, else None. `unresolved` keeps graph-lint's reading from
  before the ruling: the value cut of its leading and trailing `/`
  (`str.strip("/")`, nothing else normalized); one that then holds no `/`
  claims nothing, any other is `exact` or `prefix` as for `path`.
- Graph-lint's `_named_paths` calls `repo_kind` once per distinct value as
  written, once per run, with `PLANT`, and lowercases `name` and the path
  before it calls `repo_claim` (as today); it takes the longest `exact` or
  `prefix` claim, a tie keeping node order, and adds no notice for an
  `unresolved` value (it runs on every prompt). `anchors` calls both with
  the plant root and matches case-exact; it lists every claim, `exact` as a
  `certain` fact and `prefix` as a `maybe` one found `repo-prefix`, and each
  node whose value is `unresolved` adds one `repo-unresolved` record to
  every `anchors` answer (§6 "Incomplete").
- `governed_repositories(root)` is built on `repo_kind`: the plant root when
  it holds `.git`, then each distinct `name` of a `root` value other than
  `.`, sorted: the same set for every `root` value inside the plant as
  written; a value lexically outside the plant that resolves inside it
  through a symlinked ancestor is now outside and excluded (D1); a value
  holding a NUL byte is `unresolved` instead of crashing.
- `path_matches(path, pattern) -> bool`: graph-lint's `_path_matches` with its
  `.lower()` left to the caller: a pattern with no `/` matches the last path
  segment; one with `/` drops its leading `**/` and matches the whole path or
  any `*/`-prefixed tail. Graph-lint lowercases both sides, so its expertise
  inference reads as today; the tool's config patterns (`exclude`,
  `always_run`, `global_inputs`) call it case-sensitive (§6 "Plant test
  declaration and config").

`graph-lint.py` sets `sys.dont_write_bytecode` before it loads
`frontmatter.py`, so neither load writes a `__pycache__` into `docs/graph/`.
It loads the helper by file path from beside itself, in the anchored shape it
loads `frontmatter.py` with, lazily: once per run, the first time tier 2
reads a task path, so a lint run and a route that never reaches tier 2 never
load it. Loading the helper runs no Git call and reads no file but
`frontmatter.py`. A helper that is absent, fails to load, or lacks
`repo_kind`, `repo_claim` or `path_matches` (an older copy) raises `HelperUnavailable`
inside tier 2, which the router already catches, as it catches any other
exception there (a call whose signature changed raises `TypeError`): tier 2
claims nothing for that run, the route goes on to the next tier, and the
existing `inference_skipped` notice names the exception (`inference
skipped: HelperUnavailable`), which `--plan` prints and the route hook
passes to the session as a `!` line (SPEC-0003 §6 `notices`; no new notice
code). No second copy of the rule is kept for the fallback. In a plant both sit in
`docs/graph/` (the installer places `source_paths.py` with `place_file` on
every install and graft, and `graph-lint.py` with `place_if_missing`, which
only a graft reconciles, so a plain re-install can pair a newer helper with
an older engine: §7 `HELPER_ABSENT_BESIDE_GRAPH_LINT`); in the seed, `templates/knowledge-graph/source_paths.py`
is a byte-identical copy of `tools/source_paths.py`, held so by
`tests/seed-lint.py` as it holds the copies of `frontmatter.py`. The move is
proved by graph-lint's existing suites passing with no assertion edited and
by `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS`. Two intended changes, both
from the owner's `repo:` ruling (§12, 2026-10-07, option D). In `anchors`:
slice 1 read `repo: src/` as a prefix claim and normalized the value with
`posixpath.normpath`; now the kind decides, so `src/` and `src` over a folder
claim as `maybe` facts, `./src/lib` over a folder claims as `src/lib`, and a
value that names nothing is reported. In graph-lint: a folder or file value
without `/` (`src/` and `CMakeLists.txt` in the llama.cpp plant, `suricata`
in another plant) now claims, and a nested repository named with a
`/` stops claiming (no plant holds one); every other verdict is unchanged.
The seed's suites hold no value that moves: their `repo:` values name
nothing on disk (`billsvc` is never written), so they read as before.

### Inventory record

```yaml
inventory_record:
  path:     { type: string, plant-relative, posix }
  repo:     { type: string, governed repository path, "." for the root }
  hash:     { type: string, git blob sha1 of the content; a symlink hashes its link text;
              "" for a path `content_state` cannot hash (a FIFO, a socket, a failed open) }
  language: { enum: [python, shell, typescript, javascript, json, java, thymeleaf, yaml, sql, dockerfile, nginx, other] }
            # by extension: .py; .sh .bash; .ts .tsx .mts .cts; .js .jsx .mjs .cjs; .json; .java; .yml .yaml; .sql;
            # by place or name (§6 "Stack readers"): thymeleaf, dockerfile, nginx;
            # an extensionless file by its shebang (python*, bash, sh); else other
  test:     { enum: [test, code] }
```
The inventory is the set of paths each governed repository lists in
`git ls-files` plus `git status --untracked-files=all` (ignored files left
out), kept when `source_paths.is_code` holds, and dropped when any directory
on the way is foreign by `plant_walk.is_foreign`. A record's test class is
`test` when a `TEST_GLOBS` pattern matches it and no `exclude` pattern does;
`exclude` changes only the test class, so an excluded file keeps its links.
The `TEST_GLOBS` match uses spec-lint's `test_files` semantics, whose home
stays `templates/knowledge-graph/spec-lint.py`: patterns are `pathlib` globs
from the plant root, and files under a `SKIP_DIRS` directory (today `.git`,
`node_modules`, `.venv`, `venv`, `__pycache__`, `dist`, `build`, `target`,
`.next`) or under the specs directory are never tests. Links are read from
`python`, `shell`, `typescript`, `javascript` and each stack reader's language
(`java`, `thymeleaf`, `yaml`, `dockerfile`, `nginx`; a `sql` file defines names
and links nothing); `json` and `other` files are targets only. A repository whose Git listing fails or times out is
left out of the inventory with a `repository-unreadable` record naming it;
every other repository is inventoried and answers (§7
`REPOSITORY_UNREADABLE`).

### Link, opaque and unresolved records

```yaml
link:                          # the holder depends on the target
  holder: { type: string, inventory path holding the reference }
  target: { type: string, inventory path }
  kind:   { enum: [import, invoke, path-literal] }   # a `directory` link's kind is `path-literal`
  link:   { enum: [certain, maybe] }
  found:  { enum: [exact, resolved,                                   # certain
                   path-literal, directory, ambiguous, workspace-package,
                   same-package, view-name] }  # maybe: the reason (the last two are the Java reader's)
                   # `named` is never stored: it is the walk's step through an unresolved record
  line:   { type: int, 1-based line of the reference in the holder }
opaque:                        # a holder whose reference may name any file
  holder:    { type: string, inventory path }
  line:      { type: int, or null for unreadable }
  reference: { type: string, as written, cut to LITERAL_MAX }
  reason:    { enum: [dynamic-nonliteral, walks-tree, unreadable, alias-config-unavailable,
                          unmapped-specifier, reached-over-http] }
unresolved:                    # an import or invoke reference that names a path no inventory file holds
  holder:    { type: string, inventory path }
  line:      { type: int }
  kind:      { enum: [import, invoke] }
  reference: { type: string, as written, cut to LITERAL_MAX }
  reason:    { enum: [relative-no-file, alias-no-file, outside-repository, generated, asset] }
  base:      { type: string|null, plant-relative path the reference names before probing,
               any `?` query cut; null for outside-repository, so no host path enters the cache }
```
- `import`: Python `import` / `from … import` / `importlib.import_module("<literal>")`
  and a load by file path (below);
  TS/JS `import … from`, side-effect `import`, `export … from`, `require("…")`,
  `import("…")`. Type-only imports and `vi.mock("…")` are ordinary imports.
- Load by file path (Python, read by `ast`): a call whose callee's last name
  is `spec_from_file_location` (its second positional argument or `location=`)
  or `run_path` (its first positional argument or `path_name=`), whose
  argument is an anchored path, written in one of two shapes, exactly:
  - `P(__file__)`, then at most one `.resolve()` or `.absolute()`, then one or
    more `.parent`, then one or more `/ "<literal>"` operands; `P` is the name
    the module binds to `pathlib.Path` (`Path`, `pathlib.Path`, or an
    `import … as` alias such as `_Path`).
  - `os.path.join(D, "<literal>", …)` with every argument after `D` a literal,
    where `D` is `os.path.dirname(…)` nested one or more times around
    `__file__`, `os.path.abspath(__file__)` or `os.path.realpath(__file__)`.
  The seed's tools load their siblings in the first shape
  (`tools/code-anchor.py` 53-54, `tools/corpus-match.py` 53-54,
  `tools/graft-audit.py` 169-170). An anchored path held in a variable, a base
  other than `__file__`, or one that no load call takes is not a load: its
  strings stay `path-literal` references, and a load call whose argument is
  not anchored keeps the rules below. The link's line is the line where the
  argument starts.
- Line join (TS/JS only): a line whose code, comments stripped, ends in an
  open `import(`, `require(`, `vi.mock(`, `path.join(` or `path.resolve(` is read joined with the following
  lines, up to `JOIN_MAX` of them, until one holds the closing `)`; blank lines
  are skipped and not counted. The joined text is read once, as one line at
  the line of the call, and its lines are not read again on their own. A call
  whose argument is still open after `JOIN_MAX` lines is read as written, so a
  non-literal argument stays `dynamic-nonliteral`. Python needs no join (`ast`
  reads the whole file); shell has no such form.
- `invoke`: in a shell file, a word `python3`, `python`, `bash` or `sh` outside
  a comment (a command word or an argument, as in `add_step python3 X`), after
  any `-X` option words, followed by a script argument; `python3 -m <module>`,
  whose module resolves by the Python module rule; and `source X` / `. X`.
  `-c` and `-` arguments are inline code, not links.
- A quoted string that is an `import` specifier or an `invoke` argument is
  read as that reference only, never also as a `path-literal`, so it yields one
  link, or one record, and no second one; a quoted string that is a segment of
  a path join (below) is read as part of that join only.
- `path-literal`: any other quoted string (single, double, or a backtick
  string without `${`) of at most `LITERAL_MAX` characters with no
  whitespace and no `://`, in a Python, shell or TS/JS file. It is a `maybe`
  link with reason `path-literal` to the inventory file it resolves to, or,
  when it holds a `/` and resolves to a directory holding inventory files, a
  `maybe` link with reason `directory` to each of them; both are of kind
  `path-literal`, the one kind a quoted string that is no import or invoke
  takes. A string that resolves
  to nothing is not a reference and yields nothing: no `unresolved` or `opaque`
  record ever comes from a path literal.
  In a shell file, a word that joins quoted and unquoted parts with no space
  between them (`"$SEED"/tools/x.py`) is one string, read whole with its
  quotes removed, in place of its quoted parts. An assignment word
  `NAME=...` is read as the value after its `=`.
- Path join: an expression that builds one path from segments is one path
  literal written in pieces. Its forms:
  - Python (read by `ast`): a chain of the `/` operator, `B / s1 / … / sn`, or
    a call `os.path.join(B, s1, …, sn)`, with at least one `si` a string
    literal; `B` is the leftmost operand.
  - Shell and TS/JS (a line at a time, after the TS/JS line join, which also
    joins a line ending in an open `path.join(` or `path.resolve(`): a call
    written `path.join(`, `path.resolve(` or `os.path.join(`, its first
    argument `B` and the arguments after it, up to its `)`, the segments; and,
    in a shell file only, words joined by `/` words with a quoted string after
    the first word (`SEED / "tools" / "x.py"`, the form a Python
    here-document writes), `B` the first word.
  A segment is a literal when it is a string literal (in shell and TS/JS a
  quoted string; an f-string or template string with an interpolation is not
  one), and `B` also when it is `P("<literal>")`, `P` the name bound to
  `pathlib.Path`. The join is read as the string of its segments joined by
  `/`, each non-literal one written as a variable: `ROOT / "tools" / "x.py"`
  reads `$ROOT/tools/x.py`, `path.join(__dirname, "..", "hooks")` reads
  `$__dirname/../hooks`. That string is resolved by the shell-argument and
  path-literal order of "Resolution", in a TS/JS file too (a join names a file
  path, not a module specifier), and held to the `path-literal` bullet above:
  a `maybe` link with reason `path-literal` or `directory`, at the line where
  the join starts, or nothing. A join with no literal segment is not a
  reference. A `__file__` or `__dirname` base is a variable lead, tried from
  the holder's directory first, so a join anchored there is `maybe`: only a
  load call makes an anchored path `certain` ("Load by file path" reads its
  own argument; a load call whose argument is a join that rule does not take
  reads it by this one). A walk call whose root is a join takes it as the
  literal root of the `walks-tree` rule below.
- `certain` links: found `exact` when a relative import, a load by file path
  or an `invoke` argument names the target as written, relative to the holder
  or the repository root (a `path-literal` is never `certain`, wherever it
  resolves);
  found `resolved` when a lookup rule found it (Python module search, a
  `/`-suffix, extension or index probing, `.js` to `.ts`, tsconfig
  `paths`/`baseUrl`, a target in another governed repository). So `import a`
  beside `a.py` is `resolved` (no relative import: the module search found it)
  and `python3 b.py` beside `b.py` is `exact` (the whole string, from the
  holder's directory); a shell string that hits only after a shorter
  `/`-suffix is cut is `resolved`.
- `maybe` links: `path-literal` and `directory` as above; `ambiguous`, one
  link to each candidate of a Python module that several inventory files end
  in; `workspace-package`, one link to each inventory file under the directory
  of a tracked `package.json` whose `name` the bare TS/JS specifier names
  (TS/JS rule under "Resolution"), when no subpath of it probes to a file.
  A `directory` link goes to every inventory file below the directory, at any
  depth. A link set over `DIR_LINK_MAX` (a directory literal, a walk root or a
  workspace package) is no links and one `opaque` `walks-tree` record whose
  reference is the literal or the specifier (§7 `DIRECTORY_LITERAL_TOO_WIDE`).
- Opaque reasons: `dynamic-nonliteral`, an `import()`, `require()`,
  `import_module`, `spec_from_file_location`, `run_path` or `invoke` whose
  argument is no anchored path and neither is nor holds a literal or path
  join that resolves; `walks-tree`, a call of `os.walk`,
  `os.scandir`, `os.listdir`, `.rglob(`, `.glob(`, `glob.glob`, `readdirSync`
  or `readdir`, or a `find` or `git ls-files` command, whose root argument is
  neither a literal nor a path join, or is one that makes no `directory` link by the
  `path-literal` rule (it holds no `/`, is a glob such as `"tools/*.py"`, is
  `.` or a root, or names no directory of inventory files; a `find` root is
  read with a `/` appended): `glob.glob("tools/*.py")`, `os.walk("tools")`,
  `Path("tools").rglob("*.py")` and `find . -name '*.py'` are each `opaque`
  `walks-tree`, so no walk call is dropped in silence (a literal root that
  makes `directory` links is those links); `unreadable`, a file
  of a link-bearing language that cannot be read, decoded as UTF-8 or parsed
  (`ast` SyntaxError); `alias-config-unavailable`, a non-relative, non-package
  specifier under a tsconfig whose `extends` chain names a file the inventory
  lacks, or that the JSONC reader rejects; `unmapped-specifier`, a TS/JS
  specifier that is not relative, not led by `/`, no npm package name and not
  scheme-led, and that no `paths` pattern, `baseUrl` probe or workspace
  package resolves (`~/x` with no `~` alias, `#internal`): the config that maps it (a
  bundler alias, a package `imports` map) is one the tool does not read, so it
  may name any file. It has no base to probe, so an `unresolved` record could
  never reach an answer through a `named` step; `reached-over-http`, a file of
  the test class whose text holds a loopback URL (`http://localhost`,
  `127.0.0.1`, `0.0.0.0`, `[::1]`), a page navigation (`.goto(`) or a
  `baseURL` (`OVER_HTTP_RE`), its first such line the record: the test drives
  a started application, and what that application serves is named nowhere
  in the test's text.
- Unresolved records come only from `import` and `invoke` references.
  Reasons: `relative-no-file`, a relative specifier, a load by file path or an
  `invoke` path that resolves to no file; `alias-no-file`, a specifier an alias matched
  with no file behind it; `outside-repository`, a target outside every
  governed repository (absolute, or `..` past the plant root); `generated`, a
  target Git ignores (`git check-ignore`); `asset`, a relative or alias
  specifier with a `?` query or a `.css .scss .sass .less .svg .png .jpg .jpeg
  .gif .webp .ico .woff .woff2 .html .md` extension (the extension read after
  the query is cut). The asset's `base` is the path it names with the query
  cut (`"./a.css?raw"` in `src/app/x.ts` is `src/app/a.css`). An asset is
  never probed: when its base is an inventory path it is a `certain` `import`
  link found `exact`, otherwise an `asset` record.
- Git reads: the helper's `git` takes the set of exit codes that are answers
  (`{0}` by default; `{0, 1}` for `check-ignore`, whose exit 1 means nothing
  is ignored) and optional stdin bytes. `generated` is asked of Git once per
  repository with `check-ignore --stdin -z`, after every path outside that
  repository has become `outside-repository`, each path written as `./<path>`
  (`GIT_PATH_ARGUMENT`). A base that a foreign directory (`plant_walk.is_foreign`)
  or a nested work tree no `repo:` governs holds is not asked, because Git
  answers such a path with exit 128 for the whole call; it keeps its other
  reason, so no base can cost the repository its `generated` answers.

**Resolution** (one order, tried top-down; the first hit wins; candidates are
plant-relative inventory paths of any governed repository):
- Python module `a.b`: relative imports from the holder's package; otherwise
  `<holder dir>/a/b.py`, `<holder dir>/a/b/__init__.py`, `<repo>/a/b.py`,
  `<repo>/a/b/__init__.py`; then the inventory files ending in `/a/b.py` or
  `/a/b/__init__.py`: one is `resolved`, several are `ambiguous`, none is
  external. `from a.b import c, d` links the module file it finds AND, at the
  same base, each of `…/a/b/c.py`, `…/a/b/c/__init__.py` (and so for `d`) the
  inventory holds, because an imported name may be a submodule: so
  `from pkg import sub` beside `pkg/__init__.py` and `pkg/sub.py` links both.
  The rule is the same in each branch: relative (`from . import sub` links the
  package's `__init__.py` and `sub.py`), the holder's directory, the
  repository root and the suffix fallback (each candidate's submodule files
  share its `ambiguous` or `resolved`). With no module file, the submodule
  files alone are the links (a namespace package).
- Python load by file path: the holder's directory, one directory up for each
  `.parent` or `dirname` after the first, joined with the literals in order and
  normalized; no probing and no suffix search. A target no inventory file
  holds is an `unresolved` record, `relative-no-file` (`outside-repository`
  past the plant root).
- Shell argument and path literal: holder-directory-relative, then each
  `/`-suffix of the string, longest first, as a path relative to the holder's
  repository and then to the plant root (`$ROOT/tools/x.py` tries
  `$ROOT/tools/x.py`, then `tools/x.py`, then `x.py`). When the string's
  leading segments are variables (`$DIR/lib.sh`, `$(dirname "$0")/lib.sh`,
  `${HERE}/a/b.sh`), each suffix after them is tried first from the holder's
  directory, then from the holder's repository and the plant root, so
  `source "$DIR/lib.sh"` in `tests/t.sh` reaches `tests/lib.sh`; a hit from
  the holder's directory is found `resolved`, never `exact`. When nothing
  resolves, the record's `base` is the suffix after the variables from the
  holder's repository (one base per record; under the other reading a deleted
  file is `input-not-found`, an incomplete answer, never a silent drop). A
  string that is only a variable (`"$x"`, `${x}`), or that holds a variable
  after its leading segments (`$A/x/$B`), is `dynamic-nonliteral` when it is
  an `invoke` argument. Otherwise a string that is only a variable is nothing,
  and one that holds a variable after a named segment reads the segments
  before that variable as a directory literal (`$A/x/$B` reads `$A/x/`;
  `ROOT / "tools" / name` reads `$ROOT/tools/`): its `directory` links, or
  nothing when it names no directory of inventory files, since then no base
  this order tries holds an inventory file below it.
- TS/JS specifier: `./` and `../` from the holder's directory; otherwise the
  nearest `tsconfig.json` or `jsconfig.json` up from the holder inside its
  repository, its `extends` chain followed through relative paths to
  inventory files, child keys over parent keys: each `paths` pattern (one
  `*`), then `baseUrl`. An `extends` entry (a string or a list of strings)
  that is not relative names a package config (`@tsconfig/node20`): it is
  skipped and adds no key, and is not `alias-config-unavailable`. A specifier
  that begins with `/` and that no alias matches is `outside-repository`
  (`base` null). A workspace package is matched by the longest `name` that
  equals the specifier or is followed in it by `/`: for `@acme/ui/button`
  under the package `@acme/ui` in `packages/ui/`, the subpath is probed under
  the package directory by the probe list below (`packages/ui/button.ts`), a
  hit being one `certain` `import` link found `resolved`; with no hit, and for
  the bare `name`, the `maybe` `workspace-package` links. A specifier that is
  a valid npm package name (including `@scope/name` and `node:` names; `~`
  begins no npm name, so `~/x` is read by the alias rules alone and, when an
  alias matches it with no file behind it, is `alias-no-file`), is not
  resolved and names no workspace package is external; so is a scheme-led
  specifier, a letter then letters, digits, `+`, `-` or `.` up to a `:`
  (`node:fs`, `bun:test`, `virtual:pwa`). Any other specifier that no rule
  above resolves or records makes its holder `opaque` `unmapped-specifier`. Each base path is probed as written, then
  with `.ts .tsx .d.ts .js .jsx .mjs .cjs .mts .cts .json`, then as
  `<base>/index` with the same list; a written `.js .jsx .mjs .cjs` also
  probes `.ts .tsx .mts .cts`. In a TS/JS file, a path literal resolves by
  these rules and only when it is relative or alias-prefixed, never as a bare
  name.
- The config reader is JSONC: `//` and `/* */` comments and trailing commas
  are removed outside string literals, so `"@/*"` survives.

### Stack readers

`tools/source_readers.py` holds one reader per stack. `source-index.py`
loads it by file path beside itself (`SIBLINGS`, so its bytes are in the
cache key), hands it the helpers it shares (`joined`, `inside`, `glob_regex`,
`SCHEME_LED`, `LITERAL_MAX`, `DIR_LINK_MAX`) through `bind`, and mixes its
`StackReaders` into the extractor, which calls each reader through the one
dispatch of `run`. A reader records only what names an inventory file, with the
extractor's `link`, `define`, `opaque_at` and `missing`; an unreadable file
makes no link from its content, as in every other language.

- **Java** (`.java`): comments, string, text-block and char literals are
  blanked with every newline kept. `import a.b.C` links the one inventory file
  ending `a/b/C.java` (`resolved`), several (`ambiguous`), a nested type its
  outer file, a static import's member dropped first; `import a.b.*` each
  `.java` file directly in a directory ending in the package path
  (`directory`, over `DIR_LINK_MAX` one `walks-tree` record); an import naming no
  file records nothing. A capitalised name in the body that is not a single-type
  import and names a file of the same package, across source roots, is a
  `same-package` link (the default package is one per directory). A string
  naming a template (`orders/list`, with or without `:: fragment`) under a
  templates root is a `view-name` link, a string read as a path literal unless
  it starts with `/`, and as a classpath resource name.
- **Classpath resources**: a name (`/x/y.yaml`, `db/z.sql`, `classpath:db/m`)
  links the file, or each file of the directory, under each `src/<set>/resources`
  root, `maybe`.
- **Thymeleaf**: an `.html` file under `*/resources/templates/`; each
  `~{name :: frag}` or `~{name}` in a `th:replace`, `th:insert` or `th:include`
  names `<root>/name.html`, `exact` when held, else `unresolved`; `this` names
  none.
- **YAML**: keys tracked by indentation, `#` comments cut outside quotes. In a
  Compose file (`compose*.yml|yaml`, `docker-compose*`): `build:` and
  `build: context:` name `<context>/Dockerfile`, a service `volumes:` item
  `./src:/dst` is a bind mount linked and kept for nginx, a top-level
  `secrets: <name>: file:` names its file. A `classpath:` scalar (comma
  separated) is read as a classpath name; another scheme-led scalar names no
  file; every other scalar is read as a quoted path literal.
- **SQL** (`.sql`): definitions only (above); no outbound link.
- **Dockerfile** (a file named `Dockerfile`): each `COPY` and `ADD` source,
  continuation lines joined, relative to the file's directory: a file
  (`exact`) or each file below a directory (`directory`, never capped); a
  `--from` copy, glob, variable or URL names no file.
- **nginx** (`.conf` and `.conf.template` under an `nginx/` directory): an
  absolute `include` path under a Compose bind mount's container path links the
  mapped host file (a glob, each matching file in its directory), `maybe`.

### Definitions

```yaml
symbol:                        # one definition, read at build with the links (slice 2)
  name:  { type: string, the qualified name within its file, cut to LITERAL_MAX:
           Python joins the enclosing class and function names with "." (`Store.save`,
           `run.inner`); shell and TS/JS hold the declared name alone }
  path:  { type: string, inventory path }
  line:  { type: int, 1-based line of the `def`, `class`, assignment or declaration }
  kind:  { enum: [function, class, variable, type] }
  link:  { enum: [certain, maybe] }
  found: { enum: [ast, line-reading] }   # ast: certain; line-reading: maybe, the reason
```
- Python, read by `ast` from the parse the links already make (`certain`,
  found `ast`): every `def` and `async def` (`function`) and `class`
  (`class`) at any depth; every name an assignment or annotated assignment
  binds, alone or in a tuple or list target, whose nearest enclosing scope is
  the module or a class body, `if`, `try`, `with` and loop blocks included
  (`variable`); a `type X = ...` statement (`type`). An import, a parameter, a
  local binding inside a function, a `global` or `nonlocal` name, an
  attribute target (`self.x = 1`), a `for` or `async for` target, a
  `with ... as` or `except ... as` name, a `:=` target and an augmented
  assignment (`X += 1`; the name's first binding is its definition) define
  nothing: each is a temporary or a rebinding, not a name a worker looks up.
- The Python reader walks statement bodies (module, class, function, `if`,
  `try`, `with`, loop) with an explicit stack and never descends into
  expressions, so a file `ast` parses never fails the reader. A
  `RecursionError` or `MemoryError` in the reader makes the file
  `unreadable`, and the file's definitions are dropped with its links.
- Shell, a line at a time outside comments (`maybe`, found `line-reading`):
  a line whose first words, at any indentation, are `NAME()` or `NAME ()`
  (a `{` may follow) or `function NAME` (`function`). A here-document's
  lines are read like any other, so one that reads like a function is a
  `maybe` row (`LINE_READ_DECLARATION_IN_TEXT`). A shell variable
  assignment defines nothing, and a function name holding a `.`
  (`foo.bar()`, legal in bash) is not read.
- TS/JS, a line at a time after `strip_comments` blanks `//` and `/* */`
  comments (`maybe`, found `line-reading`): a line whose code begins at
  column 0, or after indentation with the word `export`, then any of the
  words `export`, `default`, `declare`, `abstract`, `async` in that order,
  with `function` or `function*` (`function`), `class` (`class`),
  `interface`, `type`, `enum` or `const enum` (`type`), or `const`, `let` or
  `var` (`variable`), then a name. An indented declaration without `export`
  defines nothing: it is a function's local (72 percent of the line-read
  declarations in the TypeScript plant were indented `const`, `let` or `var`), or a member
  of a block the reader cannot see, and Python's reader leaves locals out
  alike. The first declarator alone is read (`const a = 1, b = 2` defines
  `a`); a destructuring pattern, an anonymous default export,
  `export { a as b }`, a re-export and a class member define nothing (§2 out
  of scope).
- Each line-reading pattern is an extraction regex of §5 (one line,
  anchored at its start, no nested or overlapping quantifier); the name it
  reads is held to `NAME_RE` without dots, so a line-read name is ASCII.
- Definitions are read from inventory files alone, so the code-path rule
  bounds them: a file under `docs/graph/` or `.cypress/` (the helper's
  `NOT_CODE`), such as a seed tool placed in a plant's `docs/graph/`, holds
  none, and a name defined only there is `undefined`. The `symbols` answer
  states that scope in `not_read` and in `UNDEFINED_LINE`, read from
  `NOT_CODE`, never a copy; it reads no file there and adds no `incomplete`
  record, because the answer is complete for the code it names.
- Java type names (class, interface, enum, record and `@interface`, a nested one qualified by the enclosing types) and SQL `CREATE SCHEMA|TABLE|FUNCTION|INDEX|TRIGGER` names are read a line at a time (`maybe`, found `line-reading`; kinds `class`, `type`, `function`, `variable`), after comments and literals are blanked in Java. A `json` or `other` file holds no definitions.
- `json` and `other` files hold no definitions. A link-bearing file with an
  `opaque` `unreadable` record has none either; `symbols` names it in an
  `unreadable-file` record (§6 "Incomplete").
- A name matches a definition when it equals the qualified name whole, or,
  holding no `.`, equals its last segment: `save` and `Store.save` match
  `Store.save`; `Store.save` does not match `save` in another class. Matching
  is case-sensitive and exact; no pattern is read.

### History links

`--history` (on `impact` and `affected-tests`) reads, per query and for each
governed repository holding a `walked` input, `git log --no-merges
--no-renames --no-show-signature --no-color -n HISTORY_COMMITS --name-only
-z --format=/%P` through the helper's `git`, from HEAD. The marker begins
with `/`, which no Git path does, so no file name splits a commit, and it
holds the commit's parents. A commit with no parent is not read: a root
commit, or a shallow clone's boundary commit, whose parent the clone lacks,
so Git lists every file it holds as changed. Each other commit's changed
paths are joined to the repository's plant-relative path and kept when they
are inventory paths. A commit that keeps more than `HISTORY_MAX_FILES`
paths is not read (`HISTORY_BULK_COMMIT`). For each walked input I and each other inventory
path P, `count` is the number of read commits that changed both, and `of` the
number of read commits that changed I. Every P with `count` 1 or more is a
history candidate, from the input with the highest `count` (then the
smaller `of`, then the smaller input path).

```yaml
history_row:                   # a row of the answer's `history` list; the `row` shape plus `together`
  path:     string
  depth:    1
  link:     maybe                # always: history is evidence of change, never of dependency
  from:     string               # the input it changed together with
  kind:     history
  found:    history
  line:     null
  maybe:    { reason: history, holder: <the input>, line: null }
  via:      [<the input>, path]
  together: { count: int, of: int }   # read commits that changed both; read commits that changed the input
```
The `history` list holds each candidate that no other list of the answer
holds (`dependents` or `tests`, `always_run`, `floor`); `affected-tests`
keeps only test-class candidates. It is sorted by `together.count`
(highest first), then path. History rows are never walked: no link step
starts from one, and they change no other list. Before reading, each such
repository is asked `git rev-parse --is-shallow-repository`: only the exact
output `false` reads as complete; any other output (`true`, or the flag
echoed back by a Git older than 2.15) adds a `history-shallow` record, and
the history it holds is still read; a repository
with no commit, or a `git log` that fails or passes `GIT_TIMEOUT`, adds a
`history-unavailable` record and no rows from it. History follows no rename.

### Moved list

`anchors --moved` takes no path. It loads `CODE_ANCHOR` from beside the
tool by file path and calls the one function its `--compare` prints from,
`moved_list(root)`, which returns, per recorded repository, its
plant-relative path and the `(label, paths)` pairs `moved()` gives today
(slice 2 adds the function to `code-anchor.py` and `--compare` calls it, its
output unchanged). Each moved path is joined to its repository's path
(`source_paths.plant_path`) and held to `relative`; the inputs are those
paths, normalized and answered as §6 "Inputs" answers named paths, so the
answer equals `anchors <those paths>`. A repository whose only label is
`unverified (...)` adds a `moved-unverified` record (the label is the
detail); code-anchor's `Unrecorded` (no anchor, unreadable, another version)
adds `moved-unavailable` naming `.cypress/anchor.json` (its reason is the
detail); code-anchor's `GitMissing` is the `git-unavailable` record the
answer already holds. The load and the call of `moved_list` run inside one
guard: any other exception, `SystemExit` included, a `CODE_ANCHOR` that is
absent, a missing `moved_list` (a placed code-anchor older than slice 2) or
a result not of the shape above (a `paths` that is not a list or tuple of
strings, a label that is not a string) adds `moved-unavailable` naming
`docs/graph/code-anchor.py`. The `.cypress/anchor.json` subject of an
`Unrecorded` record is read inside the guard, from code-anchor's
`ANCHOR_DIR` and `ANCHOR_NAME`, with `.cypress/anchor.json` the fallback. Code-anchor loads the helper as a module instance
of its own, so the tool catches code-anchor's classes (`Unrecorded`, and its helper's
`GitMissing` and `GitFailed`), never its own. `moved_list(root)` and the
anchor read it calls take the root as a parameter (code-anchor's `--compare`
passes its `ROOT`). An empty moved list is a complete answer with no input;
its text view prints `MOVED_NONE_LINE`.

### Plant test declaration and config

The tests are the plant's `TEST_GLOBS` (read with `ast.literal_eval` from the
top-level assignment in `docs/graph/spec-lint.py`; a list of strings or
nothing). `SKIP_DIRS` is read from the same file by the same reading (a set
or list of strings), so spec-lint stays its one home; the tool's
`TEST_SKIP_DIRS` copy serves only when that assignment is absent or not
strings. `SKIP_DIRS` is seed-owned and changes only by graft, which rebuilds
the cache (`GRAFT_REBUILDS_THE_CACHE`), so it is not in the key. The optional
plant-owned config, never placed by the installer:

```yaml
# docs/graph/source-index.json
source_index_config:
  exclude:       { type: array of glob, default: [] }   # out of the test class; still inventoried and linked
  always_run:    { type: array of glob, default: [] }   # tests always listed
  global_inputs: { type: array of glob, default: [      # a change may affect every file
      "package.json", "package-lock.json", "pnpm-lock.yaml", "yarn.lock",
      "tsconfig*.json", "jsconfig*.json", "vitest.config.*", "vite.config.*",
      "jest.config.*", "playwright.config.*", "next.config.*", "pytest.ini",
      "pyproject.toml", "setup.cfg", "tox.ini", "conftest.py",
      "requirements*.txt", "uv.lock" ] }
  # no other key; a pattern with no "/" matches the last path segment, one
  # with "/" (any leading "**/" dropped) the whole plant-relative path or any
  # "*/"-prefixed tail: the helper's `path_matches`, the rule graph-lint's
  # tier 2 calls. Case-sensitive by decision: these patterns name real files,
  # whose names Git keeps case-sensitive; graph-lint lowercases both sides
  # because it matches lowercased task text.
```
Each key the file sets replaces that key's default whole; unknown keys,
non-list values and non-string items refuse the whole file
(`PLANT_CONFIG_REFUSED`).

### Inputs

Each input is normalized lexically by the tool's `plant_relative` (posix;
`./` dropped; an absolute path inside the plant made plant-relative; the
result held to the helper's `relative` predicate) and deduplicated. It is,
in this order:
- `walked`: an inventory path; or a path that is no inventory path and that
  the probe rule of one `unresolved` record's `base` hits (a deleted file a
  reference still names);
- `not-code`: a path `source_paths.is_code` refuses (under `docs/graph/` or
  `.cypress/`, a build or backup file). It is answered: no code depends on it,
  so it adds no row and never makes the answer incomplete; `anchors` still
  reads its citations;
- a path no rule above takes and that is not plant-relative: tried under each
  governed repository root; one hit takes that path and its status, several
  are `incomplete` (`ambiguous-input`);
- otherwise `incomplete`: `outside-plant`, or `input-not-found`. `anchors`
  answers a `not-found` input from the citations alone and makes no record.

### Walk

One reverse breadth-first walk serves every query. A step goes from a reached
file F to every file holding a link whose target is F, and to every holder of
an `unresolved` record that names F (a `certain` step whose `found` is `named`
and whose `kind` is the record's). The walk has two parts over the same steps:

- The input part starts from the `walked` inputs at depth 0. Its rows are the
  input rows.
- The floor part runs when at least one input is walked. It starts from every
  `opaque` holder at depth 1, as a `maybe` row whose `kind` is `opaque`, whose
  `found` and `maybe` carry the opaque reason, the holder and its line, whose
  `from` is null and whose `via` begins at the holder; it takes the same steps
  from there. A file it reaches that the input part does not reach is a floor
  row. The floor is a function of the index alone, never of the inputs, so it
  is the same for every input of one index (less the files the input part
  takes); it is listed once, apart, after the input rows.

In each part, each file is reached once, at its nearest depth; at equal depth a
`certain` chain wins over a `maybe` one, then the smaller `from`. A row's
`link` is the weakest link on its chain (`certain` only when every link is),
and a `maybe` row carries the reason, holder and line of the `maybe` link
nearest the start of its chain (the input, or the opaque holder). The walk
never stops at a test. The input part stops at `--depth`: a file it reaches
at that depth with a dependent that neither part lists is a `depth-cap`
record. The floor part has no depth bound: `--depth` bounds the distance from
an input, and the floor is the index's, not the input's; it runs until it
reaches no new file, one pass over the links, so no floor row is ever cut and
the floor adds no `incomplete` record. A floor row's depth counts from its
opaque holder (depth 1).

- `impact`: `dependents`, the input rows at depth 1 and more; `floor`, the
  floor rows.
- `affected-tests`: `tests`, the input rows of test class `test`, depth 0
  included; then `always_run`: every other test that `always_run` matches
  (`declared`), or that is a file of a link-bearing language (`python`,
  `shell`, `typescript`, `javascript`) holding no link to a `code` file and no
  `opaque` record (`no-code-edge`); a test that both rules take is
  `declared`, the rule the plant wrote; then `floor`, the floor rows of test
  class `test`. Each test is listed once, in the first of the three lists that
  takes it, so a test in `json` or `other` (a fixture) is never always-run by
  `no-code-edge`, only by `declared`. The languages a test is run in are
`RUNNABLE` (Python, shell, TS/JS and Java): a YAML or SQL test fixture or a
test template is data, link-bearing but never always-run by `no-code-edge`.
- `anchors`: the citation join below; it does not walk links.
- With `--history`, `impact` and `affected-tests` add the `history` list of
  §6 "History links" after the input rows; no other list changes.
- `symbols`: the definitions of each name (§6 "Definitions"); it does not
  walk links.

### Incomplete

An answer is `incomplete` when `incomplete` holds a record; its text view
then ends with the query's `ACTION_LINE`.

```yaml
incomplete_record:
  reason:     { enum: [see table] }
  subject:    { type: string, never empty: the table's Subject column }
  candidates: { type: array of path, ambiguous-input and ambiguous-citation only, else [] }
  detail:     { type: string|null, e.g. the refused config's error or the citation text }
```
| Reason | Trigger | Subject | Queries |
|---|---|---|---|
| `git-unavailable` | no `git` on PATH | `git` | all |
| `no-repository` | no governed Git repository | `.` (the plant root) | all |
| `repository-unreadable` | a Git call for one repository failed or timed out | the repository's plant-relative path | all |
| `config-refused` | `docs/graph/source-index.json` refused | `docs/graph/source-index.json` (the error is the detail) | all |
| `global-input` | an input matches `global_inputs` | the input | all |
| `outside-plant` | an input outside the plant root | the input | all |
| `ambiguous-input` | a repository-relative input several repositories hold | the input | all |
| `input-not-found` | an input no rule of "Inputs" takes | the input | impact, affected-tests |
| `language-not-read` | a walked input of a language in `UNREAD_LANGUAGES` (inventoried as `other`; Go, Kotlin, C#, Ruby, Rust and the like; Java and SQL are read, §6 "Stack readers"), whose own imports the tool does not read | the input (the language is the detail) | impact, affected-tests |
| `reached-over-http` | a test holding an `opaque` `reached-over-http` record, in a repository that holds a walked `code` input | that test (its reference is the detail) | affected-tests |
| `depth-cap` | a file the input part reaches at `--depth` has a dependent neither part lists | that file at the cut depth (`f4.py` for `f1.py`, `--depth 3` over `f1` to `f5`), one record each | impact, affected-tests |
| `no-test-declaration` | `TEST_GLOBS` absent, unparsable or not a list of strings | `docs/graph/spec-lint.py` | affected-tests, build |
| `no-test-files` | `TEST_GLOBS` matches no inventory file | `docs/graph/spec-lint.py` | affected-tests, build |
| `ambiguous-citation` | a bare-name citation several inventory files match, one an input | the page (the citation is the detail) | anchors |
| `unreadable-file` | a link-bearing inventory file with an `opaque` `unreadable` record | that file | symbols |
| `history-shallow` | a repository holding a walked input is a shallow clone | the repository's plant-relative path | impact, affected-tests, with `--history` |
| `history-unavailable` | that repository has no commit, or its `git log` failed or timed out | the repository's plant-relative path (the error is the detail) | impact, affected-tests, with `--history` |
| `moved-unavailable` | code-anchor has no usable anchor, or `code-anchor.py` is absent or fails to load | `.cypress/anchor.json`, or `docs/graph/code-anchor.py` (the reason is the detail) | anchors `--moved` |
| `moved-unverified` | code-anchor labels a recorded repository `unverified` | the repository's plant-relative path (the label is the detail) | anchors `--moved` |
| `repo-unresolved` | a node's `repo:` value names nothing on disk (`repo_kind` `unresolved`, §6 "Helper") | the node's plant-relative page (`REPO_UNRESOLVED_DETAIL` naming the value is the detail) | anchors, every answer, `--moved` included; build |
| `repository-unnamed` | a Git work tree nested inside a governed repository that is not itself governed: an untracked one Git lists as `<path>/`, or a submodule's gitlink whose folder holds `.git`; an ignored one is not listed (§6 "Build report"); in `anchors --moved`, an entry of code-anchor's moved list that Git gives as a directory (`wt/side/`), a work tree nested in a recorded repository | the nested work tree's plant-relative path | build; anchors `--moved` |

"The input" is the input as `plant_relative` normalizes it (§6 "Inputs"), so
it equals the input given in its normal form; an input it cannot make
plant-relative (`outside-plant`) is named as written. "All" is every query
that takes paths; `symbols` takes names, so of the reasons above it gives
`git-unavailable`, `no-repository`, `repository-unreadable` and
`unreadable-file` alone.

### Cache document

```yaml
# .cypress/source-index/index.json, written sorted and compact (separators "," and ":", no indent), trailing newline
index:
  schema: "cypress.source-index/2"
  key:
    python: { the running interpreter's major.minor, e.g. "3.12": `ast` parses by its grammar }
    tool:   { sha256 of source-index.py bytes, then each SIBLINGS file's bytes in that order }
    config: { sha256 of the config file bytes (or ""), then of the TEST_GLOBS repr }
    repositories:
      - { path: string, head: sha1, dirty: sha256 over the sorted "path\0blob\n" lines of its uncommitted code paths }
        # the uncommitted paths the inventory keeps (`is_code`, no foreign directory on the way), so nothing
        # is hashed through a symlinked directory; blob is `content_state`'s, "" when it cannot hash
  inventory:  [inventory_record]   # sorted by path
  links:      [link]               # sorted by holder, target, kind, line
  opaque:     [opaque]             # sorted by holder, line
  unresolved: [unresolved]         # sorted by holder, line, reference
  symbols:    [symbol]             # sorted by path, line, name (slice 2)
```
A document whose `schema` or `key` differs from the current one, or which is
not this shape, is rebuilt: one that is not JSON, breaks this shape, holds
another `schema` or exceeds `CACHE_MAX_BYTES` is unreadable (reason
`cache unreadable`, §7 `CACHE_UNREADABLE`); one whose `key` alone differs is a
key change. The shape check holds each `symbols` record to: `path` an
inventory path, `line` an int of 1 or more, `name` a string of at most
`LITERAL_MAX` with no NUL, `kind`, `link` and `found` from their enums,
`found: ast` with `link: certain` and `line-reading` with `maybe`; a record
that breaks it makes the document unreadable. Anchors citations are read
from the pages on every query and never cached. The key leaves out Git's ignore sources outside
the work tree (`.git/info/exclude`, the user's `core.excludesFile`): an edit
there changes the inventory without a rebuild until the next key change or a
`build` (ADR-0029, accepted gap).

### Private change maps for a single brief

The cycle driver sends `source-index.py --brief-maps` a nonempty JSON
array on stdin. Each item is one increment's nonempty array of file paths.
A bad shape or invalid JSON exits 2. A valid request exits 0 and returns
one object per row in input order. Each object has the ordinary `impact`
answer's `dependents` and `incomplete` at depth one, and the ordinary
`affected-tests` answer's `tests` and `incomplete` at the default depth,
under the two query names. Both queries share the current inventory for
this invocation only. This projection supplies orientation. It grants no
permission to omit tests or reuse verification. The ordinary query schema
and the on-disk cache contract stay unchanged.

### Query answer

```yaml
answer:
  schema: "cypress.source-index.answer/1"
  query:  { enum: [build, impact, affected-tests, anchors, symbols] }
  inputs: [{ path, status: [walked, not-code, not-found] }]   # walked or answered inputs
  depth:  int                            # impact and affected-tests
  cache:  { status: [built, reused, rebuilt, not-written], reason: string|null }
          # reason: the cause for not-written (§7); "cache unreadable" for a
          # rebuild of a document CACHE_UNREADABLE names; "build forced" for a
          # `build` over a cache that existed, whose key held or not (status
          # rebuilt); else any text or null
  incomplete: [incomplete_record]
  # build
  seconds: number                        # the build's wall time; build only, never in the cache (8.1.2)
  hints: [hint]                          # build only; [] when none, and [] when `incomplete` holds git-unavailable or no-repository (no inventory to read; §6 "Build report", 8.1.2)
  inventory: [inventory_record]
  links: [link]
  opaque: [opaque]
  unresolved: [unresolved]
  symbols: [symbol]
  # impact (dependents) and affected-tests (tests); both list the floor apart
  dependents: [row]
  tests:      [row]
  always_run: [{ path, reason: [declared, no-code-edge] }]
  floor:      [row]                      # the rows every input reaches; see "Walk"
  history:    [history_row]              # with --history only; the key is absent without it
  # symbols (inputs is [] : the names are in `names`)
  not_read: [string]                     # the helper's NOT_CODE, in its order: what holds no definition
  names: [{ name,
            definitions: [symbol],       # sorted by link (certain first), then path, then line
            undefined: bool }]           # true when `definitions` is empty
  # anchors
  files: [{ path,
            facts:   [{ page, line: int|null, form: [backtick, repo], link: [certain, maybe],
                        found: [exact, basename, repo-prefix] }],
            history: { count: int, pages: [string] },   # pages empty unless --all
            uncited: bool }]
row:
  path:  string
  depth: int                                  # 0: the input itself
  link:  { enum: [certain, maybe] }           # the weakest link on the chain; certain at depth 0
  from:  string|null                          # the nearer file; null at depth 0 and for an opaque holder
  kind:  { enum: [import, invoke, path-literal, opaque, history], or null at depth 0 }
  found: { enum: [exact, resolved, path-literal, directory, ambiguous, workspace-package,   # a link's found
                   same-package, view-name,                                               # the Java reader's maybe reasons
                   named, history,                                                        # a walk step; a history row
                   dynamic-nonliteral, walks-tree, unreadable, alias-config-unavailable,  # an opaque reason
                   unmapped-specifier, reached-over-http],
           null at depth 0 }
  line:  int|null
  maybe: { reason, holder, line } | null      # the maybe link nearest the start of the chain
  via:   [path]                               # input (floor: opaque holder) first, this path last
```
Every list is sorted: `dependents` and `tests` by link (`certain` first),
then depth, then path, so the `certain` rows come first and the input's own
`maybe` rows after them; `floor` by depth, then path; facts by link (`certain`
first), then page, then line; `history` and `names` as their shapes say;
every other list by its fields in the order the shape names them. `inputs`
lists each input once, sorted.

Citation reading for `anchors`: every `.md` page under `docs/graph/`, walked
with `plant_walk.files`; inline backtick spans outside fenced blocks; a span
that parses whole under the helper's citation grammar, else each of its
whitespace-separated tokens that holds a `/`. `#fragment` and
`:line[:col][-line]` are stripped and the line reported, never checked. Each
citation resolves through the helper's one citation-resolution function
against the inventory plus the inputs (so a deleted file still matches), in
order: plant-relative, `docs/graph/`-relative, page-relative, under each
nested governed repository (each a `certain` fact, found `exact`); then, for a
citation holding no `/`, the one inventory file of that basename (a `maybe`
fact, found `basename`); several such files make an `ambiguous-citation`
record when one is an input. `cite_problem` is the same function's strict
mode: plant-relative only, line checked. Every node's `repo:` is read by the
helper's `repo_kind` and `repo_claim` (§6 "Helper"): a value naming a
folder or a file claims each input it equals (`certain`) or is a directory
prefix of (`maybe`, found `repo-prefix`), all such nodes listed, longest
claim first; a repository, the plant root or a value outside the plant claims
nothing; a value that names nothing is read as before the owner's ruling and
adds a `repo-unresolved` record. Pages under `docs/graph/plans/`, `specs/` and
`decisions/` are `history`; every other page is a `fact`.

### Build report (8.1.2)

`build` is the one home of the setup report a plant reads after an install,
a grow or a graft: how long the build took and what it counted (the count
line and `BUILD_TIME_LINE`), every `repo:` value that names nothing (the
`repo-unresolved` records `anchors` gives, read the same way), every nested
repository no node names (`repository-unnamed`), a missing or empty test
declaration (`no-test-declaration`, `no-test-files`), the exact fix of each
record (`BUILD_FIX`), two hints about the test class and one about the
config. The installer runs
it and prints its lines (INSTALL_RUNS_THE_BUILD), and `growth-audit.py`
prints them again (GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT); neither restates a
rule. Every setup gap the build can detect is named with its fix: the tool,
its siblings and the seed skill are placed and projected by every install,
the config is optional with defaults in the tool, and the cache is built by
the install itself. The build does not judge whether `TEST_GLOBS` is right,
only whether it matches; a pattern the plant config sets that matches no
file is a `config-pattern-unmatched` hint with its fix; and it looks for
`repository-unnamed` only inside a governed repository, so below a plant
root that is not a Git work tree a repository no node names stays unseen.
When `incomplete` holds `git-unavailable` or `no-repository` there is no
inventory, so `hints` is `[]` and no hint line is printed: every hint reads
the inventory, and those two records and their fixes are the report.

A `repository-unnamed` record comes from the listing the inventory already
reads: an entry of a governed repository's `ls-files --cached --others
--exclude-standard` that is a nested Git work tree (an untracked one Git
lists as `<path>/`, or a gitlink whose folder holds `.git`) and is not a
governed repository itself. Its files are in no answer until a node's
`repo:` names it; only `build` gives the record, because naming a repository
is setup the report owns, and the queries keep their reasons.

```yaml
hint:
  hint:    { enum: [tests-outside-class, class-holds-non-tests, config-pattern-unmatched] }
  subject: { enum: ["docs/graph/spec-lint.py", "docs/graph/source-index.json"] }   # the file the owner edits
  count:   int
  paths:   [path]          # every such file, sorted; the text view shows HINT_MAX_PATHS; [] for config-pattern-unmatched
  patterns: [string]       # config-pattern-unmatched only: "<key>: <pattern>", in the file's key order, then list order (8.1.2)
build_report:
  TEST_NAME_PATTERNS: [ "test_*.py", "*_test.py", "test_*.sh", "test-*.sh", "*_test.sh",
                        "*_test.go", "*.test.*", "*.spec.*", "*_spec.rb",
                        "*Test.java", "*Tests.java", "*Test.kt", "*Tests.kt",
                        "*Test.cs", "*Tests.cs", "*Test.php" ]
      # matched against the basename with the helper's path_matches, case-sensitive
  HINT_MAX_PATHS: 5
  HINT_LINE:
    tests-outside-class: "Hint: {count} file(s) named like tests are outside TEST_GLOBS, e.g. {paths}. Add their folders to TEST_GLOBS in docs/graph/spec-lint.py, or list them under \"exclude\" in docs/graph/source-index.json if they are not tests."
    class-holds-non-tests: "Hint: {count} file(s) in the test class are not named like tests, e.g. {paths}. List the ones that are not tests under \"exclude\" in docs/graph/source-index.json; an \"exclude\" key, even [], ends this hint."
    config-pattern-unmatched: "Hint: {count} pattern(s) in docs/graph/source-index.json match no file: {patterns}."
      # {paths}: the first HINT_MAX_PATHS paths joined by ", ", each through the `?` replacement
      # {patterns}: the first HINT_MAX_PATHS patterns joined by ", ", each through the `?` replacement
  HINT_FIX:         # printed by `build` as "  fix: <text>" at once under a hint of that kind; the other hints carry their fix in HINT_LINE
    config-pattern-unmatched: "correct each pattern in docs/graph/source-index.json to the files it means (a pattern with no \"/\" matches a file name, one with \"/\" a plant-relative path), or remove it; then run python3 docs/graph/source-index.py build"
  SKILL_ROUTE_TASKS:
    impact:         "what depends on src/app.py before I change it"
    affected-tests: "which tests does a change to src/app.py reach"
    anchors:        "which graph pages cite src/app.py"
    symbols:        "where is the function save_order defined"
  SKILL_ROUTE_PHRASINGS:   # the owner's everyday wording (8.1.2, architect-8.1.2i); routed by SPEC-0002's gap and slot rules
    impact:         "what breaks if I change src/app.py"
    affected-tests: "which tests cover src/app.py"
    symbols:        "where is save_order defined"
  BUILD_FIX:        # printed by `build` alone, as "  fix: <text>" under each record of that reason
    git-unavailable:       "install Git, then run from the plant root: python3 docs/graph/source-index.py build"
    no-repository:         "the plant root is not a Git work tree and no node's repo: names a repository: if the code lives in repositories below the plant root, let grow write the nodes whose repo: names each (or write them); if the plant root is the code, run git init there and commit; then run python3 docs/graph/source-index.py build"
    repository-unreadable: "repair the repository the record names (git status must succeed in it), then run python3 docs/graph/source-index.py build"
    config-refused:        "fix docs/graph/source-index.json: only the keys exclude, always_run and global_inputs, each a list of strings; or delete the file to use the defaults"
    no-test-declaration:   "set TEST_GLOBS in docs/graph/spec-lint.py to a list of the plant's test-file patterns (the owner confirms it; grow asks it with the plant facts)"
    no-test-files:         "TEST_GLOBS in docs/graph/spec-lint.py matches no file: set it to the folders that hold the tests; while the plant has no tests, nothing to do"
    repo-unresolved:       "set the node's repo: to one plant-relative path that exists (a repository, a folder or a file), or remove the line"
    repository-unnamed:    "write (or let grow write) a node whose repo: names this repository; if it is not this plant's code, list it in the .gitignore of the repository that holds it; then run python3 docs/graph/source-index.py build"
```

A `tests-outside-class` hint counts each inventory file named like a test
(`TEST_NAME_PATTERNS`) whose test class is `code` and that the config's
`exclude` does not match; it is given when `TEST_GLOBS` is declared, matched
or not. A `class-holds-non-tests` hint counts each file of the test class not
named like a test; it is given when the plant has no
`docs/graph/source-index.json`, or one that is read and sets no `exclude`
key. The names are a guess about a project's habits, which is why each of
these two is a hint the owner rules on and the plant's declaration stays the
one rule (TESTS_ARE_THE_PLANTS_TEST_GLOBS). A `config-pattern-unmatched`
hint counts each pattern that `docs/graph/source-index.json` sets under
`exclude`, `always_run` or `global_inputs` and that matches no inventory
path by the helper's `path_matches`; it is given only when the file is read,
so a default pattern (the `global_inputs` list names files most plants
lack) and a refused file give none. Without it a typo in `always_run` would
leave the always-run set short with no record. Hints are listed in the
order of the `hint` enum. A hint never makes an answer `incomplete` and
never changes the exit code.

Each record a `build` text view lists is followed at once by its fix line
(BUILD_RECORDS_NAME_THEIR_FIX); every reason a `build` can give has one
`BUILD_FIX` entry, and a reason the build cannot give has none.

The installer's run (INSTALL_RUNS_THE_BUILD) is its last step: after every
adapter has placed its files, `EXPERT_SEED_INSTALL_PROMPT.md` is placed and
the stamp is written, and before the `NEXT STEP` notices and the closing
banner, so the report is read where the install ends and a build failure
cannot leave a file unplaced. It runs on every install that reaches that
point, a re-install and a graft's apply included, because the key (the tool,
the repositories' HEADs, the config) may have moved since the last one; a
run that stops earlier (`--check`, `--expertise propose`, a refusal, a
`die`) runs none. It runs the placed `docs/graph/source-index.py build`
with the plant root as its working directory, by the same `python3` the
installer runs its own Python with, in isolated mode (`python3 -I -B
docs/graph/source-index.py build`): `-I` keeps the script's folder, the user
site and every `PYTHON*` variable off the module path, so no file a plant
holds in `docs/graph/` is imported in place of a standard module; the tool
loads its siblings by file path and needs none of them; `-B` writes no
bytecode beside the placed files. Stdin is closed, and the run is bounded by
`INSTALL_BUILD_TIMEOUT` through Python's own subprocess timeout (macOS has
no `timeout` command, and `install.sh` stays bash 3.2). The build itself
decides what it writes: in a plant with at least one governed repository
(the plant root when it is a Git work tree, or a nested work tree a node's
`repo:` names) it writes the self-ignored cache (ADR-0029, as amended for
8.1.2); in a plant with no governed repository or no Git it writes nothing
and its report names the fix. The installer writes nothing
for it and deletes nothing. Its lines, constants of `install.sh`:

```text
INSTALL_BUILD_TIMEOUT: 120 (seconds)
INSTALL_BUILD_HEAD:    source index build (advice, never a failure of the install; SPEC-0007 "Build report"):
INSTALL_BUILD_FAILED:  source index: the build did not finish ({why}); the install is complete. Run from the plant root: python3 docs/graph/source-index.py build
```

`{why}` is `exit <code>`, `timeout`, or the error's class name, as in
`GROWTH_REPORT_FAILED`. The run is guarded so that no outcome of the build
or of the Python that runs it, a crash of that Python included, stops the
install under `set -euo pipefail` or changes its exit code; the build's
stdout is decoded as UTF-8 with `errors="replace"`. The installer prints the
build's stdout lines only when the build exits 0, each through `log`; the
build's stderr is never printed, and on any other outcome only
`INSTALL_BUILD_FAILED` is printed. The report's lines follow
`INSTALL_BUILD_HEAD`, each indented two spaces in the installer's `log` form
(`[seed]   <line>`).

`growth-audit.py`'s report (GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT) runs the
seed's own `tools/source-index.py build` in the same isolated mode
(`python3 -I -B`) with the plant root as its working directory and
`GROWTH_REPORT_TIMEOUT` of 120 s, so no plant-side code runs
and a plant whose placed copy is older still gets the current report; the
tool's key then holds the seed copy's digest, which equals the placed copy's
once the plant is installed from that seed. Its lines, constants of
`tools/growth-audit.py`:

```text
GROWTH_REPORT_HEAD:   source index (advice, not a verdict; SPEC-0007 "Build report"):
GROWTH_REPORT_FAILED: source index: the build did not answer ({why}); run python3 docs/graph/source-index.py build from the plant root
```

It guards, decodes and prints as the installer does: the build's stdout only
on exit 0, never its stderr; on any other outcome only
`GROWTH_REPORT_FAILED` is printed, and its `source_index_report` is then
empty.

**Where `source_index_report` sits in `growth-audit.py --json`** (session
ruling, non-breaking, 2026-10-09; its value corrected 2026-10-09 by
`architect-8.1.2i` to match GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT and X468):
`--json`'s top level stays the list of finding objects it is today
(`[{"verdict", "row", "detail"}, …]`), unchanged in shape and order. The
report is carried as one extra item appended to that same list, after every
finding: `{"source_index_report": <value>}`, a dict whose one key is
`source_index_report`. Its value is a list of strings: the lines the build
printed to stdout on exit 0, in order, as the text view prints them without
the two-space indent; on any other outcome (`GROWTH_REPORT_FAILED`: the tool
cannot start, exits non-zero or times out) it is `[]`, an empty list, never
`null` and never an absent item (S2). The item is appended by every lint run
that reaches its verdicts; `--agents` runs no build and appends none, `--plan`
runs no lint, and a lint that stops at a missing coverage record prints only
its `MISSING` finding. A consumer that reads `--json` as a bare list of
findings is unaffected: it sees one more item, shaped `{verdict, row,
detail}` for every prior item and `{source_index_report}` for the last one
alone, so a reader keying only on `verdict`/`row`/`detail` treats the last
item as a non-finding and skips it by that shape's absence, never by
position. No existing finding's fields, order or count changes.

### CLI

```
python3 docs/graph/source-index.py --help
python3 docs/graph/source-index.py build [--json]
python3 docs/graph/source-index.py impact         [--depth N] [--history] [--all] [--json] <path>... | -
python3 docs/graph/source-index.py affected-tests [--depth N] [--history] [--all] [--json] <path>... | -
python3 docs/graph/source-index.py anchors                  [--all] [--json] <path>... | - | --moved
python3 docs/graph/source-index.py symbols                  [--all] [--json] <name>... | -
```
`--help` prints the usage and exits 0. `build` derives the whole index and
writes the cache whatever the key says (the forced rebuild of §3); the queries
build only on a missing, unreadable or mismatched cache. `-` reads one path
per stdin line (`git diff --name-only`), for `symbols` one name. `--depth`
takes 1 to `MAX_DEPTH`. `--history` reads Git history per query (§6 "History
links"). `--moved` takes no path; a path or `-` beside it is refused, as is a
`symbols` name `NAME_RE` does not match whole (`USAGE_REFUSED`).
`--all` lifts `TEXT_MAX_ROWS` and names history pages. The text view prints
the cache line (`Cache: <status>`, then ` (<reason>)` when there is one),
then for `build` one count line (`Index: <n> file(s), <n>
test(s), <n> certain and <n> maybe link(s), <n> opaque and <n> unresolved
record(s), <n> definition(s)`; the records themselves are in `--json`),
`BUILD_TIME_LINE`, then the `incomplete` list, each record followed by its
`BUILD_FIX` line, and one `HINT_LINE` per hint, followed by its `HINT_FIX`
line when its kind has one (§6 "Build report"), for the walks one row per line
(`<depth> <link> <path>  <- <from> [<kind> <found>:<line>]`, a `maybe` row
adding `maybe: <reason> at <holder>:<line>`), the `certain` rows first, then
the input's `maybe` rows, then, with `--history`, `HISTORY_LINE` and the
history rows (`1 maybe <path>  <- <from> [history <count>/<of>]`), for
`anchors` one block per file (`MOVED_NONE_LINE` alone when `--moved` finds
nothing moved), for `symbols` one block per name (`<name>: <n>
definition(s)`, then one line per definition, `  <link> <kind>
<path>:<line> <qualified name> (<found>)`, or `UNDEFINED_LINE`), then the
`always_run` list, then `FLOOR_LINE` and the floor rows, then the
`incomplete` list, each list capped on its own with a more-line, so the floor
never pushes an input row out of the view; it closes with the query's `ACTION_LINE` when the answer is
incomplete, its `{reasons}` capped like the lists (`ACTION_MORE`), else, for `affected-tests`, with `RECOMMEND_LINE`.

## 7. Failure modes

(Authored by `architect`. Security adds adversarial cases.)

### Failure: GIT_UNAVAILABLE
- **Contract:** BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY,
  WALK_INCOMPLETE_NAMES_REASON_AND_ACTION
- **Trigger:** no `git` on PATH
- **Response:** exit 0; every result empty; `incomplete` holds
  `git-unavailable`; cache status `not-written`; the text view ends with the
  query's `ACTION_LINE`
- **Side effects:** nothing written; an existing cache is left as it is
- **Recovery:** install Git, or check the source by hand

### Failure: NO_GOVERNED_REPOSITORY
- **Contract:** BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY
- **Trigger:** the plant root is not a Git work tree and no `repo:` resolves to
  one
- **Response:** as `GIT_UNAVAILABLE`, reason `no-repository`
- **Side effects:** none
- **Recovery:** run from the plant root; if the code lives in repositories
  below it, name each in a node's `repo:`; if the plant root is the code, run
  `git init` there and commit

### Failure: REPOSITORY_UNNAMED
- **Contract:** BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING
- **Trigger:** a governed repository's listing holds a nested Git work tree
  that is not governed: no node's `repo:` names it (§6 "Build report"); the
  usual state at a first install, before grow writes `repo:` nodes
- **Response:** its files are in no inventory and no answer; `build` adds one
  `repository-unnamed` record, subject its plant-relative path, followed by
  its `BUILD_FIX` line; the queries add no record; exit 0 and the cache
  written as for any build
- **Side effects:** none
- **Recovery:** write (or let grow write) a node whose `repo:` names it, or
  list it in the holding repository's `.gitignore` if it is not the plant's
  code

### Failure: REPOSITORY_UNREADABLE
- **Contract:** WALK_INCOMPLETE_NAMES_REASON_AND_ACTION
- **Trigger:** a Git call for one governed repository fails or exceeds
  `GIT_TIMEOUT`
- **Response:** that repository contributes no inventory; `incomplete` holds
  `repository-unreadable` naming it; the other repositories answer
- **Side effects:** no cache written for this build
- **Recovery:** repair the repository; the next query rebuilds

### Failure: CYPRESS_DIR_ABSENT
- **Contract:** CACHE_WRITTEN_SELF_IGNORED
- **Trigger:** the plant root holds no `.cypress/`, or it is a symlink or not a
  directory, or the platform lacks descriptor-relative calls
- **Response:** the answer is built in memory; cache status `not-written` with
  the reason
- **Side effects:** `.cypress/` is never created; nothing is written
- **Recovery:** none needed; an install creates `.cypress/`

### Failure: CACHE_PATH_UNSAFE
- **Contract:** CACHE_WRITTEN_SELF_IGNORED
- **Trigger:** `.cypress/source-index`, its `.gitignore` or `index.json` is a
  symlink or another non-regular entry
- **Response:** cache status `not-written`, reason names the entry; the answer
  is built in memory
- **Side effects:** no symlink is followed, replaced or deleted
- **Recovery:** the owner removes the entry

### Failure: CACHE_UNREADABLE
- **Contract:** CACHE_REBUILT_WHEN_THE_KEY_CHANGES
- **Trigger:** `index.json` is not JSON, breaks the §6 shape, holds another
  schema, or is larger than `CACHE_MAX_BYTES` (never read whole)
- **Response:** cache status `rebuilt`, reason "cache unreadable"
- **Side effects:** the file is replaced atomically
- **Recovery:** none needed

### Failure: CACHE_WRITE_FAILED
- **Contract:** CACHE_WRITTEN_SELF_IGNORED
- **Trigger:** the temp write or the replace fails (disk full, permissions), or
  the document would be larger than `CACHE_MAX_BYTES`, which a later read would
  refuse
- **Response:** cache status `not-written` with the error; the answer stands
- **Side effects:** the temp file is removed; the old cache, if any, is intact
- **Recovery:** fix the cause; the next query rebuilds. A plant whose index
  is larger than `CACHE_MAX_BYTES` has no fix in this slice: the tool answers
  by rebuilding on each query, and no setting narrows the inventory (`exclude`
  only takes files out of the test class); a key that does is slice-3 work
  (owner, 2026-10-07, plan §12 question 13)

### Failure: TSCONFIG_UNREADABLE
- **Contract:** LINK_TS_SPECIFIER_CERTAIN, UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON
- **Trigger:** the nearest tsconfig is not JSONC, or its `extends` chain names
  a file the inventory lacks
- **Response:** relative specifiers still resolve; a holder of any other
  non-package specifier under that config is opaque
  (`alias-config-unavailable`), so it joins every walk as a `maybe` floor row
- **Side effects:** none
- **Recovery:** fix or commit the config

### Failure: TEST_DECLARATION_UNAVAILABLE
- **Contract:** TESTS_ARE_THE_PLANTS_TEST_GLOBS,
  WALK_INCOMPLETE_NAMES_REASON_AND_ACTION,
  BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS
- **Trigger:** `docs/graph/spec-lint.py` is absent, does not parse, or holds no
  top-level `TEST_GLOBS` list of strings (`no-test-declaration`); or its
  `TEST_GLOBS` matches no inventory file (`no-test-files`)
- **Response:** no file is a test; `impact` and `anchors` answer as usual;
  `affected-tests` and `build` are incomplete with that reason
- **Side effects:** none
- **Recovery:** restore the engine (an install places it) or fix `TEST_GLOBS`

### Failure: PLANT_CONFIG_REFUSED
- **Contract:** PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY,
  WALK_INCOMPLETE_NAMES_REASON_AND_ACTION
- **Trigger:** `docs/graph/source-index.json` is not JSON, holds an unknown
  key, a non-list value or a non-string item
- **Response:** the whole file is ignored and the defaults apply; every query
  is incomplete with `config-refused` and the error as detail, because a
  refused `always_run` or `global_inputs` would otherwise drop rows silently
- **Side effects:** none
- **Recovery:** fix the file

### Failure: INPUT_NOT_IN_INDEX
- **Contract:** INPUT_FORMS_RESOLVED, WALK_DELETED_INPUT_REACHES_ITS_NAMERS,
  WALK_INCOMPLETE_NAMES_REASON_AND_ACTION
- **Trigger:** an input is no inventory path
- **Response:** by §6 "Inputs": a deleted file a reference names is walked; a
  `not-code` input is answered; a repository-relative input one repository
  holds is that file; otherwise `ambiguous-input`, `outside-plant` or
  `input-not-found` makes the answer incomplete; the other inputs answer
- **Side effects:** none
- **Recovery:** check the source for that path

### Failure: USAGE_REFUSED
- **Contract:** WALK_INCOMPLETE_NAMES_REASON_AND_ACTION,
  SYMBOLS_LIST_EVERY_DEFINITION, ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS
- **Trigger:** an unknown query or option (`--history` on `anchors` or
  `symbols`, `--moved` on any query but `anchors`), `--depth` outside 1 to
  `MAX_DEPTH`, no path and no `-` (and, for `anchors`, no `--moved`), a path
  or `-` beside `--moved`, or a `symbols` name `NAME_RE` refuses (`--help` is
  not refused: exit 0)
- **Response:** exit 2, one stderr usage line, empty stdout
- **Side effects:** nothing read or written
- **Recovery:** correct the command line

### Failure: UNSAFE_PATH_TEXT
- **Contract:** OUTPUT_CARRIES_NO_RAW_CONTROL
- **Trigger:** an inventory path or a reference holds a control character or
  another character outside printable ASCII
- **Response:** the text view shows each such character as `?`; `--json`
  escapes it as JSON does
- **Side effects:** none
- **Recovery:** none needed

### Failure: FILE_NOT_REGULAR
- **Contract:** BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY,
  UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON,
  ANCHORS_NAME_CITING_PAGES_OR_UNCITED
- **Trigger:** at read time an inventory path or a `docs/graph/` page is a
  symlink, a FIFO, a socket, a device or a directory (a tracked `a.py` replaced
  by a FIFO; a page committed as a symlink to a file outside the plant), or its
  real path leaves its repository through a symlinked parent directory
- **Response:** a symlink stays an inventory record hashed from its link text
  and is a link target only, never a holder; any other such inventory path is
  an `opaque` record with reason `unreadable` and line null; such a page is
  skipped by `anchors`. The open uses `O_NOFOLLOW | O_NONBLOCK` and nothing is
  read before `fstat` shows a regular file, so a FIFO never blocks the query
- **Side effects:** no symlink target is read; nothing outside the governed
  repositories is opened
- **Recovery:** none needed; the owner replaces the entry with a regular file

### Failure: INPUT_EXHAUSTS_A_PARSER
- **Contract:** UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON,
  PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY, CACHE_REBUILT_WHEN_THE_KEY_CHANGES
- **Trigger:** a link-bearing file larger than `FILE_MAX_BYTES` (a vendored
  minified bundle); or a parse that raises `RecursionError`, `MemoryError` or
  `ValueError` (deeply nested Python or JSON, a NUL byte in Python source, an
  integer literal past Python's digit limit) in a source file, a tsconfig or
  `package.json`, the plant config, `spec-lint.py` or `index.json`
- **Response:** exit 0 with an answer. A source file is `opaque` `unreadable`
  (its blob hash is still computed, by streaming); a tsconfig makes its holders
  `alias-config-unavailable`; a `package.json` names no workspace package; the
  plant config is `config-refused`; `spec-lint.py` is `no-test-declaration`;
  `index.json` is rebuilt
- **Side effects:** memory stays bounded by `FILE_MAX_BYTES` per file
- **Recovery:** none needed

### Failure: DIRECTORY_LITERAL_TOO_WIDE
- **Contract:** LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE
- **Trigger:** a directory literal (quoted, or read from a path join) or one of its `/`-suffixes is empty or names
  a root (`"/"`, `"./"`, `"$ROOT/"`), or resolves to a directory holding more
  than `DIR_LINK_MAX` inventory files at any depth; or a bare TS/JS specifier
  names a workspace package holding more than `DIR_LINK_MAX` inventory files;
  strings such as `"/"` in `split("/")` are common, so without a bound each
  holder would link to every file
- **Response:** the empty suffix and a string with no named segment never
  resolve; a directory over `DIR_LINK_MAX` yields no per-file links and makes
  the holder `opaque` with reason `walks-tree` and the literal (or the
  specifier) as its reference, so the link count stays linear
  in the number of references and the dependency is still reported, as a
  `maybe` floor row
- **Side effects:** none
- **Recovery:** none needed

### Failure: TSCONFIG_EXTENDS_CYCLE
- **Contract:** LINK_TS_SPECIFIER_CERTAIN
- **Trigger:** a tsconfig `extends` chain revisits a config (`a` extends `b`
  extends `a`) or is longer than `EXTENDS_MAX`
- **Response:** as `TSCONFIG_UNREADABLE`: relative specifiers resolve; the
  holders of other non-package specifiers under that config are `opaque`
  `alias-config-unavailable`
- **Side effects:** none; the chain is followed with a visited set, never
  recursively without bound
- **Recovery:** fix the config

### Failure: GIT_PATH_ARGUMENT
- **Contract:** UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON,
  BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY
- **Trigger:** a reference whose path begins with `-` (`import "./--exec=x"`
  normalized to `--exec=x`), holds pathspec magic or glob characters
  (`:(top)`, `*`, `[`), or leaves its repository, when the tool asks Git
  whether the path is ignored (`generated`)
- **Response:** a path outside its repository is `outside-repository` before
  Git sees it; the rest go to one `git check-ignore --stdin -z` call per
  repository, never as argv, each written as `./<path>`, because Git parses
  pathspec magic in stdin paths too and one `:(exclude)` path or one path
  outside the repository makes the whole call exit 128 (both checked with Git
  on 2026-10-07; `GIT_LITERAL_PATHSPECS=1` is refused by `check-ignore`, so it
  is not the control). Exit 1 (nothing ignored) is an answer, so no reference
  can make a repository `repository-unreadable` or change which paths Git
  reports
- **Side effects:** none; Git reads, never writes
- **Recovery:** none needed

### Failure: CACHE_IGNORE_ALTERED
- **Contract:** CACHE_WRITTEN_SELF_IGNORED
- **Trigger:** `.cypress/source-index/.gitignore` is a regular file whose bytes
  differ from `CACHE_IGNORE` (a `!index.json` line added), or the process stops
  between the two writes
- **Response:** the `.gitignore` is rewritten to `CACHE_IGNORE` by the same
  exclusive-temp and atomic-replace write, before `index.json`; when that write
  fails, `index.json` is not written and the cache status is `not-written`
- **Side effects:** an `index.json` is never present without the `*` ignore
  beside it
- **Recovery:** none needed

### Failure: NON_UTF8_PATH
- **Contract:** OUTPUT_CARRIES_NO_RAW_CONTROL,
  BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY,
  BUILD_IS_DETERMINISTIC
- **Trigger:** a file name that is not valid UTF-8, or that holds a bidi
  override or another format character (U+202E)
- **Response:** exit 0 with an answer: the name is decoded with
  `surrogateescape`, `--json` and the cache are written with `ensure_ascii`,
  so a lone surrogate or format character is a `\u` escape, and the text view
  shows `?`; a write never raises `UnicodeEncodeError`
- **Side effects:** none
- **Recovery:** none needed

### Failure: DEFINITIONS_UNREADABLE
- **Contract:** SYMBOLS_UNREADABLE_FILE_MAKES_IT_INCOMPLETE
- **Trigger:** a link-bearing inventory file the build could not read,
  decode or parse (its `opaque` `unreadable` record: a syntax error, a file
  over `FILE_MAX_BYTES`, bytes that are not UTF-8, a FIFO)
- **Response:** exit 0; the definitions read elsewhere are listed; one
  `unreadable-file` record per such file; the text view ends with the
  `symbols` `ACTION_LINE`
- **Side effects:** none; nothing is read at query time
- **Recovery:** search that file by hand, or fix it

### Failure: LINE_READ_DECLARATION_IN_TEXT
- **Contract:** SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE
- **Trigger:** a shell here-document, or a TS/JS template literal spanning
  lines, holds a line that reads like a declaration (`function x() {` inside
  a test fixture written as a string)
- **Response:** a `maybe` definition found `line-reading`, which is why no
  line-read definition is `certain`; a declaration the line reading cannot
  see (a class member, a second declarator, an indented TS/JS declaration
  without `export`) is no definition (§2), never a `certain` absence
- **Side effects:** none
- **Recovery:** none needed; the reader opens the line

### Failure: HISTORY_SHALLOW
- **Contract:** HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE
- **Trigger:** with `--history`, a repository holding a walked input is a
  shallow clone, as a CI checkout often is (`actions/checkout` fetches one
  commit unless told otherwise): `git rev-parse --is-shallow-repository`
  prints anything but `false`
- **Response:** the history it holds is read and its rows listed, the
  boundary commit left out (it has no parent the clone holds, so Git lists
  every file as changed); a `history-shallow` record names the repository;
  the text view ends with the query's `ACTION_LINE`, so an opt-in `maybe`
  source turns an otherwise complete answer into "run the full suite",
  which fails toward more
- **Side effects:** none; the tool never fetches
- **Recovery:** `git fetch --unshallow`, or read the answer without history

### Failure: HISTORY_UNAVAILABLE
- **Contract:** HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE
- **Trigger:** with `--history`, a repository holding a walked input has no
  commit, or its `git log` fails or passes `GIT_TIMEOUT`
- **Response:** no history row from that repository; a
  `history-unavailable` record names it, with the error as detail; the other
  lists stand
- **Side effects:** none
- **Recovery:** commit, or repair the repository; the code links still answer

### Failure: HISTORY_BULK_COMMIT
- **Contract:** HISTORY_ROWS_ARE_MAYBE_WITH_THEIR_COUNT
- **Trigger:** a read commit changes more than `HISTORY_MAX_FILES` inventory
  files (a rename sweep, a vendored drop, a formatter run)
- **Response:** the commit is not read: it adds to no `count` and no `of`,
  so it cannot make every file it touched a history row of every other
- **Side effects:** none
- **Recovery:** none needed; the code links answer for such files

### Failure: MOVED_LIST_UNAVAILABLE
- **Contract:** ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE
- **Trigger:** `anchors --moved` with no `.cypress/anchor.json`, one code-anchor
  refuses (unreadable, another version), or no `docs/graph/code-anchor.py`
  beside the tool, one that fails to load, one with no `moved_list` (placed
  before slice 2), or any other exception or malformed result from its load
  or call (§6 "Moved list")
- **Response:** exit 0; no input; a `moved-unavailable` record with the
  reason as detail; the text view ends with the `anchors` `ACTION_LINE`
- **Side effects:** nothing written; the tool never records an anchor
- **Recovery:** canonize records the anchor; an install places
  `code-anchor.py`

### Failure: MOVED_REPOSITORY_UNVERIFIED
- **Contract:** ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE
- **Trigger:** code-anchor labels a recorded repository `unverified` (no Git
  work tree there now, a recorded commit the clone lacks, a Git failure)
- **Response:** that repository adds no input and one `moved-unverified`
  record with the label as detail; the other repositories' moved paths are
  answered
- **Side effects:** none
- **Recovery:** fetch the recorded commit, or review that repository's
  facts by hand

### Failure: REPO_VALUE_UNRESOLVED
- **Contract:** REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS,
  BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING
- **Trigger:** a node's `repo:` value names nothing on disk (`repo_kind`
  `unresolved`): a deleted or renamed folder, a comma list, a case that
  differs from disk (on a case-sensitive file system only, §6 "Helper"), an
  empty directory, another file type, or a value the
  tool cannot look up on disk (the path resolution, a stat or the one-entry
  read fails)
- **Response:** both tools read the value as before the owner's ruling (one
  holding a `/` once its leading and trailing `/` are cut is a string prefix,
  one holding none claims nothing); `anchors` adds one `repo-unresolved`
  record naming the page, with the value in `REPO_UNRESOLVED_DETAIL`, to
  every answer, which is then `incomplete`, and so does `build` (8.1.2); the
  router adds no notice
- **Side effects:** none
- **Recovery:** correct the node's `repo:` to one plant-relative path that
  exists (a repository, a folder or a file), or remove it

### Failure: HELPER_ABSENT_BESIDE_GRAPH_LINT
- **Contract:** REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS
- **Trigger:** `graph-lint.py` reaches tier 2 with no usable `source_paths.py`
  beside it: none (a hand-copied engine, a plant whose last install predates
  the helper), one that fails to load, or one whose `repo_kind`, `repo_claim`
  or `path_matches` is missing or no longer takes graph-lint's call. The likely
  form is the reverse skew: a plain re-install fast-forwards the helper
  (`place_file`) while the engine (`place_if_missing`) keeps its older calls
  until a graft reconciles it
- **Response:** `graph-lint.py` exits as it would otherwise; tier 2 claims
  nothing for that run, the route goes on to the next tier, and the notice
  `inference skipped: HelperUnavailable` (or the call's exception name) is
  printed by `--plan` and passed to the session by the route hook as a `!`
  line; lint runs never load the helper; nothing guesses a claim rule and
  no copy of it is kept
- **Side effects:** none
- **Recovery:** an install or graft places `source_paths.py` (`place_file`
  on every run); a graft reconciles the engine

### Failure: SKILL_NAME_HELD_BY_THE_PLANT
- **Contract:** SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS
- **Trigger:** before an install that brings the seed skill, the plant holds
  its own `docs/graph/skills/source-index.md` (a project skill of that name)
- **Response:** the installer places the seed's node over it as it places
  every seed skill (`place_file`, BACKUP_BEFORE_REPLACE in SPEC-0001), so the
  plant's body is kept at `<path>.bak-<timestamp>`; `graft-audit.py`
  classifies that backup by its content, `CUSTOMIZED` where it carries plant
  signal
- **Side effects:** the backup beside the node
- **Recovery:** graft renames the plant's skill (file and `id:`) and moves
  its body back from the backup; no plant is known to hold one

### Failure: SOURCE_INDEX_REPORT_UNAVAILABLE
- **Contract:** GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT
- **Trigger:** the seed's `tools/source-index.py` cannot start, exits
  non-zero, or runs past `GROWTH_REPORT_TIMEOUT`
- **Response:** `growth-audit.py` prints `GROWTH_REPORT_FAILED` naming which
  (`exit <code>`, `timeout`, or the error's class name) in place of the
  report's lines, and nothing the build wrote to stdout or stderr;
  `source_index_report` is empty; its verdicts, its exit code and the rest of
  its output are unchanged
- **Side effects:** none beyond what the build wrote atomically
  (`CACHE_WRITE_FAILED` holds)
- **Recovery:** run `build` by hand from the plant root and read its own
  message

### Failure: INSTALL_BUILD_FAILED
- **Contract:** INSTALL_RUNS_THE_BUILD
- **Trigger:** the placed `docs/graph/source-index.py` cannot start (no
  usable `python3`, an interpreter older than the tool's floor, a sibling
  missing under `--symlink` to a moved seed), exits non-zero, or runs past
  `INSTALL_BUILD_TIMEOUT`, which kills it
- **Response:** the installer prints `INSTALL_BUILD_FAILED` naming which
  (`exit <code>`, `timeout`, or the error's class name) in place of the
  report's lines, and nothing the build wrote to stdout or stderr, then its
  notices and closing banner as on any run; its exit code is the one the run
  had before the build (0 for a completed install), a crash of the Python
  that runs the build included
- **Side effects:** none beyond what the build wrote atomically; a cache the
  build did not replace stays as it was (`CACHE_WRITE_FAILED` holds), and a
  temp file a killed build leaves stays inside the self-ignored
  `.cypress/source-index/`
- **Recovery:** run the command the line names from the plant root and read
  the tool's own message; the next query rebuilds a stale cache by its key.
  On a plant whose build passes the bound or whose index passes
  `CACHE_MAX_BYTES`, the tool answers by rebuilding on each query; no setting
  narrows the inventory in this slice (slice-3 work, owner, 2026-10-07, plan
  §12 question 13)

## 8. Examples

Real figures from the seed, this plant and a TypeScript web plant as measured on 2026-10-07
(the gap reports, consolidated in the session record); outputs abbreviated.

```yaml
# Happy: the TypeScript plant, an alias import (tsconfig.json "paths": {"@/*": ["./src/*"]})
input:  impact src/lib/db/index.ts --json
output:
  cache: { status: built }
  dependents:
    - { path: src/lib/feed/service.ts,         depth: 1, link: certain, from: src/lib/db/index.ts, kind: import, found: resolved, line: 10 }  # import type { Database } from "@/lib/db"
    - { path: src/lib/jobs/register.ts,        depth: 1, link: certain, from: src/lib/db/index.ts, kind: import, found: resolved }
    - { path: src/lib/jobs/retention-sweep.ts, depth: 1, link: certain, from: src/lib/db/index.ts, kind: import, found: resolved }
    # ... src/lib/db/index.ts is a hub; the list continues
  incomplete: []
```

```yaml
# Edge: this plant (TEST_GLOBS "Cypress/tests/**/*.*", "Cypress/tests/*.*"),
# a file that is both a test step and the tool another test drives
input:  affected-tests Cypress/tests/legal-lint.py --json
output:
  tests:
    - { path: Cypress/tests/legal-lint.py,      depth: 0, link: certain, via: [Cypress/tests/legal-lint.py] }
    - { path: Cypress/tests/run.sh,             depth: 1, link: certain, kind: invoke, found: resolved, via: [Cypress/tests/legal-lint.py, Cypress/tests/run.sh] }            # add_step python3 "$ROOT/tests/legal-lint.py"
    - { path: Cypress/tests/test-legal-lint.sh, depth: 1, link: certain, kind: invoke, found: resolved, via: [Cypress/tests/legal-lint.py, Cypress/tests/test-legal-lint.sh] }  # line 18: python3 "$TMP/tests/legal-lint.py"
  floor:
    # each opaque test (a whole-tree walk: `find "$ROOT"`, `rglob`) at depth 1, maybe, reason walks-tree,
    # listed once after the input's rows, the same for every input
  incomplete: []
  # last text line: RECOMMEND_LINE. The walk never stops at a test, so
  # test-legal-lint.sh is found (a test-stop rule lost it in the co-change study,
  # 8 of 9 pairs). run.sh matches TEST_GLOBS and invokes every test, so it is
  # reached whenever any test is: a suite runner in `tests` is the full suite in
  # disguise; the plant moves it out of the test class with exclude.
```

```yaml
# Edge, large: this plant, the most-cited file (73 pages cite Cypress/install.sh)
input:  anchors Cypress/install.sh
output: |
  Cypress/install.sh: <n> fact pages, history <h> pages counted
  ... 40 fact rows ...
  - and <k> more row(s): --all lists every row and names the history pages
  # --json lists every fact page; history pages only with --all
```

```yaml
# Edge: this plant, a sibling loaded by file path (§6 "Load by file path")
input:  impact Cypress/tools/plant_walk.py --json
output:
  dependents:
    - { path: Cypress/tools/corpus-match.py, depth: 1, link: certain, from: Cypress/tools/plant_walk.py, kind: import, found: exact, line: 54 }   # spec_from_file_location("cypress_plant_walk", Path(__file__).resolve().parent / "plant_walk.py")
    - { path: Cypress/tools/graft-audit.py,  depth: 1, link: certain, from: Cypress/tools/plant_walk.py, kind: import, found: exact, line: 170 }
    - { path: Cypress/tools/growth-audit.py, depth: 1, link: certain, from: Cypress/tools/plant_walk.py, kind: import, found: exact, line: 160 }
    - { path: Cypress/tools/graft-ledger.py, depth: 2, link: certain, from: Cypress/tools/graft-audit.py, kind: import, found: exact, line: 79 }
    - { path: Cypress/tools/graft-run.py,    depth: 2, link: certain, from: Cypress/tools/graft-audit.py, kind: import, found: exact, line: 79 }
    # ... then the tests that drive these tools, and the input's maybe rows
  # as path literals these five were maybe rows, and plant_walk.py had no certain dependent
```

```yaml
# Edge: the TypeScript plant, a deleted file a reference still names (the gap scout found
# the specifier @/lib/posts/validate unresolved at HEAD; its holder is not recorded)
input:  affected-tests src/lib/posts/validate.ts --json
output:
  inputs: [ { path: src/lib/posts/validate.ts, status: walked } ]
  tests:
    # the tests that reach <holder of "@/lib/posts/validate">, each certain,
    # via [src/lib/posts/validate.ts, <holder>, ...]; the holder's row is
    # depth 1, found named, from the stored alias-no-file reference
  incomplete: []
```

```yaml
# Failure, global input: the TypeScript plant, a tsconfig edit changes every alias resolution
input:  impact tsconfig.json; affected-tests tsconfig.json; anchors tsconfig.json
output:
  incomplete: [ { reason: global-input, subject: tsconfig.json } ]
  # last text lines, one per query:
  #   Incomplete: check by hand (global-input: tsconfig.json).
  #   Incomplete: run the full suite (global-input: tsconfig.json).
  #   Incomplete: review by hand (global-input: tsconfig.json).
```

Slice 2. Figures from a temp plant over a clone of the seed at
`experimental/source-index` (913 inventory files: 48 Python, 34 shell, 2
TypeScript; no `unreadable` record; 169 non-merge commits), a throwaway `ast`
and line scan standing in for the unbuilt query, and this plant's own
`code-anchor.py --compare` output, all on 2026-10-07; outputs abbreviated.

```yaml
# Happy: the seed, a Python definition (a `def cite_problem` search, discovery report class C)
input:  symbols cite_problem --json
output:
  names:
    - name: cite_problem
      definitions:
        - { name: cite_problem, path: tools/source_paths.py, line: 363, kind: function, link: certain, found: ast }
      undefined: false
  incomplete: []
```

```yaml
# Edge: the seed, a shell function (the discovery report's `place_file` searches)
input:  symbols place_file
output: |
  Cache: reused
  place_file: 1 definition(s)
    maybe function install.sh:389 place_file (line-reading)
```

```yaml
# Edge, many: the seed, one name in five files, three of them the byte-identical
# frontmatter.py copies; `symbols main` lists 29 definitions the same way
input:  symbols parse --json
output:
  names:
    - name: parse
      definitions:   # each certain, found ast, kind function
        - { path: integrations/claude-code/frontmatter.py, line: 69 }
        - { path: templates/knowledge-graph/frontmatter.py, line: 69 }
        - { path: tests/test_frontmatter_contract.py, line: 32 }
        - { path: tools/frontmatter.py, line: 69 }
        - { path: tools/source-index.py, line: 1943 }
  incomplete: []
```

```yaml
# Edge: the seed, history in a test-first repository. RED and GREEN land in
# separate commits: tools/source-index.py changed in 5 read commits and no
# test changed in any of them; install.sh changed in 25 read commits (at most
# 40 inventory files each), tests/test-full-install.sh in 12 of them
input:  affected-tests tools/source-index.py --history --json
output:
  tests: [ ... the code-linked rows, as without --history ... ]
  history: []        # no test changed together with it; the code links carry the answer
  incomplete: []
```

```yaml
# Happy: this plant; code-anchor --compare reported Cypress commit 00f8824..a36da40
# (three paths) and one uncommitted path
input:  anchors --moved --json
output:
  inputs:
    - { path: Cypress/docs/decisions/adr-0029-source-index-is-derived-scratch.md, status: walked }
    - { path: Cypress/docs/decisions/index.md, status: walked }
    - { path: Cypress/docs/plans/grill-8.1.0-source-index.md, status: walked }
    - { path: Cypress/docs/specs/SPEC-0007-source-index.md, status: walked }
  files: [ ... the pages citing each, as `anchors <those four paths>` lists them ... ]
  incomplete: []
```

```yaml
# Edge: this plant's repo: values (5 nodes `repo: Cypress`, 2 `repo: Cypress/tools`,
# 1 `repo: Cypress/templates/`); one rule in both tools
input:  anchors Cypress/tools/code-anchor.py; graph-lint.py --plan "edit Cypress/tools/code-anchor.py"
output:
  # anchors: the two `repo: Cypress/tools` nodes, maybe, repo-prefix; the
  #   `repo: Cypress` nodes claim nothing (a folder holding .git: `root`)
  # graph-lint: a `repo: Cypress/tools` node by named_path, as before slice 2
```

```yaml
# Edge: the llama.cpp plant (seed 7.26.0), folder and file values without `/`
# (`repo: src/` on two nodes, `repo: CMakeLists.txt`, `repo: .`), after its next graft
input:  graph-lint.py --plan "fix src/llama.cpp"; anchors src/llama.cpp
output:
  # graph-lint: the first `repo: src/` node in node order by named_path (a tie
  #   keeps node order); before the ruling no node, `src` read as a repository
  # anchors: both `repo: src/` nodes, maybe, repo-prefix; `repo: .` claims
  #   nothing (the plant root)
```

```yaml
# Failure: a CI checkout (`git clone --depth 1`) asked for history
input:  affected-tests tools/code-anchor.py --history
output: |
  ...
  - incomplete: history-shallow: .
  Incomplete: run the full suite (history-shallow: .).
```

```yaml
# Edge: a plant after its graft to 8.1.2, six nodes whose repo:
# is a comma list, TEST_GLOBS ["tests/**/*.*"], a test file kept beside its code
input:  build
output: |
  Cache: built
  Index: 412 file(s), 38 test(s), ... definition(s)
  Built in 0.71 s.
  - incomplete: repo-unresolved: docs/graph/nodes/subsystem.kernels.md (repo: src/a, src/b names nothing on disk; correct the node's repo:)
  ...
  Hint: 3 file(s) named like tests are outside TEST_GLOBS, e.g. src/quant/test_pack.py, .... Add their folders to TEST_GLOBS in docs/graph/spec-lint.py, or list them under "exclude" in docs/graph/source-index.json if they are not tests.
  Incomplete: 6 setup item(s) above, each with its fix (repo-unresolved: docs/graph/nodes/subsystem.kernels.md, repo-unresolved: ...).
  # the figures and the page name are illustrative, not measured
```

```yaml
# Edge: a fresh install into an empty directory (no Git), 8.1.2; the report
# the installer prints before its NEXT STEP notices
input:  install.sh claude-code --project-dir /tmp/new
output: |
  [seed] source index build (advice, never a failure of the install; SPEC-0007 "Build report"):
  [seed]   Cache: not-written (no repository)
  [seed]   Index: 0 file(s), 0 test(s), 0 certain and 0 maybe link(s), 0 opaque and 0 unresolved record(s), 0 definition(s)
  [seed]   Built in 0.04 s.
  [seed]   - incomplete: no-repository: .
  [seed]     fix: the plant root is not a Git work tree and no node's repo: names a repository: if the code lives in repositories below the plant root, let grow write the nodes whose repo: names each (or write them); if the plant root is the code, run git init there and commit; then run python3 docs/graph/source-index.py build
  [seed]   Incomplete: 1 setup item(s) above, each with its fix (no-repository: .).
  # the cache reason and the time are illustrative; the exit code is 0
```

## 9. Acceptance criteria

(Authored by `product`. Each criterion maps to one or more contracts
in §4.)

Each criterion is measurable. A tester can write a test for it
without further clarification.

- [ ] AC-1: In a fresh install, `python3 docs/graph/source-index.py build`
  exits 0, and the inventory lists exactly the tracked and untracked
  non-ignored code files of every governed repository, never a graph page,
  a `.cypress/` file, a build or backup file, or a nested plant's file —
  maps to SOURCE_INDEX_IS_PLACED, BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY
- [ ] AC-2: `impact` lists every file that depends on an input through a
  Python import, a shell or Python invocation, or a TS/JS import (relative
  or through a `tsconfig` alias) as a `certain` row, nearest first, each
  file once at its nearest depth, with its `from`, kind, found value and
  line — maps to LINK_PYTHON_IMPORT_CERTAIN, LINK_SHELL_INVOCATION_CERTAIN,
  LINK_TS_SPECIFIER_CERTAIN, WALK_NEAREST_FIRST_ONCE
- [ ] AC-3: A dependency found only through a quoted path, a directory
  literal, an ambiguous module name or an unpinned reference is a `maybe`
  row naming the reason, holder and line of the weakest link; no such
  chain is ever `certain`. In `dependents`, the `certain` rows come first
  and the input's own `maybe` rows after them. An opaque file and its
  dependents are `maybe` rows in `floor`, listed once, apart, after the
  input rows, in every walk that has a walked input; a file the input
  part reaches is never a floor row — maps to
  LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE,
  UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON, WALK_CHAIN_IS_ITS_WEAKEST_LINK,
  WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS

- [ ] AC-4: An input given repository-relative, absolute or with `./`
  names the same file; a deleted file a stored reference still names is
  walked to its namers; a `docs/graph/` input is answered `not-code` and
  adds no `incomplete` record — maps to INPUT_FORMS_RESOLVED,
  WALK_DELETED_INPUT_REACHES_ITS_NAMERS
- [ ] AC-5: `affected-tests` lists in `tests` the rows of the input
  walk whose file is in the plant's test class (depth 0 included), each
  with its `via` path; then `always_run` (`declared`, `no-code-edge`);
  then `floor`, the floor rows of test class `test`. Each test is listed
  once, in the first of the three lists that takes it, so a test reached
  and declared is in `tests` only; the text view ends with
  `RECOMMEND_LINE` — maps to AFFECTED_TESTS_ARE_THE_WALK_FILTERED,
  AFFECTED_ALWAYS_RUN_LISTED_APART

- [ ] AC-6: The test class is the plant's `TEST_GLOBS`; a
  `docs/graph/source-index.json` key replaces only its own default, and
  `exclude` changes only the test class — maps to
  TESTS_ARE_THE_PLANTS_TEST_GLOBS, PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY
- [ ] AC-7: `anchors` lists, for each input, the citing knowledge pages
  as facts (`certain` for an exact citation or `repo:` match, `maybe` for
  a bare name or a `repo:` prefix), counts plans, specs and decisions as
  history (named with `--all`), marks an uncited file `uncited`, and makes
  an ambiguous bare-name citation an `ambiguous-citation` record — maps to
  ANCHORS_NAME_CITING_PAGES_OR_UNCITED,
  ANCHORS_BASENAME_IS_MAYBE_AMBIGUOUS_IS_INCOMPLETE
- [ ] AC-8: Every answer the walk cannot give in full exits 0, still
  lists the rows it reached, holds one `incomplete` record with the §6
  reason and subject, and ends its text view with the query's action line
  (`impact` "check by hand", `affected-tests` "run the full suite",
  `anchors` "review by hand"); `--depth 5` completes a chain that
  `--depth 3` cuts — maps to WALK_INCOMPLETE_NAMES_REASON_AND_ACTION,
  PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY
- [ ] AC-9: The first build, the install's own or a query's, writes `.cypress/source-index/index.json` and
  an inner `.gitignore` of exactly `*`, and `git status --porcelain` shows
  nothing there; a second query with no change reuses the cache byte for
  byte; a commit, an uncommitted code edit, a config edit, a `TEST_GLOBS`
  edit or a graft that changes the tool rebuilds it, with a result equal
  to a build from an empty cache — maps to CACHE_WRITTEN_SELF_IGNORED,
  CACHE_REUSED_WHILE_THE_KEY_HOLDS, CACHE_REBUILT_WHEN_THE_KEY_CHANGES,
  GRAFT_REBUILDS_THE_CACHE
- [ ] AC-10: Two builds of the same plant produce byte-identical caches
  that hold no absolute plant path — maps to BUILD_IS_DETERMINISTIC
- [ ] AC-11 (accessibility): The text view is plain line-oriented ASCII
  that carries every status in words (`certain`, `maybe`, the reason, the
  action line), never in color or layout alone; a path with a control or
  non-ASCII character prints as `?`, so a hook or brief reading the output
  cannot receive terminal control sequences — maps to
  OUTPUT_CARRIES_NO_RAW_CONTROL (failure UNSAFE_PATH_TEXT)
- [ ] AC-12 (non-functional): A full build over a 5,000-file repository
  finishes within 5 s and 64 MB peak RSS, and a cache-reusing query on the
  seed-sized plant within 1 s, measured once at verify and recorded, not
  gated (§5) — maps to BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY,
  CACHE_REUSED_WHILE_THE_KEY_HOLDS

### Slice 2

- [ ] AC-13: `symbols NAME` lists each Python `def`, `async def`, `class`,
  module- or class-level assignment and `type` statement that defines NAME
  as a `certain` row found `ast`, with path, line, kind and qualified name;
  a dotted name such as `Store.save` matches the qualified name whole; an
  import, a parameter or a local binding inside a function defines nothing,
  so a name bound only that way is `undefined` with `incomplete` empty —
  maps to SYMBOLS_PYTHON_DEFINITIONS_CERTAIN
- [ ] AC-14: A shell function (`NAME()` or `function NAME`) or a TS/JS
  declaration (`function`, `class`, `interface`, `type`, `enum`, `const`,
  `let`, `var`, after any `export`/`default`/`declare`/`abstract`/`async`)
  is listed as a `maybe` row found `line-reading`, with path, line and kind,
  and is never `certain`; a TS/JS declaration counts only at column 0 or
  after `export`, so an indented declaration without `export` (a function's
  local) is no definition; a declaration inside a comment is no definition —
  maps to SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE
- [ ] AC-15: A name defined in N files lists N definitions, the `certain`
  ones first by path, then the `maybe` ones; the tool never picks one, and
  the text view prints one line per definition — maps to
  SYMBOLS_LIST_EVERY_DEFINITION
- [ ] AC-16: A link-bearing file the index could not read (a syntax error,
  a file over `FILE_MAX_BYTES`) adds one `unreadable-file` record naming
  it, the definitions read elsewhere are still listed, the exit code is 0,
  and the text view ends with `Incomplete: search by hand (...)` — maps to
  SYMBOLS_UNREADABLE_FILE_MAKES_IT_INCOMPLETE
- [ ] AC-17: With `--history`, a file that changed together with an input
  and that no other list holds is a row in the answer's separate `history`
  list: `maybe`, kind and found `history`, with `together` `{count, of}`
  equal to the number of read commits that changed both and the number that
  changed the input; rows are sorted by `count`, highest first; a commit
  that changes more than `HISTORY_MAX_FILES` inventory files adds to no
  `count` and no `of`; `affected-tests` keeps only test-class history rows —
  maps to HISTORY_ROWS_ARE_MAYBE_WITH_THEIR_COUNT
- [ ] AC-18: An answer with `--history` equals the same answer without it
  in every key but `history` and `cache`; a file already in `dependents`, `tests`,
  `always_run` or `floor` is never a history row; without `--history` the
  answer holds no `history` key — maps to HISTORY_ONLY_ADDS
- [ ] AC-19: With `--history`, a shallow clone (any
  `git rev-parse --is-shallow-repository` output but `false`) adds one
  `history-shallow` record naming the repository and still lists the
  history rows its commits give, except its boundary commit (the one whose
  parent the clone does not hold), which is not read; a repository with no commit (or a failing `git log`) adds
  one `history-unavailable` record and no history rows; each text view ends
  with the query's action line; without `--history` neither record appears —
  maps to HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE
- [ ] AC-20: After a commit and an uncommitted edit since the anchor was
  recorded, `anchors --moved --json` equals `anchors <the moved paths>
  --json` in every key but `cache`, each repository-relative path joined
  to its repository's plant-relative path; after `code-anchor.py --record` runs again, it lists
  no input and no file, `incomplete` is empty, and the text view prints
  `MOVED_NONE_LINE` — maps to ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS
- [ ] AC-21: `anchors --moved` exits 0 and holds one `moved-unavailable`
  record when `.cypress/anchor.json` is missing (naming it) or
  `docs/graph/code-anchor.py` is missing (naming it); a repository
  code-anchor labels unverified adds one `moved-unverified` record naming
  it while the other repositories' moved paths are still answered; each
  text view ends with `Incomplete: review by hand (...)` — maps to
  ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE

- [ ] AC-22: The router and `anchors` read a node's `repo:` value by what
  it names on disk, as written, and the owner sees one of three outcomes
  for each value:
  (a) a regular file or a non-empty folder, with or without a trailing
  `/`, claims: a task naming a path under it loads that node by
  `named_path`, and `anchors` lists the node for that path, `certain` when
  the value is the file itself, `maybe` found `repo-prefix` when it is a
  folder holding the path;
  (b) a nested repository (a folder holding `.git`) claims the paths under
  it as a folder does; the plant root (`.`) or a value outside the plant
  claims no path: a file under it that no other page cites is `uncited`,
  and no `incomplete` record is added;
  (c) a value that names nothing on disk (a renamed or deleted folder, a
  comma list, a case that differs from disk, an empty folder) makes every
  `anchors` answer `incomplete`, with one `repo-unresolved` record naming
  the node's page and the value, whose detail ends "correct the node's
  repo:", and the text view ends with `Incomplete: review by hand (...)`;
  the router reads that value as before the ruling and prints no notice.
  Case is matched as written by `anchors` and folded by the router, so a
  task naming `SRC/b.py` loads the `repo: src` node. Routing changes only
  in plants that hold a folder or file value without `/`: the
  llama.cpp plant (7 nodes) and another (3 nodes) load those nodes by
  path from their next graft on, and not before; the seed's own suites do
  not change. With no usable `source_paths.py` beside `graph-lint.py`, the
  route still answers, tier 2 claims nothing, and `--plan` prints
  `inference skipped: HelperUnavailable` — maps to
  REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS

The 8.1.2 criteria (surfacing) state the owner's outcome: after install,
grow or graft the plant is "ready to go from the get-go", the person needs
to know nothing the output does not tell them, and every agent knows the
tool from the kernel and finds it by its question.

- [ ] AC-23: After a fresh `install.sh claude-code` into a temp target, each
  of the four `SKILL_ROUTE_TASKS` tasks (one per query: `impact`,
  `affected-tests`, `anchors`, `symbols`) routed by `graph-lint.py
  --plan-json` from the target loads `skill.source-index`; the placed
  `docs/graph/skills/source-index.md` is byte-identical to the seed's
  `skills/source-index/SKILL.md` and `.claude/skills/source-index/SKILL.md`
  exists; a re-install over a target from which both were removed places
  both again; a re-install over a plant-written
  `docs/graph/tools/source-index.md` and its row in `docs/graph/tools/index.md`
  leaves both byte-identical, with no backup beside either. With a node
  `repo: src` over an existing folder `src/` added to that install, each of
  the three tasks that name `src/app.py` loads that node (`how.kind`
  `named_path`) and `skill.source-index` (`how.kind` `phrase`), and the
  `symbols` task, which names no path, still loads `skill.source-index`
  (the router rule and its cap are SPEC-0002 AC-11). The owner's everyday
  wording reaches the skill too: each of the three `SKILL_ROUTE_PHRASINGS`
  tasks, "what breaks if I change src/app.py", "which tests cover
  src/app.py" and "where is save_order defined", loads `skill.source-index`
  with `how.kind` `phrase` in the fresh install; with the `repo: src` node
  added, the two that name `src/app.py` load that node (`how.kind`
  `named_path`) and `skill.source-index` (`how.kind` `phrase`), and "where
  is save_order defined" still loads `skill.source-index` (the reading of a
  phrase across a path or a code name is SPEC-0002 AC-12) — maps to
  SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS
- [ ] AC-24: An install into a Git work tree holding `src/a.py` prints, after
  the stamp line and before the `NEXT STEP` notices and the closing banner,
  `INSTALL_BUILD_HEAD` and then every line the placed `build` prints from the
  target, each indented two spaces in the installer's log form, among them
  `Cache: built` and the `BUILD_TIME_LINE`; nothing of the installer's own
  output comes between the report and the notices; the install exits 0,
  writes no `docs/graph/source-index.json`, and a following `impact src/a.py`
  reports the cache `reused`. A re-install over a plant whose cache an older
  tool built shows `Cache: rebuilt (build forced)`, so a graft's apply leaves
  the cache current. `install.sh --check`, `--expertise propose` and a refused
  run print no `INSTALL_BUILD_HEAD` and run no build — maps to
  INSTALL_RUNS_THE_BUILD, GRAFT_REBUILDS_THE_CACHE, SOURCE_INDEX_IS_PLACED
- [ ] AC-25: A failed build never fails the install: with a seed copy whose
  `tools/source-index.py` exits 3, the install prints `INSTALL_BUILD_FAILED`
  naming `exit 3` and the rerun command in place of the report, then its
  notices and closing banner, and exits 0; over a fresh non-Git directory
  the report holds the `no-repository` record and its fix line, nothing is
  written under `.cypress/source-index/`, and the install exits 0 — maps to
  INSTALL_RUNS_THE_BUILD (failure INSTALL_BUILD_FAILED)
- [ ] AC-26: Every finding in the `build` text view carries its fix: each
  `incomplete` record line (in turn `no-repository`, `no-test-declaration`,
  `config-refused`, and `repo-unresolved` for `repo: old/lib` and for the
  comma list `repo: src/a.py, src/b.py`) is followed on the next line by
  `  fix: ` and that reason's `BUILD_FIX` text, every reason a `build` can
  give has a `BUILD_FIX` entry, and the view ends with the `build`
  `ACTION_LINE`; `repo: src` over an existing folder gives no record; the
  build exits 0 and still writes the cache; a query over the same plant
  prints no fix line, and `build --json` holds no fix text — maps to
  BUILD_RECORDS_NAME_THEIR_FIX, BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING
- [ ] AC-27: The `build` text view prints the cache line, the count line,
  then `BUILD_TIME_LINE`, which is its last line when there is no record
  and no hint; `build --json` holds `seconds`, a number >= 0; two builds of
  the same plant still write byte-identical caches — maps to
  BUILD_REPORTS_ITS_TIME_AND_COUNTS
- [ ] AC-28: The test-class hints name the files and the file to edit, and
  never make an answer incomplete: two test-named files outside a declared
  `TEST_GLOBS` give one `tests-outside-class` hint, count 2, subject
  `docs/graph/spec-lint.py`, its `HINT_LINE` after the time line and no
  `ACTION_LINE`; a test-named file the config's `exclude` lists is not
  counted; with no `docs/graph/source-index.json`, two non-test files inside
  the test class give one `class-holds-non-tests` hint, count 2, subject
  `docs/graph/source-index.json`; an `exclude` key, even `[]`, ends that
  hint; a refused config gives `config-refused` and no such hint; no hint
  changes the exit code — maps to BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS,
  BUILD_HINTS_EXCLUDE_FOR_NON_TEST_FILES
- [ ] AC-29: `growth-audit.py <plant> <seed>` (the lint) prints, after its
  verdicts, `GROWTH_REPORT_HEAD` (which says "advice, not a verdict") and
  then every line the seed's `tools/source-index.py build` prints from the
  plant root, indented two spaces, a `repo: old/lib` node's
  `repo-unresolved` record and fix line among them; its exit code and its
  `VERDICTS` equal those of the same run with that node removed; `--json`
  carries the lines in `source_index_report`; `--plan` and `--agents` run no
  build; a seed copy whose `tools/source-index.py` exits 3 gives
  `GROWTH_REPORT_FAILED` naming `exit 3` and the same exit code — maps to
  GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT (failure
  SOURCE_INDEX_REPORT_UNAVAILABLE)
- [ ] AC-30: Every session knows the tool before it routes: the seed's
  `core/AGENTS.md` §5 (from the `## 5. ` heading to the next `## `) holds the
  literals `docs/graph/source-index.py` and `skill.source-index`, and the
  file stays within `KERNEL_BUDGET`; seed-lint on the shipped tree reports
  nothing, and fails naming `core/AGENTS.md §5` when either literal is
  removed from that section; a plant receives the line with the kernel's
  usual placement at install and graft — maps to
  KERNEL_NAMES_THE_SOURCE_INDEX
- [ ] AC-31: A config pattern that matches nothing is named with its fix:
  with `always_run: ["tests/t_test.py", "tests/smoek/**"]` and
  `global_inputs: ["package.json"]` in `docs/graph/source-index.json` and no
  `package.json` in the plant, `build --json` holds one
  `config-pattern-unmatched` hint, subject `docs/graph/source-index.json`,
  count 2, `patterns` `always_run: tests/smoek/**` then
  `global_inputs: package.json`; the text view prints its `HINT_LINE` and
  at once its `HINT_FIX` line (`  fix: ` and the text), no `ACTION_LINE`;
  `incomplete` is empty, the exit code is 0 and the cache is written; with
  no config file, a config that sets no `global_inputs`, or a refused
  config, there is no such hint — maps to
  BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING
- [ ] AC-32: The closing action line is cut where the record list above it
  is cut: with 41 `input-not-found` records (`TEXT_MAX_ROWS` + 1), `impact`'s
  text view ends with the `ACTION_LINE` naming the first 40 records,
  `gone/f01.py` to `gone/f40.py`, then `ACTION_MORE` with `{k}` 1; with
  `--all` it names all 41 and no `ACTION_MORE`; `--json`'s `incomplete`
  holds all 41, with `--all` or without; the `build` `ACTION_LINE` keeps
  `{n}` the count of every record when its list is cut, so the owner is told
  the whole count of setup items — maps to
  ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS

Acceptance criteria are checked off when the increment that
implements them passes its gates.

## 10. Test mapping

(Authored by `tester`, 2026-10-07, review `tester-s10`.) One case per contract
in one new suite, `tests/test-source-index.sh`, a gate step in `tests/run.sh`;
the placement contract is one E case in its owner suite,
`tests/test-full-install.sh`. A failure mode is an arm of the case whose
fixture already sets it up, never a case of its own, except `USAGE_REFUSED`,
which no contract fixture reaches. Cases follow the
code-anchor suite: synthetic Git plants built under a temp directory, Git with
a HOME of its own, the tool and its siblings copied to `<plant>/docs/graph/`,
run from the plant root; each case carries its label and the slugs it asserts,
its OK line reads `X4NN <SLUG>: … — OK`, and `SOURCE_INDEX_ONLY=X425,X431`
runs a subset. Labels `X425` to `X449` and `E15` are reserved here.

Slice 2 (`tester-slice2-s10`, 2026-10-07): labels `X450` to `X459`, one case
per slice-2 contract in the same suite, each slice-2 failure an arm of its
contract's case. The file cells read `(new case)` until RED lands (binding
below). Fixtures, all from §4 "Slice 2" and §6: history plants are synthetic
repositories with scripted commits, author and committer dates fixed, the
plant's own files committed first and apart from the counted commits; the
shallow plant is cloned with a `file://` URL, because Git ignores `--depth`
for a local path; the moved and claim cases also copy `code-anchor.py` and
`graph-lint.py` into `<plant>/docs/graph/`. X445 and X447 return to
`pending`: slice 2 turns one X445 arm and widens `USAGE_REFUSED`.

Surfacing 8.1.2 (`tester-R-8.1.2`, 2026-10-09): labels `X460` to `X468`;
one case per 8.1.2 contract in the same suite, each failure an arm of its
contract's case; the growth-audit contract is `X468`, a scenario of
`tests/test-growth-audit.sh`; KERNEL_NAMES_THE_SOURCE_INDEX is two seed-lint
`TEXT_RULES` rows.

Binding (`tests/seed-lint.py` `check_spec_test_mapping`): a row's file cell
carries the bare path only once the case exists in that file; until RED lands
the cell reads `(new)` or `(new case)`, which neither the file check nor the
label check binds. RED replaces it with the bare path.

Not tested here, by design: the helper extraction (`tools/source_paths.py`),
proved by the code-anchor, growth-audit, tool-help and full-install suites
with no assertion edited (grill §10); placement mechanics of `install.sh`
(SPEC-0001); the §5 timings (measured once at verify, not gated).
AC-12 is that measurement (grill §10), recorded at verify, so no row maps it.

Readings the tests take where §4 leaves a detail to §6 (each confirmed by
`architect-fix`, 2026-10-07; §4 and §6 now state it):
- `SOURCE_INDEX_IS_PLACED`: the config check runs after the install and
  before the `build`; since 8.1.2 the install runs a build of its own, so the
  cache check of this reading is struck (INSTALL_RUNS_THE_BUILD owns it).
- `UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON`: the `asset` record's `base`
  is the plant-relative path with the `?raw` query cut, ending in `a.css`
  (§6 "Unresolved records").
- `LINK_SHELL_INVOCATION_CERTAIN`: "one link to each target" is exactly one
  link per holder and target; a quoted `invoke` argument is not also a
  `path-literal` link (§6 "any other quoted string").
- `PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY`: a test that is both declared and
  has no code link reports `declared` (§6 lists it first).

Readings RED R1 (`tester-R1`) takes where §4 and §6 name no value; the
architect confirmed all of them on 2026-10-07 (`architect-readings`), and §4
and §6 now state each:
- `LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE`: a `directory` link has kind
  `path-literal` (the one kind a quoted string that is no import or invoke
  takes).
- `WALK_NEAREST_FIRST_ONCE`: `import a` beside `a.py` is found `resolved` (the
  Python module search), `python3 b.py` beside `b.py` is found `exact`.
- `WALK_INCOMPLETE_NAMES_REASON_AND_ACTION`: the subject of `global-input`,
  `input-not-found`, `ambiguous-input` and `outside-plant` is the input as
  given; of `depth-cap` the file at the cut depth; of `config-refused`
  `docs/graph/source-index.json`; of `repository-unreadable` the repository
  path; the text view's last line starts with the query's `ACTION_LINE` and
  names the reason.
- `CACHE_UNREADABLE`: the cache reason holds the word `unreadable`.
- `BUILD_IS_DETERMINISTIC`: "answers from the copied cache unchanged" is cache
  status `reused` in the copy.

| Contract / Failure | Test name | Test file | Level | Status |
|---|---|---|---|---|
| BUILD_INVENTORIES_THE_CODE_OF_EVERY_GOVERNED_REPOSITORY | X425 case_build_inventory | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| SEED_PLACED_FILES_ARE_NOT_THE_PLANTS_CODE | X519 case_seed_placed_scope: an install of the five hosts into a plant with its own files, one of them under `.claude/` and two under agent directories; `build`, `impact` and `symbols` | tests/test-source-index.sh | integration (synthetic Git plant, real install); red on arrival (the build listed 60 files, the placed ones among them) | green |
| BUILD_IS_DETERMINISTIC | X426 case_build_deterministic | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_WRITTEN_SELF_IGNORED | X427 case_cache_self_ignored: arm (a) | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_REUSED_WHILE_THE_KEY_HOLDS | X428 case_cache_reused; arm m4, a tracked `d/` replaced by a symlink to an outside directory: an edit there leaves the second query `reused` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_REBUILT_WHEN_THE_KEY_CHANGES | X429 case_cache_rebuilt: arms (a) to (d) and (f), one per key change, (f) another Python major.minor in the key | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| GRAFT_REBUILDS_THE_CACHE | X430 case_graft_rebuilds; amended 8.1.2: the re-install's output holds `Cache: rebuilt (build forced)` and the next query reports `reused` (was: the installer left the cache and the query rebuilt it); X430's last two checks rewritten in RED | tests/test-source-index.sh | integration (install.sh over a temp plant) | green |
| LINK_PYTHON_IMPORT_CERTAIN | X431 case_link_python_import: exactly seven certain import links, five found exact (three loads by file path) and two resolved; no path-literal link from a load argument | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| LINK_SHELL_INVOCATION_CERTAIN | X432 case_link_shell_invocation | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE | X433 case_link_path_literal: the anchored `frontmatter.py` path no load call takes is a maybe path-literal link; arm joins, the path joins of `tools/j.py`, `tools/w.py`, `tests/j.sh` and `src/ext/e.ts`, each link at the join's start line | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| LINK_TS_SPECIFIER_CERTAIN | X434 case_link_ts_specifier: six files, the sixth the line-join arm | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON | X435 case_unpinned_reference; arm R1, `import "~/x"` is opaque `unmapped-specifier`, and `bun:test` and `WORK / "scratch" / name` hold no link and no record; arm baseUrl, under `baseUrl: "."` with no matching `paths`, `~/gone`, `#internal` and `Foo/bar` (no file) are each opaque `unmapped-specifier` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| TESTS_ARE_THE_PLANTS_TEST_GLOBS | X436 case_test_globs | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| PLANT_CONFIG_REPLACES_EACH_DEFAULT_KEY | X437 case_plant_config_keys | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| WALK_NEAREST_FIRST_ONCE | X438 case_walk_nearest_first: certain rows first, then a maybe row | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| WALK_CHAIN_IS_ITS_WEAKEST_LINK | X439 case_walk_weakest_link | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS | X449 case_walk_floor: `impact a.py` then `impact z.py`, JSON and the text view; arm D4, `impact a.py --depth 1` keeps the floor `o.py`, `p.py` and is incomplete by `depth-cap` `b.py` alone | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| WALK_DELETED_INPUT_REACHES_ITS_NAMERS | X440 case_walk_deleted_input | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| INPUT_FORMS_RESOLVED | X441 case_input_forms | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| WALK_INCOMPLETE_NAMES_REASON_AND_ACTION | X442 case_walk_incomplete: arms (a) to (h), one per reason the contract lists | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| INPUT_IN_AN_UNREAD_LANGUAGE_IS_INCOMPLETE | X481 case_unread_language: a Go input, `impact` and `affected-tests`; a Python input not | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| JAVA_IMPORTS_AND_SAME_PACKAGE_REFERENCES_ARE_LINKS | X960 case_java_links: type, static, wildcard, ambiguous, JDK and library imports; same-package names; comment, literal and text-block blanking; Java tests through `affected-tests` at two depths | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| SYMBOLS_READ_JAVA_TYPES_AND_SQL_CREATE_STATEMENTS_AS_MAYBE | X961 case_java_sql_symbols: nested and annotation Java types, each SQL `CREATE` form, a migration with no outbound link | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| THYMELEAF_FRAGMENTS_AND_VIEW_NAMES_ARE_LINKS | X962 case_thymeleaf: `th:` fragments, Java view names, an `.html` file outside `resources/templates` | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| YAML_AND_COMPOSE_PATHS_ARE_LINKS | X963 case_yaml_compose: build context, bind mounts, secrets with a quoted `#`, `classpath:` locations, the scalars that name nothing | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| CLASSPATH_RESOURCES_NAMED_IN_JAVA_ARE_LINKS | X964 case_classpath_resources: resource names, a directory string, a route string, `affected-tests` of a fixture, `always_run` and `RUNNABLE` | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| DOCKERFILE_COPY_SOURCES_ARE_LINKS | X965 case_dockerfile: files, a directory over `DIR_LINK_MAX`, stage, glob, variable and URL sources | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| NGINX_INCLUDES_MAP_THROUGH_COMPOSE_MOUNTS | X966 case_nginx: a mounted include, an image file, a glob and a secrets path | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| STACK_READERS_LEAVE_THE_EARLIER_LANGUAGES_UNCHANGED | X967 case_stack_guard: the earlier links as before, Java read, Kotlin `language-not-read` | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (every `.java`, `.yaml`, `Dockerfile` and nginx file was language `other`) | green |
| AFFECTED_TESTS_ARE_THE_WALK_FILTERED | X443 case_affected_tests_filtered: certain rows first, then a maybe row | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| AFFECTED_ALWAYS_RUN_LISTED_APART | X444 case_affected_always_run: the opaque test in `floor`, the JSON and Markdown fixtures in no list | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| TEST_REACHING_CODE_OVER_HTTP_IS_INCOMPLETE | X482 case_over_http: a loopback-URL end-to-end test, `affected-tests` and `build` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| ANCHORS_NAME_CITING_PAGES_OR_UNCITED | X445 case_anchors_citing_pages: the `repo:` arm under option D, `repo: src/` (r2) and `repo: src` (r3) each a `maybe` `repo` fact found `repo-prefix` for `src/a.py`, `src` a plain folder; `lib/b.py` uncited | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| ANCHORS_BASENAME_IS_MAYBE_AMBIGUOUS_IS_INCOMPLETE | X446 case_anchors_basename | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| OUTPUT_CARRIES_NO_RAW_CONTROL | X448 case_output_no_raw_control: names holding ESC, U+202E and the byte 0xFF, text and `--json` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| SOURCE_INDEX_IS_PLACED | E15 SOURCE_INDEX_IS_PLACED; amended 8.1.2: the check that no `.cypress/source-index/` exists after the install is struck (INSTALL_RUNS_THE_BUILD owns the cache an install writes); the config check stays | tests/test-full-install.sh | integration (fresh install) | green |
| SYMBOLS_PYTHON_DEFINITIONS_CERTAIN | X450 case_symbols_python: the ten names each list one `certain` definition found `ast` in `pkg/a.py`, with line, kind and qualified name; `Store.save` lists what `save` lists; `x` and `path` `undefined`; `incomplete` empty; arm deep (§5 S1, the reader never descends into expressions), `deep.py` holding `x = a+a+...` (1,000 terms) then `def deep_ok():`: `deep_ok` lists one `certain` definition in `deep.py` and no `unreadable-file` record names it; arm GRAPH_ONLY, `docs/graph/tool.py` holding `GRAPH_ONLY = 1`: `GRAPH_ONLY` `undefined`, `not_read` `["docs/graph/", ".cypress/"]`, the text view of `symbols GRAPH_ONLY` prints `UNDEFINED_LINE` naming both | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE | X451 case_symbols_line_read: the twelve names in `install.sh` and `src/m.ts` each list one `maybe` definition found `line-reading`, with line and kind; `fake`, `z` and `y` `undefined`; arm indent, in `src/m.ts` `function i(` holds the indented `const local =` and `function nested(`, both `undefined`, and `namespace N {` holds the indented `export function ns(`, one `maybe` `function`; every other declaration line at column 0 | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| SYMBOLS_LIST_EVERY_DEFINITION | X452 case_symbols_every_definition: `parse` lists four definitions, the three `certain` ones by path, then the `maybe` one; `Reader.parse` lists the method alone; the text view of `symbols parse` prints one line per definition | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| SYMBOLS_UNREADABLE_FILE_MAKES_IT_INCOMPLETE | X453 case_symbols_unreadable: `run` lists `ok.py`; one `unreadable-file` record each for `bad.py` and `big.js`; the text view's last line is the `symbols` `ACTION_LINE` naming both | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| HISTORY_ROWS_ARE_MAYBE_WITH_THEIR_COUNT | X454 case_history_counts: `affected-tests` holds `tests/t_b.sh` `maybe` `history` `{count: 2, of: 3}`; `impact` holds it, then `c.py` `{count: 1, of: 3}`; no history row `certain`; `tests/t_wide.sh` in no list | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| HISTORY_ONLY_ADDS | X455 case_history_only_adds: the `--history` answer equals the plain one in every key but `history` and `cache`, the plain one has no `history` key; `history` holds `d.py` alone (`b.py` stays in `dependents`, `o.py` in `floor`) | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE | X456 case_history_incomplete: arm (a), `git clone --depth 2 file://<origin>`, the origin's last three commits `a.py` with `tests/t_old.sh`, `a.py` alone, `a.py` with `tests/t_new.sh`: one `history-shallow` record naming `.`, `history` holds `tests/t_new.sh` with `together` `{count: 1, of: 1}` and no `tests/t_old.sh` (the parentless boundary commit is not read); arm (b), no commit and an untracked `a.py`: one `history-unavailable` record naming `.`; each text view ends with the `affected-tests` `ACTION_LINE`; without `--history` neither record | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS | X457 case_anchors_moved: anchor recorded by the placed `docs/graph/code-anchor.py`, then a commit in nested `Cypress/` and an uncommitted `run.sh` edit; `anchors --moved` equals `anchors Cypress/tools/x.py run.sh` in every key but `cache`; after a second `--record`, no input, no file, `incomplete` empty, `MOVED_NONE_LINE` | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE | X458 case_anchors_moved_incomplete: arms (a) no `.cypress/anchor.json`, (b) the recorded `Cypress` commit replaced by one the clone lacks, `run.sh` edited, (c) no `docs/graph/code-anchor.py`, (d) a placed `code-anchor.py` with no `moved_list` (placed before slice 2), (e) a placed `code-anchor.py` whose `moved_list` returns a `paths` string, (f) a placed `code-anchor.py` whose `moved_list` raises `Unrecorded` with no `ANCHOR_NAME`; each text view ends with the `anchors` `ACTION_LINE` and prints no traceback | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| ANCHORS_MOVED_SKIPS_A_NESTED_WORK_TREE | X483 case_moved_nested_work_tree: `git worktree add wt/side` under the plant, `run.sh` edited | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS | X459 case_repo_claim, the §4 fixture, `anchors` and the seed's `graph-lint.py --plan-json` run in one plant: arm path, `anchors` lists `repo: src/lib/a.py` `certain` `exact` and `repo: src/lib/` and `repo: src` `maybe` `repo-prefix` for `src/lib/a.py`, both folders for `src/lib/c.py`, `repo: src` for `src/b.py`, `repo: CMakeLists.txt` `certain` for `CMakeLists.txt`, and the router loads the `repo: src/lib/a.py`, `repo: src/lib/`, `repo: src` and `repo: CMakeLists.txt` node by `named_path` for those four tasks; arm root+outside, `vendor/x/y.py` (a nested repository) anchored `maybe` `repo-prefix` by the `repo: vendor/x` node and its task loads that node by `named_path`, and `repo: .`, `repo: ../elsewhere` and `repo: vendor/x` add no `incomplete` record; arm unresolved (REPO_VALUE_UNRESOLVED); arm case, `repo: Src` claims nothing in `anchors` and the `SRC/b.py` task loads the `repo: src` node; arm helper-absent (HELPER_ABSENT_BESIDE_GRAPH_LINT); security arms (`security-D`): D4, a node `repo: /proc/self` claims nothing in either tool (`proc/self/x.py` uncited, the `proc/self/status` task loads no node by `named_path`) and adds no `incomplete` record; D5, `link-out`, a symlink in the plant to a directory outside it that holds `.git` and `z.py`, claims nothing in either tool, is not in the cache key's `repositories`, and `build` inventories no file under it; D6, `pipe`, a FIFO in the plant (`mkfifo`), adds one `repo-unresolved` record, and `graph-lint.py --plan-json` returns within 20 s (it does not block); D1's no-stat for an outside value is a code-review check, not an arm; Platform probe (`devils-advocate-8.1.2` 7): the arm case and the `repo: Src` record of arm unresolved run only on a case-sensitive file system, as §6 "Helper" states; the case first writes `probe` in its temp plant and stats `PROBE`, and when that stat finds the file it skips those two checks with a printed reason (the CI's macOS leg, APFS by default), every other arm running | tests/test-source-index.sh | integration (synthetic plant, the seed's graph-lint.py placed) | green |
| GIT_UNAVAILABLE | X442 case_walk_incomplete: arm (f), PATH holds python3 and no git; an existing cache left byte-identical | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| NO_GOVERNED_REPOSITORY | X442 case_walk_incomplete: arm (i), a plant root that is no Git work tree | tests/test-source-index.sh | integration (synthetic plant) | green |
| REPOSITORY_UNREADABLE | X442 case_walk_incomplete: arm (j), a nested governed repository with a corrupt index; the root repository still answers; arm (m3), a git that fails only `ls-files` in `vendor/lib` names `vendor/lib`, not `.` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CYPRESS_DIR_ABSENT | X427 case_cache_self_ignored: arm (b), no `.cypress/`; status `not-written`, `.cypress/` not created | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_PATH_UNSAFE | X427 case_cache_self_ignored: arm (c), `.cypress/source-index` a symlink to a directory outside the plant; status `not-written`, the target untouched | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_IGNORE_ALTERED | X427 case_cache_self_ignored: arm (d), an inner `.gitignore` holding `!index.json` is rewritten to `*` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_UNREADABLE | X429 case_cache_rebuilt: arm (e), `index.json` not JSON, then valid JSON of another schema | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| CACHE_WRITE_FAILED | (no test: the temp file and atomic replace are the helper's write, whose fault path tests/test-code-anchor.sh proves; a lost cache is rebuilt on the next query) | — | — | skipped |
| TSCONFIG_UNREADABLE | X435 case_unpinned_reference: the `extends` arm (`alias-config-unavailable`), whose holder's relative import still resolves | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| TEST_DECLARATION_UNAVAILABLE | X442 case_walk_incomplete: arms (g) `no-test-declaration` and (h) `no-test-files` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| PLANT_CONFIG_REFUSED | X442 case_walk_incomplete: arm (e), an unknown key; `config-refused` with the error as detail | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| INPUT_NOT_IN_INDEX | X441 case_input_forms, and X442 case_walk_incomplete: arms (b) `input-not-found`, (c) `ambiguous-input`, (k) `outside-plant` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| USAGE_REFUSED | X447 case_usage_refused: an unknown query or option, `--depth 0` and `--depth 6`, no path; `--help` exits 0; slice-2 arms: `--history` on `anchors` and on `symbols`, `--moved` on `impact`, `anchors` with no path and no `--moved`, `anchors --moved a.py` and `anchors --moved -`, and `symbols` names `NAME_RE` refuses whole (`a..b`, and a name ending in a newline); each writes no cache | tests/test-source-index.sh | integration (CLI) | green |
| UNSAFE_PATH_TEXT | X448 case_output_no_raw_control: the ESC arm; the text view shows `?`, `--json` escapes it | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| FILE_NOT_REGULAR | X435 case_unpinned_reference: a tracked file replaced by a FIFO is opaque `unreadable`, line null, and the query does not block; X425 holds the symlink arm (a record, never a holder) | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| INPUT_EXHAUSTS_A_PARSER | X435 case_unpinned_reference: a Python file over `FILE_MAX_BYTES` (its blob hash still listed) and one holding a NUL byte are opaque `unreadable` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| DIRECTORY_LITERAL_TOO_WIDE | X433 case_link_path_literal: `"/"`, `"./"` and `"$ROOT/"` link nothing; a directory over `DIR_LINK_MAX` makes its holder opaque `walks-tree` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| TSCONFIG_EXTENDS_CYCLE | X434 case_link_ts_specifier: an `extends` cycle keeps the relative import and makes the alias holder opaque `alias-config-unavailable` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| GIT_PATH_ARGUMENT | X435 case_unpinned_reference: `./--exec=x`, `./:(top)q`, `./*` stay `relative-no-file` records and a path past the root `outside-repository`, the `generated` record still found beside bases under a symlinked directory and an ungoverned nested work tree (arm m2), and the build complete | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| NON_UTF8_PATH | X448 case_output_no_raw_control: the 0xFF arm, decoded as U+DCFF in `--json`; on a filesystem that refuses a non-UTF-8 name (APFS, EILSEQ) the arm cannot be built, and the case says SKIPPED for it in its OK line | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| DEFINITIONS_UNREADABLE | X453 case_symbols_unreadable: the `bad.py` (syntax error) and `big.js` (over `FILE_MAX_BYTES`) arms; the FIFO and non-UTF-8 forms reach `symbols` through the same `opaque` `unreadable` record X435 proves | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| LINE_READ_DECLARATION_IN_TEXT | X451 case_symbols_line_read: arm text, a here-document line `function hx() {` in `install.sh` and a template-literal line `function tx() {` at column 0 in `src/m.ts` each list one `maybe` definition; `const a1 = 1, b1 = 2` at column 0 defines `a1` and leaves `b1` `undefined` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| HISTORY_SHALLOW | X456 case_history_incomplete: arm (a) | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| HISTORY_UNAVAILABLE | X456 case_history_incomplete: arm (b); the failing and timed-out `git log` triggers give the same record and are not separate arms | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| HISTORY_BULK_COMMIT | X454 case_history_counts: the commit of `a.py` with `HISTORY_MAX_FILES` other inventory files adds to no `count` and no `of` | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| MOVED_LIST_UNAVAILABLE | X458 case_anchors_moved_incomplete: arms (a), (c), (d), (e) and (f), `moved-unavailable` naming `.cypress/anchor.json`, then `docs/graph/code-anchor.py` three times (no input in (e)), then `.cypress/anchor.json` (the fallback subject, no traceback) | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| MOVED_REPOSITORY_UNVERIFIED | X458 case_anchors_moved_incomplete: arm (b), `moved-unverified` naming `Cypress`, `run.sh` still an input and answered | tests/test-source-index.sh | integration (synthetic Git plant, scripted commits) | green |
| REPO_VALUE_UNRESOLVED | X459 case_repo_claim: arm unresolved, `anchors` holds one `repo-unresolved` record for each of the `repo: old/lib`, `repo: gone` and `repo: Src` nodes, subject the page, detail `REPO_UNRESOLVED_DETAIL` naming the value, and its text view ends with the `anchors` `ACTION_LINE`; the `old/lib/z.py` task loads the `repo: old/lib` node by `named_path` (the reading from before the ruling), and the router adds no notice for any `repo:` value; the `repo: Src` record runs only on a case-sensitive file system, by the probe of the REPO_CLAIM row | tests/test-source-index.sh | integration (synthetic plant, the seed's graph-lint.py placed) | green |
| HELPER_ABSENT_BESIDE_GRAPH_LINT | X459 case_repo_claim: arm helper-absent, no `source_paths.py` beside `graph-lint.py` and a node `repo: src/lib/`: the `src/lib/a.py` task's `--plan-json` exits 0, `notices` holds `{code: inference_skipped, text: "inference skipped: HelperUnavailable"}`, and no LOAD entry is `named_path` | tests/test-source-index.sh | integration (synthetic plant, the seed's graph-lint.py placed) | green |
| SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS | X460 case_skill_routes (8.1.2): a fresh `install.sh claude-code` into a temp target: the placed skill node byte-identical to `skills/source-index/SKILL.md`, its `.claude/skills/` projection present, `--plan-json` for each `SKILL_ROUTE_TASKS` task loads `skill.source-index`, and for each `SKILL_ROUTE_PHRASINGS` task loads it by `phrase`; a re-install after the plant wrote its own `docs/graph/tools/source-index.md` and a row in `tools/index.md` leaves both byte-identical with no backup; arm owned-path (the owner's option (a), plan §12 question 12): a node `repo: src` over an existing `src/` added, each `SKILL_ROUTE_TASKS` and `SKILL_ROUTE_PHRASINGS` task naming `src/app.py` loads that node by `named_path` and the skill by `phrase`, each `symbols` task loads the skill by `phrase` (amended 2026-10-09, `architect-8.1.2i`); arm SKILL_NAME_HELD_BY_THE_PLANT is the existing seed-skill backup path and gets no arm | tests/test-source-index.sh | integration (temp install) | green |
| BUILD_REPORTS_ITS_TIME_AND_COUNTS | X461 case_build_report_time (8.1.2): `build` text view: cache line, count line, `Built in <n.nn> s.` last; `build --json` `seconds` a number >= 0; the cache bytes equal across two builds (BUILD_IS_DETERMINISTIC unchanged) | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING | X462 case_build_repo_values (8.1.2): `repo: old/lib` and `repo: src/a.py, src/b.py` each one `repo-unresolved` record, `repo: src` none; the text view ends with the `build` `ACTION_LINE`; exit 0; the cache written; arm unnamed (REPOSITORY_UNNAMED) | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| REPOSITORY_UNNAMED | X462 case_build_repo_values (8.1.2, `devils-advocate-8.1.2` 1a): arm unnamed, an arm of the BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING case: a nested Git work tree `vendor/lib/` with its own commit and no node naming it gives one `repository-unnamed` record, subject `vendor/lib`, its `BUILD_FIX` line under it, and no inventory path under `vendor/lib/`; arm ignored (`vendor/lib/` in the root's `.gitignore`) and arm named (`repo: vendor/lib`) give none; an `impact` over the plant holds no such record | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS | X463 case_build_tests_outside_class (8.1.2): arms (a) no `TEST_GLOBS`, (b) a `TEST_GLOBS` matching nothing, (c) two test-named files outside the class and one excluded by the config; the records and hints as §4 states; (c) has no `ACTION_LINE` | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| BUILD_HINTS_EXCLUDE_FOR_NON_TEST_FILES | X464 case_build_hint_exclude (8.1.2): arms no config, `{"exclude": []}`, a refused config | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING | X466 case_build_hint_config_patterns (8.1.2): the §4 plant: one `config-pattern-unmatched` hint, count 2, `patterns` `always_run: tests/smoek/**` and `global_inputs: package.json`, its `HINT_LINE` then its `HINT_FIX` line, exit 0, no `ACTION_LINE`; arms no config and a config with no `global_inputs` (no such hint), a refused config (no such hint) | tests/test-source-index.sh | integration (synthetic Git plant) | green |
| KERNEL_NAMES_THE_SOURCE_INDEX | (8.1.2) two `TEXT_RULES` rows of seed-lint, run on the real tree; no new case: a declarative rule is proved by the run (ADR-0023; doctrine text carries no test of its own), and X381 already proves that a `require` row fires | tests/seed-lint.py | lint (real tree) | green |
| BUILD_RECORDS_NAME_THEIR_FIX | X465 case_build_fix_lines (8.1.2): arms (a) no repository, (b) no `TEST_GLOBS`, (c) a refused config: each record line followed at once by `  fix: ` and its `BUILD_FIX` text; an `impact` over arm (b) prints no fix line; `build --json` holds no fix text; the text view ends with the `build` `ACTION_LINE` "Incomplete: <n> setup item(s) above, each with its fix (", so the case file's `ACTION` prefix for `build` changes with it | tests/test-source-index.sh | integration (synthetic plant) | green |
| INSTALL_RUNS_THE_BUILD | X467 case_install_runs_build (8.1.2): an install into a Git work tree holding `src/a.py`: `INSTALL_BUILD_HEAD` and the indented build lines (`Cache: built`, the time line) after the stamp line and before the closing banner, exit 0, a following `impact src/a.py` reports `reused`, no `docs/graph/source-index.json`; arm: a fresh directory with no governed repository, the `no-repository` record and its fix line, no `.cypress/source-index/`, exit 0; arm: `--check` over the installed target prints no `INSTALL_BUILD_HEAD`; security arms (`security-8.1.2`): A1, the target commits `docs/graph/fnmatch.py` and `docs/graph/json.py`, each writing a marker file when imported: after the install no marker exists and the report's lines are printed; A4, in A1's target a node `repo: old/\x1b[31mlib`: the install output shows `?` there and holds no byte 0x1b; A3, a seed copy whose `tools/source-index.py` writes the bytes `\xff\xfe` to stdout and exits 0: the install exits 0 and prints the closing banner | tests/test-source-index.sh | integration (temp install) | green |
| INSTALL_BUILD_FAILED | X467 case_install_runs_build (8.1.2): an arm of the INSTALL_RUNS_THE_BUILD case: a seed copy whose `tools/source-index.py` exits 3 gives `INSTALL_BUILD_FAILED` naming `exit 3`, the closing banner after it, and exit 0; A2 (`security-8.1.2`): that fake tool also writes `\x1b[2J` and `MARK-OUT` to stdout and `MARK-ERR` and `\x1b]0;x\x07` to stderr before it exits 3, and the install's stdout and stderr hold neither marker and no byte 0x1b or 0x07 | tests/test-source-index.sh | integration (temp install) | green |
| GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT | X468 scn_x468 (8.1.2): a temp install with a `--plan` record and a node `repo: old/lib`: the lint prints `GROWTH_REPORT_HEAD` and the indented `repo-unresolved` line after its verdicts, its exit code equal to the same run with the node removed; `--json` `source_index_report`; `--plan` runs no build (no `.cypress/source-index/` after it) | tests/test-growth-audit.sh | integration (temp install) | green |
| SKILL_NAME_HELD_BY_THE_PLANT | (8.1.2) no arm: the seed-skill backup path SPEC-0001 BACKUP_BEFORE_REPLACE already holds | — | — | skipped (owned by SPEC-0001 BACKUP_BEFORE_REPLACE) |
| SOURCE_INDEX_REPORT_UNAVAILABLE | X468 scn_x468 (8.1.2): an arm of the GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT case: a seed copy whose `tools/source-index.py` exits 3 gives `GROWTH_REPORT_FAILED` naming `exit 3` and the same exit code; A2 (`security-8.1.2`): the fake tool also writes `\x1b[2J` and `MARK-OUT` to stdout and `MARK-ERR` and `\x1b]0;x\x07` to stderr before it exits 3: growth-audit's output holds neither marker and no byte 0x1b or 0x07, and `--json` `source_index_report` is empty | tests/test-growth-audit.sh | integration (temp install) | green |
| ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS | X470 x470 (8.1.2, graft finding F2): the §4 plant: `impact` over the 41 missing inputs ends with the `ACTION_LINE` naming `gone/f01.py` to `gone/f40.py` and `ACTION_MORE` with 1, the record list above it cut with its more-line; with `--all` all 41 and no `ACTION_MORE`; `--json` 41 records | tests/test-source-index.sh | integration (synthetic Git plant); red on arrival (the action line names all 41 records, no ACTION_MORE) | green |
Status values: `red` (test exists, fails), `green` (test exists,
passes), `pending` (test not yet written), `skipped` (with reason).

## 11. Open questions

| Question | Why it matters | Current assumption | Owner | Resolves by |
|---|---|---|---|---|

The three 8.1.2 questions were ruled by the owner on 2026-10-07 (plan §12
questions 12 to 14): option (a) for skill routing, SPEC-0002
`PATH_ROUTE_ADDS_SEED_SKILL_PHRASES` and the owned-path arm of
SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS; an inventory-narrowing key is
slice-3 work, recorded in §2 and not specified; a config pattern that
matches no file is a hint with its fix,
BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING.

A spec with open questions is unsigned. Sign off (§0) only when the
table is empty or every row's "current assumption" is recorded as a
flagged assumption in grill.md §12. Sign-off keeps the status `draft`;
`active` lands with the spec's first RED tests (test-first COMMIT),
`implemented` when every contract is green.

## 12. Changelog

- 2026-10-07 — created in `draft` (`architect-s4b`): §4 to §8.
- 2026-10-07 — amended after review `reviewer-spec` (`architect-amend`): one walk with three link kinds.
- 2026-10-07 — joint-pass step 3: §3 and §9 (`product-s3s9`), §10 (`tester-s10`), §5 and seven §7 abuse cases (`security-s5s7`).
- 2026-10-07 — step-3 returns applied (`architect-fix`): placement checked before any query; asset `base` with the query cut; an import or invoke string is never also a path literal; `declared` before `no-code-edge`; contract `OUTPUT_CARRIES_NO_RAW_CONTROL` added; `named` defined as a walk step; the four bounds `FILE_MAX_BYTES`, `DIR_LINK_MAX`, `EXTENDS_MAX`, `CACHE_MAX_BYTES`; `mkdir` in `DIR_FD_CALLS`; `unresolved` gains `kind` and a null `base` for `outside-repository`, and comes only from import and invoke references; the helper's `git` takes an answer exit set and stdin.
- 2026-10-07 — devils-advocate verdicts applied (`architect-da`): the floor (the `maybe` rows every input reaches: opaque holders and their dependents) listed once and apart after the input rows, `certain` rows first, contract `WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS` added and `WALK_CHAIN_IS_ITS_WEAKEST_LINK` and `AFFECTED_ALWAYS_RUN_LISTED_APART` amended; `no-code-edge` only for link-bearing languages; `exact` no longer claimed for path literals; §6 "Helper" names the four interface changes code-anchor gets; the input normalizer is `plant_relative`, the helper's `relative` stays a predicate; the Python major.minor joins the cache key (an arm of `CACHE_REBUILT_WHEN_THE_KEY_CHANGES`); the Python floor corrected to 3.12; the TS/JS line join (`JOIN_MAX`, an arm of `LINK_TS_SPECIFIER_CERTAIN`); AC-11 remapped to `OUTPUT_CARRIES_NO_RAW_CONTROL` at product's request (mapping only).
- 2026-10-07 — section 9 aligned with the floor (`product-ac5`): AC-3 and AC-5 state the `floor` list and the one-list precedence tests, always_run, floor.
- 2026-10-07 — plan §12 question 5 closed (`architect-q5`), the owner accepting recommendation (b): a Python load by file path (`spec_from_file_location` or `run_path` over a path anchored at `__file__`, the two shapes of §6 "Links") is a `certain` `import` link found `exact`, an arm of `LINK_PYTHON_IMPORT_CERTAIN`; a missing target is `relative-no-file`; `LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE` now takes an anchored path no load call takes; §2 links line and a §8 example (`plant_walk.py`) added.
- 2026-10-07 — RED for plan increments 3 to 7 (`tester-R1`): §10 bound to `tests/test-source-index.sh` (X425 to X449) and `tests/test-full-install.sh` E15, every row `red`; rows added for `OUTPUT_CARRIES_NO_RAW_CONTROL` (X448), `WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS` (X449) and the security failures, each an arm of its contract's case; status `active` with the first RED tests (§11).
- 2026-10-07 — RED R1 readings ruled (`architect-readings`), all confirmed, none amended, no test change: a `directory` link's kind is `path-literal`; `import a` beside `a.py` is found `resolved` and `python3 b.py` beside `b.py` `exact`; §6 "Incomplete" gains a Subject column (an input as normalized, which equals the input given in its normal form; `config-refused` the config path; `depth-cap` the file at the cut depth; the four subject-less reasons named); the cache reason of a `CACHE_UNREADABLE` rebuild is `cache unreadable`, another `schema` included; a copied plant's cache status is `reused`; `WALK_NEAREST_FIRST_ONCE` and `AFFECTED_TESTS_ARE_THE_WALK_FILTERED` each gain the one `maybe` row (`e.py`, `tests/p_test.py`) that shows the `certain` rows come first.
- 2026-10-07 — code review `reviewer-code` (fix-list item 12) applied by `architect-review-fixes`, as clarifications inside the existing contracts, no new contract and no version bump: §6 "Resolution": `from a.b import c` links the module file and each submodule file `c` the inventory holds, in every branch (M1); variable-led shell strings (`$DIR/x`, `$(dirname "$0")/x`) try the holder's directory first, a hit there `resolved`, the unresolved `base` still repository-relative (M3); a workspace package matched by `name` or `name/`, the subpath probed to a `certain` `resolved` link, else the `maybe` package links (M6); a leading `/` with no alias match is `outside-repository` and `~` begins no npm name (m1); a non-relative tsconfig `extends` is skipped (m9e). §6 "Links": a walk call whose literal root makes no `directory` link is `opaque` `walks-tree` (M2); a `directory` link reaches every file below at any depth, and a workspace link set over `DIR_LINK_MAX` is `opaque` `walks-tree` with the specifier as reference (m9a, m9b; §7 `DIRECTORY_LITERAL_TOO_WIDE` widened to match); a foreign or ungoverned-work-tree base is not asked of `check-ignore` (m2). §6 inventory: `hash` "" when `content_state` cannot hash (m9c); a repository whose listing fails is left out with `repository-unreadable` and the others answer (m3); the key's dirty paths are those the inventory keeps (m4); `SKIP_DIRS` read from the placed spec-lint.py, the copy a fallback, not keyed because graft rebuilds (m8); `config_matches` case-sensitive by decision, the tail rule written out (m8). §6 answer and CLI: a forced `build` over an existing cache is `rebuilt` with reason `build forced` (m9d); the `build` text view is the cache line and one count line, formats given (m9 build text). Intended verdict change (m6): the helper's `split_citation` strips whitespace before it cuts the `:line` suffix, so growth-audit's `graph_leaf_filled` and grounding loop now read `x.md:3 ` (trailing space) as `x.md`, where before the raw `x.md:3` was never substantive; this corrects §6 "Helper" ("no growth-audit verdict changes") for that one input, because one parse is the point of the helper.
- 2026-10-07 — slice-1 final decisions after the measurement (grill §10), by `architect-final`, as clarifications inside the existing contracts, no new contract: §6 "Links" reads a path join (a Python `/` chain or `os.path.join`; a shell or TS/JS `path.join(`, `path.resolve(` or `os.path.join(`; a shell run of `/` words, the here-document form) as one path literal, non-literal segments written as variables, so it is a `maybe` `path-literal` or `directory` link and a `__file__` or `__dirname` base is a variable lead, never `certain` outside a load call (D1, D2); a shell word joining quoted and unquoted parts is one string (D1); a string or join holding a variable after a named segment reads the segments before it as a directory literal (D1); a walk root may be a join; the TS/JS line join also takes `path.join(` and `path.resolve(`. §6 "Resolution": a scheme-led specifier is external, and a specifier no rule resolves or records makes its holder `opaque` `unmapped-specifier`, a new opaque reason, because a base-less `unresolved` record never reaches an answer (R1). §6 "Walk": the floor part has no depth bound, and `depth-cap` comes from the input part alone (D4). §2 states host settings commands out of scope (D3). §4 `LINK_PATH_LITERAL_AND_DIRECTORY_ARE_MAYBE`, `UNPINNED_REFERENCE_RECORDED_WITH_ITS_REASON`, `WALK_FLOOR_LISTED_APART_AFTER_THE_INPUT_ROWS` and `WALK_INCOMPLETE_NAMES_REASON_AND_ACTION` gain the arms; §5 records the measured timings; §7 `DIRECTORY_LITERAL_TOO_WIDE` names joined directory literals. The §10 rows are the R3 tester's (grill §9).
- 2026-10-07 — second code review (`reviewer-code-2`): a specifier whose `baseUrl` probe misses is `unmapped-specifier` like any other unresolved specifier (the probe resolves, it does not map); an assignment word is read as its value. Applied in session from the reviewer's rulings.
- 2026-10-07 — `implemented`: every contract green and the full seed gate green at b70b0d9 (session, `verify.status-evidence`).
- 2026-10-07 — slice 2 added by `architect-slice2` (owner: "slice 2 ok"; `protocol.specify`, a spec may grow by slice), on product's §3 "Slice 2": §1 and §2 move the slice-2 items into scope (the Never list kept); §4 adds ten contracts, `SYMBOLS_PYTHON_DEFINITIONS_CERTAIN`, `SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE`, `SYMBOLS_LIST_EVERY_DEFINITION`, `SYMBOLS_UNREADABLE_FILE_MAKES_IT_INCOMPLETE`, `HISTORY_ROWS_ARE_MAYBE_WITH_THEIR_COUNT`, `HISTORY_ONLY_ADDS`, `HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE`, `ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS`, `ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE` and `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS`; §5 adds the slice-2 timings, security rules and the definition names to Privacy; §6 adds the `symbol` record and the definition rules, history links (`--history`, `history_row` with `together: {count, of}`), the moved list, the helper's `repo_claim` and `path_matches`, five `incomplete` reasons, `INDEX_SCHEMA` `/2` (the cache gains `symbols`; `ANSWER_SCHEMA` stays `/1`, the answer only gains keys) and the CLI; §7 adds eight failures and widens `USAGE_REFUSED`; §8 adds seven seed and plant examples. The protocol wiring is prose (grill §9 increment 21), no tool contract. One intended revision of a signed contract, recorded here as the slice-1 m6 change was: `ANCHORS_NAME_CITING_PAGES_OR_UNCITED` no longer reads `repo: src/` as a `maybe` prefix claim, because the helper's one `repo_claim` is graph-lint's rule (a value with no `/` once its leading and trailing `/` are cut is a repository root, and nothing is normalized beyond that cut), so graph-lint's routing stays as it is and the two tools agree; the `repo-prefix` arm moves to `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS`. Sign-offs of product, tester and security cleared for slice 2.
- 2026-10-07 — slice 2 reopens the spec: status `active` (from `implemented`); slice 1's evidence stands as recorded: `tests/test-source-index.sh` (25 cases, X425 to X449) and `tests/test-full-install.sh` (E15), wired into `tests/run.sh`, every slice-1 §10 row green but `CACHE_WRITE_FAILED` (skipped: the helper's atomic write is proved by the code-anchor fault case), the full seed gate run-parallel OK, 51 of 51 steps, 38.6 s, at `b70b0d9`; the measurement in grill §10. `implemented` returns when every slice-2 row is green after G8.
- 2026-10-07 — slice-2 review findings applied by `architect-slice2-fix`, inside the slice-2 contracts, no contract added and none removed. Tester: `HISTORY_SHALLOW_OR_MISSING_IS_INCOMPLETE` clones `--depth 2` through `file://` (a plain local path clone is not shallow) and pins the held commits; §6 "History links" leaves out a commit with no parent (a root commit, or a shallow clone's boundary commit, which Git lists as changing every file); `HISTORY_ONLY_ADDS` and `ANCHORS_MOVED_EQUALS_THE_NAMED_PATHS` compare every key but `cache`. Security: the definition reader is iterative over statement bodies (S1); `--moved` guards the load and the call of `moved_list` and catches code-anchor's own classes, with the root a parameter (S2); `git log` takes `--no-renames --no-show-signature --no-color` and a `/`-led marker (S3); only `false` from the shallow probe reads as complete (S4); `NAME_RE` is matched whole (S5); the cache block is `/2` and the shape check covers `symbols` (S6); `graph-lint.py` sets `sys.dont_write_bytecode` before its loads (S7); §5 states the buffered `git log` and every `detail` through the `?` replacement. Devils-advocate: (b) a TS/JS declaration counts at column 0 or after `export`, so function locals define nothing (an arm of `SYMBOLS_LINE_READ_DECLARATIONS_ARE_MAYBE`); (d) `graph-lint.py` loads the helper lazily in tier 2 and a missing or skewed helper costs tier 2 alone, named by the existing `inference_skipped` notice, instead of failing every route (§7 `HELPER_ABSENT_BESIDE_GRAPH_LINT`); (a) and (c) are plan changes (grill §9, §10, §11); §2 cites ADR-0018's reason, a tool called at each file access. §6 and §8: the sibling-load line numbers corrected (`code-anchor.py` 53-54, `graft-audit.py` 169-170). `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS` is unchanged, pending the owner's `repo:` ruling (grill §12 question 6).
- 2026-10-07 — slice-2 code review (`reviewer-slice2`, fixes 5 and 6) and measurement 2 (`measure-slice2`, defects M2-1, M2-3, M2-6) applied by `architect-slice2-m2`; the `repo:` claim (§12 question 6) untouched, pending the owner. §3: a nested Python function is a definition (qualified), a nested TS/JS function is not, as §4 and §6 already said; an `undefined` answer names what the tool does not read. §6 "Definitions": the define-nothing list names `for`/`async for` targets, `with`/`except ... as` names, `:=` targets and augmented assignments (reviewer ruling 1, upheld: the code is right, the spec was silent), shell variables and dotted shell function names; the code-path rule bounds definitions, stated in the new `symbols` answer key `not_read` (the helper's `NOT_CODE`) and in `UNDEFINED_LINE` (M2-3: a name defined only in a placed seed tool under `docs/graph/` is `undefined` and says why, with no `incomplete` record). §4 `SYMBOLS_PYTHON_DEFINITIONS_CERTAIN` gains the `GRAPH_ONLY` arm; `ANCHORS_MOVED_WITHOUT_A_LIST_IS_INCOMPLETE` gains two arms (a `paths` string; `Unrecorded` without `ANCHOR_NAME`), and §6 "Moved list" states the malformed shape and the subject read inside the guard. §5: the slice-2 figures and M2-1 decided as a reduction, not a restated budget: the cache is written compact and `build` holds no parsed cache while it derives; 64 MB stands. §6 "Cache document": compact layout (derived scratch, ADR-0029; the tool digest in the key rebuilds an indented cache; schema `/2` unchanged, the shape is the same). Reviewer ruling 2: the X447 newline arms stand as written.
- 2026-10-07 — the owner's `repo:` ruling applied by `architect-D` (owner: "yes all" to decisions 1 to 4 of the internal brainstorm `architect-brainstorm`, option D; closes grill §12 question 6): what a `repo:` value names on disk decides whether it claims paths. §4 `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS` rewritten with one arm per kind (path: a regular file or a non-empty folder claims, slash or not; root and outside: a directory holding `.git`, the plant root and a value outside the plant claim nothing; unresolved: the reading from before the ruling plus the `repo-unresolved` record; case: the kind is decided on the value as written, the router folds case when it matches and `anchors` does not); `ANCHORS_NAME_CITING_PAGES_OR_UNCITED` revised a second time: `repo: src/` and `repo: src` over a folder are `maybe` `repo-prefix` facts, and its uncited file is `lib/b.py`, as its case already holds. §2 states the ruling. §5 and §6 "Helper": `repo_kind(plant, value) -> (kind, name)` (stats, reads one entry of a directory without `.git`, opens no file, runs no Git), `repo_claim(name, path, kind)`, `governed_repositories` built on `repo_kind` (the same set), `REPO_UNRESOLVED_DETAIL`; §6 "Incomplete" gains `repo-unresolved`; §7 gains `REPO_VALUE_UNRESOLVED` and `HELPER_ABSENT_BESIDE_GRAPH_LINT` names `repo_kind` (its response unchanged: tier 2 claims nothing, `inference_skipped`); §8 adds the llama.cpp example. Intended routing change, accepted by the owner (decision 2): graph-lint's tier 2 changes in plants that hold a folder or file value without `/` (7 nodes in the llama.cpp plant, 3 in another) at their next graft, and a nested repository named with a `/` would stop claiming (no plant holds one); the seed's suites do not change. `anchors` reports every value naming nothing on disk in each answer (decision 3; the plant of §8's 8.1.2-graft example held 6 comma lists). Not changed: SPEC-0002 `GRAPH_ROUTE_NAMED_PATH_LOADS_ITS_OWNER` already says "a `repo:` value that names a repository root claims no path". §9 and §10 are product's and tester's to follow.
- 2026-10-07 — §9 follows the owner's `repo:` ruling (`product-D`): AC-22 maps REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS in owner terms, one outcome per kind (a file or a non-empty folder claims; the root, a nested repository or an outside value claims nothing; a value naming nothing is `incomplete` with a `repo-unresolved` record and the action "correct the node's repo:"), the case fold, the routing change in two plants (7 nodes in the llama.cpp plant, 3 in the other) at their next graft only, and the missing helper (HELPER_ABSENT_BESIDE_GRAPH_LINT); the placeholder note is gone. §3 gains one sentence on the claim. §7 `REPO_VALUE_UNRESOLVED`: "a value the resolution or the stat refuses" reworded as a value the tool cannot look up on disk, meaning unchanged.
- 2026-10-07 — security review of option D's stat path (`security-D`, no finding, no block) applied by `architect-D2`, inside `REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS`, no contract added and none changed: §6 "Helper" `repo_kind` normalizes the joined value lexically before any system call, and a value then outside the plant root is `outside` with no stat, so `../x`, `/proc/self` or `/net/host/x` touches no file system outside the plant (D1); it reads a directory's one entry with `os.scandir` and `next`, never a whole-directory listing, and an error of that read is `unresolved` (D2); §5 Security states the exact guarantee: a directory opened read-only for its one entry, no Git, no write, no `~`, `$VAR` or glob expansion, and a value's only effect beyond a claim is slice 1's `governed_repositories` (D3); §7 `REPO_VALUE_UNRESOLVED` names the one-entry read in its trigger. §10 X459 gains the security arms D4 (`repo: /proc/self`), D5 (a symlink out of the plant) and D6 (a FIFO); D1's no-stat is a review check. Security signed in §0.
- 2026-10-07 — §6 "Helper" `governed_repositories` wording corrected per review-code-4 Minor 1 (`architect-fix-D`): the same set for every `root` value inside the plant as written; a value lexically outside the plant that resolves inside it through a symlinked ancestor is now outside and excluded, D1; a value holding a NUL byte is `unresolved` instead of crashing. No contract changed.
- 2026-10-07 — implemented (`tester-final`): every §10 row green at `68c970e` for slice 1 and slice 2 with option D, wired into tests/run.sh (51 of 51); status moves from `active` to `implemented`; ADR-0029 moves from proposed to accepted.
- 2026-10-07 — 8.1.2 surfacing added by `architect-8.1.2` (owner: "go do it. update graft and install/growth"), on plan `docs/plans/grill-8.1.2-tool-surfacing.md`; status `active` (from `implemented`; a seed spec is never `draft`, seed-lint), so spec-lint's coverage check stays red on exactly these seven contracts until the 8.1.2 RED lands, and `implemented` returns when every 8.1.2 row is green; slices 1 and 2 keep their evidence. §1 and §2 state the slice; §4 adds seven contracts, `SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS`, `BUILD_REPORTS_ITS_TIME_AND_COUNTS`, `BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING`, `BUILD_NAMES_TESTS_OUTSIDE_THE_TEST_CLASS`, `BUILD_HINTS_EXCLUDE_FOR_NON_TEST_FILES`, `INSTALL_NAMES_THE_FIRST_BUILD` and `GROWTH_AUDIT_PRINTS_THE_BUILD_REPORT`; §6 adds "Build report" (the `hint` record, `TEST_NAME_PATTERNS`, `HINT_LINE`, `SKILL_ROUTE_TASKS`, `FIRST_BUILD_STEP`, growth-audit's lines), the answer keys `seconds` and `hints` (`ANSWER_SCHEMA` stays `/1`: keys added, none removed), `BUILD_TIME_LINE`, `build` in the Queries cells of `no-test-declaration`, `no-test-files` and `repo-unresolved`, and the build text view; §7 adds `SKILL_NAME_HELD_BY_THE_PLANT` and `SOURCE_INDEX_REPORT_UNAVAILABLE` and widens `REPO_VALUE_UNRESOLVED` and `TEST_DECLARATION_UNAVAILABLE` to `build`; §8 adds the build report example; §10 adds the rows, `pending`. The owner's approved shape was a seed tool card in `docs/graph/tools/` and a catalog row; the design is a seed skill instead, because a Tier-3 card is not routed and a seed card in that collection would turn growth-audit's `ABSENT` rows for it into `CONTRADICTED` (ADR-0030, put to the owner as plan §12 question 1). §3 and §9 are product's to follow.
- 2026-10-07 — rewritten for the owner's rulings by `architect-8.1.2b` (plan §12 question 2: "ACTUALLY BUILD IT. a user cannot be expected to know that it needs to do things if it executes a graft/install/growth. the plant needs to be ready to go from te get-go after executing the protocols"; question 3: "yes"; question 1 taken as yes until the owner rules on ADR-0030). `INSTALL_NAMES_THE_FIRST_BUILD` is replaced by `INSTALL_RUNS_THE_BUILD`: every install that places files, and so every graft's apply, runs the placed `build` as its last step and prints its report, bounded by `INSTALL_BUILD_TIMEOUT` and never failing the install (§7 `INSTALL_BUILD_FAILED`). Contract `BUILD_RECORDS_NAME_THEIR_FIX` added: a `build` prints the exact fix under each record (§6 `BUILD_FIX`), so a fresh plant with no Git or no tests is told what to do. `SOURCE_INDEX_IS_PLACED` and `GRAFT_REBUILDS_THE_CACHE` amended (the install writes the cache through the tool; their §10 rows `pending` until RED edits E15 and X430); `SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS` gains the re-install arm that reaches a plant installed before 8.1.2. ADR-0029 amended to match. §1, §2, §6 "Build report" and "CLI", §7, §8 and §10 follow; spec-lint stays red on exactly the eight 8.1.2 contracts until RED.
- 2026-10-07 — the 8.1.2 security and devils-advocate reviews applied by `architect-8.1.2d`, inside the 8.1.2 contracts, no contract added or removed; the §10 rows stay `pending`. Security (`security-8.1.2`, no finding, no block): the installer and growth-audit run the tool as `python3 -I -B`, stated in §5 Security and §6 "Build report" (S1); they print the build's stdout only on exit 0 and never its stderr, growth-audit's `source_index_report` empty on a failure (S2, §6 and §7); the run is guarded under `set -euo pipefail` and its stdout decoded with `errors="replace"` (S3); the skill states §5's limit line (S4, §2); arms A1 to A4 on the INSTALL_RUNS_THE_BUILD, INSTALL_BUILD_FAILED and SOURCE_INDEX_REPORT_UNAVAILABLE rows; security signed in §0; S5 not applied. Devils-advocate (`devils-advocate-8.1.2`): the build record `repository-unnamed` for a nested work tree no `repo:` names, an And of BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING, §6 "Incomplete" and "Build report", §7 REPOSITORY_UNNAMED, its §10 row (1a); "no finding means ready" narrowed to "every setup gap the build can detect is named with its fix" in §3 and §6 (1b); "a Git work tree" scoped to "a plant with at least one governed repository" in §3, §4 INSTALL_RUNS_THE_BUILD and §6 (3); the `no-repository` fix reordered for umbrella plants, §6 and §8 (5); §7 INSTALL_BUILD_FAILED and CACHE_WRITE_FAILED recovery: no setting narrows the inventory in this slice (6); the X459 case checks run only on a case-sensitive file system, by a probe stated in §10 (7); the `build` `ACTION_LINE` names the setup items and their fixes (11). Three owner questions left pending in §11 and plan §12 (questions 12 to 14): skill routing (a) or (b), with (b) stated provisionally and its owned-path arm; an inventory-narrowing key for slice 3; a hint for a config pattern that matches nothing.
- 2026-10-07 — the owner's rulings of 2026-10-07 applied by `architect-8.1.2e` (plan §12 questions 12 to 14, the kernel line, the cache bound). Question 12, option (a), "change now": §3, §1 and the owned-path arm of SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS and its §10 row now assert the skill beside the owning node; the router rule is SPEC-0002's (`PATH_ROUTE_ADDS_SEED_SKILL_PHRASES`, `PATH_ROUTE_SKILL_ADDITION_IS_CAPPED`, ADR-0026 "Amendment, 8.1.2", ratification pending). Question 13: an inventory-narrowing config key is slice-3 work, recorded in §2 and in the recoveries of §7 `CACHE_WRITE_FAILED` and `INSTALL_BUILD_FAILED`. Question 14: contract BUILD_HINTS_CONFIG_PATTERNS_THAT_MATCH_NOTHING; §6 "Build report" gains the hint kind `config-pattern-unmatched`, the hint key `patterns`, its `HINT_LINE` and `HINT_FIX`, and the hint order; §6 "CLI" prints the fix line under such a hint. Kernel ("1 yes add it"): contract KERNEL_NAMES_THE_SOURCE_INDEX, held by two seed-lint `TEXT_RULES` rows; `KERNEL_BUDGET` rises from 8,000 to 8,200 bytes in `tests/seed-lint.py` and `tests/ratchets.json`; §5 states it. `CACHE_MAX_BYTES` rises from 64 MiB (67,108,864) to 196 MiB (205,520,896) in §6, and §5 records the measurement owed before release: the peak RSS of a cached query near the bound. ADR-0029 and ADR-0030 revised to match. §11 is empty. §9 is product's to follow for the two new contracts; §10 rows `pending`. spec-lint stays red on the 8.1.2 contracts until RED.
- 2026-10-09 — 8.1.2 product pass (`product-8.1.2c`) on §9's two new
  contracts, closing the follow left open above. No contract changed. §10
  rows stay `pending`; spec-lint stays red on the 8.1.2 contracts until
  RED.
- 2026-10-09 — 8.1.2 RED (`tester-R-8.1.2`, plan increment 3). §10 maps
  every 8.1.2 row: X460 to X467 in `tests/test-source-index.sh`, X468
  in `tests/test-growth-audit.sh`, the two `TEXT_RULES` rows in
  `tests/seed-lint.py`; each `red`. X430's last two checks rewritten (`red`);
  E15's cache check struck (`green`); the case file's `build` `ACTION`
  prefix follows the new `ACTION_LINE`; X459's case checks guarded by the
  case-sensitivity probe. No contract changed.
- 2026-10-09 — tester-R-8.1.2's open question on `--json` placement ruled
  (`architect-8.1.2h`), non-breaking, no contract changed: §6 "Build report"
  states that `growth-audit.py --json`'s top level stays the finding list
  it is today, with `source_index_report` carried as one extra appended
  item, `{"source_index_report": <value>}` (the build's answer, or `{}` per
  S2 on failure); every existing finding's shape, order and count is
  unchanged.
- 2026-10-09 — two GREEN blockers and one §6 mismatch ruled
  (`architect-8.1.2i`). (1) `skill.source-index` was unreachable on a fresh
  install (graph-lint error; `tests/test-full-install.sh` asserts a clean
  lint): plan increment 5 gains the edges, `skill.source-index` in the
  `peers:` of `protocol.verify`, `protocol.canonize`, `protocol.grow` and
  `protocol.graft` (the skill's own peers; seed machinery, so a grafted
  plant whose `index.md` is its own reaches it too) and in the "Situational
  skills" line of `templates/knowledge-graph/index.md`; no contract
  changed. (2) The owned-path arm could not go green: SPEC-0002 gains
  `PATH_OR_IDENTIFIER_DOES_NOT_BREAK_A_PHRASE` and
  `PATH_OR_IDENTIFIER_FILLS_A_SLOT_WORD`; SOURCE_INDEX_SKILL_ROUTES_ITS_FOUR_QUESTIONS
  gains an And for §6 `SKILL_ROUTE_PHRASINGS` (the owner's everyday
  wording) and its owned-path arm names their kinds; its §10 row amended,
  `red`. (3) §6 "Where `source_index_report` sits": the value is the list
  of the build's report lines, `[]` on a failure, as the contract, X468 and
  the code have it (the entry above said the build's `--json` document or
  `{}`, which nothing implemented); §6 "Build report" and the answer's
  `hints` line state that `hints` is `[]` when `incomplete` holds
  `git-unavailable` or `no-repository`. §9 is product's to follow for the
  new And.
- 2026-10-09 — the 8.1.2 test graft's findings F2 and F3 applied by
  `architect-8.1.2j` (report `tester-verify-8.1.2`: a graft of a copy of
  one plant, and a synthetic plant near `CACHE_MAX_BYTES`). F2: on a big
  tree the closing `Incomplete:` line named all 64 `depth-cap` records on
  one line while the record list above it was cut at `TEXT_MAX_ROWS`.
  Contract `ACTION_LINE_NAMES_AT_MOST_TEXT_MAX_ROWS_RECORDS` added: the
  text view's `{reasons}` names at most `TEXT_MAX_ROWS` records, then the
  new §6 constant `ACTION_MORE`; `--all` lifts it, `--json` is unchanged,
  and the `build` line's `{n}` stays the whole count. §5 "Cost", §6
  `ACTION_LINE` (which now states `{reasons}`, until now read only from the
  code) and §6 "CLI" follow; §8's example of a plant after its 8.1.2 graft shows the
  `<reason>: <subject>` form the code prints. §10 row `pending` until the
  RED of plan increment 11. F3: §5 "Cache bound" records the measurement
  owed by plan increment 10 and corrects the inferred fill count from
  about 200,000 files to about 100,000 at the measured link density. §9 is
  product's to follow for the new contract.
- 2026-10-14 — tokens that identified projects the seed was harvested from
  (plant names) were recast in place, under the exception of `CLAUDE.md`
  Conventions as [ADR-0031](../decisions/adr-0031-donor-tokens-recast-generically.md)
  amends it: each passage of §5, §6, §8 and this changelog that named a
  plant now names it generically (a TypeScript web plant, the TypeScript
  plant, one plant and another, a plant after its 8.1.2 graft), and no
  figure, rule or decision changed. The original text remains at the prior
  tags and in history; history was not rewritten, and published tags and
  Releases keep it.
- 2026-10-14 — three contracts added, by `architect`, each with its RED
  observed first on a synthetic plant and its GREEN in one increment, from
  defects plants reported: `INPUT_IN_AN_UNREAD_LANGUAGE_IS_INCOMPLETE` (a Go
  input answered an empty list of dependents, now `language-not-read`, with
  `UNREAD_LANGUAGES` its one home; a reader per language stays a stack-keyed
  module added on its own), `TEST_REACHING_CODE_OVER_HTTP_IS_INCOMPLETE` (an
  end-to-end test that drives a started application held no link to the code
  it reaches, and read as `always_run` `no-code-edge`; it is now `opaque`
  `reached-over-http` at build and a `reached-over-http` record in
  `affected-tests`), and `ANCHORS_MOVED_SKIPS_A_NESTED_WORK_TREE` (a work tree
  added under the plant made the moved list's directory entry refuse the whole
  list as `moved-unavailable`; it is now one `repository-unnamed` record and
  the rest is answered). §6 "Links", "Walk" and "Incomplete" follow. The
  `NON_UTF8_PATH` arm of X448 reports SKIPPED where the filesystem refuses the
  name, instead of a harness error.
- 2026-10-14 — §5 "Compatibility" points at the seed's Python floor in
  SPEC-0005 §5, its one home since the owner decided on 2026-10-14 that the
  floor is 3.14, in place of the 3.12 figure and its two reasons it restated.
- 2026-11-09 — a repository nested in the plant claims its directory. The
  owner decided on 2026-11-05 that a subsystem whose `repo:` names a git
  directory inside the plant routes the paths under it, in the router and in
  `anchors` alike: a live run's app subsystem, the one node owning the app's
  change flow, was never entered by a path. The plant root itself still
  claims nothing. §2, §4 REPO_CLAIM_READ_ALIKE_BY_ROUTER_AND_ANCHORS's root
  arm, §6 "Helper" `repo_claim`, §9 and X459's root+outside arm (seen red
  first) follow; SPEC-0002 GRAPH_ROUTE_NAMED_PATH_LOADS_ITS_OWNER says the
  same. The rest of option D stands.
- 2026-11-10 — an independent review found that after a fresh install the
  index inventoried the installer's own files (54 of 60 inventoried files and
  210 of 212 definitions were seed tooling), so `impact` and `symbols` answered
  with them. Added SEED_PLACED_FILES_ARE_NOT_THE_PLANTS_CODE (X519, seen red
  first). The design is a list of exact placed paths, because the stamp does not
  enumerate placed paths and a directory prefix would hide plant-authored files.
- 2026-11-11 — stack readers. The owner decided on 2026-11-11 to port into the
  seed's source index the language readers a plant had grown for its own stack,
  and amended this spec's "never other languages": a reader is a stack-keyed
  module, and the readers that ship are Java, Thymeleaf templates, YAML (with
  Compose), SQL, Dockerfile and nginx, in `tools/source_readers.py`, placed
  beside the tool and digested in the cache key. `.java` and `.sql` leave
  `UNREAD_LANGUAGES` because they are read now; `language-not-read` stays for
  every other unread language. Added the contracts under §4 "Stack readers"
  (eight, each case X960 to X967 seen red first on a synthetic plant and green
  in the one increment that added the module), §6 "Stack readers", the new
  `language` values `java`, `thymeleaf`, `yaml`, `sql`, `dockerfile`, `nginx`,
  the `found` values `same-package` and `view-name`, `RUNNABLE`, and the
  `UNDEFINED_LINE` text, which names the Java and SQL definitions it now reads.
  §2 and §10 follow.
- 2026-12-13. Added the private batch map projection to §6. The parity and
  fallback checks in `tests/test-brief.sh` compare it with both queries.
- 2026-12-21. A harvest correction: an `exclude` pattern that names a nested work
  tree silences its `build` record `repository-unnamed`
  (BUILD_NAMES_REPO_VALUES_THAT_NAME_NOTHING). The `BUILD_FIX` text is
  unchanged.
