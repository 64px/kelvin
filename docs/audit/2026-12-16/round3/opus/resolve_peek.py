import sys, json
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, fresh
exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root, env, log = fresh(out, "resolve")
with Mcp(exe, root / "work", env, log) as s:
    r = s.call("do", path="m328.kicad_pro", create=True, code=sys.argv[3])
    print(len(r.text.encode()), r.seconds); print(r.text)
