"""Supplement the locked audit for trials that hit the time limit without a provider receipt."""
import argparse
from collections import Counter
import json
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "sweeps")]
import audit_pairs as frozen
from audit_pairs import ARMS, check, fingerprint, hashed, read, tree
from score import score

FIELDS = dict(input="input_tokens", output="output_tokens",
              cache_read="cache_read_input_tokens", cache_write="cache_creation_input_tokens")


def partial(rows, record, limit):
    check(record["exit"] == f"stopped at the time limit of {limit} s", "not a time limit")
    check(record["wall_s"] >= limit and record["cost_estimated"] and record["stop"] is None,
          "incorrect termination or meter")
    check(not any(r["type"] == "result" for r in rows), "receipt available, run the original audit")
    messages, calls = {}, Counter()
    for row in rows:
        if row["type"] != "assistant":
            continue
        msg = row["message"]
        check(msg["id"], "missing message id")
        usage = {k: msg["usage"][f] for k, f in FIELDS.items()}
        check(all(isinstance(v, int) and v >= 0 for v in usage.values()), "bad partial usage")
        messages.setdefault(msg["id"], usage)
        calls.update(c["name"] for c in msg["content"] if c["type"] == "tool_use")
    check(messages and list(messages.values()) == record["turns_usage"], "partial turn amounts")
    check(len(messages) == record["model_responses"], "partial turn count")
    errors = sum(bool(c.get("is_error")) for r in rows if r["type"] == "user"
                 for c in r["message"]["content"] if isinstance(c, dict) and c["type"] == "tool_result")
    check(errors == record["errors"], "partial error count")
    check(calls == record["tool_calls"]["by_tool"] and sum(calls.values()) == record["tool_calls"]["total"],
          "partial tool calls")
    counts = {key: sum(m[key] for m in messages.values()) for key in FIELDS}
    check(all(record["tokens"][k] == v for k, v in counts.items())
          and sum(counts.values()) == record["tokens"]["total"], "partial token amounts")
    return dict(observed=sum(counts.values()), responses=len(messages), calls=sum(calls.values()))


def compare(pairs):
    eligible = [p for p in pairs if all(p[arm]["strict"] for arm in ARMS)]
    complete = [p for p in eligible if not any(p[arm]["cost_estimated"] for arm in ARMS)]
    def ratio(rows):
        k, c = (sum(p[arm]["total"] for p in rows) for arm in ARMS)
        return round(k/c, 5) if c else None
    def win(p):
        k, c = (p[arm]["total"] for arm in ARMS)
        return k < c
    return dict(pairs=len(pairs), strict=[sum(p[arm]["strict"] for p in pairs) for arm in ARMS],
                recorded_ratio=ratio(pairs), matched_strict=len(eligible),
                matched_recorded_wins=sum(map(win, eligible)),
                matched_recorded_at_quarter=sum(p["quarter_with_pass"] for p in eligible),
                matched_with_receipts=len(complete), matched_receipt_wins=sum(map(win, complete)),
                matched_receipt_ties=sum(p[ARMS[0]]["total"] == p[ARMS[1]]["total"] for p in complete),
                matched_receipt_ratio=ratio(complete),
                matched_receipt_median=median(p["token_ratio"] for p in complete) if complete else None,
                matched_receipt_at_quarter=sum(p["quarter_with_pass"] for p in complete))


def audit(root, exclude, scorecard):
    lock = root / "plan.lock.json"
    plan, earlier, scores = read(lock), read(exclude), read(scorecard)
    check(scores == score(root), "scorecard disagrees with locked scorer")
    check(tree(root/"specs") == plan["pins"]["specs"], "specs changed")
    check(earlier["records"] == plan["excluded_records"] and earlier["reserved"] == plan["excluded_sealed"],
          "wrong exclusion set")
    seen, seeds = set(earlier["seen"]), set(earlier["used"])
    evidence, introductions, limits = {}, {}, {}
    first, totals = Counter(), {arm: Counter() for arm in ARMS}
    cases = plan["cases"]
    labels = {case["id"]+"-"+arm for case in cases for arm in ARMS}
    check(len(labels) == 2*len(cases) and labels == set(plan["checks"]) == {d.name for d in (root/"runs").iterdir()},
          "unmatched trials")
    check({d.name for d in (root/"specs").iterdir()} == {c["id"] for c in cases}, "extra inputs")
    for case in cases:
        family, suffixes = case["family"], set()
        first[family,case["order"][0]] += 1
        spec = read(root/"specs"/case["id"]/"spec.json")
        key = fingerprint([spec["family"], spec["expect"]])
        check(key not in seen and case["seed"] not in seeds, "repeated case")
        seen.add(key)
        seeds.add(case["seed"])
        for arm in ARMS:
            label = case["id"]+"-"+arm
            try:
                intro, common, values, evidence[label] = frozen.auditable(root,plan,case,spec,arm)
            except ValueError as error:
                if str(error) != "missing or duplicate provider completion":
                    raise
                path = root/"runs"/label
                name = f'{family}-sealed-{case["seed"]}'
                log = path/"private"/arm/name/"transcript.jsonl"
                run = path/arm/name/"run.json"
                record = read(run)
                limits[label] = partial([json.loads(line) for line in log.read_bytes().splitlines() if line],
                                        record, plan["timeout_seconds"])
                evidence[label] = [hashed(log),hashed(run)]
                prompt = (run.parent/"prompt.txt").read_text()
                intro, _, common = prompt[len(spec["prompt"].strip()):].strip().partition("KiCad's stock libraries")
            else:
                totals[arm].update(values)
            check(introductions.setdefault(arm,intro) == intro, "unexpected introduction")
            suffixes.add(common)
        check(len(suffixes) == 1, "different prompt suffixes")
    check(sum(n for (f,a),n in first.items() if a == ARMS[0])*2 == len(cases), "unbalanced first agent")
    if len(cases) == 16:
        check(all(first[f,ARMS[0]] == first[f,ARMS[1]] for f,_ in first), "unbalanced first agent by family")
    return dict(plan_sha256=hashed(lock), prior_sha256=hashed(exclude), record_set_sha256=fingerprint(evidence),
                original_trials=len(labels), provider_receipts=len(labels)-len(limits), timed_out_without_receipt=limits,
                receipt_totals=totals, order=list(ARMS), all_trials=compare(scores["pairs"]),
                families={f:compare([p for p in scores["pairs"] if p["family"] == f]) for f in sorted({f for f,_ in first})})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ["root","exclude","scorecard"]:
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    print(json.dumps(audit(args.root,args.exclude,args.scorecard),indent=2))
