"""Model the measured paths with round 2's token model and compare with KiCad's metered isolated-confirm sessions.

python3 -I -B tokens3.py RUN_DIR  (RUN_DIR holds mid/, rf1/, rt1/ and startup.json from this round)
Every figure is a model of the shortest valid path, not a meter reading. No guide read is counted.
"""
import json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import KICAD_BASE, kelvin_base, session_tokens  # noqa: E402

CONFIRM = Path(__file__).resolve().parents[2] / "sweeps" / "isolated-confirm.json"


def main():
    run = Path(sys.argv[1])
    startup = json.loads((run / "startup.json").read_text()) if (run / "startup.json").exists() else dict(instructions_bytes=881, tools_list_bytes=3793)
    base = kelvin_base(startup["instructions_bytes"] + startup["tools_list_bytes"])
    mid = {r["variant"]: r for r in json.loads((run / "mid/design_mid.json").read_text())}
    mid2 = {r["variant"]: r for r in json.loads((run / "mid/design_mid.json").read_text())}
    rf = json.loads((run / "rf1/review_fix.json").read_text())
    rt = json.loads((run / "rt1/route_mid.json").read_text())
    spec_req = 3300
    steps = lambda r: [[(spec_req if i == 0 else 200, s["bytes"], s["image_tokens"])] for i, s in enumerate(r["steps"])]
    paths = {
        "design m328, guide spec, holes (2 calls)": steps(mid["guide"]),
        "design m328, solid pour, no holes (1 call)": steps(mid2["solid"]),
        "design m328, no holes, thermal hold + zone fix (2 calls)": steps(mid2["noholes"]),
        "design m328, first try: resolve, pin-name miss, rebuild, hole approval (4 calls)":
            [[(700, 4001, 0)], [(spec_req, mid["names"]["steps"][0]["bytes"], 0)], [(spec_req, mid["guide"]["steps"][0]["bytes"], 0)], [(200, mid["guide"]["steps"][1]["bytes"], 0)]],
        "review+repair pic_programmer, 5 faults (5 calls)": [[(700 if s["step"].startswith("repair") else 200, s["bytes"], 0)] for s in rf["steps"]],
        "route complex_hierarchy stripped (1 call)": steps(rt[1]),
        "route pic_programmer stripped (1 call, 85/86, held)": steps(rt[0]),
    }
    out = {name: session_tokens(t, base, loads_skill=False) for name, t in paths.items()}
    confirm = json.loads(CONFIRM.read_text())
    kicad = {}
    for p in confirm["pairs"]:
        kicad.setdefault(p["family"], []).append(dict(id=p["id"], kicad=p["kicad-skill"]["total"], kelvin=p["kelvin"]["total"], kelvin_calls=p["kelvin"]["calls"], kicad_calls=p["kicad-skill"]["calls"], peak=p["kelvin"]["peak_input"]))
    print(json.dumps(dict(base=round(base), kicad_base=KICAD_BASE, modelled=out, confirm=kicad), indent=1))


if __name__ == "__main__":
    main()
