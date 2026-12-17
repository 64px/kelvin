#!/usr/bin/env python3
"""Offline context and cost accounting for benchmark `run.json` records and scripted MCP traffic."""
import argparse
import json
import math
import sys
from pathlib import Path

PARTS = {"input": "input", "cache_creation": "cache_write", "cache_read": "cache_read", "output": "output"}
METRICS = (*PARTS, "total", "cost_usd", "tool_calls")


def traffic(calls):
    """Byte accounting for one conversation, in call order: each call re-reads every earlier request and reply.

    These are wire or text bytes chosen by the caller, not tokens or money.
    """
    repeated_requests = repeated_replies = requests = replies = largest = 0
    for index, call in enumerate(calls):
        sizes = [call.get(key) if isinstance(call, dict) else None for key in ("request_bytes", "reply_bytes")]
        if not all(_count(size) for size in sizes):
            raise ValueError(f"call {index}: request_bytes and reply_bytes must be non-negative integers")
        repeated_requests += requests
        repeated_replies += replies
        requests += sizes[0]
        replies += sizes[1]
        largest = max(largest, sizes[1])
    new, repeated = requests + replies, repeated_requests + repeated_replies
    return {
        "calls": len(calls), "request_bytes": requests, "reply_bytes": replies, "new_bytes": new,
        "repeated_request_bytes": repeated_requests, "repeated_reply_bytes": repeated_replies,
        "repeated_bytes": repeated, "cumulative_bytes": new + repeated,
        "final_context_bytes": new, "largest_reply_bytes": largest,
        "estimated": {"method": "bytes/4, not observed", "cumulative_tokens": (new + repeated) // 4},
    }


def _count(value):
    return type(value) is int and value >= 0


def parse_run(record):
    """One `run.json` written by `cargo xtask bench-ax` or `bench-agent`, reduced to its usage.

    `tokens` is already the session total. `turns_usage` is its per-response breakdown and is never added to it.
    """
    if not isinstance(record, dict) or not isinstance(record.get("arm"), str):
        raise ValueError("not a run record: no arm")
    family = record.get("family")
    if family is None:
        family, task, number = "bench-ax", f"task-{record.get('task')}", record.get("task")
    else:
        task, number = f"{record.get('variant')}-{record.get('seed')}", record.get("seed")
    if not _count(number) or not isinstance(family, str):
        raise ValueError("no task number or seed")
    issues = []
    tokens = record.get("tokens") if isinstance(record.get("tokens"), dict) else {}
    values = {name: tokens.get(key) if _count(tokens.get(key)) else None for name, key in PARTS.items()}
    known = all(value is not None for value in values.values())
    values["total"] = sum(values.values()) if known else None
    if not known:
        issues.append("incomplete token counts")
    elif tokens.get("total") != values["total"]:
        issues.append("token total does not equal the sum of its parts")
    cost = record.get("cost_usd")
    values["cost_usd"] = cost if type(cost) in (int, float) and math.isfinite(cost) and cost > 0 else None
    if values["cost_usd"] is None:
        issues.append("missing or zero cost")
    calls = record.get("tool_calls") if isinstance(record.get("tool_calls"), dict) else {}
    values["tool_calls"] = calls.get("total") if _count(calls.get("total")) else None
    by_tool = calls.get("by_tool") if isinstance(calls.get("by_tool"), dict) else None
    if by_tool is not None and sum(by_tool.values()) != values["tool_calls"]:
        issues.append("tool calls by name do not add up to the total")
    turns = record.get("turns_usage") or []
    for name, key in PARTS.items():
        if known and sum(turn.get(key) or 0 for turn in turns) > values[name]:
            issues.append(f"per-response {name} exceeds the session total")
    estimated = record.get("cost_estimated") is not False
    if estimated:
        issues.append("usage estimated: the run has no final result record")
    if record.get("setup_error") or record.get("stop") == "attach_error":
        issues.append("setup or attach error")
    grade = record.get("grade") if isinstance(record.get("grade"), dict) else {}
    return {
        "family": family, "task": task, "tool": record["arm"], "repeat": record.get("repeat", 0),
        "values": values, "by_tool": by_tool, "issues": issues, "estimated": estimated,
        "passed": grade.get("pass"), "model": record.get("model"), "claude_code": record.get("claude_code"),
        "peak_context_tokens": max(
            (sum(turn.get(key) or 0 for key in ("input", "cache_write", "cache_read")) for turn in turns), default=None),
        "tool_result_bytes": record.get("tool_result_bytes"),
        "identity": json.dumps([record.get(key) for key in
                                ("started_unix", "tokens", "cost_usd", "tool_calls", "turns_usage", "model")],
                               sort_keys=True),
    }


def load(paths):
    """Reads every `run.json` under the paths. Returns (unique runs, unreadable files, duplicates skipped)."""
    files = []
    unreadable = []
    for path in map(Path, paths):
        found = sorted(path.rglob("run.json")) if path.is_dir() else [path]
        if not found:
            unreadable.append(f"{path}: no run.json found")
        files.extend(found)
    runs, seen, duplicates = [], {}, 0
    for file in files:
        try:
            run = parse_run(json.loads(file.read_text(encoding="utf-8")))
        except (OSError, ValueError, TypeError, AttributeError) as error:
            unreadable.append(f"{file}: {error}")
            continue
        key = (run["family"], run["task"], run["tool"], run["repeat"], run["identity"])
        if key in seen:
            duplicates += 1
            if seen[key]["passed"] != run["passed"]:
                seen[key]["passed"] = None
            continue
        seen[key] = run
        runs.append(run)
    return runs, unreadable, duplicates


def _sum(runs, name):
    values = [run["values"][name] for run in runs]
    return None if None in values else round(sum(values), 6)


def aggregate(runs):
    """Totals per family, task and tool. A total is None when any of its runs does not know that number."""
    groups = {}
    for run in runs:
        groups.setdefault((run["family"], run["task"], run["tool"]), []).append(run)
    out = []
    for (family, task, tool), members in sorted(groups.items()):
        by_name = {}
        for run in members:
            for name, count in (run["by_tool"] or {}).items():
                by_name[name] = by_name.get(name, 0) + count
        peaks = [run["peak_context_tokens"] for run in members]
        sizes = [run["tool_result_bytes"] for run in members]
        totals = {name: _sum(members, name) for name in METRICS}
        out.append({
            "family": family, "task": task, "tool": tool, "runs": len(members),
            "passed": sum(run["passed"] is True for run in members),
            "graded": sum(run["passed"] is not None for run in members),
            "estimated_runs": sum(run["estimated"] for run in members),
            "tokens": {name: totals[name] for name in (*PARTS, "total")},
            "cost_usd": totals["cost_usd"], "tool_calls": totals["tool_calls"],
            "calls_by_name": None if any(run["by_tool"] is None for run in members) else by_name,
            "peak_context_tokens": None if None in peaks else max(peaks),
            "tool_result_bytes": sum(sizes) if all(map(_count, sizes)) else None,
            "issues": sorted({issue for run in members for issue in run["issues"]}),
        })
    return out


def _ratios(base, candidate):
    out = {}
    for name in METRICS:
        before, after = _sum(base, name), _sum(candidate, name)
        out[name] = {"baseline": before, "candidate": after,
                     "ratio": after / before if before and after is not None else None}
    return out


def compare(runs, baseline, candidate, unreadable=()):
    """Paired ratios, candidate over baseline. One bad pair withholds its task's figures and the overall ones."""
    if baseline == candidate:
        raise ValueError("choose two different tools")
    jobs = {}
    for run in runs:
        if run["tool"] in (baseline, candidate):
            job = jobs.setdefault((run["family"], run["task"]), {})
            job.setdefault((run["repeat"], run["tool"]), []).append(run)
    tasks, matched = [], {baseline: [], candidate: []}
    for (family, task), slots in sorted(jobs.items()):
        reasons = []
        pairs = {baseline: [], candidate: []}
        for repeat in sorted({repeat for repeat, _ in slots}):
            pair = [slots.get((repeat, tool), []) for tool in (baseline, candidate)]
            for tool, found in zip((baseline, candidate), pair):
                if len(found) != 1:
                    reasons.append(f"repeat {repeat}: {len(found)} {tool} runs, need exactly 1")
                reasons += [f"repeat {repeat} {tool}: {issue}" for run in found for issue in run["issues"]]
                pairs[tool] += found
            if all(len(found) == 1 for found in pair):
                for field in ("model", "claude_code"):
                    first, second = pair[0][0][field], pair[1][0][field]
                    if first is None or first != second:
                        reasons.append(f"repeat {repeat}: {field} differs or is unknown ({first} / {second})")
        entry = {"family": family, "task": task, "comparable": not reasons, "reasons": reasons}
        if not reasons:
            entry["metrics"] = _ratios(pairs[baseline], pairs[candidate])
            for tool in matched:
                matched[tool] += pairs[tool]
        tasks.append(entry)
    blocked = [f"unreadable record: {item}" for item in unreadable]
    if not tasks:
        blocked.append("no runs for these tools")
    rejected = sum(not entry["comparable"] for entry in tasks)
    if rejected:
        blocked.append(f"{rejected} of {len(tasks)} tasks rejected")
    overall = {"comparable": not blocked, "reasons": blocked}
    if not blocked:
        overall["metrics"] = _ratios(matched[baseline], matched[candidate])
        overall["passed"] = {tool: sum(run["passed"] is True for run in found) for tool, found in matched.items()}
        overall["graded"] = {tool: sum(run["passed"] is not None for run in found) for tool, found in matched.items()}
    return {"baseline": baseline, "candidate": candidate, "tasks": tasks, "overall": overall}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="+", help="run.json files or folders to search for them")
    parser.add_argument("--baseline")
    parser.add_argument("--candidate")
    options = parser.parse_args(argv)
    if bool(options.baseline) != bool(options.candidate):
        parser.error("--baseline and --candidate go together")
    runs, unreadable, duplicates = load(options.paths)
    report = {"groups": aggregate(runs), "duplicates_skipped": duplicates, "unreadable": unreadable}
    if options.baseline:
        report["comparison"] = compare(runs, options.baseline, options.candidate, unreadable)
    json.dump(report, sys.stdout, indent=2)
    print()
    if options.baseline:
        return 0 if report["comparison"]["overall"]["comparable"] else 2
    return 2 if unreadable else 0


if __name__ == "__main__":
    sys.exit(main())
