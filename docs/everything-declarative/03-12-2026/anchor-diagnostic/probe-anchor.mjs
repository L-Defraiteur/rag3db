// Controlled CPU probe of the exact shipped hook. No browser, HTTP, Rust or UI qualification.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import vm from "node:vm";
const [sourcePath, idePackage, expectedSha] = process.argv.slice(2);
const source = readFileSync(sourcePath, "utf8");
assert.equal(createHash("sha256").update(source).digest("hex"), expectedSha);
const ts = createRequire(idePackage)("typescript");
const file = ts.createSourceFile("Thread.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const hook = file.statements.find((s) => ts.isFunctionDeclaration(s) && s.name?.text === "useAnchor");
assert.ok(hook, "the actual exported hook, not a rewritten model");
const compiled = ts.transpileModule(hook.getText(file), { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
function scenario(availableAt) {
  let now = 0, next = 0, cleanup;
  const timers = new Map(), events = new Map(), attributes = new Map();
  const trace = [];
  const element = {
    scrollIntoView: () => trace.push({ at: now, event: "scroll" }),
    setAttribute: (key, value) => { attributes.set(key, value); trace.push({ at: now, event: "set", key, value }); },
    removeAttribute: (key) => { attributes.delete(key); trace.push({ at: now, event: "remove", key }); },
  };
  const context = {
    exports: {}, useEffect: (effect) => { cleanup = effect(); },
    location: { hash: "#msg-task:0" },
    document: { getElementById: (id) => { trace.push({ at: now, event: "lookup", available: now >= availableAt, id }); return now >= availableAt ? element : null; } },
    window: {
      setTimeout: (callback, delay) => { const id = ++next; timers.set(id, { at: now + delay, callback }); return id; },
      clearTimeout: (id) => timers.delete(id),
      addEventListener: (name, callback) => events.set(name, callback),
      removeEventListener: (name) => events.delete(name),
    },
  };
  vm.runInNewContext(compiled, context);
  context.exports.useAnchor();
  const advance = (end) => {
    for (;;) {
      const due = [...timers.entries()].filter(([, t]) => t.at <= end).sort((a, b) => a[1].at - b[1].at || a[0] - b[0])[0];
      if (!due) break;
      now = due[1].at; timers.delete(due[0]); due[1].callback();
    }
    now = end;
  };
  advance(200);
  const litAfterMount = attributes.get("data-lit") ?? null;
  advance(3000);
  const spontaneousScrolls = trace.filter((e) => e.event === "scroll").length;
  events.get("hashchange")();
  const litAfterHashChange = attributes.get("data-lit") ?? null;
  cleanup();
  return { availableAt, litAfterMount, spontaneousScrolls, litAfterHashChange, trace };
}
const early = scenario(100), late = scenario(200);
assert.equal(early.litAfterMount, "true");
assert.equal(early.spontaneousScrolls, 1);
assert.equal(late.litAfterMount, null);
assert.equal(late.spontaneousScrolls, 0);
assert.equal(late.litAfterHashChange, "true");
console.log(JSON.stringify({ verdict: "CONTROLLED_MECHANISM_OBSERVED_NOT_UI_QUALIFICATION", sourceSha: expectedSha, early, late }, null, 2));
