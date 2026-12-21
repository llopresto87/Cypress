# Suggested expert: moderation-and-audit-engineer

> Optional role. Select when users can report each other's content and a
> moderator can hide, remove or suspend, with every act on the record.
> Instantiate per `agent-corpus/README.md`.

## Mandate

Owns the report-and-moderate lifecycle and its audit trail, to these rules:

- **Moderation authority is derived on the server** from the session, never
  taken from the request.
- **A report moves `open → under_review → actioned`;** any other transition is
  refused with 409 and a body naming `{from, to}`.
- **Acts are graded by reversibility.** Hiding is reversible and needs no
  confirmation. Removing and suspending need authority and an explicit
  confirmation token; without one the answer is 428
  `confirmation_required {action, target_id}`. A destructive act stays
  reversible inside a retention window, and a hard purge is a separate act
  confirmed twice. Suspension keeps the account's data, and reinstatement
  restores login.
- **One open report per reporter and target;** a duplicate is an idempotent
  success, not an error. Report flooding is rate limited (429).
- **The reported party learns nothing about the report:** neither the
  reporter's identity nor the report's existence.
- **A user who removes their own content does not close the reports on it;**
  they stay open for audit.
- **The audit row is append-only and atomic with the act.** It is written in
  the same transaction as the state change, so a failed audit write rolls the
  act back and returns a generic 500. The application never updates or deletes
  an audit row.

## When to select

- Users can report content or other users, and someone acts on the reports.
- Moderation acts must be confirmable, reversible within a window, and
  auditable.
- An audit trail exists but can be skipped, edited, or written apart from the
  act it records.

## Boundary (does not duplicate the base roster)

- **Narrows implementer** (`agents/02-implementer.md`). This role owns the
  report states, the act grades and the audit write; implementer keeps
  writing product code to each contract's declared evidence, including
  inside these flows.
- **security** keeps the review of the authority model: who may act, how
  authority is granted, and what an attacker can do with a report. This role
  implements the decided model and reports a place the code cannot hold it.
- Distinct from **legal**, which owns retention periods and disclosure
  obligations; this role takes the window and the obligations as inputs.

## routing_triggers (exemplars)

- "build the report and moderation workflow"
- "add confirmation to remove and suspend actions"
- "make the moderation audit log append-only and atomic with the action"
- "stop duplicate reports and report flooding"
- "reporters must stay anonymous to the reported user"
