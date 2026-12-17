// Proof for kelvin.lib.create({library, register:true, ...}): runs the real createPart text of prelude.js
// against stubs of call/apply/bad. No engine, no network, no writes.
// Usage: node docs/audit/2026-12-16/round3/named_libraries_proof.mjs [--mutate=<name>]
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const source = readFileSync(new URL("../../../../crates/plugins/src/prelude.js", import.meta.url), "utf8");
const from = source.indexOf("  const packageKinds = {");
const to = source.indexOf("  const attempt = (body) => {");
assert(from > 0 && to > from, "markers moved in prelude.js");
let text = source.slice(from, to);

const mutation = process.argv.find((arg) => arg.startsWith("--mutate="))?.slice(9);
const mutations = {
  "named-ignored": ["const named = register === true && library !== undefined;", "const named = false;"],
  "any-nickname": ['!/^[A-Za-z0-9_-]{1,64}$/.test(library)', "false"],
  "kelvin-parts-allowed": ['library.toLowerCase() === "kelvin-parts"', "false"],
  "split-libraries": ["spec.footprint_library !== undefined && spec.footprint_library !== library", "false"],
  "pads-dropped": ["pads: body === undefined ? layout : undefined", "pads: undefined"],
  "register-without-opt-in": ["const named = register === true && library !== undefined;", "const named = library !== undefined;"],
  "silent-register-hint": ["      throw bad(\"kelvin.lib.create\", `the project does not register", "      call(\"part_create\", {silent: true}); throw bad(\"kelvin.lib.create\", `the project does not register"],
  "kelvin-parts-spec-changed": ["    if (register) return call(\"part_create\", { checked: true, picture, brief, spec: { name,", "    if (register) return call(\"part_create\", { checked: true, picture, brief, spec: { pads: layout, name,"],
};
if (mutation) {
  const [needle, replacement] = mutations[mutation];
  assert(text.includes(needle), `mutation ${mutation} no longer matches`);
  text = text.replace(needle, replacement);
}

class KelvinError extends Error {
  constructor(failure) { super(failure.cause); Object.assign(this, failure); }
}
const bad = (target, cause, hint) => new KelvinError({ error: "bad arguments", target, cause, hint, reason: "bad_argument" });
const own = (map, key) => typeof key === "string" && Object.prototype.hasOwnProperty.call(map, key);
const shown = (value) => (typeof value === "string" ? value : JSON.stringify(value));
const host = { calls: [], applyError: undefined };
const call = (op, args) => { host.calls.push([op, JSON.parse(JSON.stringify(args))]); return { written: ["/p/libs/a"] }; };
const apply = (calls) => { host.calls.push(["apply", calls]); if (host.applyError) throw host.applyError; };
const api = new Function("KelvinError", "bad", "own", "shown", "call", "apply", `${text}\nreturn {createPart};`)(KelvinError, bad, own, shown, call, apply);

const reset = () => { host.calls = []; host.applyError = undefined; };
const refusal = (run) => { try { run(); } catch (error) { assert(error instanceof KelvinError, error?.stack); return error; } assert.fail("expected a refusal"); };
const header = { pad: { size_mm: [1.6, 1.6], drill_mm: 0.8 }, pins: [{ number: 1, name: "A", type: "passive", at_mm: [0, 0] }, { number: 2, name: "B", type: "passive", at_mm: [2.54, 0] }] };
const connector = { type: "connector", rows: 1, columns: 2, pitch: 2.54, body: [5, 3], pad: [1.7, 1.7], drill: 1 };
const named = (extra) => ({ library: "Local", register: true, name: "Hdr", reference: "J", ...header, ...extra });
const tests = [];
const test = (name, run) => tests.push([name, run]);

test("manual pads with library and register:true make one part_create call with every pad and no design edit", () => {
  reset();
  api.createPart(named());
  assert.deepEqual(host.calls.map(([op]) => op), ["part_create"]);
  const { spec, checked } = host.calls[0][1];
  assert.equal(checked, true);
  assert.equal(spec.library, "Local");
  assert.equal(spec.name, "Hdr");
  assert.equal(spec.reference, "J");
  assert.equal(spec.package, undefined);
  assert.deepEqual(spec.pads, [
    { number: 1, at_mm: [0, 0], size_mm: [1.6, 1.6], drill_mm: 0.8 },
    { number: 2, at_mm: [2.54, 0], size_mm: [1.6, 1.6], drill_mm: 0.8 },
  ]);
  assert.deepEqual(spec.pins, [{ number: 1, name: "A", type: "passive" }, { number: 2, name: "B", type: "passive" }]);
});

test("a package with library and register:true reaches the engine with the library and no pads", () => {
  reset();
  api.createPart({ library: "Local", register: true, name: "P", footprint_name: "P_2x1", pin_type: "passive", pins: ["A", "B"], package: connector, brief: true });
  const [op, args] = host.calls[0];
  assert.equal(op, "part_create");
  assert.equal(args.brief, true);
  assert.equal(args.spec.library, "Local");
  assert.equal(args.spec.footprint_name, "P_2x1");
  assert.deepEqual(args.spec.package, connector);
  assert.equal(args.spec.pads, undefined);
});

test("register:true without library is the same call as before and carries no library field", () => {
  reset();
  api.createPart({ register: true, name: "K", pin_type: "passive", pins: ["A", "B"], package: connector });
  const { spec } = host.calls[0][1];
  assert.deepEqual(Object.keys(spec).sort(), ["description", "name", "package", "pins", "reference"]);
  assert.deepEqual(host.calls.map(([op]) => op), ["part_create"]);
});

test("a library without register:true still edits the registered library through apply and never calls part_create", () => {
  reset();
  api.createPart({ library: "Local", name: "H", reference: "J", ...header });
  assert.deepEqual(host.calls.map(([op]) => op), ["apply"]);
});

test("register:true with manual pads and no library is refused and names the library route", () => {
  reset();
  const error = refusal(() => api.createPart({ register: true, name: "H", ...header }));
  assert.equal(error.problems[0].path, "package");
  assert.match(error.cause, /register:true with library/);
  assert.equal(host.calls.length, 0);
});

test("a nickname that is a path, has a space, is empty, is too long or is not text is refused before any call", () => {
  for (const library of ["../x", "a/b", "a b", "", "x".repeat(65), "a.b", 5, null]) {
    reset();
    const error = refusal(() => api.createPart(named({ library })));
    assert(error.problems.some((problem) => problem.path === "library"), JSON.stringify(library));
    assert.equal(host.calls.length, 0, JSON.stringify(library));
  }
});

test("kelvin-parts in any case is refused as a named library", () => {
  for (const library of ["kelvin-parts", "Kelvin-Parts"]) {
    reset();
    const error = refusal(() => api.createPart(named({ library })));
    assert.match(error.cause, /belongs to register:true without library/);
    assert.equal(host.calls.length, 0);
  }
});

test("a different footprint_library is refused and the same one is accepted", () => {
  reset();
  const error = refusal(() => api.createPart(named({ footprint_library: "Other" })));
  assert.equal(error.problems.find((problem) => problem.path === "footprint_library").reason, "invalid_value");
  assert.equal(host.calls.length, 0);
  api.createPart(named({ footprint_library: "Local" }));
  assert.equal(host.calls.length, 1);
});

test("package and manual pads together are refused, and so is a manual pin without a number", () => {
  reset();
  assert(refusal(() => api.createPart(named({ package: connector, pin_type: "passive" }))).problems.some((problem) => problem.path === "package"));
  assert(refusal(() => api.createPart(named({ pins: [{ type: "passive", at_mm: [0, 0] }] }))).problems.some((problem) => problem.path === "pins[0].number"));
  assert.equal(host.calls.length, 0);
});

test("independent problems of a named call are reported together", () => {
  reset();
  const error = refusal(() => api.createPart({ library: "bad name", register: true, name: "A:b", value: "x", ...header, pins: [] }));
  assert.deepEqual(error.problems.map((problem) => problem.path).sort(), ["library", "name", "pins", "value"]);
  assert.equal(host.calls.length, 0);
});

test("an unknown library without register:true names both deliberate routes and writes nothing", () => {
  reset();
  host.applyError = new KelvinError({ error: "command failed", cause: 'no footprint library table names the library "Local"', reason: "refused" });
  const manual = refusal(() => api.createPart({ library: "Local", name: "X", ...header }));
  assert.match(manual.hint, /repeat the call with register:true and keep library: "Local"/);
  assert.match(manual.hint, /libs\/Local\.kicad_sym and libs\/Local\.pretty/);
  const packaged = refusal(() => api.createPart({ library: "Local", name: "X", package: connector, pin_type: "passive", pins: ["A", "B"] }));
  assert.match(packaged.hint, /repeat the call with register:true and keep library/);
  assert.match(packaged.hint, /repeat the call with register:true and without library/);
  assert.deepEqual(host.calls.map(([op]) => op), ["apply", "apply"]);
});

let failed = 0;
for (const [name, run] of tests) {
  try { run(); console.log("ok   ", name); } catch (error) { failed += 1; console.log("FAIL ", name, "\n     ", String(error.message).split("\n")[0]); }
}
console.log(`${tests.length - failed}/${tests.length} passed${mutation ? ` with mutation ${mutation}` : ""}`);
process.exit(failed ? 1 : 0);
