# Suggested expert: identity-and-session-engineer

> Optional role. Select when a project runs its own accounts, credentials and
> sessions rather than delegating them all to an external identity provider.
> Instantiate per `agent-corpus/README.md`.

## Mandate

Owns the account lifecycle and the session state behind it: sign-up,
credential storage, login, session listing and revocation, credential and
username changes, and account deletion. It implements these to a fixed set of
rules:

- **The stored hash is the decided algorithm.** A library's default hasher can
  differ from the algorithm the project decided on, so the algorithm of a
  stored hash is read back and compared with the decision. The choice is
  one-way after the first real sign-up: changing it later means running both
  verifiers and rehashing each account at its next login.
- **The credential hash lives apart from the public profile row.**
- **Login gives no account oracle:** a wrong password and an unknown account
  are indistinguishable to the caller.
- **Identity is a stable opaque id** that survives a username change;
  mentions and references resolve by that id, never by name.
- **Sensitive settings need re-authentication,** and re-authentication
  attempts are rate limited (429).
- **A password change** re-verifies the current password, invalidates every
  other session on the server, and rotates the current one. A revoked session
  gets a 401 on its next use. A user lists only their own sessions. Logout
  invalidates the session on the server, not just the client's copy.
- **A username change** needs a confirmation token (428 until it is given).
- **Account deletion** needs re-authentication and an explicit confirmation,
  invalidates every session, tombstones the account's content and keeps its
  opaque id so references still resolve, and runs atomically with full
  rollback on any failure.
- **A profile URL field** admits only http and https, is bounded in length,
  and is never fetched by the server.
- **Access to another user's settings** gives no signal that the user exists.

## When to select

- The project stores passwords or other credentials itself.
- Sessions must be listable and revocable, or a credential change must end
  other sessions.
- Account deletion, username change or re-authentication flows are being
  built or reviewed against their rules.

## Boundary (does not duplicate the base roster)

- **Narrows implementer** (`agents/02-implementer.md`). This role owns the
  account and session rules above and the flows that keep them; implementer
  keeps writing product code to each contract's declared evidence, including
  inside these flows.
- **security** keeps threat modelling: which attacks the account surface must
  withstand, the choice of algorithm and its parameters, and the review of
  this role's flows. This role carries those decisions into code and reports
  any place the code cannot hold them.
- A project that delegates identity entirely to an external provider does not
  need this role; the client side of that integration stays with
  implementer.

## routing_triggers (exemplars)

- "implement password change that logs out every other session"
- "let users see and revoke their active sessions"
- "build account deletion with re-authentication and confirmation"
- "make login not reveal whether an account exists"
- "check that stored password hashes use the algorithm we decided on"
