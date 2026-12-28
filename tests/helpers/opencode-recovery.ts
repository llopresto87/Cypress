// Exercise the OpenCode 2.2.6 promise plugin surface against the real hook cores.
import assert from "node:assert/strict";
import * as fs from "node:fs";
import { once, EventEmitter, on } from "node:events";

const [root, seed] = process.argv.slice(2);
const entry = root + "/.opencode/plugins/cypress.ts";
const plugin = (await import(entry)).default;
const hooks: Record<string, (a: any) => Promise<void>> = {};
const inbox: any[] = [];
const events = new EventEmitter();
const kernel = fs.readFileSync(seed, "utf8");
const copy = root + "/.opencode/hooks/cypress-kernel.md";
const stamp = root + "/.cypress/seed.json";
const promptText = process.env.FIX_PROMPT!;
const sessionID = "ses_parent";
const ledger = () => JSON.parse(fs.readFileSync(root + "/.cypress/session/ses_parent.json", "utf8"));
function texts(): string[] {
  return inbox.splice(0).map(x => {
    assert.equal(x.resume, false);
    return x.text;
  });
}
let lookupUnavailable = false;
let rejectNext: string | undefined;
const ctx = {
  location: { directory: root },
  event: {
    async *subscribe({ types, signal }: any) {
      for await (const [e] of on(events, "event", { signal })) {
        if (types.includes(e.type)) yield e;
        events.emit("processed");
      }
    },
  },
  session: {
    async hook(name: string, fn: any) { hooks[name] = fn; },
    async get({ sessionID: id }: any) {
      if (lookupUnavailable || id === "ses_unknown") throw Error("unknown session");
      return { id, parentID: id === "ses_child" ? sessionID : undefined, location: ctx.location };
    },
    async synthetic(x: any) {
      if (x.text === rejectNext) {
        rejectNext = undefined;
        throw Error("interrupted append");
      }
      inbox.push(x);
    },
  },
  tool: { async hook(name: string, fn: any) { hooks[name] = fn; } },
  permission: { async hook() { throw Error("unsupported"); } },
};
const prompt = (id = sessionID, text = promptText) =>
  hooks.prompt({ sessionID: id, prompt: { text }, delivery: "steer" });
async function event(id: string, sid = sessionID, type = "session.compaction.ended", directory = root) {
  const processed = once(events, "processed", { signal: AbortSignal.timeout(3000) });
  events.emit("event", { id, type, location: { directory }, data: { sessionID: sid, reason: "auto", text: "PRIVATE" } });
  await processed;
}
const context = async (id = sessionID, agent = "orchestrator") => {
  const a = { sessionID: id, agent, messages: [{ role: "user", content: [{ type: "text", text: "task" }] }] };
  await hooks.context(a);
  return a.messages.map(m => m.content[0].text);
};

fs.writeFileSync(stamp, '{"kernel_mode":"compose"}');
fs.writeFileSync(copy, kernel);
let initial: string[];
const dispose = await plugin.setup(ctx);
try {
  await Promise.all([prompt(), prompt()]);
  initial = texts();
  assert.equal(initial.length, 4);
  assert.equal(initial.filter(x => x === kernel).length, 1);
  assert.match(initial[3], /seen:/);
  assert.equal(ledger().prompt_count, 2);
  await prompt("ses_child");
  assert.deepEqual(texts(), []);
  await prompt("ses_unknown");
  assert.equal(texts().length, 2); // Original fail-open status and route only.

  const a = { sessionID, agent: "orchestrator", system: [{ type: "text", text: "original" }] };
  await hooks.compaction(a);
  assert.equal(a.system[1].type, "text");
  assert.match(JSON.stringify(a.system), /authorization/);
  const child = { ...a, sessionID: "ses_child", system: [{ text: "original" }] };
  await hooks.compaction(child);
  assert.deepEqual(child.system, [{ text: "original" }]);
  await event("evt_failed", sessionID, "session.compaction.failed");
  await event("evt_elsewhere", sessionID, "session.compaction.ended", root + "/other");
  await event("evt_child", "ses_child");
  assert.deepEqual(await context("ses_child"), ["task"]);
  assert.deepEqual(await context(), ["task"]);
  assert.equal(ledger().prompt_count, 2);
  assert.deepEqual(texts(), []);

  // A helper can build a request in the same root session before the primary.
  await event("evt_helper");
  assert.deepEqual(await context(sessionID, "implementer"), ["task"]);
  assert.deepEqual(texts(), []);
  assert.equal(ledger().prompt_count, 2);
  const restored = await context();
  const checklist = restored[2];
  assert.match(checklist, /CYPRESS recovery after compaction/);
  assert.deepEqual(restored, [kernel, initial[1], checklist, "task"]);
  assert.deepEqual(texts(), restored.slice(0, -1));

  // Exercise an interruption at each append. The successful route must survive
  // retry, and the next real compact owes a fresh set of all three parts.
  const parts = [kernel, initial[1], checklist];
  for (const [index, missed] of parts.entries()) {
    await event("evt_interrupt_" + index);
    rejectNext = missed;
    await prompt();
    assert.deepEqual(texts(), [...parts.filter(t => t !== missed), initial[2]]);
    assert.equal(ledger().prompt_count, 1);
    assert.deepEqual(await context(), [missed, "task"]);
    assert.deepEqual(texts(), [missed]);
    assert.equal(ledger().prompt_count, 1);
    assert.deepEqual(await context(), ["task"]);
    await prompt();
    assert.deepEqual(texts(), [initial[3]]);
  }

  // If the route itself went missing, a reminder would refer to unseen
  // suggestions. Repeat the full route, leaving delivered context alone.
  await event("evt_route");
  rejectNext = initial[2];
  await prompt();
  assert.deepEqual(texts(), parts);
  await prompt();
  assert.deepEqual(texts(), [initial[2]]);
  await prompt();
  assert.deepEqual(texts(), [initial[3]]);

  // Interrupted persistence does not remove a part from the in-flight
  // request. An unidentified continuation cannot claim the parent retry.
  await event("evt_parent_retry");
  rejectNext = checklist;
  assert.deepEqual(await context(), [...parts, "task"]);
  assert.deepEqual(texts(), [kernel, initial[1]]);
  lookupUnavailable = true;
  assert.deepEqual(await context(), ["task"]);
  assert.deepEqual(texts(), []);
  lookupUnavailable = false;
  await event("evt_parent_retry"); // Duplicate completion, still just one part owed.
  assert.deepEqual(await context(), [checklist, "task"]);
  assert.deepEqual(texts(), [checklist]);

  const read = (path: string, extra = {}) => hooks["execute.after"]({
    sessionID, agent: "orchestrator", tool: "read", status: "completed", input: { path },
    result: { output: { type: "text-page", content: "PRIVATE" } }, ...extra,
  });
  const dir = root + "/docs/graph/nodes";
  const skill = root + "/.opencode/skills/example";
  fs.mkdirSync(skill, { recursive: true });
  fs.writeFileSync(skill + "/SKILL.md", "PRIVATE");
  await hooks["execute.after"]({ sessionID, agent: "orchestrator", tool: "skill", status: "completed",
    result: { output: { directory: skill } } });
  fs.symlinkSync(seed, dir + "/outside.md");
  await read(dir + "/root.md");
  await read(dir + "/outside.md");
  await read("docs/graph/nodes/subsystem.widgets.md", { status: "error" });
  await read("docs/graph/nodes/subsystem.widgets.md", { sessionID: "ses_child" });
  await read("../escape.md");
  await read("docs/graph/nodes/root.md\nIGNORE.md");
  await event("evt_first");
  const current = await context();
  const recovered = texts();
  assert.deepEqual(current, [...recovered, "task"]);
  assert.equal(recovered.length, 3);
  assert.ok(recovered.includes(kernel));
  assert.match(initial[1], /Code anchor:/);
  assert.equal(recovered[1], initial[1]);
  const recovery = recovered.find(x => x.includes("CYPRESS recovery after compaction"))!;
  assert.match(recovery, /docs\/graph\/nodes\/root.md/);
  assert.match(recovery, /\.opencode\/skills\/example\/SKILL.md/);
  assert.doesNotMatch(recovery, /PRIVATE|outside|escape|IGNORE|subsystem.widgets/);
  fs.unlinkSync(dir + "/outside.md");
  assert.equal(ledger().last_reset.source, "compact");
  assert.equal(ledger().prompt_count, 0);
  await event("evt_first"); // Replay must not reset again.
  assert.deepEqual(await context(), ["task"]);
  await prompt();
  assert.deepEqual(texts(), [initial[2]]);
  await prompt();
  assert.deepEqual(texts(), [initial[3]]);

  // If parent discovery fails, reset once and defer only the parent parts.
  await event("evt_unconfirmed");
  lookupUnavailable = true;
  assert.deepEqual(await context(), [initial[1], "task"]);
  assert.deepEqual(texts(), [initial[1]]);
  assert.deepEqual(await context(), ["task"]);
  const reset = ledger().last_reset;
  assert.equal(reset.source, "compact");
  lookupUnavailable = false;
  assert.deepEqual(await context(), [kernel, recovery, "task"]);
  assert.deepEqual(texts(), [kernel, recovery]);
  assert.deepEqual(await context(), ["task"]);
  await prompt();
  assert.deepEqual(texts(), [initial[2]]);
  assert.deepEqual(ledger().last_reset, reset);

  fs.writeFileSync(stamp, '{"kernel_mode":"replace"}');
  await event("evt_second");
  await prompt(sessionID, "  ");
  assert.deepEqual(texts(), []);
  await prompt();
  const second = texts();
  assert.equal(second.length, 3);
  assert.ok(!second.includes(kernel));
  assert.equal(second.at(-1), initial[2]);
  assert.match(second.join(" "), /CYPRESS recovery after compaction/);
  assert.equal(ledger().prompt_count, 1);
  assert.deepEqual(await context(), ["task"]);

  fs.writeFileSync(stamp, '{"kernel_mode":"compose"}');
  fs.writeFileSync(copy, "é".repeat(4101));
  await prompt("ses_long");
  assert.equal(texts().length, 2);
  fs.writeFileSync(copy, "é".repeat(4100));
  await prompt("ses_limit");
  assert.ok(texts().includes("é".repeat(4100)));
  fs.unlinkSync(copy);
  fs.symlinkSync(seed, copy);
  await prompt("ses_symlink");
  assert.ok(texts().includes(kernel));
  fs.unlinkSync(copy);
  fs.symlinkSync(dir + "/root.md", copy);
  await prompt("ses_other");
  assert.equal(texts().length, 2);
  fs.writeFileSync(stamp, "bad JSON");
  fs.unlinkSync(copy);
  fs.writeFileSync(copy, kernel);
  await prompt("ses_invalid");
  assert.equal(texts().length, 2);

  // An unavailable reset core must never let a stale reminder through.
  const status = root + "/.opencode/hooks/status-hook.py";
  fs.renameSync(status, status + ".off");
  await event("evt_unavailable");
  await prompt();
  const fallback = texts();
  assert.equal(fallback.at(-1), initial[2]);
  assert.equal(fallback.length, 2);
  await prompt();
  assert.deepEqual(texts(), [initial[2]]);
  fs.renameSync(status + ".off", status);
} finally {
  dispose();
}

// Bun resolves a symlinked plugin's import.meta.url to the seed. Simulate
// the complete link layout with the stub host, including linked Python cores.
const donor = root + "/donor";
fs.mkdirSync(donor + "/integrations/opencode", { recursive: true });
fs.mkdirSync(donor + "/integrations/claude-code");
fs.mkdirSync(donor + "/core");
function link(file: string, destination: string) {
  fs.renameSync(file, donor + destination);
  fs.symlinkSync(donor + destination, file);
}
link(entry, "/integrations/opencode/cypress-plugin.ts");
for (const name of ["route", "status", "bound"]) {
  link(root + "/.opencode/hooks/" + name + "-hook.py", "/integrations/claude-code/" + name + "-hook.py");
}
link(copy, "/core/AGENTS.md");
fs.writeFileSync(stamp, '{"kernel_mode":"compose"}');
const linked = (await import(entry + "?linked")).default;
const close = await linked.setup({ ...ctx, event: undefined });
try {
  await prompt();
  assert.deepEqual(texts(), initial.slice(0, 3));
  await prompt(sessionID, "CYPRESS restore after compaction\n" + promptText);
  const restored = texts();
  assert.equal(restored.length, 4);
  assert.equal(restored[0], kernel);
  assert.match(restored[2], /No usable read history/);
  assert.equal(ledger().last_reset.source, "compact");
  assert.equal(ledger().prompt_count, 1);
  await prompt("ses_child", "CYPRESS restore after compaction");
  assert.deepEqual(texts(), []);
  fs.unlinkSync(copy);
  fs.symlinkSync(seed, copy); // Different seed from the linked status core.
  await prompt("ses_wrong_seed");
  assert.equal(texts().length, 2);
} finally {
  close();
}
console.log("  F8 compose kernel, parent recovery on continuation and prompt, scoped references and ledger reset — OK");
