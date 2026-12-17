"""Run thermal repair against the compiled CLI. KiCad checks each saved design.

python3 -I -B thermal.py KELVIN OUT_DIR
"""
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(HERE.parent / "round2" / "opus"))
from design import SPECS, spec_js  # noqa: E402
from r2 import Mcp, field, fresh, kicad_check  # noqa: E402

PRELUDE = (ROOT / "crates/plugins/src/prelude.js").read_text()



def between(text, start, end):
    return text[text.index(start):text.index(end)]


HELPERS = "const build = kelvin.build, pour = kelvin.board.pour;\n"

STATE = """
const state = () => ({
  zones: kelvin.find({kind: "zone", fields: ["id"]}).map(z => { const t = kelvin.query("item", {id: z.id}).text;
    return [/\\(thermal_gap ([\\d.]+)/.exec(t)[1], /\\(thermal_bridge_width ([\\d.]+)/.exec(t)[1], /\\(connect_pads( \\w+)?/.exec(t)[1]?.trim() ?? "thermal"].join("/"); }),
  starved: kelvin.drc.local({}).rules.filter(r => r.rule === "starved_thermal").reduce((n, r) => n + r.count, 0),
  opens: kelvin.board.opens({limit: 0}).total,
  copper: ["track", "via"].flatMap(kind => [...kelvin.find({kind, fields: ["*"], limit: 100000})].map(row => JSON.stringify(row))).sort(),
});
"""


def script(spec, options):
    body = spec_js(SPECS[spec]).replace('finish: {pour: {"net": "GND", "layers": ["F.Cu", "B.Cu"]}}', "finish: true")
    return body + HELPERS + STATE + f"""
build(spec);
const before = state();
const report = pour({{net: "GND", layers: ["F.Cu", "B.Cu"], ...{json.dumps(options)}}});
const after = state();
return JSON.stringify({{bridges: report.bridges, held: report.starved_thermal, before: before.copper.length, kept: before.copper.join() === after.copper.join(), zones: after.zones, starved: after.starved, opens: after.opens}});
"""


def run(session, **args):
    reply = session.call("do", **args)
    while "state: running" in reply.text:
        reply = session.call("do", job="j1", wait=120)
    return reply


def journey(exe, out, label, spec, code):
    root, env, log = fresh(out, label)
    with Mcp(exe, root / "work", env, log) as s:
        reply = run(s, path=f"{spec}.kicad_pro", create=True, save=True, code=code)
        first = reply.text
        rule = field(first, "rule_id")
        held = re.findall(r"^\s*(?:- )?no: (\S+)", first, re.M)
        if held == ["rules_changed"] and rule:
            reply = run(s, save=True, expected_rules=rule)
    result = re.search(r"^result: (.*)$", first, re.M)
    saved = "persisted: true" in reply.text
    return dict(first=first, held=held, saved=saved,
                logs=re.findall(r"kelvin\.board\.pour: [^\"\n]*", first),
                result=json.loads(json.loads(result.group(1))) if result and result.group(1).startswith('"') else {},
                kicad=kicad_check(env, root / "work", spec) if saved else None)


DEFAULT = ["0.5/0.5/thermal"] * 2


# Each guard against a board that no design here produces: the engine replies are stubbed.
GUARDS = r"""
const run = (trial, given = {}) => {
  let zone = {gap: 0.5, width: 0.5}, tried = [];
  const id = "0a1b2c3d-0000-4000-8000-000000000000";
  const state = () => zone.gap === 0.5 && zone.width === 0.5 ? {starved: 1} : {starved: 0, ...trial};
  const call = op => {
    const now = state();
    if (op === "zones_at") return [now.dropped ? [] : [{net: "GND", layer: "F.Cu"}]];
    const rules = [];
    if (now.starved) rules.push({rule: "starved_thermal", severity: "error", count: now.starved, violations: [{ids: "#a1b2c3", uuids: [id, "pad"]}]});
    if (now.worse) rules.push({rule: "clearance", severity: "error", count: 1, violations: [{ids: "#f"}]});
    const pad = now.replaced ? "other" : "original";
    rules.push({rule:"silk_overlap", severity:"warning", count:1, capped:now.capped,
                violations:[{uuids:[pad, "second"], x:now.moved ? 3 : 1, y:2, detail:"text over text"}]});
    return {rules};
  };
  const query = () => ({text: `(min_thickness 0.25) (fill yes (thermal_gap ${zone.gap}) (thermal_bridge_width ${zone.width}))`});
  const apply = (command, args) => {
    if (command === "board.edit_zone") { zone = {gap: args.thermal_gap / 1e6, width: args.spoke_width / 1e6}; tried.push([zone.gap, zone.width]); return {}; }
    return {output: [{refused: [], refill_converged: !state().diverged}]};
  };
  const attempt = body => { const before = zone; const value = body(); if (!value) zone = before; return {ok: !!value, value}; };
  const find = () => [{net: "GND", layers: "F.Cu", x: 1, y: 1}];
  const opens = () => ({nets: state().open ? {GND: 1} : {}});
  const units = {mm: v => Math.round(v * 1e6), toMm: v => v / 1e6};
  const log = () => {}, bad = (target, cause) => new Error(cause);
  RELIEVE
  relievePour("GND", [id], given, ["F.Cu"], false, log);
  return {zone: [zone.gap, zone.width], tried};
};
const kept = out => out.zone.join() === "0.5,0.5";
console.log(JSON.stringify({
  clean: !kept(run({})),
  dropped: kept(run({dropped: true})),
  worse: kept(run({worse: true})),
  swapped_warning: kept(run({replaced:true})),
  moved_warning: kept(run({moved:true})),
  capped: kept(run({capped:true})),
  open: kept(run({open: true})),
  diverged: kept(run({diverged: true})),
  starved: kept(run({starved: 1})),
  never_wider: run({starved: 1}).tried.every(([gap, width]) => gap <= 0.5 && gap >= 0.25 && width <= 0.5 && width >= 0.25),
  explicit_width: run({}, {spoke_width: 500000}).tried.every(([, width]) => width === 0.5),
}));
"""


def guards():
    source = GUARDS.replace("RELIEVE", between(PRELUDE, "  const copperState", "  const pour = (spec,"))
    return json.loads(subprocess.run(["node", "-e", source], capture_output=True, text=True, check=True, timeout=60).stdout)


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    failures = []

    def check(label, ok, got):
        print(("ok   " if ok else "FAIL ") + label, "" if ok else json.dumps(got)[:1500], flush=True)
        if not ok:
            failures.append(label)

    for name, ok in guards().items():
        check(f"guard: {name}", ok, name)

    got = journey(exe, out, "default", "ldo_usb", script("ldo_usb", {}))
    r = got["result"]
    check("a repairable default pour clears starved_thermal and keeps thermal reliefs",
          r.get("starved") == 0 and r.get("opens") == 0 and r.get("zones") != DEFAULT and all(z.endswith("/thermal") for z in r.get("zones", [])), got["first"])
    check("the repair is named in the log", any("thermal reliefs use gap" in line for line in got["logs"]), got["logs"])
    check("the repair keeps every track and via", r.get("before", 0) > 0 and r.get("kept") is True, r)

    got = journey(exe, out, "explicit", "ldo_usb", script("ldo_usb", {"thermal_gap_mm": 0.5, "spoke_width_mm": 0.5}))
    r = got["result"]
    check("explicit gap and spoke are kept although pads starve", r.get("zones") == DEFAULT and r.get("starved", 0) > 0, got["first"])

    got = journey(exe, out, "explicit-gap", "ldo_usb", script("ldo_usb", {"thermal_gap_mm": 0.5}))
    r = got["result"]
    check("an explicit gap alone is kept", bool(r.get("zones")) and all(z.startswith("0.5/") for z in r["zones"]), got["first"])

    got = journey(exe, out, "full", "ldo_usb", script("ldo_usb", {"pad_connection": "full"}))
    check("explicit solid connections are not searched", got["result"].get("starved") == 0 and not got["logs"], got["first"])

    clean = {"drc": {"error": 0, "warning": 0}, "unconnected": 0, "parity": 0, "erc": {"error": 0, "warning": 0}}
    for spec in ("opamp2", "blink555", "rs485"):
        got = journey(exe, out, f"zone-only-{spec}", spec, script(spec, {}))
        r = got["result"]
        check(f"{spec}: no safe setting, so defaults stay and the hold remains",
              r.get("zones") == DEFAULT and r.get("starved", 0) > 0 and r.get("kept") is True and not got["saved"]
              and any("remain on GND" in line for line in got["logs"]), got["first"])

        got = journey(exe, out, f"bridge-{spec}", spec, script(spec, {"bridge": True}))
        r = got["result"]
        if spec == "blink555":
            check("failed bridge leaves copper unchanged and identifies the held pads",
                  not got["saved"] and r.get("kept") is True and r.get("starved", 0) > 0
                  and all(row["pad"] and row["layer"] and row["cause"] for row in r["held"]) and len(r["held"]) == r["starved"], got["first"])
        else:
            check(f"{spec}: bridge clears thermals, preserves settings and passes KiCad",
                  got["saved"] and all(got["kicad"].get(key) == value for key, value in clean.items())
                  and r.get("zones") == DEFAULT and r.get("starved") == 0 and r.get("opens") == 0
                  and r.get("bridges") and r.get("kept") is False, [got["first"],got["kicad"]])

    matcher = between(PRELUDE, "    const owner = violation =>", "    const measure = (initial")
    probe = """
const ids = ["00ab12cd-0000-4000-8000-000000000000"];
""" + matcher + """
return JSON.stringify([[ids[0], "pad"], ["pad", ids[0]], [ids[0].slice(0, 8)], ["00ab12cd-0000-4000-8000-000000000001"]].map(uuids => ours({ids: "#ab12cd", uuids})));
"""
    got = journey(exe, out, "handles", "ldo_usb", probe)
    check("leading zeros survive and similar handles cannot match a different zone", got["result"] == [True, True, False, False], got["first"])

    got = journey(exe, out, "finish", "ldo_usb", spec_js(SPECS["ldo_usb"]) + HELPERS + "\nreturn build(spec).finish.unconnected.total;")
    check("finish saves a board that KiCad passes",
          got["saved"] and all(got["kicad"].get(key) == value for key, value in clean.items()), dict(held=got["held"], kicad=got["kicad"], logs=got["logs"]))

    print("failures:", len(failures))
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()
