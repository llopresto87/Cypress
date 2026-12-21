# Tool: agent-guidance-layer-lint

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). Orientation for a reusable tool, a blueprint: the
> rule families and the self-test discipline are stack-neutral; the file
> names, the caps, the forbidden vocabulary and the runtime allowlist are the
> project's.

## 0. Identity

- **Category:** ops
- **Name:** agent-guidance-layer-lint
- **Language / runtime:** a POSIX shell script with `grep`, `sed` and `find`,
  plus one JSON parse (any interpreter the host has, or `jq`).
- **Stability:** **blueprint**: proven in practice in a project that kept its
  agent guidance as a small rule file, knowledge pages, skills and harness
  settings; no implementation ships here, and the source project's self-test
  was not mined as content. §6 states the cases to build.

## 1. What it does

Lints a project's **agent-guidance layer**: the vendor-neutral rule file, the
knowledge pages it routes to, the skills, and the harness settings. That layer
rots quietly: a page links a path that moved, a skill nobody names, a
subcommand the deploy script dropped, a host address pasted into an example,
a settings file that no longer denies what the rule file says is denied. Each
rot is invisible to the code's own gates, because none of it is code.

One run checks every family below and prints one line per finding
(`<file>:<line>  <rule>  <what>`); exit 1 on any finding, 0 on none.

The seed's own graph tools answer narrower questions: `citation-anchor-resolver`
resolves `path:line` anchors, and a plant's graph lint checks node frontmatter
and edges. This tool is for a project whose guidance is a hand-kept layer
rather than a routed graph, or for the files around a graph that its lint
does not read.

## 2. Interface & invocation

```
guidance-lint              # lint the layer, exit 1 on any finding
guidance-lint --self-test  # prove every rule fails on a deliberately bad tree
```

- **Refuses to run under xtrace** (`case "$-" in *x*) … exit 3`): the run
  calls the secret scanner and reads settings, and a trace would echo both.
- **Exit codes:** 0 clean; 1 at least one finding; 2 the invocation or the
  lint's own configuration is invalid; 3 a required tool (the secret scanner,
  the JSON parser) is absent, or xtrace is on. This is the durable-gate grammar
  `skills/toolcraft` names.

## 3. Approach / algorithm

Each family is one function over the layer's files:

1. **Required files** exist: the rule file, the host file, the knowledge
   index, the settings file.
2. **Forbidden vocabulary:** the names of unrelated tooling (another harness,
   another project's commands), matched case-insensitively as whole words, so
   guidance copied from elsewhere is caught.
3. **Line caps per file kind**, as parameters (for example rule file 100
   lines, knowledge page 120, skill 150): an always-loaded file that grows is
   paid for on every session.
4. **The host file imports the rule file** with a bare `@<rule file>` line, so
   the vendor-neutral file stays the one home and the host file adds only what
   that host needs.
5. **Skill frontmatter:** each skill opens with `---`, carries
   `name: <its directory name>` and a non-empty `description:`.
6. **Freshness line:** every knowledge page carries a `Last verified against:`
   line, so a reader can tell a page checked last week from one nobody
   re-read.
7. **Orphans:** every skill is named in the rule file, and every knowledge
   page is linked from the index; an unlinked page is never loaded.
8. **Paths resolve:** every repository path in a code span or a relative link
   exists, with a short allowlist for paths that exist only at runtime.
9. **Documented subcommands exist:** every subcommand the guidance documents
   for the deploy script is a case the script handles; when the script has a
   twin (a second entry point for another shell), check the twin too.
10. **No host addresses:** no IPv4 literal other than loopback and the
    any-address; the human names the host per session, and an address in
    guidance becomes the address every session uses.
11. **Secret scan:** run the project's secret scanner over the layer.
12. **Settings:** the harness settings file is valid JSON, and its deny list
    covers pushing and reading env files.

## 4. Portable vs blueprint

- **Portable (carry over):** the rule families; the whole-word forbidden
  match; caps as parameters; the bare-import check; the freshness line; the
  orphan checks in both directions; the twin-script subcommand check; the
  host-address rule; the self-test that proves each rule can fail; the xtrace
  refusal.
- **Fill in per project:** the file names and kinds; the cap values; the
  forbidden vocabulary; the runtime-only path allowlist; the deploy script's
  subcommand parser; the secret scanner; the settings keys the host uses for
  denies.

## 5. Pitfalls and sharp edges

- **A rule that cannot fail is decoration.** The `--self-test` mode builds a
  bad tree per rule and asserts each finding fires; a lint without it passes
  the day a regex stops matching.
- **Whole words only.** A substring match on a short tool name flags ordinary
  words, and the reader learns to ignore the lint.
- **The allowlist stays short.** Every entry is a path the lint no longer
  checks; review it when it grows.
- **A subcommand check that reads only one script** misses the twin that the
  guidance also documents.

## 6. Tests that cover it

Build these with the implementation, one bad tree per rule, each asserting its
finding and nothing else: a missing required file; a forbidden word inside a
longer word (no finding) and as a whole word (finding); a file one line over
its cap; a host file without the bare import; a skill whose `name:` differs
from its directory; a page without the freshness line; an unnamed skill and
an unlinked page; a code span naming a missing path; a documented subcommand
the script lacks, in the script and in its twin; a private IPv4 literal; a
settings file that is invalid JSON, and one that does not deny a push. Then a
clean tree (exit 0) and an xtrace run (refused).

- **How to run the tests:** `<the plant's test command for its implementation>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/ops/citation-anchor-resolver.md` (anchor
  resolution in a graph); `tool-corpus/ops/outgoing-tree-secret-gate.md` (the
  secret scan this lint calls); `tool-corpus/ops/destructive-command-guard-hook.md`
  (the deny layer the settings check reads).
- **Seed nodes:** `skills/toolcraft` (exit grammar, self-test doctrine).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-11-20: created as a blueprint from a guidance-layer lint a project ran
  over its rule file, knowledge pages, skills and settings; its self-test was
  not mined as content, so §6 states the cases to build.
