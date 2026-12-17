"""Inject the faults, inspect, then read the per-rule details the guide points to. python3 -I -B peek2.py KELVIN OUT"""
import json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, demo, fresh  # noqa: E402
from faults import inject  # noqa: E402

exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root, env, log = fresh(out, "peek2")
folder = demo(root, "pic_programmer")
inject(folder / "pic_programmer.kicad_pcb")
with Mcp(exe, folder, env, log) as s:
    r = s.call("do", path="pic_programmer.kicad_pro", code="return kelvin.inspect({refill:true});")
    r = s.call("do", job="r1", select=["/drc/rules", "/drc/unconnected", "/drc/parity", "/drc/shorting_items", "/drc/track_width", "/drc/courtyards_overlap"])
    print(len(r.text.encode())); print(r.text)
