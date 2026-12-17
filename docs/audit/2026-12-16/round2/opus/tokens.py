"""Turn measured call sizes into session token estimates and compare them with KiCad's metered sessions.

python3 -I -B tokens.py EVIDENCE_DIR > tokens.json

EVIDENCE_DIR holds design.json, families.json and startup bytes from this round. The model is
T = sum over responses of (B + context so far + output). B is the metered first-response context
(docs/progress/agent-paths-1215.md), adjusted for today's MCP startup bytes. It is a model, not a meter:
on the 15 Dec simulation pair it is within 5% of the metered totals for both tools.
"""
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import KICAD_BASE, kelvin_base, session_tokens  # noqa: E402

# Metered KiCad sessions, docs/progress/wide-pilot-1215.md and docs/progress/access-pilot-1216.md.
KICAD = {"setup (15 Dec)": (111518, 6), "setup (16 Dec)": (128908, 5), "fabcheck": (77204, 6), "review": (1129938, 24), "sim": (21579, 2),
         "library": (101135, 5), "design": (1739215, 24), "route": (503314, 12)}
# Metered Kelvin sessions on older binaries, same sources.
KELVIN_METERED = {"setup (15 Dec)": (70399, 4), "setup (16 Dec)": (206797, 8), "fabcheck": (96595, 6), "review": (402966, 14), "sim": (27330, 2),
                  "library": (115198, 6), "design": (4184725, 51), "route": (511147, 15)}


def rows_of(evidence, family):
    return [(r["request_bytes"] or 60, r["reply_bytes"], r["image_tokens"] or 0) for r in evidence["families"][family]["rows"]]


def main():
    folder = Path(sys.argv[1])
    design = json.loads((folder / "design.json").read_text())
    fam = json.loads((folder / "families.json").read_text())
    startup = design["runs"][0]["startup"]
    mcp_bytes = startup["instructions"] + startup["tools"]
    run = {(r["spec"], r["variant"]): r for r in design["runs"]}
    as_calls = lambda r: [(x["request_bytes"], x["reply_bytes"], x["image_tokens"]) for x in r["rows"]]
    render_violation = (40, 300, (800 * 800 + 749) // 750)
    paths = {}
    for spec in ("blink555", "rs485", "ldo_usb", "opamp2"):
        forced = as_calls(run[(spec, "guide")])
        fixed = as_calls(run[(spec, "solid")])[:1]
        paths[f"design {spec}"] = dict(today_forced=[[c] for c in forced], today_hinted=[[forced[0]], [render_violation]] + [[c] for c in forced[1:]], fixed=[[c] for c in fixed])
    single = lambda family: [[c] for c in rows_of(fam, family)]
    for family in ("setup", "library", "review", "fabcheck", "sim"):
        calls = single(family)
        if family == "sim":
            calls = calls[:1]
        if family == "fabcheck":
            calls = calls[-1:]
        if family in ("library", "setup"):
            calls = calls[:1]
        paths[family] = dict(today_forced=calls, fixed=calls)
    if "route" in fam["families"]:
        for demo, ev in fam["families"]["route"]["evidence"].items():
            calls = [[(120, b, 0)] for b in ev["bytes"]]
            follow = folder / f"route2-{demo}.json"
            if follow.exists():
                calls += [[(420, row["bytes"], 0)] for row in json.loads(follow.read_text())["rows"][1:]]
            paths[f"route {demo}"] = dict(today_forced=calls, fixed=calls[:1])
    out = dict(mcp_startup_bytes=mcp_bytes, kelvin_base=round(kelvin_base(mcp_bytes)), kelvin_base_at_4_bytes=round(kelvin_base(mcp_bytes, 4.0)), kicad_base=KICAD_BASE,
               kicad_metered=KICAD, kelvin_metered=KELVIN_METERED, paths={})
    for name, variants in paths.items():
        row = {}
        for variant, turns in variants.items():
            for skill in (True, False):
                for bpt in (2.5, 3.0, 4.0):
                    est = session_tokens(turns, kelvin_base(mcp_bytes, bpt), loads_skill=skill, bpt=bpt)
                    row[f"{variant}{'' if skill else ' no-skill'} bpt{bpt}"] = est
        out["paths"][name] = row
    floor = session_tokens([[]][:0], kelvin_base(mcp_bytes), loads_skill=False)
    out["one_response_floor"] = floor
    out["two_response_floor"] = session_tokens([[(60, 200, 0)]], kelvin_base(mcp_bytes), loads_skill=False)
    out["two_response_floor_kicad"] = session_tokens([[(60, 200, 0)]], KICAD_BASE, loads_skill=False)
    calib = dict(kelvin_sim_model=session_tokens([[(70, 1200, 0)]], 11965, loads_skill=False)["tokens"], kelvin_sim_metered=27330,
                 kicad_sim_model=session_tokens([[(1500, 1000, 0)]], 9303, loads_skill=False)["tokens"], kicad_sim_metered=21579)
    out["calibration"] = calib
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
