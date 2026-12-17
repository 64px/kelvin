"""Shared helpers for the round-3 Opus probes. Reuses the round-2 harness: isolated settings, KiCad oracle through xtask, token model."""
import json
import os
from pathlib import Path
import re
import shutil
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "round2" / "opus"))
from r2 import Mcp, copy_demo, field, fresh, kicad_check, session_tokens, kelvin_base, KICAD_BASE  # noqa: E402,F401


def holds(text):
    return re.findall(r"^\s*(?:- )?no: (\S+)", text, re.M)


def nexts(text):
    return re.findall(r'^\s+"((?:render|do|search|open) [^"]*)"', text, re.M)


def row(step, reply):
    return dict(step=step, bytes=len(reply.text.encode()), error=reply.error, persisted="persisted: true" in reply.text,
                holds=holds(reply.text), next=nexts(reply.text)[:3], seconds=round(reply.seconds, 1), image_tokens=reply.image_tokens())


def demo(root, name):
    return copy_demo(name, Path(root) / "work" / name)


def dump(out, name, data):
    Path(out).mkdir(parents=True, exist_ok=True)
    (Path(out) / name).write_text(json.dumps(data, indent=1))


def kicad_detail(env, project_dir, stem):
    """KiCad DRC (refill, parity) with the description of every unconnected item and per-rule counts."""
    import subprocess, tempfile
    from r2 import ORACLE, oracle_env
    env = oracle_env(env)
    scratch = Path(tempfile.mkdtemp(prefix="detail-", dir=env["TMPDIR"]))
    report = scratch / f"{stem}-drc.json"
    run = subprocess.run([*ORACLE, "drc", str(Path(project_dir) / f"{stem}.kicad_pcb"), str(report)], cwd=project_dir, env=env, capture_output=True, text=True, timeout=600)
    if run.returncode != 0 or not report.exists():
        return dict(error=(run.stdout + run.stderr)[-400:])
    data = json.loads(report.read_text())
    counts = {}
    for v in data.get("violations", []):
        counts[v["type"]] = counts.get(v["type"], 0) + 1
    return dict(rules=counts, unconnected=[[i.get("description") for i in u.get("items", [])] for u in data.get("unconnected_items", [])])
