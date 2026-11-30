---
name: review-rendered-ui
description: Verify a UI change by rendering every surface in both colour schemes at two widths, judging each render against the design baseline, reproducing each structural defect and re-observing its fix, and recording the renders as evidence. Invoke when only structure-level page tests have run on a UI change.
id: skill.review-rendered-ui
tier: 2
kind: skill
title: review-rendered-ui, a looked-at render as the evidence a UI change was seen
owns:
  - review-rendered-ui.render-matrix
  - review-rendered-ui.structural-defect-to-red
requires:
load_when:
  - "look at the rendered ui before calling it done"
  - "screenshot every page in light and dark mode"
  - "page tests pass but nobody has seen the render"
  - "visual review of the ui change"
prevents: A UI change is reported verified on structural page tests alone while the drawn page shows empty containers, a broken layout at one width, or flat type weight.
est_tokens: 1396
---

# Suggested skill: review-rendered-ui

> Optional procedure: a UI change is not verified until a real render of it has
> been looked at. Structure-level page tests over parsed markup pass against a
> tree no human has seen drawn; this procedure captures every surface rendered,
> in both colour schemes and at two widths, judges it against the design
> baseline, and re-observes each defect it finds once it is fixed. Composes
> `protocols/verify.md` (the verification gate this is a required step of),
> `protocols/test-first.md` (a defect found here is reproduced by the render
> that found it, and earns a page test only where `test-first.proportionate-checks`
> owes one), and `core/method/design-posture.md` (the baseline the render is
> judged against) by reference; it seeds no data (`skill-corpus/seed-demo-world-for-manual-ui-review.md`
> owns getting a reviewable instance populated, and runs before this). Parameterized
> by `<SURFACES>` (every page or screen of every client the product exposes),
> `<DESIGN_BASELINE>` (the mockups and design tokens to judge against), and
> `<RENDER_HARNESS>` (how a real render is produced: a headless browser, a
> device, a kiosk).

## When to apply

- A UI change is being verified and only structure-level tests (assertions over
  parsed markup, not a render) have run. Those tests passing is not done: they
  pass against a tree nobody has seen drawn, and the first renders routinely
  surface visual and template defects the structural tests cannot reach.
- A UI slice is about to be reported complete, or a design review is due.

## The one rule: a passing structural suite is not a looked-at render

Assertions over parsed markup prove the tree has the right shape; they say
nothing about what it looks like drawn. A suite of such tests can be green while
the rendered page shows a header-only table (a region whose rows never came), a
titled section with nothing under it, a broken layout at one width, or type that
reads as the same weight everywhere. "Green page tests" is therefore evidence
the structure holds, never evidence the UI was seen. This procedure is the step
that supplies the missing evidence.

## The procedure

### 1. Render every surface, in both schemes, at two widths

Capture `<SURFACES>`, every page of every client, rendered through
`<RENDER_HARNESS>`, each in the light and dark colour scheme and at a wide and a
narrow width. A surface missing from the set is a surface nobody verified;
enumerate them from the product's own routing, not from memory.

### 2. Judge each render against the design baseline

Compare each capture to `<DESIGN_BASELINE>`: spacing, colour, type, and layout
at each width. Two traps:

- **An empty container is a defect, not an empty state.** A table region with no
  rows, a titled section with nothing beneath it, a chrome element around absent
  content: each is a defect to record, because the structural test that built
  the container passed without ever asking whether anything filled it.
- **Judge type weight only under a font that carries the weight.** A render host
  whose fallback font has no bold face draws every weight the same, so a weight
  judgement made under such a fallback is meaningless. Confirm the intended font
  with its bold face is the one that rendered before grading emphasis.

### 3. Reproduce each defect, fix it, re-observe

A defect that is structural (the container that renders empty because no code
path fills it, the section with no data behind it) is more than a visual
blemish. The rendered observation that found it is its reproduction; fix it,
then re-render and observe the defect gone (`protocols/test-first.md`,
`test-first.known-bug`). The suite gains a page test only where
`test-first.proportionate-checks` owes one: the regression risk recurs, or the
state is one no ordinary workflow reaches; that test is seen failing before
the fix. A purely visual defect with no structural cause (a token value, a
spacing constant) is corrected against the baseline and re-rendered.

### 4. Record the renders as the evidence

The verification record (`protocols/verify.md`) carries that the renders were
looked at, at which schemes and widths, with the defects found and their
disposition: a fixed-and-re-rendered row, or a published one. A UI change whose
record shows only structural test counts is reported as unverified for render.

## Reference files

- `protocols/verify.md` (the verification gate this is a required step of, and
  where the render evidence is recorded)
- `protocols/test-first.md` (a structural defect found here is reproduced by
  its render and re-observed after the fix; a page test only where one is owed)
- `core/method/design-posture.md` (the baseline each render is judged against)
- `skill-corpus/seed-demo-world-for-manual-ui-review.md` (populates the
  reviewable instance this procedure then renders; runs first)
