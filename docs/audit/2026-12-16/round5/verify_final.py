"""Reconcile the eight-pair draw without printing task prompts or private artifacts."""
import argparse
from collections import Counter
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "round4"))
from verify import ARMS, FAMILIES, audit_limits, breakdown, check, check_pool, hashed, read, tree

parser = argparse.ArgumentParser(description=__doc__)
for name in ("root", "prior", "pool"):
    parser.add_argument(name, type=Path)
parser.add_argument("--scorecard", type=Path)
args = parser.parse_args()
path = args.root / "plan.lock.json"
plan, prior = read(path), read(args.prior)
cases = plan["cases"]
check(plan["model"] == "claude-sonnet-5-5" and plan["usd_per_job"] == 6 and plan["timeout_seconds"] == 1800, "changed model or limits")
check("reference" not in plan and len(plan["checks"]) == 16, "wrong launch count")
check([r["id"] for r in cases] == [f"{i:02}" for i in range(1, 9)], "case order")
check(Counter(r["family"] for r in cases) == Counter((*FAMILIES, "design")), "wrong family mix")
check(len({r["seed"] for r in cases}) == 8, "repeated seed")
check(all(sorted(r["order"]) == sorted(ARMS) for r in cases), "missing competitor")
check(Counter(r["order"][0] for r in cases) == dict.fromkeys(ARMS, 4), "wrong order balance")
frozen = read(HERE / "frozen.json")["sha256"]
check(plan["pins"]["kelvin"] == frozen["kelvin"] and plan["pins"]["xtask"] == frozen["xtask"], "wrong binary")
check(hashed(args.prior) == frozen["exclusions"], "wrong prior")
check(prior["records"] == 230 and prior["reserved"] == 137, "exclusions")
result = check_pool(args.root, args.pool, prior, plan)
result["case_hashes"] = sorted(tree(p.parent) for p in args.pool.glob("*/*/spec.json"))
result["plan"] = hashed(path)
result["first"] = dict(Counter(r["order"][0] for r in cases))
result["retired"] = len(result["case_hashes"])
if args.scorecard:
    result["receipts"] = audit_limits.audit(args.root, args.prior, args.scorecard)
    result["results"] = breakdown(read(args.scorecard)["pairs"], ARMS[1])
print(json.dumps(result, indent=2))
