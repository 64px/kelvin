"""Does a revision-only title-block edit keep the title? Both routes, on a copy of pic_programmer.

python3 -I -B titleblock.py KELVIN OUT_DIR
"""
import json
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import fresh  # noqa: E402
from harness import Mcp, copy_demo  # noqa: E402


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    report = {}
    for route in ("setup", "command"):
        root, env, log = fresh(out, route)
        env.setdefault("JOURNEY_DEMOS", os.environ.get("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos")))
        copy_demo("pic_programmer", root / "work" / "pic_programmer")
        with Mcp(exe, root / "work", env, log) as s:
            path = "pic_programmer/pic_programmer.kicad_pro"
            if route == "setup":
                edit = s.call("do", path=path, setup={"title_block": {"revision": "E"}})
            else:
                edit = s.call("do", path=path, code="kelvin.apply('board.set_title_block',{revision:'E'}); return 1")
            after = s.call("do", code="return kelvin.setup(['title_block'])")
        report[route] = dict(edit=[l.strip() for l in edit.text.splitlines() if "title" in l or "changed" in l][:4],
                             after=after.text.strip()[:240], title_kept="SERIAL PIC PROGRAMMER" in after.text)
    (out / "titleblock.json").write_text(json.dumps(report, indent=1))
    print(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
