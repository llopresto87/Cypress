// OpenCode 2 promise plugin. The three Python cores own routing, ledger
// reset, status and shell policy. OpenCode supplies the compaction boundary,
// parent identity, current request and completed read references. The plugin
// writes no files and starts no generation. See README for the 2.2.6 limits.
//
// The depth is the number of `parentID` links above the session, read with
// `session.get`: a root session has none. A value this host does not give is
// left out, and the core then fails toward inclusion (SPEC-0003 I-1).
//
// Installed to `.opencode/plugins/cypress.ts` by `install.sh opencode`, beside
// the cores at `.opencode/hooks/`. OpenCode 2 loads `.opencode/plugins/` on its
// own and runs TypeScript with Bun, with no build step and no install: the one
// import outside `node:` is the host's bundled `@opencode/plugin`.
//
// Each core runs with no shell (spawn with an argument vector), with a timeout,
// and only from the directory the install placed it in. A missing core, a
// timeout, an error or a hook this host does not offer injects nothing and
// refuses nothing. Each hook is registered in its own guard, so a hook the host
// lacks leaves the others working. The kernel's own FIRST MOVE is the floor, so
// route-first holds without this file.

import { Plugin } from "@opencode/plugin";
import { spawn } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

// The interpreter the cores run on. install.sh writes here the Python it found
// at the seed's floor (SPEC-0001 HOOKS_RUN_ON_THE_FLOOR_INTERPRETER).
const PYTHON = "python3";

// Each wait outlasts every wait inside its core: route-hook.py waits up to
// ROUTER_TIMEOUT for the router; status-hook.py waits for the register and
// then ANCHOR_TIMEOUT for the code anchor; bound-hook.py runs no process.
const ROUTE_TIMEOUT_MS = 20_000;
const STATUS_TIMEOUT_MS = 25_000;
const BOUND_TIMEOUT_MS = 10_000;

// Bound the walk. Even a partial chain proves this is a child.
const DEPTH_WALK_MAX = 32;

type Ran = { code: number | null; stdout: string; stderr: string };

// The cores sit in `../hooks/` beside this file's own directory; when that
// directory cannot be resolved, in the project's `.opencode/hooks/`. No upward
// walk: a core this install did not place is never run.
function hooksDir(ctx: any): string | undefined {
  try {
    const plugin = fileURLToPath(import.meta.url);
    const hooks = path.join(path.dirname(plugin), "..", "hooks");
    if (hooks.endsWith("/.opencode/hooks")) return hooks;
    // Bun resolves a symlinked plugin to the seed. Use the project side only
    // when the installed entry actually resolves to this module.
    const dir = projectDir(ctx);
    if (dir && fs.realpathSync(path.join(dir, ".opencode/plugins/cypress.ts")) === plugin) {
      return path.join(fs.realpathSync(dir), ".opencode", "hooks");
    }
  } catch {
    return undefined;
  }
}

function projectDir(ctx: any): string | undefined {
  try {
    const dir = ctx?.location?.directory;
    return typeof dir === "string" && dir ? dir : undefined;
  } catch {
    return undefined;
  }
}

function corePath(ctx: any, name: string): string | undefined {
  try {
    const dir = hooksDir(ctx);
    if (!dir) return undefined;
    const script = path.join(dir, name);
    return fs.existsSync(script) ? script : undefined;
  } catch {
    return undefined;
  }
}

// Run one core with no shell. Resolves with its exit code and output, or with
// nothing on a spawn error or a timeout (the core is then killed). Never rejects.
function runCore(ctx: any, name: string, args: string[], input: string, timeoutMs: number): Promise<Ran | undefined> {
  return new Promise((resolve) => {
    let settled = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const done = (r: Ran | undefined) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      resolve(r);
    };
    const script = corePath(ctx, name);
    if (!script) return done(undefined);
    try {
      const child = spawn(PYTHON, ["-S", script, ...args], {
        cwd: projectDir(ctx) ?? process.cwd(),
        shell: false,
        stdio: ["pipe", "pipe", "pipe"],
      });
      timer = setTimeout(() => {
        try { child.kill("SIGKILL"); } catch { /* already gone */ }
        done(undefined);
      }, timeoutMs);
      const out: Buffer[] = [];
      const err: Buffer[] = [];
      child.stdout?.on("data", (b: Buffer) => out.push(b));
      child.stderr?.on("data", (b: Buffer) => err.push(b));
      child.on("error", () => done(undefined));
      child.on("close", (code: number | null) =>
        done({ code, stdout: Buffer.concat(out).toString("utf8"), stderr: Buffer.concat(err).toString("utf8") }));
      child.stdin?.on("error", () => { /* a core that does not read stdin */ });
      child.stdin?.end(input);
    } catch {
      done(undefined);
    }
  });
}

// The core's `hookSpecificOutput.additionalContext`, or nothing when it printed
// nothing or no hook envelope.
function additionalContext(r: Ran | undefined): string | undefined {
  try {
    const text = r?.code === 0 ? JSON.parse(r.stdout)?.hookSpecificOutput?.additionalContext : undefined;
    return typeof text === "string" && text ? text : undefined;
  } catch {
    return undefined;
  }
}

// The `parentID` of a session, "" for a session with none, or nothing when the
// host did not answer.
async function parentOf(ctx: any, sessionID: string): Promise<string | undefined> {
  try {
    const got = await ctx.session.get({ sessionID });
    if (!got || typeof got !== "object") return undefined;
    const s = "parentID" in got || !("data" in got) ? got : got.data;
    if (!s || s.id !== sessionID) return undefined;
    const parent = s.parentID;
    if (parent != null && typeof parent !== "string") return undefined;
    return typeof parent === "string" && parent ? parent : "";
  } catch {
    return undefined;
  }
}

// How many `parentID` links sit above the session: 0 for a root session, or
// nothing when the host did not answer for the session itself. A chain the
// host stops answering part way up is still a child: the links read so far.
async function depthOf(ctx: any, sessionID: string): Promise<number | undefined> {
  let id = sessionID;
  for (let depth = 0; depth < DEPTH_WALK_MAX; depth++) {
    const parent = await parentOf(ctx, id);
    if (parent === undefined) return depth > 0 ? depth : undefined;
    if (!parent) return depth;
    id = parent;
  }
  return DEPTH_WALK_MAX; // Even a truncated chain proves this is a child.
}

// `--session-id=` and `--depth=`, each left out when the host does not give it.
function sessionOptions(sessionID: unknown, depth: number | undefined): string[] {
  const options: string[] = [];
  if (typeof sessionID === "string" && sessionID) options.push(`--session-id=${sessionID}`);
  if (Number.isInteger(depth)) options.push(`--depth=${depth}`);
  return options;
}

// True when the host marks the turn as one it wrote itself, not a typed prompt.
function synthetic(a: any): boolean {
  try {
    return a?.metadata?.synthetic === true || a?.delivery === "synthetic" || a?.delivery?.synthetic === true;
  } catch {
    return false;
  }
}

async function onEvaluate(ctx: any, a: any): Promise<void> {
  const shell = a?.action === "shell";
  if (!shell && a?.action !== "edit") return;
  const resources = a.resources;
  const unavailable = "CYPRESS cannot check project write paths. Restore durable-hook.py before writing.";
  if (!Array.isArray(resources) || !resources.length) {
    a.effect = "deny";
    a.message = unavailable;
    return;
  }
  for (const resource of resources) {
    if (typeof resource !== "string" || !resource.trim()) {
      a.effect = "deny";
      a.message = unavailable;
      return;
    }
    const input = JSON.stringify({ hook_event_name: "PreToolUse", cwd: projectDir(ctx),
      tool_name: shell ? "Bash" : "Edit", tool_input: shell ? { command: resource } : { file_path: resource } });
    if (shell) {
      const bound = await runCore(ctx, "bound-hook.py", [], input, BOUND_TIMEOUT_MS);
      if (bound?.code === 2 && bound.stderr) {
        a.effect = "deny";
        a.message = bound.stderr;
        return;
      }
    }
    const checked = await runCore(ctx, "durable-hook.py", [], input, BOUND_TIMEOUT_MS);
    if (checked?.code !== 0) {
      a.effect = "deny";
      a.message = checked?.stderr || unavailable;
      return;
    }
  }
}

// Anchor both files to this installation, even when the host runs from a
// subdirectory. Only the installed bootstrap may point back to the seed.
function plantRoot(ctx: any): string | undefined {
  const dir = hooksDir(ctx);
  if (!dir) return;
  const root = path.resolve(dir, "../..");
  if (dir !== path.join(root, ".opencode", "hooks")) return;
  return root;
}

const KERNEL = ".opencode/hooks/cypress-kernel.md";

function localFile(root: string, relative: string): string | undefined {
  let file = root;
  const parts = relative.split("/");
  for (const dir of parts.slice(0, -1)) {
    file = path.join(file, dir);
    if (!fs.lstatSync(file).isDirectory()) return;
    if (fs.existsSync(path.join(file, ".git")) || fs.existsSync(path.join(file, ".cypress"))) return;
  }
  file = path.join(file, parts.at(-1)!);
  if (relative === KERNEL && fs.lstatSync(file).isSymbolicLink()) {
    file = fs.realpathSync(file);
    if (!file.endsWith("/core/AGENTS.md")) return;
    // Under --symlink the sibling status core identifies the same seed,
    // even if the installer rendered the plugin for another interpreter.
    const status = path.join(root, ".opencode/hooks/status-hook.py");
    if (fs.lstatSync(status).isSymbolicLink() &&
        fs.realpathSync(status) !== path.resolve(file, "../../integrations/claude-code/status-hook.py")) return;
  }
  const info = fs.lstatSync(file);
  if (info.isFile() && info.nlink === 1) return file;
}

function readBounded(root: string, relative: string, limit: number): string | undefined {
  const file = localFile(root, relative);
  if (!file) return;
  const fd = fs.openSync(file, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
  try {
    const stat = fs.fstatSync(fd);
    if (!stat.isFile() || stat.nlink !== 1 || stat.size > limit) return;
    const bytes = Buffer.alloc(stat.size + 1);
    if (fs.readSync(fd, bytes, 0, bytes.length, 0) !== stat.size) return;
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes.subarray(0, stat.size));
  } finally {
    fs.closeSync(fd);
  }
}

function composeKernel(ctx: any): string | undefined {
  try {
    const root = plantRoot(ctx);
    if (!root) return;
    const stamp = readBounded(root, ".cypress/seed.json", 1024 * 1024);
    if (stamp && JSON.parse(stamp)?.kernel_mode === "compose") {
      const kernel = readBounded(root, KERNEL, 8200);
      if (kernel?.trim() && !/[\x00-\x08\x0b-\x1f\x7f]/.test(kernel)) return kernel;
    }
  } catch {
    // Missing, malformed or unsafe local files leave the host's AGENTS.md alone.
  }
}

// Only names of successful local Markdown reads. No bodies, command lines,
// prompt text, summary text or tool output enter this record.
function reference(ctx: any, a: any): string | undefined {
  if (a.status !== "completed" || a.agent !== "orchestrator") return;
  const root = plantRoot(ctx);
  const cwd = projectDir(ctx);
  if (!root || !cwd) return;
  let name: unknown;
  if (a.tool === "read" && ["file", "text-page"].includes(a.result?.output?.type)) {
    name = a.input?.path;
  } else if (a.tool === "skill" && typeof a.result?.output?.directory === "string") {
    name = a.result.output.directory + "/SKILL.md";
  }
  if (typeof name !== "string" || !name.endsWith(".md") || name.split("/").includes("..")) return;
  // macOS may spell the same working directory /var or /private/var.
  // Resolve only the host directory, never a path supplied by a tool.
  const absolute = path.resolve(cwd, name);
  const local = path.relative(cwd, absolute);
  const target = local.startsWith("../") ? absolute : path.resolve(fs.realpathSync(cwd), local);
  const rel = path.relative(root, target);
  if (rel.length > 160 || !/^(?:\.opencode\/skills\/)?[\w-][\w.-]*(?:\/[\w-][\w.-]*)*$/.test(rel)) return;
  if (localFile(root, rel)) return rel;
}

const HANDOFF = "CYPRESS handoff. Preserve the active request, authorization limits, decisions, open questions, " +
  "tier, protocol step, spec and plan paths, scoped instructions, Markdown reads (including shell reads), " +
  "worker IDs, handbacks, holds and revision-bound checks in the required summary format.";
const RECOVER = "CYPRESS recovery after compaction. Confirm the request, permissions, tier and protocol step. " +
  "Reopen applicable AGENTS.md files, instructions and graph nodes from the summary and task. " +
  "For missing routing context repeat the kernel FIRST MOVE on the active task. " +
  "Check the spec, plan, holds, worker handbacks and evidence against the current revision. " +
  "Reconcile spawn IDs with python3 docs/graph/brief.py --log before dispatch. " +
  "If orchestrating, check the current role with python3 docs/graph/agent_compose.py --role orchestrator --text. " +
  "Pause affected work if a required decision or instruction is unavailable.";

type State = {
  root?: boolean;
  // A rejected route has already advanced the ledger. Reset it before routing
  // again, without repeating the kernel or status already delivered.
  ledger?: "ready" | "unavailable" | "retry";
  lastEvent?: string;
  compact?: boolean;
  // Keep the result of one reset. Recheck files for any deferred parent parts.
  pending?: { kernel: boolean; status?: string; recovery: boolean };
  reads?: string[];
  tail?: Promise<void>;
};

function recovery(ctx: any, state: State): string {
  const root = plantRoot(ctx);
  const paths = state.reads?.filter(rel => {
    try { return root && localFile(root, rel); } catch { return false; }
  });
  return RECOVER + (paths?.length
    ? "\nRecent reads (partial, newest first). Reopen only applicable files in scope.\n- " + paths.join("\n- ")
    : "\nNo usable read history. Reconstruct the active files from the task and summary.");
}

async function inject(ctx: any, sessionID: string, text?: string): Promise<boolean> {
  if (!text) return true;
  try {
    await ctx.session.synthetic({ sessionID, text, resume: false });
    return true;
  } catch {
    return false;
  }
}

// An automatic compact can continue inside an already prepared turn. Splice
// into that request too. A failed append leaves only that part for next time.
async function deliverPending(ctx: any, state: State, sessionID: string, messages?: any[]) {
  const pending = state.pending;
  if (!pending) return;
  const kernel = state.root && pending.kernel ? composeKernel(ctx) : undefined;
  const checklist = state.root && pending.recovery ? recovery(ctx, state) : undefined;
  if (messages) {
    const texts = [kernel, pending.status, checklist].filter(Boolean);
    const at = messages.at(-1)?.role === "user" ? messages.length - 1 : messages.length;
    messages.splice(at, 0, ...texts.map(text => ({ role: "user", content: [{ type: "text", text }] })));
  }
  if (state.root && await inject(ctx, sessionID, kernel)) pending.kernel = false;
  if (await inject(ctx, sessionID, pending.status)) pending.status = undefined;
  if (state.root && await inject(ctx, sessionID, checklist)) pending.recovery = false;
  if (!pending.kernel && !pending.status && !pending.recovery) state.pending = undefined;
}

async function deliver(ctx: any, state: State, sessionID: string, prompt?: string, messages?: any[]) {
  if (!prompt && !state.compact && !state.pending) return;
  const depth = await depthOf(ctx, sessionID);
  state.root = depth === 0;
  if (depth !== undefined && depth > 0) {
    state.compact = false;
    state.pending = undefined;
    return;
  }
  const options = sessionOptions(sessionID, depth);
  const compact = state.compact || (state.root && prompt?.split("\n", 1)[0].trim() === "CYPRESS restore after compaction");
  const fresh = compact || state.ledger === undefined;
  if (fresh || (prompt && state.ledger === "retry")) {
    const source = compact ? "compact" : "startup";
    const status = await runCore(ctx, "status-hook.py", [`--source=${source}`, ...options], "", STATUS_TIMEOUT_MS);
    state.ledger = status?.code === 0 && !status.stderr.includes("status-hook: session ledger not reset")
      ? "ready" : "unavailable";
    if (fresh) {
      state.compact = false;
      state.pending = { kernel: true, status: additionalContext(status), recovery: compact };
    }
  }
  await deliverPending(ctx, state, sessionID, messages);
  if (!prompt) return;
  // A stale ledger must not suppress the full route if the reset core failed.
  const args = state.ledger === "ready" ? options : sessionOptions(undefined, depth);
  const route = await runCore(ctx, "route-hook.py", [`--prompt=${prompt}`, ...args], "", ROUTE_TIMEOUT_MS);
  if (!await inject(ctx, sessionID, additionalContext(route))) state.ledger = "retry";
}

export default Plugin.define({
  id: "cypress",
  async setup(ctx: any) {
    const sessions = new Map<string, State>();
    const stop = new AbortController();
    // Serialise reset and routing for one session, leaving other sessions free.
    function enqueue(id: string, work: (state: State) => Promise<void>): Promise<void> {
      if (typeof id !== "string" || !id) return Promise.resolve();
      const state = sessions.get(id) ?? {};
      sessions.set(id, state);
      state.tail = (state.tail ?? Promise.resolve()).then(() => work(state)).catch(() => {
        // Leave any undelivered context pending for the next eligible request.
      });
      return state.tail;
    }

    async function watch() {
      const types = ["session.compaction.ended", "session.deleted"];
      for await (const event of ctx.event.subscribe({ types, signal: stop.signal })) {
        const id = event?.data?.sessionID;
        if (event?.type === "session.deleted") {
          sessions.delete(id);
        } else if (event?.type === "session.compaction.ended" && typeof event.id === "string" &&
                   (!event.location || event.location.directory === projectDir(ctx))) {
          // A manual compact can leave the host idle. Don't queue a new turn.
          const eventID = event.id;
          void enqueue(id, async state => {
            if (state.lastEvent === eventID) return;
            state.lastEvent = eventID;
            state.compact = true;
          });
        }
      }
    }
    void watch().catch(() => { /* unsupported or disposed stream */ });

    try {
      await ctx.session.hook("prompt", async (a: any) => {
        const text = a?.prompt?.text;
        if (typeof text !== "string" || !text.trim() || synthetic(a)) return;
        await enqueue(a.sessionID, state => deliver(ctx, state, a.sessionID, text));
      });
    } catch { /* no prompt hook */ }
    try {
      await ctx.session.hook("context", async (a: any) => {
        // Auxiliary requests can share the primary session id.
        if (a?.agent !== "orchestrator" || !Array.isArray(a.messages) || !sessions.has(a.sessionID)) return;
        await enqueue(a.sessionID, state => deliver(ctx, state, a.sessionID, undefined, a.messages));
      });
    } catch { /* recovery waits for the next prompt */ }
    try {
      await ctx.session.hook("compaction", async (a: any) => {
        // This request can be speculative or fail. Never reset here.
        try {
          if (a.agent !== "orchestrator" || !Array.isArray(a.system)) return;
          if (await depthOf(ctx, a.sessionID) === 0) a.system.push({ type: "text", text: HANDOFF });
        } catch { /* keep the original summary request */ }
      });
    } catch { /* no summary guidance */ }
    try {
      await ctx.tool.hook("execute.after", async (a: any) => {
        try {
          const state = sessions.get(a.sessionID);
          if (!state?.root) return;
          const rel = reference(ctx, a);
          if (rel) state.reads = [rel, ...(state.reads ?? []).filter(p => p !== rel)].slice(0, 32);
        } catch { /* a missing or unsafe reference is omitted */ }
      });
    } catch { /* no read history */ }
    try {
      await ctx.permission.hook("evaluate", async (a: any) => {
        try { await onEvaluate(ctx, a); } catch {
          if (a?.action === "shell" || a?.action === "edit") {
            a.effect = "deny";
            a.message = "CYPRESS could not check the project write destination.";
          }
        }
      });
    } catch { /* no evaluate hook */ }
    return () => stop.abort();
  },
});
