# Tool: config-driven-server-response-harness

> Project-agnostic capability notes, kept in the seed's tool corpus
> (`tool-corpus/README.md`). This page is a **BLUEPRINT**: the argument, the
> staging sequence, and the declared blind spot are portable; the config-rewrite
> table that makes a real configuration run detached is binary-specific and is
> written per server.

## 0. Identity

- **Category:** ops
- **Name:** config-driven-server-response-harness
- **Language / runtime:** any (a script driver, the server binary itself, and a
  protocol client)
- **Stability:** **blueprint only** — no portable implementation. The rewrite
  rules that turn a production configuration into one that runs in a scratch
  directory without daemonizing are specific to each server binary, which is
  exactly why this is a blueprint and not a script.

## 1. What it does

Measures what a config-driven server binary **actually emits over the wire** for
a chosen route and header matrix — without a daemon, without live upstreams, and
without touching the running system.

It exists because the usual alternative is **static analysis of the
configuration**: reading the config files and reasoning about what the server
would do. That reasoning is a reimplementation of the server's own directive
resolution — inheritance between scopes, ordering rules, which directives replace
rather than merge, which are dropped in an error path — and it is wrong in
exactly the places where the configuration is subtle. The binary already knows.
Ask it.

Optionally, it does the same against **two revisions** of the configuration and
diffs the emitted responses, which turns "did this change alter what clients
see?" into a mechanical comparison rather than a review opinion.

## 2. Interface & invocation

```sh
response-harness \
  --config <the real, committed configuration tree> \
  [--config-b <a second revision, to diff against>] \
  --route <path> [--route <path> ...] \
  --header-matrix <the set of request header combinations to send> \
  [--port <scratch listen port>]
```

- **Inputs:** the real configuration tree as committed; the routes to probe; the
  header matrix; optionally a second configuration revision.
- **Outputs:** per route and header combination, the **status line and full
  response headers as emitted**, and a verdict per asserted rule; in diff mode, a
  per-response difference between the two revisions.
- **Exit codes:** non-zero on any asserted rule that is not present in the
  emitted response, on a syntax-check failure, or on a render failure.
- **Preconditions:** the server binary is available locally; it has a
  **syntax-check mode**; it can be told to run in the foreground with a
  caller-chosen prefix, log destination, and listen address.

## 3. Approach / algorithm

Four steps, in order. Each one exists to remove a specific way the measurement
could be a fiction.

### 1. Render the real, committed configuration into a scratch environment

Copy the **committed** configuration — not a hand-written approximation of it —
into a throwaway directory, and apply a **rewrite table** so it can run there: a
caller-chosen listen address and port, foreground execution rather than
daemonizing, scratch paths for logs, temporary state, and process files, and
removal of directives that require privileges or system integration the harness
does not have.

Keep the rewrite table **small, explicit, and enumerated**, and print it. Every
rewritten directive is a difference between what is measured and what runs in
production, so the list of them is part of the result, not an implementation
detail. If the table ever needs to touch a directive that participates in the
property under test, the harness is no longer measuring that property.

**Apply the rewrite table recursively through the whole include chain**, not
only to the top-level file. A configuration that includes other files, which
in turn include others, carries the same path-dependent directives at every
level, and a rewrite that stops at the entry file leaves a dangling reference
inside a nested include. That either fails the syntax check outright — the
better outcome, because it stops the run — or, worse, resolves against
whatever the host machine happens to have at that path, so the harness
silently measures the **host's own** configuration instead of the one under
test.

**A configuration fragment that is itself generated is rendered by the shipped
generator, at the same revision as the configuration being measured, never
hand-written for the occasion.** Hand-writing a stand-in for a generated
fragment turns the harness back into the static-analysis reasoning it exists
to replace, and it silently stops exercising whatever floor or validation the
real generator enforces.

**Synthesise the credentials file the configuration references** (a password
file, a key the server must open to start). Its content is not under
measurement, and a synthetic one lets an older revision render whose real
file has left the tree.

### 2. Validate with the binary's own syntax-check mode

Before starting anything, run the server's own configuration check against the
rendered tree. This catches rewrite mistakes immediately and, more importantly,
guarantees that what follows is a configuration the **binary** accepts — not one
the harness believes is fine.

### 3. Sever every upstream to a dead local port

Point every backend, proxy target, and upstream at a local port with nothing
listening. The server then answers every proxied route with **its own error
response**, generated by its own configuration, with no dependency on any service
being up.

### 4. Measure the emitted response

Send each route × header-matrix combination and record what comes back —
verbatim. The assertion is over the **emitted bytes**, not over the config text.
In diff mode (before/after across two revisions), render each revision's tree
from version control with `git show <rev>:<path>`, never from the working
copy, measure both, and print a **changed-cells block**: only the route ×
header cells whose emitted value differs. A comparison someone rebuilds by hand
each time it is needed is the recurrence that earns this mode.

### Why a dead backend is not a weaker test — the key argument

This is what makes the whole approach valid without live upstreams, and it is
**service-agnostic**:

> The property under test is a rule the configuration declares
> **unconditionally**. That is exactly the class of rule that also survives on an
> **error response** — the server applies it regardless of what the upstream did,
> because it was told to apply it always. And an error response is **provably the
> worst case**: it is the path with the least upstream cooperation, the shortest
> processing, and the most opportunity for a rule to be skipped. A rule present
> on the error response is present on the success response a fortiori.

So measuring against a dead backend is **not** a weaker test than measuring
against a live one for unconditional rules — it is the stronger end of the same
test, obtained without any infrastructure.

### The single blind spot, declared

**A rule the configuration marks CONDITIONAL is not covered.** A directive that
applies only on certain statuses, only for certain content types, only when the
upstream set or omitted something, only on a matched response characteristic —
that rule may legitimately be absent from an error response, and the harness
cannot distinguish "correctly absent here" from "missing everywhere".

Declare this rather than glossing it. The harness should **enumerate the
conditional rules it found and state that they are out of scope**, in its own
output, next to the green. A gate that reports a clean run while silently not
covering a subset of the rules is the exact shape that turns into a false
assurance later; naming the subset costs one printed list and keeps the result
honest.

## 4. Portable vs blueprint

- **Blueprint (the whole page):** the rewrite table — which directives to
  neutralize, how to force foreground execution, where the binary insists on
  writing — is specific to each server binary and is the reason no portable
  script exists.
- **Durable across every implementation:** (a) render the **committed**
  configuration rather than a hand-written stand-in; (b) validate with the
  binary's own check mode before measuring; (c) sever upstreams to a dead local
  port and measure the server's own error responses; (d) assert over emitted
  bytes, never over config text; (e) the worst-case argument that makes (c)
  valid for unconditional rules; (f) declaring the conditional-rule blind spot in
  the output.

## 5. Pitfalls and sharp edges

- **Rewriting a directive that participates in the property under test
  invalidates the run.** Print the rewrite table every time so this is visible
  rather than assumed.
- **Static analysis of the configuration is the thing being replaced, not a
  sanity check on it.** When the two disagree, the emitted response is right.
  Resisting that is how a harness gets "corrected" back into a config parser.
- **A conditional rule read as covered is the one real false assurance here.**
  Enumerate them; do not let a green summary imply coverage the run does not
  have.
- **Say which server block was measured.** A configuration with a TLS block
  and a cleartext redirect block renders both, but a matrix sent only to the
  TLS port never probes the redirect block, whose emitted headers can differ.
  Name the measured blocks in the output, or add the cleartext port to the
  matrix.
- **A dead port and a filtered port are not the same thing.** Nothing listening
  gives a prompt connection refusal and the server's own error path; a silently
  dropped connection gives a timeout path, which may be a different configuration
  branch with different emitted headers. Ensure the upstream port is genuinely
  refusing.
- **Scratch is not production.** The harness answers what the configuration
  emits; it does not answer whether the deployed instance is running that
  configuration. That is a separate check against the live endpoint.
- **The header matrix is the coverage.** A rule that only appears for certain
  request characteristics is only measured if the matrix contains them; an
  under-specified matrix produces a green with a silent gap.
- **Leaving the scratch server running poisons later runs.** Bind to a
  caller-chosen port, and tear down unconditionally, including on failure paths,
  so a second run does not measure the first run's process. **A multi-process
  server must be stopped with the graceful signal to its master, run with only
  one worker.** A hard kill of the master orphans workers that keep holding the
  port, and the *next* run then finds no free port — the failure surfaces one
  run later and looks unrelated to its cause.
- **A version gap between the local binary and the one actually shipped is a
  silent way to invalidate the measurement.** Print both the locally installed
  binary's version and the shipped version — derived from the project's own
  build file, never hardcoded — on every run. For a directive whose behaviour
  differs between the two versions, a measurement taken on the local binary is
  not proof of what the shipped one does; say so rather than letting the two be
  read as interchangeable.
- **A self-test must assert that the neutralization actually held, not merely
  that the harness ran.** Include a case that fails if any proxied route ever
  answers with success: a success response there means the upstream was not
  actually severed, and the whole worst-case argument in §3 depends on every
  measured response coming from the server's own dead-upstream error path.

## 6. Tests that cover it

Cover: an unconditional rule present in the configuration appears in the emitted
error response for every route and header combination in the matrix; removing
that rule from the configuration makes the harness go red (the mutation that
proves it measures anything at all); a syntax error in the rendered tree fails at
the check step, before any request is sent; the upstream port genuinely refuses
connections; the rewrite table is printed and contains no directive involved in
an asserted rule; conditional rules are enumerated in the output and declared
out of scope; diff mode reports no difference between two identical revisions and
reports exactly the changed response fields between two that differ; the scratch
server is torn down even when a request fails.

- **How to run the tests:** `<the plant's test command for its implementation>`

## 7. References & neighbours

- **Related tools:** `tool-corpus/ops/layered-config-merge-verifier.md` (what a
  layered configuration **declares** after the merge — the static counterpart to
  this dynamic measurement); `tool-corpus/testing/http-smoke-suite.md` (the same
  assertions against a **live** deployed endpoint);
  `tool-corpus/testing/auth-parity-oracle.md` (the same measure-the-real-component
  posture applied to an authentication decision).
- **Sources:** distilled from practice; no external URL.

## 8. Changelog

- 2026-09-13 — created by docs-librarian.
- 2026-09-26 — folded in the recursive-include-chain rewrite and the
  shipped-generator-only rule for generated fragments (§3 step 1), and the
  version-skew printing, graceful-shutdown, and neutralization self-test
  pitfalls (§5), by docs-librarian.
- 2026-11-20: added the synthetic credentials file (§3 step 1), the
  revision-rendered before/after mode with its changed-cells block (§3 step 4)
  and the measured-block pitfall (§5), from a harvest.
