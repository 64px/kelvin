"""Reconcile a complete isolated comparison to its lock and provider records without printing task data."""
import argparse
from collections import Counter
from hashlib import sha256
import json
import math
from pathlib import Path
from statistics import median

ARMS = ("kelvin", "kicad-skill")
PROVIDER = dict(input="inputTokens", output="outputTokens", cache_read="cacheReadInputTokens", cache_write="cacheCreationInputTokens")
COMMON = {"mcp__trial__" + tool for tool in ("Bash", "Read", "Write", "Edit", "Skill")}
KELVIN = {"mcp__kelvin__" + tool for tool in ("open", "do", "render", "search")}


def check(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def hashed(path):
    return sha256(path.read_bytes()).hexdigest()


def fingerprint(data):
    return sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()


def tree(folder):
    check(folder.is_dir() and not folder.is_symlink(), "expected a sealed directory")
    members = {}
    for file in folder.rglob("*"):
        check(not file.is_symlink(), "link in sealed inputs")
        if file.is_file():
            members[file.relative_to(folder).as_posix()] = hashed(file)
    return fingerprint(members)


def meter(rows, record):
    check(rows[0]["type"] == "system" and rows[0]["model"] == record["model"], "provider model")
    check(rows[0]["permissionMode"] == "dontAsk", "unexpected permission mode")
    check(set(rows[0]["tools"]) == COMMON | (KELVIN if record["arm"] == "kelvin" else set()), "capability mismatch")
    check(rows[-1]["type"] == "result" and sum(r["type"] == "result" for r in rows) == 1, "missing or duplicate provider completion")
    receipt = rows[-1]
    check(receipt["subtype"] == record["stop"] and receipt["is_error"] == record["is_error"], "stop reason")
    check(receipt["subtype"] in ("success", "error_max_budget_usd"), "abnormal stop")
    usage = receipt["modelUsage"]
    check(record["model"] in usage and all(v.get("costBasis") == "list" for v in usage.values()), "missing main model or unexpected cost basis")
    measured = {k: sum(u[f] for u in usage.values()) for k, f in PROVIDER.items()}
    check(measured == {k: record["tokens"][k] for k in PROVIDER}, "provider categories")
    check(sum(measured.values()) == record["tokens"]["total"], "provider sum")
    check(abs(sum(row["costUSD"] for row in usage.values()) - receipt["total_cost_usd"]) < 1e-6, "model price mismatch")
    check(not record["cost_estimated"] and abs(receipt["total_cost_usd"] - record["cost_usd"]) <= 0.00005001, "provider-reported list cost")
    replies = [r["message"] for r in rows if r["type"] == "assistant"]
    check(len({m["id"] for m in replies}) == record["model_responses"] == len(record["turns_usage"]), "response count")
    uses = Counter(b["name"] for m in replies for b in m["content"] if b["type"] == "tool_use")
    check(uses == record["tool_calls"]["by_tool"] and sum(uses.values()) == record["tool_calls"]["total"], "tool count")
    errors = sum(bool(b.get("is_error")) for r in rows if r["type"] == "user"
                 for b in r["message"]["content"] if isinstance(b, dict))
    check(errors == record["errors"], "error count")
    check(record["wall_s"] + 0.1 >= receipt["duration_ms"] / 1000, "wall time shorter than provider duration")
    return {**measured, "total": sum(measured.values()), "main_model": sum(usage[record["model"]][k] for k in PROVIDER.values()),
            "responses": len({m["id"] for m in replies}), "calls": sum(uses.values()), "tool_errors": errors,
            "permission_denials": len(receipt.get("permission_denials", [])), "provider_list_usd": receipt["total_cost_usd"],
            "strict": int(record["grade"]["clean_strict"]), "pass": int(record["grade"]["pass"])}


def auditable(root, plan, case, spec, arm):
    label = case["id"] + "-" + arm
    name = f'{case["family"]}-sealed-{case["seed"]}'
    path = root / "runs" / label
    folder = path / arm / name
    spec_dir = root / "specs" / case["id"]
    job = read(folder / "job.json")
    check(all(job[k] == spec[k] for k in ("prompt", "name", "family", "expect")), "brief or answer changed")
    check(job["seed"] == case["seed"] and job["family"] == case["family"], "case identity")
    check(tree(folder / "seed") == tree(spec_dir / "input"), "initial files differ")
    if (spec_dir / "baseline").exists():
        check(tree(folder / "baseline") == tree(spec_dir / "baseline"), "private reference differs")
    prompt = (folder / "prompt.txt").read_text()
    check(prompt.startswith(spec["prompt"].strip()), "task prefix")
    tail = prompt[len(spec["prompt"].strip()):].strip()
    intro, sep, common = tail.partition("KiCad's stock libraries")
    check(sep and intro.startswith("Your tools: ") and "Your tool guide is installed as a project skill." in common, "declared tools")
    check([tree(folder / "client/.claude/skills"), hashed(folder / "prompt.txt"),
           fingerprint(read(folder / "mcp.json")["mcpServers"])] == plan["checks"][label], "frozen guidance")
    transcript = path / "private" / arm / name / "transcript.jsonl"
    rows = [json.loads(line) for line in transcript.read_bytes().splitlines() if line]
    record = read(path / "results" / arm / name / "run.json")
    check(record == read(folder / "run.json"), "stored grade or usage was replaced")
    check(record["arm"] == arm and record["family"] == case["family"] and record["seed"] == case["seed"]
          and record["model"] == record["model_requested"] == plan["model"] and record["variant"] == "sealed", "run identity")
    return intro, common, meter(rows, record), [hashed(transcript), hashed(folder / "run.json")]


def audit(root, exclude, output=None):
    lock = root / "plan.lock.json"
    plan, prior = read(lock), read(exclude)
    check(tree(root / "specs") == plan["pins"]["specs"], "task lock")
    check(prior["records"] == plan["excluded_records"] and prior["reserved"] == plan["excluded_sealed"], "exclusion inventory")
    cases = plan["cases"]
    labels = {case["id"] + "-" + arm for case in cases for arm in ARMS}
    check(len(labels) == 2 * len(cases) > 0 and set(plan["checks"]) == labels, "lock labels")
    check({p.name for p in (root / "runs").iterdir()} == labels, "missing or extra trial")
    check({p.name for p in (root / "specs").iterdir()} == {c["id"] for c in cases}, "missing or extra spec")
    seeds, identities = set(prior["used"]), set(prior["seen"])
    hosts = {}
    totals = {arm: Counter() for arm in ARMS}
    evidence = {}
    wins, ties, eligible, passes = 0, 0, [], 0
    order = Counter()
    by_family = Counter()
    for case in cases:
        check(sorted(case["order"]) == sorted(ARMS), "arm identity")
        order[case["order"][0]] += 1
        by_family[case["family"], case["order"][0]] += 1
        spec = read(root / "specs" / case["id"] / "spec.json")
        identity = fingerprint([spec["family"], spec["expect"]])
        check(identity not in identities and case["seed"] not in seeds, "repeated seed or grading expectation")
        identities.add(identity)
        seeds.add(case["seed"])
        pair, tails = {}, set()
        for arm in ARMS:
            label = case["id"] + "-" + arm
            try:
                intro, common, metrics, evidence[label] = auditable(root, plan, case, spec, arm)
            except (KeyError, ValueError, IndexError, FileNotFoundError) as err:
                raise ValueError(f"{label}: {err}") from err
            check(hosts.setdefault(arm, intro) == intro, "arm introduction changed between tasks")
            tails.add(common)
            pair[arm] = metrics
            totals[arm].update(metrics)
        check(len(tails) == 1, "prompt after tool introduction differs")
        k, c = (pair[arm] for arm in ARMS)
        if k["strict"] and c["strict"]:
            passes += 1
            wins += int(k["total"] < c["total"])
            ties += int(k["total"] == c["total"])
            eligible.append(k["total"] / c["total"])
    check(order[ARMS[0]] == order[ARMS[1]], "unbalanced arm order")
    if len(cases) == 16:
        check(all(by_family[f, ARMS[0]] == by_family[f, ARMS[1]] for f, _ in by_family), "family order")
    if output:
        scores = read(output)
        check(scores["plan_sha256"] == hashed(lock) and scores["model"] == plan["model"], "scorecard lock")
        check([p["id"] for p in scores["pairs"]] == [c["id"] for c in cases], "scorecard case order")
        sums = {arm: Counter() for arm in ARMS}
        ratios = []
        for c, pair in zip(cases, scores["pairs"]):
            check(pair["order"] == c["order"] and pair["family"] == c["family"], "scorecard allocation")
            for arm in ARMS:
                result, = (root / "runs" / (c["id"]+"-"+arm) / "results" / arm).glob("*/run.json")
                original = read(result)
                row = pair[arm]
                peak = max(t["input"] + t["cache_write"] + t["cache_read"] for t in original["turns_usage"])
                tokens = original["tokens"]
                expected = {**tokens, "calls": original["tool_calls"]["total"], "responses": original["model_responses"],
                            "strict": original["grade"]["clean_strict"], "pass": original["grade"]["pass"],
                            "usd": original["cost_usd"], "seconds": original["wall_s"], "errors": original["errors"],
                            "cost_estimated": original["cost_estimated"], "stop": original["stop"], "peak_input": peak,
                            "non_cache_read": tokens["input"] + tokens["cache_write"] + tokens["output"]}
                check(expected == row, "published pair differs from run")
                for key, value in expected.items():
                    if key == "peak_input":
                        sums[arm][key] = max(sums[arm][key], value)
                    elif key != "stop":
                        sums[arm][key] += value
            k, c = (pair[arm] for arm in ARMS)
            ratios.append(round(k["total"] / c["total"], 4))
            check(pair["token_ratio"] == ratios[-1], "pair ratio")
            check(pair["quarter_with_pass"] == (k["strict"] and c["strict"] and k["total"] * 4 <= c["total"]), "pair target")
        computed = {arm: {key: round(value, 6) for key, value in counts.items()} for arm, counts in sums.items()}
        check(scores["totals"] == computed, "scorecard aggregate")
        check(scores["median_ratio"] == median(ratios), "scorecard median")
        check(scores["quarter_with_pass"] == sum(t <= 0.25 for t in eligible), "scorecard target")
    n = passes - ties
    tail = sum(math.comb(n, j) for j in range(0, min(wins, n-wins) + 1)) / (2 ** n)
    return {"plan_sha256": hashed(lock), "record_set_sha256": fingerprint(evidence), "prior_sha256": hashed(exclude),
            "original_trials": len(evidence), "first_in_pair": order, "totals": totals,
            "strict_matches": passes, "strict_token_wins": wins, "ties": ties,
            "strict_at_quarter": sum(t <= 0.25 for t in eligible),
            "descriptive_two_sided_sign_p": min(1, round(tail * 2, 6))}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("exclude", type=Path)
    parser.add_argument("--scorecard", type=Path)
    args = parser.parse_args()
    print(json.dumps(audit(args.root, args.exclude, args.scorecard), indent=2))
