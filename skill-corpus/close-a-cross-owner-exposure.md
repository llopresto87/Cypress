---
name: close-a-cross-owner-exposure
description: Remediate a proven cross-owner (cross-tenant) authorization hole by scoping ownership in the handler layer through one shared helper, returning 404 not 403, and overriding a list endpoint's owner filter, after diagnosing colliding permission tuples and sibling-handler asymmetry. Invoke when a pentest or review proved one owner can read or change another's records, or when authorization checks are copied unevenly across handlers.
id: skill.close-a-cross-owner-exposure
tier: 2
kind: skill
title: close-a-cross-owner-exposure, scope ownership in the handler layer once and withhold existence
owns:
  - close-a-cross-owner-exposure.diagnose
  - close-a-cross-owner-exposure.helper-first-scoping
  - close-a-cross-owner-exposure.not-found-not-forbidden
requires:
load_when:
  - "one tenant can read another tenant's records, close a cross-owner data exposure"
  - "authorization ownership check is missing on some handlers, broken object-level access control"
  - "remediate an IDOR or cross-client exposure a pentest proved"
prevents: A cross-owner authorization hole is patched by copying the ownership check inline into each handler, so the asymmetric drift that caused the hole returns, and a 403 on a foreign record confirms its existence to an enumerating attacker.
est_tokens: 1352
---

# Suggested skill: close-a-cross-owner-exposure

> Optional procedure, the remediation path for a **proven** cross-owner
> (cross-tenant) authorization exposure: one owner reaching another's records.
> It begins where `skill-corpus/adversarial-pentest-passes.md` and
> `skill-corpus/fleet-security-review.md` leave off (they find and review; this
> closes), and composes `core/method/contract-posture.md`, which owns
> server-side authorization and the honest-error rule
> (`contract-posture.authorization`, `contract-posture.errors`). It adds the
> handler-scoping and existence-withholding discipline those do not spell out.

## When to apply

- A pentest or review **proved live** that a caller can read or modify records
  belonging to another owner, or that the ownership check is present on some
  handlers and absent on siblings.
- A later central authorization mechanism is planned, and the question is how to
  close the hole now without the patch itself becoming the next drift.

## Diagnose before fixing

- **Colliding permission tuples.** Two policies bound to the same
  `(resource, action)` are one policy at runtime; the policy *name* is cosmetic.
  A "view-own" and a "view-any" policy mapped to the same tuple and seeded to a
  low-privilege role let that role pass the broader policy. List the effective
  tuples, not the named policies.
- **Sibling asymmetry is the evidence.** When two sibling handlers carry the
  ownership check and ten do not, that asymmetry is evidence of an oversight,
  not a design: a correct design would not scatter the check. Count the handlers
  that have it against those that should.
- **A read endpoint gated by a modify permission has no view control at all**:
  the gate is the wrong verb.

## Fix: scope ownership in the handler layer, once

- **One shared helper, mandatory.** Scope ownership through a single helper
  (is-this-caller-an-operator, and resolve the caller to its own owner) that
  every handler calls. Inline-copied branches are **forbidden**: the asymmetric
  drift they cause is the exact failure being fixed. A later central mechanism
  then *deletes* call sites rather than rewriting the handlers.
- **Return 404, never 403, on a record the caller does not own.** A 403 confirms
  the row exists and belongs to someone else: exactly the fact an anti-
  enumeration posture exists to withhold, and decisive when identifiers are
  sequential or otherwise guessable. Operator-only surfaces likewise return 404
  to a non-operator.
- **Override, don't trust, a list endpoint's owner filter.** A list endpoint
  with an *optional* owner filter must, for a non-operator, be overridden with
  the caller's own owner, never left to honour a caller-supplied value.

## Record and bound the fix

- **Doing nothing is rarely viable for a finding proven live.** Say so in the
  decision record with the proof. An owner who declines the fix anyway records
  an accepted residual (`core/method/incident-posture.md` §6).
- **Audit principal-less consumers before reaching for a global query filter.**
  A global filter silently changes every consumer of the entity, including
  background jobs and system paths that have no principal; enumerate them first.
  The handler-layer helper is preferred precisely because it does not have this
  blast radius.
- **State what the fix does NOT close**, so a reader does not credit the change
  with closing the rest of the surface. Adding a new handler is adding a hole
  until its ownership branch is written, which is itself the argument for
  moving the check off the handler and into a mechanism that cannot be forgotten.

## Reference files

- `core/method/contract-posture.md` (owns server-side authorization and the
  honest-error rule this remediation enforces)
- `skill-corpus/adversarial-pentest-passes.md` (proves the exposure this page
  closes; the 404-masking it checks for is the posture enforced here)
- `skill-corpus/fleet-security-review.md` (the breadth review that surfaces the
  sibling asymmetry across a fleet)
- `skill-corpus/erase-a-subject-across-stores.md` (the sibling data-handling
  procedure that likewise withholds existence)
