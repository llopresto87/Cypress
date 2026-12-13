<!--
Template: role-adaptation.template.md
Optional authoring form. A role adaptation is one plant-owned method node
that changes HOW one existing agent role works in this plant; its contract
(fields, binding, retirement, the three facts of activation) is
docs/graph/_schema.md, "Role adaptations", and when it is the right remedy
is `delegation.gap-remedy` (docs/graph/method/delegation.md). Use this form
when it helps; any node that meets the schema is valid, and no role owes one.
Save as docs/graph/method/<name>.md, add its row to docs/graph/index.md,
run `python3 docs/graph/graph-lint.py` and
`python3 docs/graph/agent_compose.py --role <role> --inspect`, then recompose
each host (`install.sh <host> --check` names what is stale).
Delete these comments, every {{PLACEHOLDER}} and the synthetic example
before shipping the node.
-->
---
id: method.{{name}}
tier: 2
kind: method
origin: project
format: cypress.role-adaptation/1
adapts: agent.{{role}}
title: {{role}} in this plant, {{the obligation in one line}}
owns:
  - {{name}}.role-delta
requires:
load_when:
  - "{{the work this delta concerns, as a developer would type it}}"
est_tokens: {{honest estimate of the whole file}}
---

# {{role}} in this plant

## Requirement

{{The obligation this role carries in this plant, in one or two sentences,
written as the action the role takes.}}

## Evidence

{{What establishes it: the source paths and symbols, the incident or review
record, the owner's dated words. Each claim cites where it comes from; an
unknown is "not recorded".}}

## What the role does differently

{{The concrete steps the role adds or changes, in the order it takes them.
Point at the nodes that own the facts these steps use; this node holds only
the role-specific implication.}}

## Why the charter and routed guidance are insufficient

{{Which knowledge node, `crosscut.operator` rule or project skill was
considered, and why the obligation belongs to this role's behavior rather
than to that owner.}}

## Distinguishing scenario

{{One task where the adapted role acts differently from the unadapted one:
the input, what the unadapted role does, what the adapted role does.}}

<!--
Synthetic example (labelled synthetic; no real project):

adapts: agent.reviewer, id: method.reviewer-job-cancellation

Requirement: when a diff adds or changes a background job, the reviewer
confirms the job honours cancellation and reports a job that ignores it
as a blocking finding.
Evidence: the job runner's cancel hook (path and symbol), a recorded
incident where a cancelled job kept writing, the owner's dated rule.
What the role does differently: for each job in the diff, locate its
cancellation check between units of work, the cleanup on cancel, and the
test that cancels it mid-run; cite the job runner's node for the API.
Why insufficient: the runner's node says how cancellation works; the
obligation to block a review on it is the reviewer's alone.
Distinguishing scenario: a diff adds a nightly export job with no
cancellation check; the unadapted reviewer passes it on its tests, the
adapted reviewer raises a blocking finding naming the missing check.
-->
