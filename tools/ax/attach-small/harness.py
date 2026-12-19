#!/usr/bin/env python3
"""Small baseline harness: Codex (gpt-6.3-astra, high) lays out buck/start, with (A) Kelvin MCP or (B) plain KiCad.

usage: run.sh A|B     env CAP_SECONDS (default 1200), MODEL (default gpt-6.3-astra), KELVIN_BIN, APPROVE_MODE (default approve: Codex runs
with approval_policy never and blocks every MCP tool it cannot call safely; auto leaves it to the tool annotations)
"""
import os, sys, shutil, subprocess, threading, time, json, re, signal

HOME = os.path.expanduser("~")
BENCH = os.path.join(HOME, "kelvin-bench")
SMALL = os.path.join(BENCH, "small")
KIT = os.path.join(BENCH, "repo", "buck", "start")
KELVIN = os.environ.get("KELVIN_BIN", "/Applications/Kelvin.app/Contents/MacOS/kelvin")
CAP = int(os.environ.get("CAP_SECONDS", "1200"))
MODEL = os.environ.get("MODEL", "gpt-6.3-astra")

PROMPT = ("Read TASK.md in this folder and do the task it describes. Nobody will answer questions: "
          "decide for yourself and stop when the board is finished.")

KELVIN_BULLET = (
    "- Kelvin 0.2.0 (an agent-native PCB design tool that reads and writes KiCad boards) is available two ways: as MCP\n"
    "  tools (the MCP server `kelvin` is already registered) and as the `kelvin` command line at\n"
    "  `/Applications/Kelvin.app/Contents/MacOS/kelvin` (`kelvin --help`). Use `kicad-cli` (above) to check the board.\n"
)


EXPLICIT = (
    "- Use the Kelvin MCP tools for this job: placement, routing, pours, checks and the save. Do not write pcbnew\n"
    "  scripts or edit the board file by hand.\n"
)

AUTOHINT = (
    "- Kelvin places and routes for you. `board.autoplace_selected` arranges chosen parts; `board.autoroute` (MCP) or\n"
    "  `kelvin pcb autoroute buck.kicad_pcb` routes every open connection. Place the critical parts, autoroute, then fix\n"
    "  what is left. Do not type tracks and vias by hand.\n"
)

def ps_tree(root):
    out = subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,time="], capture_output=True, text=True).stdout
    rows, kids = {}, {}
    for line in out.splitlines():
        p = line.split()
        if len(p) < 4:
            continue
        pid, ppid, rss = int(p[0]), int(p[1]), int(p[2])
        rows[pid] = (ppid, rss, cpu_secs(p[3]))
        kids.setdefault(ppid, []).append(pid)
    tree, stack = [], [root]
    while stack:
        x = stack.pop()
        if x in rows:
            tree.append(x)
        stack.extend(kids.get(x, []))
    return tree, rows


def cpu_secs(s):
    parts = s.split(":")
    t = 0.0
    for q in parts:
        t = t * 60 + float(q)
    return t


def kill_tree(root):
    tree, _ = ps_tree(root)
    for sig in (signal.SIGTERM, signal.SIGKILL):
        for pid in tree:
            try:
                os.kill(pid, sig)
            except ProcessLookupError:
                pass
        time.sleep(3)


def main():
    which = sys.argv[1].upper()
    assert which in ("A", "B", "C", "D")
    kelvin = which in ("A", "C", "D")
    base = os.path.join(SMALL, which)
    if os.path.exists(base):
        os.rename(base, base + ".old-" + time.strftime("%Y%m%d-%H%M%S"))
    work = os.path.join(base, "work")
    os.makedirs(base)
    shutil.copytree(KIT, work)
    codex_home = os.path.join(base, "codex-home")
    kh = os.path.join(base, "kicad-home")
    os.makedirs(codex_home)
    os.makedirs(os.path.join(kh, "config"))
    os.makedirs(os.path.join(kh, "cache"))
    shutil.copy(os.path.join(HOME, ".codex", "auth.json"), os.path.join(codex_home, "auth.json"))
    os.chmod(os.path.join(codex_home, "auth.json"), 0o600)
    with open(os.path.join(codex_home, "config.toml"), "w") as f:
        f.write('approval_policy = "never"\nsandbox_mode = "workspace-write"\n\n'
                '[sandbox_workspace_write]\nwritable_roots = ["%s"]\nnetwork_access = false\n\n'
                '[shell_environment_policy]\ninherit = "all"\n' % kh)

    tp = os.path.join(work, "TASK.md")
    task = open(tp).read().replace("(10.0.5)", "(10.0.7)")
    if kelvin:
        marker = "- KiCad's own check:"
        assert marker in task
        task = task.replace(marker, KELVIN_BULLET + (EXPLICIT if which in ("C", "D") else "") + (AUTOHINT if which == "D" else "") + marker)
    open(tp, "w").write(task)

    env = dict(os.environ)
    env.update(CODEX_HOME=codex_home, KICAD_CONFIG_HOME=os.path.join(kh, "config"),
               KICAD_CACHE_HOME=os.path.join(kh, "cache"))
    if kelvin:
        subprocess.run(["codex", "mcp", "add", "kelvin", "--env", "KICAD_CONFIG_HOME=" + env["KICAD_CONFIG_HOME"],
                        "--env", "KICAD_CACHE_HOME=" + env["KICAD_CACHE_HOME"], "--", KELVIN, "mcp"],
                       env=env, check=True, capture_output=True)
        mode = os.environ.get("APPROVE_MODE", "approve")
        config = os.path.join(codex_home, "config.toml")
        text = open(config).read()
        assert "[mcp_servers.kelvin]\n" in text
        if mode != "auto":
            open(config, "w").write(text.replace("[mcp_servers.kelvin]\n", '[mcp_servers.kelvin]\ndefault_tools_approval_mode = "%s"\n' % mode, 1))

    cmd = ["/usr/bin/time", "-l", "-o", os.path.join(base, "time.txt"),
           "codex", "exec", "--json", "--skip-git-repo-check", "-m", MODEL,
           "-c", "model_reasoning_effort=high", PROMPT]
    t0 = time.time()
    proc = subprocess.Popen(cmd, cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=open(os.path.join(base, "stderr.txt"), "w"), text=True)
    json.dump({"pid": proc.pid, "start": t0, "cmd": cmd, "cap": CAP}, open(os.path.join(base, "meta.json"), "w"))

    tl = open(os.path.join(base, "transcript.jsonl"), "w")
    tt = open(os.path.join(base, "times.tsv"), "w")

    def reader():
        n = 0
        for line in proc.stdout:
            n += 1
            tl.write(line)
            tl.flush()
            tt.write("%d\t%.2f\n" % (n, time.time() - t0))
            tt.flush()

    th = threading.Thread(target=reader, daemon=True)
    th.start()

    cpu_last = {}
    peak_rss, peak_n, peak_cpu_live = 0, 0, 0.0
    samples = open(os.path.join(base, "samples.csv"), "w")
    samples.write("t,nprocs,rss_kb_sum,cpu_live_sum\n")
    capped = False
    while proc.poll() is None:
        tree, rows = ps_tree(proc.pid)
        rss = sum(rows[p][1] for p in tree)
        live = sum(rows[p][2] for p in tree)
        for p in tree:
            cpu_last[p] = max(cpu_last.get(p, 0.0), rows[p][2])
        peak_rss, peak_n, peak_cpu_live = max(peak_rss, rss), max(peak_n, len(tree)), max(peak_cpu_live, live)
        samples.write("%.0f,%d,%d,%.2f\n" % (time.time() - t0, len(tree), rss, live))
        samples.flush()
        if time.time() - t0 > CAP:
            capped = True
            kill_tree(proc.pid)
            break
        time.sleep(1)
    proc.wait()
    th.join(timeout=5)
    wall = time.time() - t0
    tl.close()
    tt.close()
    json.dump({"which": which, "wall_s": wall, "capped": capped, "exit": proc.returncode,
               "peak_rss_kb_tree": peak_rss, "peak_procs": peak_n,
               "cpu_sampled_sum_s": sum(cpu_last.values()), "cpu_peak_live_s": peak_cpu_live},
              open(os.path.join(base, "harness.json"), "w"), indent=1)

    subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "analyze.py"), which], env=dict(env, KELVIN_SMALL=SMALL))


if __name__ == "__main__":
    main()
