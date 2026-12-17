"""MCP search replies for batched exact names: how many contracts per reply, and bytes. python3 -I -B search_peek.py KELVIN OUT QUERY..."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, fresh  # noqa: E402
exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root, env, log = fresh(out, "search")
with Mcp(exe, root / "work", env, log) as s:
    for q in sys.argv[3:]:
        r = s.call("search", query=q)
        names = [l for l in r.text.splitlines() if l.strip().startswith("- name:") or l.strip().startswith("name:")]
        print(f"{len(r.text.encode()):6} B  {len(names)} contracts  {q[:90]}  | {[l for l in r.text.splitlines() if 'next_from' in l or 'showing' in l][:2]}")
