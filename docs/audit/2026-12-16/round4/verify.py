"""Check the balanced draw and reconcile both comparisons without printing task content."""

import argparse
import json
import math
from collections import Counter
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "round3"), str(HERE.parent / "sweeps")]
import audit_limits
from audit_pairs import ARMS, check, fingerprint, hashed, meter, read, tree
from score import metrics, score

FAMILIES = ("design", "route", "review", "setup", "library", "sim", "fabcheck")
NOW, OTHER = ARMS
OLD = "reference"


def check_draw(plan):
    cases = plan["cases"]
    check([c["id"] for c in cases] == [f"{i:02}" for i in range(1, 29)], "case count or order")
    check(len({c["seed"] for c in cases}) == len(cases), "duplicate seed")
    check(all(sorted(c["order"]) == sorted(ARMS) for c in cases), "competitors")
    check(
        plan["model"] == "claude-sonnet-5-5" and plan["timeout_seconds"] == 1800 and plan["usd_per_job"] == 6,
        "model or limits",
    )
    check(plan["remaining"] == dict.fromkeys(FAMILIES, 1), "not one reserve per family")
    check(plan["pins"]["kelvin"] != plan["pins"]["reference"], "same version twice")
    checks = plan["checks"]
    check(set(checks) == {c["id"] + "-" + a for c in cases for a in ARMS}, "primary partial")
    reference = plan["reference_checks"]
    check(set(reference) == {c["id"] + "-kelvin" for c in cases if "reference" in c}, "reference partial")
    check(all(v[1] == checks[k][1] for k, v in reference.items()), "different prompts by version")
    for family in FAMILIES:
        rows = [c for c in cases if c["family"] == family]
        ref = [c for c in rows if "reference" in c]
        check(Counter(c["order"][0] for c in rows) == dict.fromkeys(ARMS, 2), "primary balance")
        check(Counter(c["order"][0] for c in ref) == dict.fromkeys(ARMS, 1), "reference balance")
        check(sorted(c["reference"] for c in ref) == ["after", "before"], "version balance")


def check_pool(root, pool, prior, plan):
    check(tree(pool) == plan["pool_sha256"], "pool changed since lock")
    check(tree(root / "specs") == plan["pins"]["specs"], "selected specs changed")
    seen = set(prior["seen"])
    seeds = set(prior["used"])
    selected, full = set(), {}
    for family in FAMILIES:
        group = list((pool / family).iterdir())
        check(len(group) == 5, "wrong number of cases")
        for folder in group:
            spec = read(folder / "spec.json")
            check(spec["family"] == family, "pool family")
            signature = fingerprint([spec["family"], spec["expect"]])
            check(signature not in seen, "repeated expectation")
            seen.add(signature)
            full[tree(folder)] = family
    check(len(full) == 35, "duplicate input")
    for c in plan["cases"]:
        key = tree(root / "specs" / c["id"])
        check(key not in selected and full.get(key) == c["family"], "not a draw without replacement")
        check(c["seed"] not in seeds, "old seed")
        selected.add(key)
    return dict(pool_fingerprint=fingerprint(full), selected=fingerprint(sorted(selected)))


def reference_row(root, case, plan):
    label = case["id"] + "-kelvin"
    stem = f"{case['family']}-sealed-{case['seed']}"
    run = root / OLD / "runs" / label
    old = run / NOW / stem
    new = root / "runs" / label / NOW / stem
    check(hashed(new / "prompt.txt") == hashed(old / "prompt.txt"), "changed prompt")
    left, right = read(old / "job.json"), read(new / "job.json")
    check(all(left[k] == right[k] for k in ("family", "name", "expect", "prompt", "seed")), "changed job")
    for name in ("seed", "baseline"):
        if (old / name).exists() or (new / name).exists():
            check(tree(old / name) == tree(new / name), "changed starting files")
    check(
        [
            tree(old / "client/.claude/skills"),
            hashed(old / "prompt.txt"),
            fingerprint(read(old / "mcp.json")["mcpServers"]),
        ]
        == plan["reference_checks"][label],
        "reference tools",
    )
    record = read(old / "run.json")
    check(record == read(run / "results" / NOW / stem / "run.json"), "reference grade or usage changed")
    log = run / "private" / NOW / stem / "transcript.jsonl"
    rows = [json.loads(line) for line in log.read_bytes().splitlines() if line]
    if any(row["type"] == "result" for row in rows):
        meter(rows, record)
    else:
        audit_limits.partial(rows, record, plan["timeout_seconds"])
    return metrics(record, case, NOW, plan["model"]), [hashed(log), hashed(old / "run.json")]


def stats(rows, other):
    def totals(eligible):
        return {
            arm: {
                k: round(sum(p[arm][k] for p in eligible), 5)
                for k in (
                    "pass",
                    "strict",
                    "responses",
                    "calls",
                    "errors",
                    "total",
                    "input",
                    "output",
                    "cache_write",
                    "cache_read",
                    "seconds",
                    "usd",
                    "cost_estimated",
                )
            }
            for arm in (NOW, other)
        }

    def ratio(pairs):
        return sum(p[NOW]["total"] for p in pairs) / sum(p[other]["total"] for p in pairs) if pairs else None

    matched = [p for p in rows if all(p[a]["strict"] and not p[a]["cost_estimated"] for a in (NOW, other))]
    ratios = [p[NOW]["total"] / p[other]["total"] for p in matched]
    wins = sum(r < 1 for r in ratios)
    losses = sum(r > 1 for r in ratios)
    n = wins + losses
    probability = min(1, 2 * sum(math.comb(n, i) for i in range(min(wins, losses) + 1)) / (2**n)) if n else None
    return dict(
        cases=len(rows),
        all_recorded=totals(rows),
        matched=len(matched),
        matched_totals=totals(matched),
        ratio=ratio(matched),
        median=median(ratios) if ratios else None,
        wins=wins,
        losses=losses,
        ties=len(matched) - n,
        quarter=sum(r <= 0.25 for r in ratios),
        sign_p=probability,
    )


def breakdown(rows, comparator):
    return dict(
        stats(rows, comparator),
        by_family={k: stats([p for p in rows if p["family"] == k], comparator) for k in FAMILIES},
        ratio_without={k: stats([p for p in rows if p["family"] != k], comparator)["ratio"] for k in FAMILIES},
    )


def complete(root, exclude, plan, card):
    main = audit_limits.audit(root, exclude, card)
    primary = read(card)["pairs"]
    check(
        {d.name for d in (root / OLD / "runs").iterdir()} == set(plan["reference_checks"]),
        "extra or missing controls",
    )
    controls = []
    receipts = {}
    order = []
    for c, p in zip(plan["cases"], primary, strict=True):
        seq = [root / "runs" / (c["id"] + "-" + arm) for arm in c["order"]]
        if "reference" in c:
            prior, receipts[c["id"]] = reference_row(root, c, plan)
            controls.append(
                dict(id=c["id"], family=c["family"], placement=c["reference"], kelvin=p[NOW], reference=prior)
            )
            seq.insert(0 if c["reference"] == "before" else len(seq), root / OLD / "runs" / (c["id"] + "-kelvin"))
        for path in seq:
            logs = list((path / "private").glob("*/*/transcript.jsonl"))
            check(len(logs) == 1, "transcript count")
            order.append(logs[0].stat().st_mtime_ns)
    check(all(i <= j for i, j in zip(order, order[1:])), "trials out of order")
    return dict(
        primary_audit=main,
        reference_observations=controls,
        reference_sha256=fingerprint(receipts),
        vs_kicad=breakdown(primary, OTHER),
        vs_previous=breakdown(controls, OLD),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ["root", "exclude", "pool"]:
        parser.add_argument(name, type=Path)
    parser.add_argument("--scores", type=Path, help="Also verify completed trials and the scorecard.")
    args = parser.parse_args()
    plan = read(args.root / "plan.lock.json")
    check_draw(plan)
    summary = check_pool(args.root, args.pool, read(args.exclude), plan)
    summary.update(plan=hashed(args.root / "plan.lock.json"), exclude=hashed(args.exclude))
    if args.scores:
        check(read(args.scores) == score(args.root), "primary scores")
        summary.update(complete(args.root, args.exclude, plan, args.scores))
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
