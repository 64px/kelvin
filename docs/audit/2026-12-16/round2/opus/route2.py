"""Route a stripped mid-size demo: the guide's call, then one follow-up with the ladder's options on the open nets.

python3 -I -B route2.py KELVIN OUT_DIR [DEMO STEM]

Counterexample for the router option search: when the first pass stops on its time limit, retry returns
before the ladder (ladder.rs), so the reply carries no retry report. The follow-up applies the options the
ladder would have tried (plane_cost false, shove) to the open nets only, then saves, and KiCad checks the file.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import Mcp, fresh, kicad_check  # noqa: E402
import harness  # noqa: E402

harness.CALL_SECONDS = 900
FIRST = "return kelvin.apply('board.autoroute',{max_seconds:240,retry:true}).output[0]"
FOLLOW = """const open = Object.keys(kelvin.board.opens({limit:0}).nets);
const r = kelvin.apply('board.autoroute',{nets: open, plane_cost:false, shove:true, max_seconds:240, retry:true}).output[0];
return {nets: open.length, routed: r.routed, of: r.of, stopped: r.stopped, failed: (r.failed||[]).map(f=>f.kind), opens: kelvin.board.opens({limit:0}).total};"""


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    demo, stem = (sys.argv[3], sys.argv[4]) if len(sys.argv) > 4 else ("interf_u", "interf_u")
    out.mkdir(parents=True, exist_ok=True)
    root, env, log = fresh(out, f"route2-{demo}")
    env["JOURNEY_DEMOS"] = os.environ.get("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos"))
    strip = Path(__file__).resolve().parents[2] / "opus-journeys" / "strip.py"
    subprocess.run([sys.executable, "-I", str(strip), demo, stem, str(root / "work" / demo)], check=True, capture_output=True, text=True, env=env)
    rows = []
    with Mcp(exe, root / "work", env, log) as s:
        first = s.call("do", path=f"{demo}/{stem}.kicad_pro", limit=290, code=FIRST)
        rows.append(dict(call="guide autoroute", seconds=first.seconds, bytes=len(first.text.encode()), routed=re.findall(r"^  (routed|of|stopped|status): (.*)$", first.text, re.M),
                         retry_block="\n  retry:" in first.text, plane_splits=first.text.count("plane_split")))
        follow = s.call("do", save=True, limit=290, code=FOLLOW)
        rows.append(dict(call="follow-up with ladder options", seconds=follow.seconds, bytes=len(follow.text.encode()), persisted="persisted: true" in follow.text,
                         holds=re.findall(r"^\s*(?:- )?no: (\S+)", follow.text, re.M), result=re.search(r"^result:\n((?:  .*\n)+)", follow.text, re.M).group(1) if re.search(r"^result:\n", follow.text, re.M) else follow.text[:600]))
    after = kicad_check(env, root / "work" / demo, stem) if "persisted: true" in follow.text else {}
    report = dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), demo=demo, rows=rows, kicad_after=after, follow_tail=follow.text[:3000])
    (out / f"route2-{demo}.json").write_text(json.dumps(report, indent=1))
    print(json.dumps({k: v for k, v in report.items() if k != "follow_tail"}, indent=1))


if __name__ == "__main__":
    main()
