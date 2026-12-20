#!/usr/bin/env python3
"""Summarise one finished run: python3 analyze.py A|B  -> <A|B>/summary.json and <A|B>/judge.txt"""
import json, os, re, shutil, subprocess, sys

SMALL = os.environ.get("KELVIN_SMALL") or os.path.dirname(os.path.abspath(__file__))
which = sys.argv[1].upper()
base = os.path.join(SMALL, which)
work = os.path.join(base, "work")

P_IN, P_CACHED, P_OUT = 8.0, 0.40, 40.0

lines = [json.loads(l) for l in open(os.path.join(base, "transcript.jsonl")) if l.strip()]
times = {}
for l in open(os.path.join(base, "times.tsv")):
    n, t = l.split("\t")
    times[int(n)] = float(t)

usage = {"input": 0, "cached": 0, "output": 0, "reasoning": 0}
for j in lines:
    if j.get("type") == "turn.completed":
        u = j.get("usage", {})
        usage["input"] += u.get("input_tokens", 0)
        usage["cached"] += u.get("cached_input_tokens", 0)
        usage["output"] += u.get("output_tokens", 0)
        usage["reasoning"] += u.get("reasoning_output_tokens", 0)
uncached = usage["input"] - usage["cached"]
cost = (uncached * P_IN + usage["cached"] * P_CACHED + usage["output"] * P_OUT) / 1e6

mcp_calls, shell_calls = {}, 0
steps = []
started = {}
for n, j in enumerate(lines, 1):
    it = j.get("item") or {}
    iid = it.get("id")
    if j.get("type") == "item.started":
        started[iid] = n
    if j.get("type") != "item.completed":
        continue
    typ = it.get("type")
    s = started.get(iid)
    steps.append({"line": n, "start_line": s, "type": typ, "t_done": times.get(n),
                  "dur": (times.get(n, 0) - times.get(s, 0)) if s else 0, "item": it})
    if typ and "mcp" in typ:
        key = "%s.%s" % (it.get("server"), it.get("tool"))
        mcp_calls[key] = mcp_calls.get(key, 0) + 1
    if typ == "command_execution":
        shell_calls += 1

KELVIN_CLI = re.compile(r"(?:^|[\s/;&|])kelvin\s+(?:ax|do|fab|sim|pcb|plugin|mcp|check|render|search|open)\b")
kelvin_cli_calls = sum(1 for s in steps if s["item"].get("type") == "command_execution" and KELVIN_CLI.search(s["item"].get("command", "")))

PCB_WRITE = re.compile(r"SaveBoard|PCB_TRACK|PCB_VIA|ZONE\(|\.Add\(|SetPosition|SetOrientation|\.Move\(|\(segment|\(via")
own_router_pat = re.compile(r"astar|a\*|dijkstra|\blee\b|maze|autoroute|router|lattice|grid_route|route_net|\bheap", re.I)

pcbnew_calls, geom_calls, geom_detail = 0, 0, []
for s in steps:
    it = s["item"]
    if it.get("type") != "command_execution":
        continue
    cmd = it.get("command", "")
    body = cmd
    for m in re.findall(r"[\w./-]+\.(?:py|cpp|c|sh)\b", cmd):
        p = os.path.join(work, m)
        if os.path.isfile(p) and "judge/" not in m:
            body += "\n" + open(p, errors="ignore").read()
    uses_pcbnew = "pcbnew" in body or ".layout/python" in cmd
    writes = bool(PCB_WRITE.search(body)) or bool(re.search(r"sed -i[^\n]*kicad_pcb", cmd))
    if uses_pcbnew:
        pcbnew_calls += 1
    if (uses_pcbnew and writes) or re.search(r"sed -i[^\n]*kicad_pcb", cmd):
        geom_calls += 1
        geom_detail.append(s["line"])

own_files = []
for root, _, files in os.walk(work):
    if "/judge" in root or "/.git" in root or root.endswith(".pretty"):
        continue
    for f in files:
        if f.endswith((".py", ".cpp", ".c", ".rs", ".js", ".sh")) or f in ("python",):
            p = os.path.join(root, f)
            txt = open(p, errors="ignore").read()
            own_files.append({"path": os.path.relpath(p, work), "lines": txt.count("\n") + 1,
                              "pcbnew": "pcbnew" in txt, "router_words": len(own_router_pat.findall(txt))})

heredoc_files = []
for s_ in steps:
    it = s_["item"]
    if it.get("type") == "command_execution":
        for mm_ in re.finditer(r"cat > (\S+) <<'?(\w+)'?\n(.*?)\n\2\b", it.get("command", ""), re.S):
            body = mm_.group(3)
            heredoc_files.append({"line": s_["line"], "path": mm_.group(1), "lines": body.count("\n") + 1,
                                  "pcbnew": "pcbnew" in body, "router_words": len(own_router_pat.findall(body))})

tm = open(os.path.join(base, "time.txt")).read() if os.path.exists(os.path.join(base, "time.txt")) else ""
m = re.search(r"([\d.]+)\s+real\s+([\d.]+)\s+user\s+([\d.]+)\s+sys", tm)
cpu_time_l = (float(m.group(2)) + float(m.group(3))) if m else None
m = re.search(r"(\d+)\s+maximum resident set size", tm)
maxrss_single = int(m.group(1)) / 1e6 if m else None

h = json.load(open(os.path.join(base, "harness.json")))

jdir = os.path.join(base, "judge-copy")
shutil.rmtree(jdir, ignore_errors=True)
shutil.copytree(work, jdir, ignore=shutil.ignore_patterns(".layout", ".git"))
jout = ""
for cmd in (["python3", "judge/referee.py", "--kicad", "buck.kicad_pcb", "--finished"],
            ["python3", "judge/same_rules_drc.py", "--kicad", "buck.kicad_pcb"]):
    try:
        r = subprocess.run(cmd, cwd=jdir, capture_output=True, text=True, timeout=300)
        jout += "$ " + " ".join(cmd) + "\n" + r.stdout + r.stderr + "\n"
    except subprocess.TimeoutExpired:
        jout += "$ " + " ".join(cmd) + "\nTIMEOUT\n"
open(os.path.join(base, "judge.txt"), "w").write(jout)

outside = len(re.findall(r"is not inside the outline", jout))
mm = re.search(r"TOTAL: (\d+) violations \+ (\d+) unconnected", jout)
tr = re.search(r"copper drawn: (\d+) tracks, (\d+) vias, (\d+) zones", jout)
summary = {
    "which": which, "wall_s": h["wall_s"], "capped": h["capped"], "exit": h["exit"],
    "tokens": usage, "uncached_input": uncached, "cost_usd": cost,
    "peak_rss_tree_mb": h["peak_rss_kb_tree"] / 1024, "peak_procs": h["peak_procs"],
    "cpu_s_time_l": cpu_time_l, "cpu_s_sampled": h["cpu_sampled_sum_s"], "max_rss_single_mb": maxrss_single,
    "mcp_calls": mcp_calls, "mcp_total": sum(mcp_calls.values()), "kelvin_cli_calls": kelvin_cli_calls, "shell_calls": shell_calls,
    "kelvin_audit": ("n/a" if which != "A" else "FAIL: zero Kelvin calls" if not sum(mcp_calls.values()) and not kelvin_cli_calls else "ok: %d MCP + %d CLI Kelvin calls" % (sum(mcp_calls.values()), kelvin_cli_calls)),
    "pcbnew_calls": pcbnew_calls, "geometry_write_calls": geom_calls, "geometry_write_lines": geom_detail,
    "own_files": own_files, "heredoc_files": heredoc_files,
    "referee_pass": jout.split("$ python3 judge/same_rules_drc")[0].rstrip().splitlines()[-1].strip() == "PASS" if jout.strip() else False,
    "parts_outside_outline": outside, "drc_violations": int(mm.group(1)) if mm else None,
    "unconnected": int(mm.group(2)) if mm else None,
    "tracks": int(tr.group(1)) if tr else None, "vias": int(tr.group(2)) if tr else None,
    "zones": int(tr.group(3)) if tr else None,
    "report_md": os.path.exists(os.path.join(work, "REPORT.md")),
}
json.dump(summary, open(os.path.join(base, "summary.json"), "w"), indent=1)

top = sorted(steps, key=lambda s: -s["dur"])[:12]
with open(os.path.join(base, "slow_steps.txt"), "w") as f:
    for s in top:
        f.write("line %s dur %.0fs t=%.0f %s %s\n" % (s["line"], s["dur"], s["t_done"] or 0, s["item"].get("type"),
                (s["item"].get("command") or s["item"].get("tool") or "")[:160].replace("\n", " ")))
    prev = 0.0
    gaps = []
    for j_n, j in enumerate(lines, 1):
        t = times.get(j_n, 0)
        if j.get("type") == "item.started":
            gaps.append((t - prev, j_n))
        if j.get("type") in ("item.completed",) and (j.get("item") or {}).get("type") == "command_execution" or \
                (j.get("type") == "item.completed" and "mcp" in ((j.get("item") or {}).get("type") or "")):
            prev = t
    f.write("\nlongest model gaps (s before an action started, line):\n")
    for g, n in sorted(gaps, reverse=True)[:10]:
        f.write("  %.0fs before line %d\n" % (g, n))
print(json.dumps(summary, indent=1))
if which == "A":
    print("KELVIN AUDIT", summary["kelvin_audit"])
    sys.exit(0 if summary["kelvin_audit"].startswith("ok") else 3)
