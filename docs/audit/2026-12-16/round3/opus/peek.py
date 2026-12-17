"""Inject the faults and show the first inspect reply and the detail read. python3 -I -B peek.py KELVIN OUT"""
import json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, demo, fresh, kicad_check  # noqa: E402
from faults import inject  # noqa: E402

exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root, env, log = fresh(out, "peek")
folder = demo(root, "pic_programmer")
print(json.dumps(inject(folder / "pic_programmer.kicad_pcb")))
print(json.dumps(kicad_check(env, folder, "pic_programmer")))
with Mcp(exe, folder, env, log) as s:
    r = s.call("do", path="pic_programmer.kicad_pro", code="return kelvin.inspect({refill:true});")
    print(r.text)
