"""Shared helpers for the round-2 Opus probes: isolated MCP sessions, an independent KiCad check, and a token model.

No model runs here. Each journey is a scripted agent with a fixed policy, so a forced extra call shows as a row.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "opus-journeys"))
from harness import Log, Mcp, copy_demo, isolated_env, shell  # noqa: E402

ORACLE = [os.environ.get("JOURNEY_XTASK", "xtask"), "journey-oracle"]


def fresh(out, name):
    root = Path(out) / name
    root.mkdir(parents=True)
    (root / "work").mkdir()
    return root, isolated_env(root), Log(name)


def field(text, name):
    found = re.search(rf"^{re.escape(name)}: (.*)$", text, re.M)
    return found.group(1).strip() if found else None


STOCK = os.environ.get("JOURNEY_STOCK", "/Applications/KiCad/KiCad.app/Contents/SharedSupport")


def oracle_env(env):
    """KiCad CLI gets its own config home with the stock library tables, so library warnings mean real library problems."""
    home = Path(env["HOME"]) / "kicad-oracle"
    tables = home / "10.0"
    tables.mkdir(parents=True, exist_ok=True)
    for name in ("sym-lib-table", "fp-lib-table"):
        if not (tables / name).exists():
            (tables / name).write_text((Path(STOCK) / "template" / name).read_text())
    oracle = dict({**os.environ, **env}, KELVIN_KICAD_CONFIG=str(home), KICAD_CONFIG_HOME=str(home), KICAD_CACHE_HOME=str(Path(env["HOME"]) / "kicad-oracle-cache"),
                  KICAD10_SYMBOL_DIR=f"{STOCK}/symbols", KICAD10_FOOTPRINT_DIR=f"{STOCK}/footprints", KICAD10_3DMODEL_DIR=f"{STOCK}/3dmodels",
                  KICAD10_TEMPLATE_DIR=f"{STOCK}/template")
    return oracle


def kicad_check(env, project_dir, stem):
    """Independent oracle: KiCad's own KiCad CLI DRC (with parity and refill) and ERC on the saved files, isolated settings."""
    out = {}
    env = oracle_env(env)
    pcb, sch = Path(project_dir) / f"{stem}.kicad_pcb", Path(project_dir) / f"{stem}.kicad_sch"
    scratch = Path(tempfile.mkdtemp(prefix="checks-", dir=env["TMPDIR"]))
    if pcb.exists():
        report = scratch / f"{stem}-drc.json"
        run = subprocess.run([*ORACLE, "drc", str(pcb), str(report)],
                             cwd=project_dir, env=env, capture_output=True, text=True, timeout=600)
        if run.returncode == 0 and report.exists():
            data = json.loads(report.read_text())
            sev = lambda rows: {s: sum(1 for r in rows if r.get("severity") == s) for s in ("error", "warning")}
            out["drc"] = sev(data.get("violations", []))
            out["drc_rules"] = sorted({r.get("type") for r in data.get("violations", [])})
            out["unconnected"] = len(data.get("unconnected_items", []))
            out["parity"] = len(data.get("schematic_parity", []))
        else:
            out["drc_error"] = (run.stdout + run.stderr)[-400:]
    if sch.exists():
        report = scratch / f"{stem}-erc.json"
        run = subprocess.run([*ORACLE, "erc", str(sch), str(report)],
                             cwd=project_dir, env=env, capture_output=True, text=True, timeout=600)
        if run.returncode == 0 and report.exists():
            data = json.loads(report.read_text())
            rows = [v for sheet in data.get("sheets", []) for v in sheet.get("violations", [])]
            out["erc"] = {s: sum(1 for r in rows if r.get("severity") == s) for s in ("error", "warning")}
            out["erc_rules"] = sorted({r.get("type") for r in rows})
        else:
            out["erc_error"] = (run.stdout + run.stderr)[-400:]
    return out


# Token model. B values come from metered first responses (docs/progress/agent-paths-1215.md):
# Kelvin 11,965 and KiCad 9,201 tokens on 15 Dec, when Kelvin's MCP startup text was 6,532 B.
# BYTES_PER_TOKEN is an assumption for TOON, JS and JSON text; vary it to see the sensitivity.
KICAD_BASE = 9201
KELVIN_BASE_1215 = 11965
MCP_BYTES_1215 = 6532
BYTES_PER_TOKEN = 3.0
OUT_PER_RESPONSE = 600
SKILL_BYTES = 3000


def kelvin_base(mcp_bytes, bpt=BYTES_PER_TOKEN):
    return KELVIN_BASE_1215 - (MCP_BYTES_1215 - mcp_bytes) / bpt


def session_tokens(turns, base, skill_bytes=SKILL_BYTES, loads_skill=True, bpt=BYTES_PER_TOKEN, out=OUT_PER_RESPONSE):
    """turns: list of responses, each a list of (request_bytes, reply_bytes, image_tokens) for the calls it made.
    A skill load adds one response; the final answer adds one more. Every response rereads the whole context."""
    responses = ([[(40, skill_bytes, 0)]] if loads_skill else []) + list(turns) + [[]]
    context, total, rows = base, 0, []
    for calls in responses:
        total += context + out
        rows.append(context)
        context += out + sum(req / bpt + reply / bpt + img for req, reply, img in calls)
    return dict(responses=len(responses), tokens=round(total), first=round(rows[0]), last=round(rows[-1]))
