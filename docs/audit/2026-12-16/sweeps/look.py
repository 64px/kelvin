"""A read with picture must show the requested editor, without changing the project."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "opus-journeys"))
from findings import Mcp, copy_demo, fresh

root, env, log = fresh(Path(sys.argv[2]), "look")
work = root / "work"
project = copy_demo("pic_programmer", work / "pic")
def snapshot():
    return {p: p.read_bytes() for p in project.glob("*.kicad_*")}

before = snapshot()
with Mcp(Path(sys.argv[1]).resolve(), work, env, log) as s:
    for focus, view in [("sch:R1", "schematic"), ("pcb:R1", "board"), ("R1", "board")]:
        first = {"path": "pic/pic_programmer.kicad_pro"} if focus == "sch:R1" else {}
        r = s.call("do", **first, look=focus, code='return kelvin.summary("R1").kind')
        assert not r.error and "result: part" in r.text and "view: " + view in r.text, r.text
        assert "revision: 0" in r.text and len(r.sizes) == 1 and max(r.sizes[0]) == 640, r.text
    move = 'kelvin.apply("item.move",{ids:["R1"],dx:mm(1)});return 1'
    bad = s.call("do", look="sch:", code=move)
    assert bad.error and "needs a reference" in bad.text, bad.text
    rolled = s.call("do", preview=True, look=True, code=move)
    assert not rolled.sizes and "look_failed" in rolled.text and "revision: 0" in rolled.text, rolled.text
    changed = s.call("do", look="pcb:R1", code=move)
    assert "applied: true" in changed.text and "view: board" in changed.text and len(changed.sizes) == 1, changed.text
assert snapshot() == before
print("Three live reads, malformed scope, rollback and live edit passed. Pictures in", root)
