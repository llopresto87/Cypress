// prime-status-extension.mjs — executable event-bus coverage of the installed
// `.prime/agent/extensions/status-extension.ts` (SPEC-0003
// PRIME_PARENT_DELIVERY_IS_BOUND_TO_A_VERIFIED_SESSION).
//
// SIMULATED: the host. Only the extension API (`pi.on`, `pi.exec`), the event
// payloads and the session metadata (`getSessionId`, `getHeader().rlmDepth`)
// are stand-ins, and the controlled failures are injected by this file. REAL:
// the extension source and the installed Python hook, which `pi.exec` runs with
// the requested cwd, arguments and timeout. Whether live Prime reuses one module
// across sessions, orders callbacks as simulated here, or keeps its session
// object stable is NOT established by this file; both registrations (separate
// module instances) and interleaved callbacks on shared state are exercised.
//
// Run: node|bun tests/helpers/prime-status-extension.mjs <plant-dir>
// The plant already holds `.prime/agent/extensions/status-extension.ts`, the
// core under `.prime/agent/hooks/`, a graph with an orchestrator charter and
// adaptation, and a status register. Exit 0 and one `OK <case>` line per case.
// It needs a runtime that runs TypeScript (Bun, or Node with type stripping);
// plants need none.

import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { pathToFileURL } from "node:url";

const plant = path.resolve(process.argv[2] ?? "");
const extFile = path.join(plant, ".prime", "agent", "extensions", "status-extension.ts");
assert.ok(fs.existsSync(extFile), `no installed extension at ${extFile}`);

const HEADER = "CYPRESS role context: orchestrator. This is the effective prompt for this session";
const NOT_DELIVERED = "Role context: not delivered. This session did not report depth 0";
const UNAVAILABLE = "Role context: unavailable.";
const ORCH = "zq-sentinel-orch-adapt";
const OTHER = ["zq-sentinel-impl-adapt", "zq-sentinel-impl-charter"];

let instance = 0;
async function load(dir) {
  const url = pathToFileURL(path.join(dir, ".prime", "agent", "extensions", "status-extension.ts")).href;
  return (await import(`${url}?instance=${instance++}`)).default;   // a fresh module: fresh state
}

// The host: handlers by event; `emit` awaits them all as the host awaits session
// handlers, and returns the first result an event handler gave.
function host(dir, { before } = {}) {
  const handlers = new Map();
  const calls = [];
  const pi = {
    on: (name, fn) => handlers.set(name, [...(handlers.get(name) ?? []), fn]),
    exec: (cmd, args, opts) => new Promise((resolve, reject) => {
      const n = calls.push({ cmd, args: [...args], opts: { ...opts } });
      const go = () => {
        if (pi.failNext) { const f = pi.failNext; pi.failNext = undefined; return f(resolve, reject); }
        execFile(cmd, args, { cwd: opts.cwd, timeout: opts.timeout, encoding: "utf8" },
          (error, stdout, stderr) => resolve({ stdout: stdout ?? "", stderr: stderr ?? "", code: error ? 1 : 0 }));
      };
      const wait = before?.(n, args);
      wait ? setTimeout(go, wait) : go();
    }),
    failNext: undefined,
  };
  return {
    pi, calls, dir,
    emit: async (name, event, ctx) => {
      let out;
      for (const fn of handlers.get(name) ?? []) { const r = await fn(event, ctx); if (out === undefined) out = r; }
      return out;
    },
  };
}

// A session as the host reports it. `id` and `depth` may be values or functions
// (called on every read, to throw or change); `cwd` is the plant.
function session(cwd, id, depth) {
  const read = (v) => (typeof v === "function" ? v() : v);
  return {
    cwd,
    sessionManager: {
      getSessionId: () => read(id),
      getHeader: () => { const d = read(depth); return d === null ? null : { rlmDepth: d }; },
    },
  };
}

const ledgerDir = (dir) => path.join(dir, ".cypress", "session");
function seedLedger(dir, id) {
  fs.mkdirSync(ledgerDir(dir), { recursive: true, mode: 0o700 });
  fs.chmodSync(ledgerDir(dir), 0o700);
  fs.writeFileSync(path.join(ledgerDir(dir), ".gitignore"), "*\n");
  const f = path.join(ledgerDir(dir), `${id}.json`);
  fs.writeFileSync(f, JSON.stringify({ version: 1, session_id: id, prompt_count: 3, surfaced: [], peers_seen: [], last_reset: null }), { mode: 0o600 });
  return f;
}
const ledger = (dir, id) => JSON.parse(fs.readFileSync(path.join(ledgerDir(dir), `${id}.json`), "utf8"));
const resetSource = (dir, id) => ledger(dir, id).last_reset?.source ?? null;

const uuid = (n) => `3b9f1c2e-5d4a-4e8b-9a61-0c7f2d8e${String(n).padStart(4, "0")}`;
const startup = { reason: "startup" };
const prompt = {};

function copyPlant(src) {
  const dst = fs.mkdtempSync(path.join(os.tmpdir(), "cy-prime-ext-"));
  fs.cpSync(src, dst, { recursive: true });
  fs.rmSync(path.join(dst, ".cypress"), { recursive: true, force: true });
  return dst;
}

function core(dir, ...args) {   // the unopted core: the ordinary status and anchor text
  return new Promise((resolve) => execFile("python3", ["-S", path.join(dir, ".prime/agent/hooks/status-hook.py"), ...args],
    { cwd: dir, encoding: "utf8" }, (_e, stdout) => {
      try { resolve(JSON.parse(stdout).hookSpecificOutput.additionalContext); } catch { resolve(""); }
    }));
}
function composed(dir) {
  return new Promise((resolve, reject) => execFile("python3", ["docs/graph/agent_compose.py", "--role", "orchestrator", "--text"],
    { cwd: dir, encoding: "utf8" }, (e, stdout) => (e ? reject(e) : resolve(stdout.replace(/\n+$/, "")))));
}
const text = (m) => m?.message?.content;
const countOf = (s, sub) => s.split(sub).length - 1;

const results = [];
const cases = [];
const test = (name, fn) => cases.push([name, fn]);

// P1.1 — a unique parent at depth zero followed by two turns
test("a depth-zero parent gets the orchestrator prompt once, then only silence", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const A = session(dir, uuid(1), 0);
  seedLedger(dir, uuid(1));
  await h.emit("session_start", startup, A);
  const first = await h.emit("before_agent_start", prompt, A);
  const second = await h.emit("before_agent_start", prompt, A);
  assert.ok(text(first)?.startsWith(HEADER), "the canonical orchestrator prompt leads");
  assert.equal(countOf(text(first), HEADER), 1);
  assert.equal(countOf(text(first), ORCH), 1, "the local rule rides once");
  assert.ok(text(first).includes(await composed(dir)), "the prompt is agent_compose.py --text byte for byte");
  const plain = await core(dir, "--source=startup", `--session-id=${uuid(1)}`, "--depth=0");
  assert.ok(plain && text(first).endsWith(plain), "ordinary status and anchor follow, unchanged");
  assert.equal(second, undefined, "no second injection");
  assert.equal(h.calls.length, 1, "one core run");
  assert.deepEqual(h.calls[0].args.slice(3), [`--session-id=${uuid(1)}`, "--depth=0", "--role-context=orchestrator"]);
  assert.equal(h.calls[0].opts.cwd, dir);
  assert.equal(h.calls[0].opts.timeout, 25000);
  assert.equal(resetSource(dir, uuid(1)), "startup");
});

// P1.2 — every reset event, the missed startup, and a late completion
test("each reset event resets its own ledger before routing and re-arms one delivery", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const A = session(dir, uuid(2), 0);
  for (const [ev, payload, source] of [["session_start", { reason: "resume" }, "resume"], ["session_compact", {}, "session_compact"],
                                       ["session_tree", {}, "session_tree"], ["refine_complete", {}, "refine_complete"]]) {
    seedLedger(dir, uuid(2));
    await h.emit(ev, payload, A);
    assert.equal(resetSource(dir, uuid(2)), source, `${ev} resets before the next prompt`);
    assert.ok(text(await h.emit("before_agent_start", prompt, A))?.startsWith(HEADER), `${ev}: delivered`);
    assert.equal(await h.emit("before_agent_start", prompt, A), undefined, `${ev}: once`);
  }
  seedLedger(dir, uuid(2));   // a missed startup: the first prompt runs it
  const B = session(dir, uuid(3), 0); seedLedger(dir, uuid(3));
  assert.ok(text(await h.emit("before_agent_start", prompt, B))?.startsWith(HEADER));
  assert.equal(resetSource(dir, uuid(3)), "startup");
});

test("a newer reset is not overwritten by an older reset finishing late", async () => {
  const dir = copyPlant(plant);
  const h = host(dir, { before: (n) => (n === 1 ? 700 : 0) }); (await load(dir))(h.pi);
  const A = session(dir, uuid(4), 0); seedLedger(dir, uuid(4));
  const older = h.emit("session_start", startup, A);          // its core run starts late
  const newer = h.emit("session_compact", {}, A);
  await Promise.all([older, newer]);
  assert.equal(resetSource(dir, uuid(4)), "session_compact", "the later event's reset is the one that stands");
  assert.ok(text(await h.emit("before_agent_start", prompt, A))?.startsWith(HEADER));
  assert.equal(await h.emit("before_agent_start", prompt, A), undefined);
});

test("a missing depth at compact and first prompt still leaves the verified parent its role", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const id = uuid(18);
  const unknown = session(dir, id, null), parent = session(dir, id, 0);
  seedLedger(dir, id);
  await h.emit("session_compact", {}, unknown);
  assert.ok(text(await h.emit("before_agent_start", prompt, unknown))?.startsWith(NOT_DELIVERED));
  assert.equal(await h.emit("before_agent_start", prompt, unknown), undefined);
  assert.equal(await h.emit("before_agent_start", prompt, session(dir, id, 1)), undefined);
  assert.equal(h.calls.length, 1);
  const verified = text(await h.emit("before_agent_start", prompt, parent));
  assert.ok(verified?.startsWith(HEADER) && verified.includes(ORCH), "verified parent missed its role");
  assert.equal(await h.emit("before_agent_start", prompt, parent), undefined);
  assert.equal(h.calls.length, 2);
});

// P1.3 — an unreadable id at a depth-zero startup, then another callback
test("an unreadable id at startup gives a later child nothing and takes nobody else's text", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const B = session(dir, uuid(5), 0); seedLedger(dir, uuid(5));
  await h.emit("session_start", startup, B);                   // a valid pending parent
  const lost = session(dir, () => { throw new Error("no id"); }, 0);
  await h.emit("session_start", startup, lost);
  const calls = h.calls.length;
  const childLedger = seedLedger(dir, uuid(6));
  const before = fs.readFileSync(childLedger, "utf8");
  const child = session(dir, () => { throw new Error("no id"); }, 1);
  assert.equal(await h.emit("before_agent_start", prompt, child), undefined, "a child gets no injection");
  assert.equal(h.calls.length, calls, "and no core run");
  assert.equal(fs.readFileSync(childLedger, "utf8"), before, "and no ledger mutation");
  const m = text(await h.emit("before_agent_start", prompt, B));
  assert.ok(m?.startsWith(HEADER), "the valid pending parent still receives its own text");
  assert.equal(await h.emit("before_agent_start", prompt, B), undefined, "once");
});

test("an unreadable id with an unknown depth gets the documented diagnostic and status, no parent prompt", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const B = session(dir, uuid(7), 0); seedLedger(dir, uuid(7));
  await h.emit("session_start", startup, B);
  const lost = session(dir, () => { throw new Error("no id"); }, 0);
  await h.emit("session_start", startup, lost);
  const unknown = session(dir, () => { throw new Error("no id"); }, null);   // no header at all
  const m = text(await h.emit("before_agent_start", prompt, unknown));
  assert.ok(m?.startsWith(NOT_DELIVERED), `the documented diagnostic leads: ${m?.slice(0, 120)}`);
  assert.ok(!m.includes(ORCH) && !m.includes(HEADER), "no parent instructions");
  assert.ok(m.length > NOT_DELIVERED.length, "the ordinary status follows when the core is available");
  assert.ok(text(await h.emit("before_agent_start", prompt, B))?.startsWith(HEADER), "the pending parent is untouched");
});

// P1.4 — interleaving, resets of a child, absent or changing ids, reused ids, an interrupted core
test("two interleaved parents each receive their own text once; a child reset erases nothing", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const A = session(dir, uuid(8), 0), B = session(dir, uuid(9), 0), C = session(dir, uuid(10), 2);
  seedLedger(dir, uuid(8)); seedLedger(dir, uuid(9)); const c = seedLedger(dir, uuid(10));
  const cBefore = fs.readFileSync(c, "utf8");
  await Promise.all([h.emit("session_start", startup, A), h.emit("session_start", startup, B), h.emit("session_start", startup, C)]);
  assert.equal(fs.readFileSync(c, "utf8"), cBefore, "a child's reset mutates nothing");
  assert.equal(resetSource(dir, uuid(8)), "startup"); assert.equal(resetSource(dir, uuid(9)), "startup");
  const [ma, mb] = [await h.emit("before_agent_start", prompt, A), await h.emit("before_agent_start", prompt, B)];
  assert.ok(text(ma)?.startsWith(HEADER) && text(mb)?.startsWith(HEADER));
  assert.equal(await h.emit("before_agent_start", prompt, A), undefined);
  assert.equal(await h.emit("before_agent_start", prompt, B), undefined);
  assert.equal(await h.emit("before_agent_start", prompt, C), undefined, "the child never receives the parent prompt");
  const ids = h.calls.map((x) => x.args.find((a) => a.startsWith("--session-id="))).sort();
  assert.deepEqual(ids, [`--session-id=${uuid(8)}`, `--session-id=${uuid(9)}`].sort(), "each core run carried its own session's id");
});

test("an empty or absent id never reuses a pending role message and an id that changes is not delivered", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const B = session(dir, uuid(11), 0); seedLedger(dir, uuid(11));
  await h.emit("session_start", startup, B);
  for (const id of ["", undefined]) {
    const anon = session(dir, () => id, 1);
    assert.equal(await h.emit("before_agent_start", prompt, anon), undefined);
  }
  let reads = 0;
  const flip = session(dir, () => (reads++ % 2 === 0 ? uuid(11) : uuid(12)), 0);   // B at the start, another at delivery
  assert.equal(await h.emit("before_agent_start", prompt, flip), undefined, "the id changed across the await: not delivered");
  let thrown = 0;
  const gone = session(dir, () => { if (thrown++ > 0) throw new Error("gone"); return uuid(11); }, 0);
  assert.equal(await h.emit("before_agent_start", prompt, gone), undefined, "the id became unreadable at delivery: not delivered");
  assert.ok(true);
  const again = host(dir); (await load(dir))(again.pi);   // no stale replay from a dropped message
  assert.ok(text(await again.emit("before_agent_start", prompt, B))?.startsWith(HEADER), "a fresh module, a fresh startup");
});

test("a switch during delivery leaves the role for its verified parent, once", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const id = uuid(19), A = session(dir, id, 0), B = session(dir, uuid(20), 0);
  seedLedger(dir, id);
  await h.emit("session_start", startup, B);
  for (const change of ["id", "depth"]) {
    await h.emit("session_compact", {}, A);
    let reads = 0;
    const switching = change === "id"
      ? session(dir, () => reads++ ? uuid(20) : id, 0)
      : session(dir, id, () => reads++ ? 1 : 0);
    assert.equal(await h.emit("before_agent_start", prompt, switching), undefined);
    const turns = await Promise.all([h.emit("before_agent_start", prompt, A), h.emit("before_agent_start", prompt, A)]);
    const delivered = turns.filter(Boolean);
    assert.equal(delivered.length, 1, change);
    assert.ok(text(delivered[0]).startsWith(HEADER) && text(delivered[0]).includes(ORCH));
    assert.equal(resetSource(dir, id), "session_compact");
  }
  assert.ok(text(await h.emit("before_agent_start", prompt, B))?.startsWith(HEADER));
  assert.equal(h.calls.length, 3, "returning did not rerun status or reset routing");
});

test("a newer reset supersedes a delivery already awaiting its result", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const A = session(dir, uuid(21), 0);
  await h.emit("session_compact", {}, A);
  const older = h.emit("before_agent_start", prompt, A);
  const newer = h.emit("session_tree", {}, A);
  assert.equal(await older, undefined, "do not deliver the earlier reset's role");
  await newer;
  assert.ok(text(await h.emit("before_agent_start", prompt, A))?.startsWith(HEADER));
  assert.equal(await h.emit("before_agent_start", prompt, A), undefined);
});

test("the same id in two installations is two sessions", async () => {
  const one = copyPlant(plant), two = copyPlant(plant);
  const h1 = host(one), h2 = host(two);
  (await load(one))(h1.pi);                 // two registrations of the extension
  (await load(two))(h2.pi);
  const A1 = session(one, uuid(13), 0), A2 = session(two, uuid(13), 0);
  seedLedger(one, uuid(13)); seedLedger(two, uuid(13));
  await Promise.all([h1.emit("session_start", startup, A1), h2.emit("session_start", startup, A2)]);
  assert.ok(text(await h1.emit("before_agent_start", prompt, A1))?.startsWith(HEADER));
  assert.ok(text(await h2.emit("before_agent_start", prompt, A2))?.startsWith(HEADER));
  // the same module serving both plants (a shared registration): keyed by cwd too
  const dir3 = copyPlant(plant);
  const shared = host(one); (await load(one))(shared.pi);
  const S1 = session(one, uuid(14), 0), S2 = session(dir3, uuid(14), 0);
  seedLedger(one, uuid(14)); seedLedger(dir3, uuid(14));
  await shared.emit("session_start", startup, S1);
  await shared.emit("session_start", startup, S2);
  assert.ok(text(await shared.emit("before_agent_start", prompt, S1))?.startsWith(HEADER));
  assert.ok(text(await shared.emit("before_agent_start", prompt, S2))?.startsWith(HEADER));
});

test("an interrupted core call injects nothing, replays nothing, and the next reset delivers", async () => {
  const dir = copyPlant(plant);
  const h = host(dir); (await load(dir))(h.pi);
  const A = session(dir, uuid(15), 0), B = session(dir, uuid(16), 0);
  seedLedger(dir, uuid(15)); seedLedger(dir, uuid(16));
  h.pi.failNext = (_resolve, reject) => reject(new Error("killed"));
  await h.emit("session_start", startup, A);
  await h.emit("session_start", startup, B);
  assert.equal(await h.emit("before_agent_start", prompt, A), undefined, "no message from a failed run");
  assert.equal(await h.emit("before_agent_start", prompt, A), undefined, "and no replay");
  assert.ok(text(await h.emit("before_agent_start", prompt, B))?.startsWith(HEADER), "another session's text is intact");
  await h.emit("session_compact", {}, A);
  assert.ok(text(await h.emit("before_agent_start", prompt, A))?.startsWith(HEADER), "the next reset delivers");
});

test("a composition that cannot be made is named in the context and the status still follows", async () => {
  const dir = copyPlant(plant);
  fs.appendFileSync(path.join(dir, "docs/graph/method/orch-adapt.md"), "\n");
  const f = path.join(dir, "docs/graph/method/orch-adapt.md");
  fs.writeFileSync(f, fs.readFileSync(f, "utf8").replace("cypress.role-adaptation/1", "cypress.role-adaptation/2"));
  const h = host(dir); (await load(dir))(h.pi);
  const A = session(dir, uuid(17), 0); seedLedger(dir, uuid(17));
  await h.emit("session_start", startup, A);
  const m = text(await h.emit("before_agent_start", prompt, A));
  assert.ok(m?.startsWith(UNAVAILABLE), `unavailable leads: ${m?.slice(0, 100)}`);
  assert.ok(!m.includes(ORCH) && !OTHER.some((s) => m.includes(s)), "no role text, and no other role's");
  assert.ok(m.length > 600, "the status lines still follow");
  assert.equal(resetSource(dir, uuid(17)), "startup", "the ledger was still reset");
});

let failed = 0;
for (const [name, fn] of cases) {
  try { await fn(); console.log(`OK ${name}`); }
  catch (e) { failed++; console.error(`FAIL ${name}\n  ${String(e?.stack ?? e).split("\n").slice(0, 6).join("\n  ")}`); }
}
process.exit(failed ? 1 : 0);
