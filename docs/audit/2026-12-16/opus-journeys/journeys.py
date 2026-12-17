"""Scripted, model-free journeys against one Kelvin binary with isolated settings.

python3 -I journeys.py KELVIN OUT_DIR JOURNEY...

Every journey works in a fresh scratch folder under OUT_DIR, copies any demo it uses, and
writes OUT_DIR/<journey>.json with every call. Nothing outside OUT_DIR is written.
"""
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from harness import Log, Mcp, copy_demo, isolated_env, shell, summarize

JOURNEYS = {}


def journey(fn):
    JOURNEYS[fn.__name__] = fn
    return fn


def field(text, key):
    m = re.search(r"^\s*" + re.escape(key) + r":\s*(.*)$", text, re.M)
    return m.group(1).strip() if m else None


LED_SPEC = """const spec = {
  parts: [
    {ref:"J1", symbol:"Connector_Generic:Conn_01x04", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"},
    {ref:"U1", symbol:"Regulator_Linear:AMS1117-3.3", footprint:"Package_TO_SOT_SMD:SOT-223-3_TabPin2"},
    {ref:"C1", pick:"cap 10uF 0805"}, {ref:"C2", pick:"cap 10uF 0805"},
    {ref:"R1", pick:"res 1k 0603"}, {ref:"D1", pick:"led 0603"},
    {ref:"R2", pick:"res 10k 0603"}, {ref:"SW1", symbol:"Switch:SW_Push", footprint:"Button_Switch_SMD:SW_Push_1TS009xxxx-xxxx-xxxx_6x6x5mm"}],
  nets: {"+5V":["J1.1","U1.3","C1.1"], "+3V3":["U1.2","C2.1","R1.1","R2.1","J1.2"], "LED_A":["R1.2","D1.A"],
         "BTN":["R2.2","SW1.1","J1.3"], "GND":["J1.4","U1.1","C1.2","C2.2","D1.K","SW1.2"]},
  board: {place:"auto", size_mm:[40,30], holes:2}};"""


@journey
def design(exe, out):
    """New board from a spec, routed, poured, saved and delivered: follows kelvin-design.md and kelvin-delivery.md."""
    log = Log("design")
    env = isolated_env(out)
    work = out / "work"
    work.mkdir()
    with Mcp(exe, work, env, log) as s:
        first = s.call("do", why="create and resolve pins and pads (design page, step 0)", path="lamp.kicad_pro", create=True,
               code='return kelvin.lib.resolve(["Regulator_Linear:AMS1117-3.3","Switch:SW_Push",{pick:"res 1k 0603"},{pick:"led 0603"},{pick:"cap 10uF 0805"}])')
        if "needs_footprint" in first.text:
            s.call("do", why="resolve gave needs_footprint with no candidates; search the footprint", forced="lookup: resolve names no footprint candidates",
                   code='return kelvin.lib.find("tactile switch smd 6mm", {kind:"footprint"})')
        s.call("do", why="dry run then build (design page, step 1)", code=LED_SPEC + """
const plan = kelvin.build({...spec, dry_run: true});
return plan.error || plan.unresolved.length || plan.board?.outside_outline.length || plan.board?.courtyard_overlaps ? plan : kelvin.build(spec);""")
        route = s.call("do", why="route, tidy, pour, save and deliver in one call (design step 2-3)", checkpoint="placed", save=True, limit=180,
                       deliver={"folder": "fab", "house": "kicad"}, code="""
const r = kelvin.apply("board.autoroute", {max_seconds: 60, retry: true});
kelvin.apply("board.tidy_silkscreen", {refs: ["H1","H2"], apply: true});
kelvin.apply("board.add_zone", {layer: "F.Cu", net: "GND", points: kelvin.board.outline().polygons[0].outline});
kelvin.apply("zone.fill", {});
return {routed: r.routed, of: r.of, opens: kelvin.board.opens({limit:0})};""")
        job = re.search(r"^job: (j\d+)", route.text, re.M)
        while job and "persisted" not in route.text:
            route = s.call("do", why="wait for the long call", forced="poll: call passed 45 s", job=job.group(1), wait=120)
            job = re.search(r"^job: (j\d+)", route.text, re.M)
        rid = re.search(r"rule_id: (\S+)", route.text)
        if rid:
            route = s.call("do", why="approve the board-only rule changes from holes:2 (design page: save-only call)",
                           forced="rule approval for rules the agent's own build created", save=True, expected_rules=rid.group(1),
                           deliver={"folder": "fab", "house": "kicad"})
        s.call("do", why="confirm delivery state as the final report needs", code="return kelvin.fab.check({folder:'fab',compact:true})")
    return log


@journey
def startup(exe, out):
    """Startup bytes of each standalone surface, and the first full-tools page."""
    log = Log("startup")
    env = isolated_env(out)
    work = out / "work"
    work.mkdir()
    for flags, extra in [([], None), ([], {"KELVIN_MCP_TOOLS": "legacy"}), (["--full-tools"], None), (["--level", "all"], None)]:
        with Mcp(exe, work, env, log, flags=flags, extra_env=extra) as s:
            log.rows[-1].update(surface=(extra or {}).get("KELVIN_MCP_TOOLS") or " ".join(flags) or "default", names=s.tools[:40], next_cursor=s.next_cursor,
                                instructions=s.instructions)
    return log


def main():
    exe = Path(sys.argv[1]).resolve()
    out = Path(sys.argv[2]).resolve()
    for name in sys.argv[3:]:
        folder = out / name
        if folder.exists():
            raise SystemExit(f"{folder} exists; use a fresh OUT_DIR")
        folder.mkdir(parents=True)
        log = JOURNEYS[name](exe, folder)
        (out / (name + ".json")).write_text(json.dumps(dict(summary=summarize(log), rows=log.rows), ensure_ascii=False, indent=1))
        print(json.dumps(summarize(log)))
        for row in log.rows:
            if row["kind"] == "startup":
                print(f"  startup {row.get('surface', '')}: instructions {row['instructions_bytes']} B, tools {row['tools']} in {row['tools_bytes']} B")
                continue
            head = row.get("tool") or " ".join(row["argv"][1:4])
            print(f"  [{row['n']}] {head} {'ERR' if row['error'] else 'ok'} {row['reply_bytes']} B img={row.get('images')} {row['seconds']}s :: {row['why']}")
            print("      " + row["text"][:1500].replace("\n", "\n      "))


if __name__ == "__main__":
    main()
