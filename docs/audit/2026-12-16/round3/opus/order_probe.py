"""Does routing order recover the plane_split refusals? Strip pic_programmer, route the nets the full run refused first, then the rest.

python3 -I -B order_probe.py KELVIN OUT NET [NET ...]
"""
import json, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import dump, fresh, kicad_check, kicad_detail  # noqa: E402
from plane_probe import STRIP, route, _get, _failed  # noqa: E402


def main():
    exe, out, nets = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), sys.argv[3:]
    root, env, _ = fresh(out, "order-pic_programmer")
    work = root / "work"
    subprocess.run([sys.executable, "-I", str(STRIP), "pic_programmer", "pic_programmer", str(work / "pic_programmer")], capture_output=True, text=True, env=env).check_returncode()
    pcb = work / "pic_programmer" / "pic_programmer.kicad_pcb"
    first, c1 = route(exe, env, pcb.parent, pcb, nets)
    second, c2 = route(exe, env, pcb.parent, pcb)
    data = dict(first_nets=nets, first=dict(exit=c1, routed=_get(first, "routed"), failed=[{k: f.get(k) for k in ("net", "kind")} for f in _failed(first)]),
                rest=dict(exit=c2, routed=_get(second, "routed"), failed=[{k: f.get(k) for k in ("net", "kind")} for f in _failed(second)]),
                kicad=kicad_check(env, pcb.parent, "pic_programmer"), detail=kicad_detail(env, pcb.parent, "pic_programmer"))
    dump(out, "order_probe.json", data)
    print(json.dumps(data))


if __name__ == "__main__":
    main()
