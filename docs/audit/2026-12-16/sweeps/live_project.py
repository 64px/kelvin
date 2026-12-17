"""A clearance tightened through do {setup} must reach the pour before anything is saved.

python3 -I -B live_project.py KELVIN OUT_DIR

Offline. Settings and the board live under OUT_DIR. No KiCad program runs and no stock library is read.
The gap is measured from the filled polygon in the saved board file, so it does not rest on a Kelvin check.
Prints `reproduces: true` while the pour ignores the unsaved clearance.
"""
import json
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "opus-journeys"))
from harness import Log, Mcp, isolated_env

VIA = (120.0, 115.0)
ZONE = "99999999-0000-4000-8000-000000000001"
BOARD = f"""(kicad_pcb (version 20260206) (generator "pcbnew") (generator_version "10.0") (general (thickness 1.6))
 (paper "A4") (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
 (gr_rect (start 100 100) (end 140 130) (stroke (width 0.1) (type default))
  (fill no) (layer "Edge.Cuts") (uuid "eeeeeeee-0000-4000-8000-000000000001"))
 (via (at 105 105) (size 0.8) (drill 0.4) (layers "F.Cu" "B.Cu") (net "GND") (uuid "cccccccc-0000-4000-8000-000000000001"))
 (via (at {VIA[0]:g} {VIA[1]:g}) (size 0.8) (drill 0.4) (layers "F.Cu" "B.Cu") (net "A") (uuid "cccccccc-0000-4000-8000-000000000002"))
 (zone (net "GND") (layer "F.Cu") (uuid "{ZONE}") (hatch edge 0.5) (connect_pads (clearance 0.5))
  (min_thickness 0.25) (fill yes (thermal_gap 0.5) (thermal_bridge_width 0.5))
  (polygon (pts (xy 102 102) (xy 138 102) (xy 138 128) (xy 102 128))))
)"""


def gap(board):
    best = math.inf
    for block in board.split("(filled_polygon")[1:]:
        points = [(float(x), float(y)) for x, y in re.findall(r"\(xy ([-\d.]+) ([-\d.]+)\)", block)]
        for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
            dx, dy = bx - ax, by - ay
            length = dx * dx + dy * dy
            at = 0 if length == 0 else max(0, min(1, ((VIA[0] - ax) * dx + (VIA[1] - ay) * dy) / length))
            best = min(best, math.hypot(ax + at * dx - VIA[0], ay + at * dy - VIA[1]))
    return None if best == math.inf else round(best - 0.4, 3)


def main(exe, out):
    out = Path(out).resolve()
    work = out / "work"
    work.mkdir(parents=True)
    env = isolated_env(out)
    env.pop("KICAD_STOCK_DATA_HOME", None)
    board = work / "t.kicad_pcb"
    board.write_text(BOARD)
    (work / "t.kicad_pro").write_text("{}")
    rows = {}
    with Mcp(exe, work, env, Log("live_project")) as session:
        def step(name, **arguments):
            reply = session.call("do", **arguments).text
            rows[name] = dict(persisted="persisted: true" in reply, gap_mm=gap(board.read_text()), reply=reply)

        step("fill", path="t.kicad_pro", save=True, code="kelvin.apply('zone.fill', {}); return 1")
        step("tighten", save=True, setup={"constraints": {"min_clearance_mm": 1.5}})
        step("explicit_fill", save=True, code="kelvin.apply('zone.fill', {}); return 1")
    assert rows["fill"]["persisted"] and 0.45 < rows["fill"]["gap_mm"] < 0.6, rows["fill"]
    tightened = rows["tighten"]["persisted"] and rows["tighten"]["gap_mm"] >= 1.49
    report = dict(reproduces=not tightened, steps=rows)
    (out / "result.json").write_text(json.dumps(report, indent=1))
    print(f"reproduces: {str(not tightened).lower()}")
    for name, row in rows.items():
        print(f"{name}: persisted {row['persisted']}, saved gap {row['gap_mm']} mm")


if __name__ == "__main__":
    main(*sys.argv[1:])
