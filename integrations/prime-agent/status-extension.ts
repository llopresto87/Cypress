// status-extension.ts — the Prime Agent envelope of the session-start hook core.
//
// It runs `status-hook.py`, the Python core Claude Code runs on SessionStart,
// with the argv envelope on each session event that can leave the model
// without context it was shown: `session_start` (every reason),
// `session_compact`, `session_tree` and `refine_complete`. The core resets the
// session ledger route-hook.py keeps, and returns the status register summary
// and the code anchor line. This file holds that text, keyed by session id,
// and injects it on the next prompt of that session, once. A session with no
// event seen (a missed `session_start`) runs the core as `startup` first. A
// child session (`rlmDepth` above 0) gets nothing, because the core emits
// nothing for it (SPEC-0003, ADR-0024). The same run carries the orchestrator's
// effective role prompt for a parent (depth 0) session, so it follows every
// reset the status text does. This file composes no text and writes no file.
//
// Installed to `.prime/agent/extensions/status-extension.ts` by
// `install.sh prime-agent`, beside the core at `.prime/agent/hooks/`, and
// auto-discovered like route-extension.ts. It NEVER blocks: a missing core, a
// timeout or any error injects nothing.

import * as fs from "node:fs";
import * as path from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

// The interpreter the core runs on. install.sh writes here the Python it found
// at the seed's floor (SPEC-0001 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER).
const PYTHON = "python3";

// Prime's opt-in to its role prompt: the core leads its context with the
// orchestrator's effective prompt (charter, always_loads nodes and the plant's
// role adaptation, composed by docs/graph/agent_compose.py) for a session whose
// depth the host reports as 0. A session with no reported depth is named by the
// core and not treated as the orchestrator; a child gets nothing. A Claude Code
// or Copilot run of the same core passes no such option and is unchanged.
const ROLE_CONTEXT = "--role-context=orchestrator";

type Session = {
  cwd: string;
  sessionManager: { getSessionId(): string; getHeader(): { rlmDepth?: unknown } | null };
};

// What one event knew about its session, read once. `id` and `depth` are left
// out when the host does not give them (a throwing or empty getter, a missing
// or non-integer depth).
type Snap = { cwd: string; id?: string; depth?: number };

function snap(ctx: Session): Snap {
  const s: Snap = { cwd: ctx.cwd };
  try {
    const id = ctx.sessionManager.getSessionId();
    if (typeof id === "string" && id) s.id = id;
  } catch {
    // no id: the session cannot be attributed
  }
  try {
    const depth = ctx.sessionManager.getHeader()?.rlmDepth;
    if (typeof depth === "number" && Number.isInteger(depth) && depth >= 0) s.depth = depth;
  } catch {
    // no depth: the core keeps the status lines and withholds the role prompt
  }
  return s;
}

const isChild = (s: Snap): boolean => s.depth !== undefined && s.depth > 0;
// One session of one plant. The same id in two plants is two sessions.
const keyOf = (s: Snap): string | undefined => (s.id ? `${s.cwd}\u0000${s.id}` : undefined);

// The core sits in `../hooks/` beside this file's directory; when that
// directory cannot be resolved, in the plant's `.prime/agent/hooks/`. No
// upward walk: a core this install did not place is never run.
function corePath(cwd: string): string | undefined {
  const dir = typeof __dirname === "string"
    ? path.join(__dirname, "..", "hooks")
    : path.join(cwd, ".prime", "agent", "hooks");
  const script = path.join(dir, "status-hook.py");
  return fs.existsSync(script) ? script : undefined;
}

// `--session-id=` and `--depth=` from the snapshot, each left out when the host
// did not give it: no session id resets nothing, and no depth keeps the status
// lines while the core withholds the role prompt it cannot attribute.
function sessionOptions(s: Snap): string[] {
  const options: string[] = [];
  if (s.id) options.push(`--session-id=${s.id}`);
  if (s.depth !== undefined) options.push(`--depth=${s.depth}`);
  return options;
}

// The core's `hookSpecificOutput.additionalContext`, or nothing when it printed
// nothing or no hook envelope.
function additionalContext(stdout: string): string | undefined {
  try {
    const text = JSON.parse(stdout)?.hookSpecificOutput?.additionalContext;
    return typeof text === "string" && text ? text : undefined;
  } catch {
    return undefined;
  }
}

async function runCore(pi: ExtensionAPI, s: Snap, source: string): Promise<string | undefined> {
  try {
    const script = corePath(s.cwd);
    if (!script) return undefined;
    const r = await pi.exec(PYTHON, ["-S", script, source, ...sessionOptions(s), ROLE_CONTEXT],
      { timeout: 25_000, cwd: s.cwd });
    return additionalContext(r.stdout);
  } catch {
    return undefined;
  }
}

// The text each verified session is owed, not yet injected, with the depth it
// was composed for; the sessions an event was seen for; and the last reset run
// of each session, so the next one starts after it.
type Held = { text: Promise<string | undefined>; depth: number | undefined };
const held = new Map<string, Held>();
const seen = new Map<string, number | undefined>();
const tail = new Map<string, Promise<unknown>>();
// A session with no readable id has no slot. Its own prompt gets one core run
// per plant for the life of this module, derived from that event alone.
const anonymous = new Set<string>();

// The returned promise settles when the core has run, so the reset is written
// before the host, which awaits session handlers, delivers the next prompt to
// route-extension.ts. It never rejects: runCore catches every error. Nothing is
// run or kept for a child or a session with no readable id.
function reset(pi: ExtensionAPI, s: Snap, source: string): Promise<string | undefined> | undefined {
  const key = keyOf(s);
  if (!key || isChild(s)) return undefined;
  const run = (tail.get(key) ?? Promise.resolve()).then(() => runCore(pi, s, source));
  tail.set(key, run);
  void run.then(() => { if (tail.get(key) === run) tail.delete(key); });
  seen.set(key, s.depth);
  held.set(key, { text: run, depth: s.depth });
  return run;
}

const message = (content: string) => ({ message: { customType: "cypress-status", content, display: true } });

export default function statusExtension(pi: ExtensionAPI): void {
  pi.on("session_start", async (event, ctx) => {
    await reset(pi, snap(ctx), `--source=${event.reason ?? "unknown"}`);
  });
  pi.on("session_compact", async (_event, ctx) => {
    await reset(pi, snap(ctx), "--source=session_compact");
  });
  pi.on("session_tree", async (_event, ctx) => {
    await reset(pi, snap(ctx), "--source=session_tree");
  });
  pi.on("refine_complete", async (_event, ctx) => {
    await reset(pi, snap(ctx), "--source=refine_complete");
  });
  pi.on("before_agent_start", async (_event, ctx) => {
    try {
      const now = snap(ctx);
      if (isChild(now)) return;
      const key = keyOf(now);
      if (!key) {
        // no id: no pending text can be this session's. Run the core for this
        // event alone, once per plant, with no session id (so no ledger is reset).
        if (anonymous.has(now.cwd)) return;
        anonymous.add(now.cwd);
        const content = await runCore(pi, now, "--source=startup");
        const after = snap(ctx);
        if (!content || isChild(after) || after.id || after.depth !== now.depth) return;
        return message(content);
      }
      let entry = held.get(key);
      // a pending text composed for another depth is not this event's: derive it again
      const stale = entry !== undefined && entry.depth !== now.depth;
      // An unknown-depth diagnostic does not discharge the parent role.
      // Derive fresh text once when the same session first confirms depth 0.
      const verified = now.depth === 0 && seen.get(key) !== 0;
      if (stale || (!entry && (!seen.has(key) || verified))) {
        reset(pi, now, "--source=startup");
        entry = held.get(key);
      }
      if (!entry) return;
      const content = await entry.text;
      // A newer reset or another prompt can win during the await. Only the
      // current entry may be consumed, and a switch leaves it for its owner.
      if (held.get(key) !== entry) return;
      if (!content) {
        held.delete(key); // an interrupted core supplied nothing to deliver
        return;
      }
      const after = snap(ctx);
      if (keyOf(after) !== key || after.depth !== entry.depth) return;
      held.delete(key);
      return message(content);
    } catch {
      return;
    }
  });
}
