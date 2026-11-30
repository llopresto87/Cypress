## 8.7.1 — converting a plant grown before 8.7.0 (2026-11-30)

The owner decided on 2026-11-30 that a plant grown under the old test-first
rule is brought to the evidence-first doctrine of 8.7.0 as part of its growth,
and only where its base needs it.

### For plants

- The graft gains a fifth migration, "Evidence-first migration: pre-8.7.0 →
  8.7.0" (`protocols/graft.md`). It applies only when the plant's base, the
  version Phase 1 reads from its stamp, is older than 8.7.0. A plant grown at
  8.7.0 or later owes nothing, and a later graft, 8.7 to 8.8 say, never
  repeats it. The graft lists the plant pages that still carry the retired
  rule, proposes the conversion, and stops, because a graft leaves every test
  in place.
- A new suggested skill, `skill-corpus/evidence-first-conversion.md`, is the
  conversion. The owner places it with `install.sh <host> --expertise
  skill-corpus/evidence-first-conversion` and starts it as its own unit of
  work. It confirms the machinery, sweeps the old rule out of the plant's own
  pages, re-kinds each spec's contracts by the evidence that already proves
  them, and re-plans the open increments that no longer owe a test. It then
  surveys the suite once, read-only, and puts each proposed removal to the
  owner by name with its survivor. The confirmed removals land in one shrink
  increment that re-proves the suite. A contract's last evidence, a failing
  test, a security control, a test of §10 origin `bug` and a test no §10 row
  maps are never on that list.
- `tools/delivery_rules.py --scan ROOT` reads every Markdown file under a root,
  such as a plant's `docs/graph/`, for the retired sentences. It folds case and
  line breaks as `--tree` does, so the sweep finds a sentence a page wraps
  across two lines (SPEC-0005 FORBIDDEN_SENTENCE_IS_IN_NO_METHOD_SOURCE, X911
  extended).

### In the seed

- Plan increment 26 records the round. The seed's own gate changed only by the
  `--scan` case above.
- The skill-corpus catalog lists the new page under test-first and
  verification, and says it was written in the seed by the owner's decision,
  not harvested.
