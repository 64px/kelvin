// Proof for R3-07: runs the real createPart, packaged and createSpec text of prelude.js
// against stubs of call/apply/bad. No engine, no network, no writes.
// Usage: node docs/audit/2026-12-16/round3/library_proof.mjs [--mutate=<name>]
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const source = readFileSync(new URL("../../../../crates/plugins/src/prelude.js", import.meta.url), "utf8");
const from = source.indexOf("  const packageKinds = {");
const to = source.indexOf("  const attempt = (body) => {");
assert(from > 0 && to > from, "markers moved in prelude.js");
let text = source.slice(from, to);

const mutation = process.argv.find((arg) => arg.startsWith("--mutate="))?.slice(9);
const mutations = {
  "alias-ignored": ['packageSizes.has(base) && known.includes(base) ? base : undefined', "undefined"],
  "conflict-allowed": ['if (given.has(name)) flag(', "if (false) flag("],
  "stop-at-first": ["    refuse(\"kelvin.lib.create\", problems, wantsPackage", "    problems.length = Math.min(problems.length, 1); refuse(\"kelvin.lib.create\", problems, wantsPackage"],
  "silent-register": ["      throw bad(\"kelvin.lib.create\", `the project does not register", "      call(\"part_create\", {silent: true}); throw bad(\"kelvin.lib.create\", `the project does not register"],
  "brief-always": ["{ checked: true, picture, brief,", "{ checked: true, picture, brief: true,"],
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
const call = (op, args) => { host.calls.push([op, args]); return { written: ["/p/libs/a"] }; };
const apply = (calls) => { host.calls.push(["apply", calls]); if (host.applyError) throw host.applyError; };
const api = new Function("KelvinError", "bad", "own", "shown", "call", "apply", `${text}\nreturn {createPart, createSpec, packaged};`)(KelvinError, bad, own, shown, call, apply);

const reset = () => { host.calls = []; host.applyError = undefined; };
const refusal = (run) => { try { run(); } catch (error) { assert(error instanceof KelvinError, error?.stack); return error; } assert.fail("expected a refusal"); };
const soic = { type: "soic", pins: 8, pitch: 1.27, body: [3.9, 4.9], span: 6, lead_length: 0.6, lead_width: 0.45 };
const pins = ["A", "B", "C", "GND", "D", "E", "F", "VCC"];
const register = (extra) => ({ register: true, name: "A", reference: "U", pin_type: "passive", pins, ...extra });
const registeredWith = (pkg) => { reset(); api.createPart(register({ package: pkg })); return host.calls.find(([op]) => op === "part_create")[1].spec.package; };
const tests = [];
const test = (name, run) => tests.push([name, run]);

test("bare names pass through unchanged and _mm names reach the engine as bare names", () => {
  assert.deepEqual(registeredWith(soic), soic);
  const aliased = { kind: "soic", pins: 8, pitch_mm: 1.27, body_mm: [3.9, 4.9], span_mm: 6, lead_length_mm: 0.6, lead_width_mm: 0.45 };
  assert.deepEqual(registeredWith(aliased), soic);
  assert.deepEqual(registeredWith({ ...soic, pitch: undefined, pitch_mm: 1.27 }).pitch, 1.27);
});

test("a bare name and its _mm twin refuse, even with the same value, naming both spellings", () => {
  for (const twin of [1.27, 1.0]) {
    reset();
    const error = refusal(() => api.createPart(register({ package: { ...soic, pitch_mm: twin } })));
    assert.match(error.cause, /package\.pitch and package\.pitch_mm both set pitch/);
    assert.equal(host.calls.length, 0);
  }
  const both = refusal(() => api.createPart(register({ package: { ...soic, kind: "soic" } })));
  assert.match(both.cause, /package\.type and package\.kind both name the package type/);
});

test("independent invalid fields come back together with structured problems", () => {
  reset();
  const error = refusal(() => api.createPart({ register: true, footprint_library: "Local", name: "A:b", value: "x", package: { type: "soic", pins: 8, pitch_mm: 1.27, body_width: 4 }, pins: [] }));
  const paths = error.problems.map((problem) => problem.path);
  assert.deepEqual(paths, ["value", "package.body_width", "package.body", "package.span", "package.lead_length", "package.lead_width", "footprint_library", "name", "pins"]);
  assert.equal(error.total, paths.length);
  assert.match(error.cause, /^9 problems: /);
  assert.deepEqual(error.problems.find((problem) => problem.path === "value").reason, "unknown_key");
  assert.deepEqual(error.problems.find((problem) => problem.path === "package.lead_length").reason, "missing");
  assert.equal(host.calls.length, 0);
});

test("a land pattern lifts the span and lead size requirement and nothing else", () => {
  const land = { type: "soic", pins: 8, pitch: 1.27, body: [3.9, 4.9], land: { pad: [1.5, 0.6], spacing: 5.2 } };
  assert.deepEqual(registeredWith(land), land);
  const error = refusal(() => api.createPart(register({ package: { type: "soic", pitch: 1.27, land: land.land } })));
  assert.deepEqual(error.problems.map((problem) => problem.path), ["package.pins", "package.body"]);
});

test("a unit suffix on a count is named, and an unknown type lists the types", () => {
  const error = refusal(() => api.createPart(register({ package: { ...soic, pins_mm: 8 } })));
  assert.match(error.cause, /pins is not a size so drop the _mm/);
  const kind = refusal(() => api.createPart(register({ package: { type: "SOIC", pins: 8 } })));
  assert.match(kind.cause, /not a package type, use one of chip, soic, sot, qfp, qfn, bga, dip, connector/);
});

test("the old registration and manual calls still work and nothing registers unasked", () => {
  reset();
  api.createPart({ library: "Local", name: "H", reference: "J", pad: { size_mm: [1.6, 1.6], drill_mm: 0.8 }, pins: [{ number: 1, type: "passive", at_mm: [0, 0] }] });
  assert.deepEqual(host.calls.map(([op]) => op), ["apply"]);
  assert.equal(host.calls[0][1][0].args.pads[0].size_mm[0], 1.6);
});

test("a library the project does not register refuses without writing and names the deliberate route", () => {
  reset();
  host.applyError = new KelvinError({ error: "command failed", cause: 'no footprint library table names the library "Local"', reason: "refused" });
  const error = refusal(() => api.createPart({ library: "Local", name: "X", package: soic, pins: [{ name: "A", type: "passive" }] }));
  assert.match(error.cause, /does not register a library named "Local", so nothing was created/);
  assert.match(error.hint, /repeat the call with register:true and without library/);
  assert.deepEqual(host.calls.map(([op]) => op), ["apply"]);
  host.applyError = new KelvinError({ error: "command failed", cause: 'no symbol library is named "Local"; library.list shows the libraries' });
  assert.match(refusal(() => api.createPart({ library: "Local", name: "X", pad: {}, pins: [{ number: 1, type: "passive", at_mm: [0, 0], size_mm: [1, 1] }] })).hint, /repeat the call with register:true and keep library: "Local"/);
  host.applyError = new KelvinError({ error: "command failed", cause: "disk full" });
  assert.equal(refusal(() => api.createPart({ library: "Local", name: "X", package: soic, pins: [{ name: "A", type: "passive" }] })).cause, "disk full");
});

test("brief does not register an existing-library edit and reaches part_create when asked", () => {
  reset();
  api.createPart(register({ package: soic }));
  assert.equal("brief" in host.calls[0][1] && host.calls[0][1].brief !== undefined, false);
  reset();
  api.createPart(register({ package: soic, brief: true }));
  assert.equal(host.calls[0][1].brief, true);
  reset();
  const made = api.createPart({ library: "L", name: "X", package: soic, pins: ["A"], pin_type: "passive", brief: true });
  assert.equal(made.symbol, "L:X");
  assert.equal(host.calls.length, 1);
  assert.equal(host.calls[0][0], "apply");
});

test("parts.create takes the same aliases and leaves other specs alone", () => {
  const options = { spec: { name: "A", package: { kind: "soic", pins: 8, pitch_mm: 1.27, body: [3.9, 4.9], span: 6, lead_length: 0.6, lead_width: 0.45 }, pins: [] }, replace: true };
  assert.deepEqual(api.createSpec(options), { spec: { ...options.spec, package: soic }, replace: true });
  assert.deepEqual(api.createSpec({ spec: { name: "x" } }), { spec: { name: "x" } });
  assert.deepEqual(api.createSpec(undefined), {});
  assert.equal(refusal(() => api.createSpec({ spec: { package: { type: "dip" } } })).target, "kelvin.parts.create");
});

let failed = 0;
for (const [name, run] of tests) {
  try { run(); console.log("ok   ", name); } catch (error) { failed += 1; console.log("FAIL ", name, "\n     ", String(error.message).split("\n")[0]); }
}
console.log(`${tests.length - failed}/${tests.length} passed${mutation ? ` with mutation ${mutation}` : ""}`);
process.exit(failed ? 1 : 0);
