"""Baseline of each demo board: one read-only inspect with refill, reply size and counts. python3 -I -B baseline.py KELVIN OUT [DEMO:FILE ...]"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, demo, dump, fresh, row  # noqa: E402

DEFAULT = ["pic_programmer:pic_programmer.kicad_pro", "stickhub:StickHub.kicad_pro", "ecc83:ecc83-pp.kicad_pro", "complex_hierarchy:complex_hierarchy.kicad_pro"]


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    rows = []
    for item in sys.argv[3:] or DEFAULT:
        name, pro = item.split(":")
        root, env, log = fresh(out, name)
        folder = demo(root, name)
        with Mcp(exe, folder, env, log) as s:
            r = s.call("do", path=pro, code="return kelvin.inspect({refill:true});")
            rows.append(dict(demo=name, **row("inspect", r), text=r.text))
            print(name, rows[-1]["bytes"], r.seconds, flush=True)
    dump(out, "baseline.json", rows)


if __name__ == "__main__":
    main()
