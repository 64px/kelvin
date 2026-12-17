"""Copy run output into evidence/: long replies cut at 1,800 characters, scratch paths written as $RUN. python3 -I -B compact3.py RUN_DIR"""
import json, shutil, sys
from pathlib import Path

run, here = Path(sys.argv[1]).resolve(), Path(__file__).resolve().parent / "evidence"
here.mkdir(exist_ok=True)


def cut(v):
    if isinstance(v, str):
        v = v.replace(str(run), "$RUN")
        return v if len(v) <= 1800 else v[:1800] + f"… [{len(v)} chars]"
    if isinstance(v, list):
        return [cut(x) for x in v]
    if isinstance(v, dict):
        return {k: cut(x) for k, x in v.items()}
    return v


for src, dst in [("startup.json", "startup.json"), ("tokens3.json", "tokens.json"), ("mid/design_mid.json", "design_mid.json"), ("rf1/review_fix.json", "review_fix.json"),
                 ("rt1/route_mid.json", "route_mid.json"), ("pl1/plane_probe.json", "plane_probe.json"), ("ord1/order_probe.json", "order_failed_first.json"),
                 ("ord2/order_probe.json", "order_two_first.json"), ("rb1/rollback.json", "rollback.json"), ("fam/families.json", "families.json"),
                 ("r2design/design.json", "r2_design_rerun.json"), ("r2hints/hints.json", "r2_hints_rerun.json"), ("r2change/change.json", "r2_change_rerun.json"),
                 ("base1/baseline.json", "baseline.json")]:
    p = run / src
    if p.exists():
        (here / dst).write_text(json.dumps(cut(json.loads(p.read_text())), indent=1))
    else:
        print("missing", src)
for src, dst in [("r2design-oracle.jsonl", "r2_design_oracle.jsonl")]:
    (here / dst).write_text((run / src).read_text().replace(str(run), "$RUN"))
