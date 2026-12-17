"""Compare two perf builds against identical copper-free copies. Never approve a partial save."""
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / "round2" / "opus"))
from r2 import Mcp, fresh

code = """const r = kelvin.apply("board.autoroute",{retry:true, max_seconds:240, timing:true}).output[0];
return [r.routed,r.connections,r.stopped,r.timing.phases.filter(s=>s.phase==="routing_again").length]"""
check = """const d = kelvin.drc({refill:true,parity:true,all_track_errors:true});
return [d.errors,d.warnings,d.unconnected.length,d.parity.length,d.zone_fill.complete,kelvin.board.opens({limit:0}).total]"""


def read(s, source, **opts):
    start = time.monotonic()
    answer = s.call("do", code=source, limit=300, **opts)
    calls = 1
    while "state: running" in answer.text:
        answer = s.call("do", job=re.search(r"^job: (j\d+)", answer.text, re.M)[1], wait=300)
        calls += 1
    elapsed = time.monotonic() - start
    assert not answer.error, answer.text[:500]
    line = re.search(r"^result\[\d+\]: (.+)$", answer.text, re.M)
    if not line:
        raise ValueError(answer.text[:400])
    return line[1].split(","), round(elapsed, 2), calls, answer.text


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


if __name__ == "__main__":
    old, new, out = map(lambda x: Path(x).resolve(), sys.argv[1:])
    out.mkdir()
    seed = out / "seed"
    subprocess.run([sys.executable, "-IB", str(here.parent / "opus-journeys" / "strip.py"),
                    "interf_u", "interf_u", str(seed)], check=True)
    record = dict(board_sha256=digest(seed / "interf_u.kicad_pcb"), route=code, check=check, runs=[])
    for label, binary in [("old", old), ("new", new), ("new-repeat", new), ("old-repeat", old)]:
        root, env, log = fresh(out, label)
        work = root / "work"
        shutil.copytree(seed, work / "interf_u")
        with Mcp(binary, work, env, log) as session:
            rows, seconds, calls, text = read(session, code, path="interf_u/interf_u.kicad_pro")
            (root / "route.txt").write_text(text)
            errors, warnings, opens, parity, filled, edges = read(session, check)[0]
        assert digest(work / "interf_u/interf_u.kicad_pcb") == record["board_sha256"]
        run = dict(label=label, binary_sha256=digest(binary), elapsed_s=seconds, calls=calls,
                   routed=int(rows[0]), requested=int(rows[1]), stopped=None if rows[2] == "null" else rows[2],
                   retries=int(rows[3]), errors=int(errors), warnings=int(warnings), unconnected=int(opens),
                   parity=int(parity), refill_complete=filled == "true", board_opens=int(edges))
        print(run, flush=True)
        record["runs"].append(run)
        (out / "matched.json").write_text(json.dumps(record, indent=2)+"\n")
