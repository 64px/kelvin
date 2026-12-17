"""A refused hatch fill must block copper acceptance and every subsequent checked save."""
from pathlib import Path
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "opus-journeys"))
from findings import Mcp, fresh

ZONE = "99999999-0000-4000-8000-000000000001"
BOARD = f"""(kicad_pcb (version 20260206) (generator "pcbnew") (general (thickness 1.6))
 (paper "A4") (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
 (gr_rect (start 100 100) (end 140 130) (stroke (width 0.1) (type default))
  (fill no) (layer "Edge.Cuts") (uuid "eeeeeeee-0000-4000-8000-000000000001"))
 (zone (net "GND") (layer "F.Cu") (uuid "{ZONE}") (hatch edge 0.5)
  (connect_pads yes (clearance 0.2)) (min_thickness 0.2)
  (fill yes (mode hatch) (thermal_gap 0.5) (thermal_bridge_width 0.5)
   (hatch_thickness 0.3) (hatch_gap -0.3) (hatch_orientation 0))
  (polygon (pts (xy 102 102) (xy 110 102) (xy 110 108) (xy 102 108)))
  (filled_polygon (layer "F.Cu") (pts (xy 102 102) (xy 110 102) (xy 110 108) (xy 102 108))))
)"""
MOVE = f'return kelvin.apply("board_item.move_exact",{{ids:["{ZONE}"],dx:mm(1)}}).revision'
TRACK = """return kelvin.tryCopper({candidates:[[{command:'board.add_track',
 args:{layer:'F.Cu',start:[mm(110),mm(115)],end:[mm(130),mm(115)]}}]]})"""


def check(exe, folder, valid):
    root, env, log = fresh(folder, "good" if valid else "bad")
    work = root / "work"
    board = work / "test.kicad_pcb"
    board.write_text(BOARD.replace("hatch_gap -0.3", "hatch_gap 0.3") if valid else BOARD)
    project = work / "test.kicad_pro"
    project.write_text("{}")
    before = board.read_bytes(), project.read_bytes()
    with Mcp(exe, work, env, log) as session:
        def run(code, save=False):
            return session.call("do", path=project.name, code=code, save=save).text

        if valid:
            reply = run(MOVE, True)
            assert "persisted: true" in reply and board.read_bytes() != before[0], reply
            return
        preflight = run("return kelvin.fab({folder:'out',refill:true}).preflight")
        assert "zone refill refused" in preflight and ZONE in preflight and "FAIL" in preflight, preflight
        reason = run(TRACK)
        assert "cannot verify copper" in reason and ZONE in reason, reason
        assert "result: 0" in run("return kelvin.find('track').length")
        for code in [MOVE, 'return kelvin.apply("zone.fill_dirty",{}).output',
                     f'return kelvin.apply("zone.fill_selected",{{zones:["{ZONE}"]}}).output',
                     'return kelvin.apply("zone.fill",{}).output']:
            reply = run(code, True)
            assert "blocked: true" in reply and "persisted: true" not in reply, reply
            assert "may_be_stale" in reply and "zone.fill" in reply, reply
            assert (board.read_bytes(), project.read_bytes()) == before


with tempfile.TemporaryDirectory() as scratch:
    for valid in (False, True):
        check(Path(sys.argv[1]).resolve(), Path(scratch), valid)
print("Refused pours blocked, files unchanged, valid refill saved")
