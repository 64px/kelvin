"""Publish paired usage and grades without task text, seeds, file paths or transcripts."""
import hashlib
import json
import statistics
import sys
from pathlib import Path

ARMS = ("kelvin", "kicad-skill")


def metrics(record, case, arm, model):
    if any(record[k] != v for k, v in dict(arm=arm, model=model, model_requested=model,
                                          family=case["family"], seed=case["seed"], variant="sealed").items()):
        raise ValueError(f"Unmatched record for {case['id']} {arm}")
    tokens = record["tokens"]
    turns = record["turns_usage"]
    if not turns or tokens["total"] != sum(tokens[k] for k in ("input", "output", "cache_read", "cache_write")):
        raise ValueError("Missing or inconsistent token counts")
    return {
        "pass": record["grade"]["pass"], "strict": record["grade"]["clean_strict"],
        "stop": record["stop"], "cost_estimated": record["cost_estimated"],
        "responses": len(turns), "calls": record["tool_calls"]["total"], "errors": record["errors"],
        "usd": record["cost_usd"], "seconds": record["wall_s"], **tokens,
        "non_cache_read": tokens["total"] - tokens["cache_read"],
        "peak_input": max(sum(turn[k] for k in ("input", "cache_write", "cache_read")) for turn in turns),
    }


def score(root):
    lock = (root / "plan.lock.json").read_bytes()
    plan = json.loads(lock)
    cases = plan["cases"]
    if not cases or len({case["seed"] for case in cases}) != len(cases):
        raise ValueError("Missing or repeated tasks")
    pairs = []
    for case in cases:
        if set(case["order"]) != set(ARMS) or len(case["order"]) != 2:
            raise ValueError("Unexpected arm order")
        pair = {k:case[k] for k in ("id", "family", "order")}
        for arm in ARMS:
            results = root / "runs" / f"{case['id']}-{arm}" / "results" / arm
            record, = results.glob("*/run.json")
            pair[arm] = metrics(json.loads(record.read_bytes()), case, arm, plan["model"])
        kelvin, kicad = (pair[arm] for arm in ARMS)
        pair["token_ratio"] = round(kelvin["total"] / kicad["total"], 4)
        pair["quarter_with_pass"] = kelvin["strict"] and kicad["strict"] and 4 * kelvin["total"] <= kicad["total"]
        pairs.append(pair)
    totals = {}
    for arm in ARMS:
        rows = [p[arm] for p in pairs]
        totals[arm] = {k: round(sum(r[k] for r in rows), 6) for k in rows[0] if k not in ("stop", "peak_input")}
        totals[arm]["peak_input"] = max(r["peak_input"] for r in rows)
    return dict(plan_sha256=hashlib.sha256(lock).hexdigest(), model=plan["model"], pairs=pairs, totals=totals,
                median_ratio=statistics.median(p["token_ratio"] for p in pairs),
                quarter_with_pass=sum(p["quarter_with_pass"] for p in pairs))


if __name__ == "__main__":
    print(json.dumps(score(Path(sys.argv[1])), indent=2))
