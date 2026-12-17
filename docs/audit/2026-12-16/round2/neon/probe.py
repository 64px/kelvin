#!/usr/bin/env python3
"""Independent Round-2 audit probe for Kelvin (Gemini 4 Neon).

Runs offline against a compiled `kelvin` binary in isolated scratch and config
directories. Produces:
  - findings.json       (reproducibility checks, Round-1 reconciliation, negative controls)
  - measurements.json   (surface byte budgets, 7-family live measurements, token model,
                         and a strictly separated in-flight search baseline)

Usage:
  python3 -I docs/audit/2026-12-16/round2/neon/probe.py \
      /Users/hridyaagrawal/kelvin-build/tmp-tokens16/first-checked \
      docs/audit/2026-12-16/round2/neon
"""
import csv
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
DEFAULT_STOCK = "/Applications/KiCad/KiCad.app/Contents/SharedSupport"


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def copy_rw(src: Path, dst: Path) -> None:
    shutil.copytree(src, dst)
    for p in [dst, *dst.rglob("*")]:
        try:
            mode = p.stat().st_mode
            p.chmod(mode | stat.S_IWUSR | (stat.S_IXUSR if p.is_dir() else 0))
        except OSError:
            pass


def isolated_env(root: Path, stock: str | None) -> dict[str, str]:
    env = os.environ.copy()
    for key, sub in [
        ("HOME", "home"),
        ("TMPDIR", "tmp"),
        ("KELVIN_CONFIG_HOME", "cfg"),
        ("KICAD_CONFIG_HOME", "kcfg"),
        ("KICAD_CACHE_HOME", "kcache"),
    ]:
        d = root / sub
        d.mkdir(parents=True, exist_ok=True)
        env[key] = str(d)
    env["KELVIN_OFFLINE"] = "1"
    env["KELVIN_REF"] = os.environ.get("KELVIN_REF", str(Path.home() / "kelvin-ref"))
    if stock is None:
        env.pop("KICAD_STOCK_DATA_HOME", None)
    else:
        env["KICAD_STOCK_DATA_HOME"] = stock
    env.pop("KELVIN_BINARY", None)
    return env


def run_cli(exe: Path, args: list[str], env: dict[str, str], cwd: Path, timeout: int = 60) -> dict:
    t0 = time.monotonic()
    r = subprocess.run(
        [str(exe), *args],
        cwd=str(cwd),
        env=env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )
    return {
        "rc": r.returncode,
        "sec": round(time.monotonic() - t0, 3),
        "stdout_bytes": len(r.stdout.encode()),
        "stderr_bytes": len(r.stderr.encode()),
        "stdout": r.stdout,
        "stderr": r.stderr,
    }


class Mcp:
    def __init__(self, exe: Path, cwd: Path, env: dict[str, str], flags: tuple[str, ...] = ()):
        self.p = subprocess.Popen(
            [str(exe), "mcp", *flags],
            cwd=str(cwd),
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        self.n = 0
        self.init_res = self.req(
            "initialize",
            {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "neon-r2-probe", "version": "1"},
            },
        )
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        self.p.stdin.flush()
        self.tools_res = self.req("tools/list", {})

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def req(self, method: str, params: dict) -> dict:
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise RuntimeError("MCP EOF: " + self.p.stderr.read())
            msg = json.loads(line)
            if msg.get("id") == self.n:
                return msg

    def call(self, tool: str, **args) -> dict:
        t0 = time.monotonic()
        res = self.req("tools/call", {"name": tool, "arguments": args})
        dt = round(time.monotonic() - t0, 3)
        if "error" in res:
            txt = json.dumps(res["error"])
            return {"error": True, "rpc_error": True, "text": txt, "bytes": len(txt.encode()), "imgs": [], "sec": dt}
        r = res.get("result", {})
        texts, imgs = [], []
        for c in r.get("content", []):
            if c.get("type") == "text":
                texts.append(c["text"])
            elif c.get("type") == "image":
                imgs.append(len(c.get("data", "")))
        text = "\n".join(texts)
        return {"error": bool(r.get("isError")), "rpc_error": False, "text": text, "bytes": len(text.encode()), "imgs": imgs, "sec": dt}

    def close(self) -> None:
        try:
            if self.p.stdin:
                self.p.stdin.close()
            self.p.wait(5)
        except Exception:
            self.p.kill()


def parse_search_names(text: str) -> list[str]:
    names = []
    for line in text.splitlines():
        m = re.match(r"^results\[\d+\]:\s*(.*)$", line)
        if m:
            try:
                items = json.loads("[" + m.group(1) + "]")
            except json.JSONDecodeError:
                items = next(csv.reader([m.group(1)]))
            for item in items:
                nm = re.match(r"^([a-zA-Z0-9_.-]+(?:\s+[a-zA-Z0-9_.-]+)?(?=\s*[\(\[]))|^([a-zA-Z0-9_.-]+)", str(item).strip())
                if nm:
                    names.append(nm.group(1) or nm.group(2))
    return names


LAMP_SPEC_TEMPLATE = """const spec = {
  parts: [
    {ref:"J1", symbol:"Connector_Generic:Conn_01x04", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"},
    {ref:"U1", symbol:"Regulator_Linear:AMS1117-3.3", footprint:"Package_TO_SOT_SMD:SOT-223-3_TabPin2"},
    {ref:"C1", pick:"cap 10uF 0805"}, {ref:"C2", pick:"cap 10uF 0805"},
    {ref:"R1", pick:"res 1k 0603"}, {ref:"D1", pick:"led 0603"},
    {ref:"R2", pick:"res 10k 0603"}, {ref:"SW1", symbol:"Switch:SW_Push", footprint:"Button_Switch_SMD:SW_Push_1TS009xxxx-xxxx-xxxx_6x6x5mm"}],
  rails: ["+5V", "+3V3", "GND"],
  nets: {"+5V":["J1.1","U1.3","C1.1"], "+3V3":["U1.2","C2.1","R1.1","R2.1","J1.2"], "LED_A":["R1.2","D1.A"],
         "BTN":["R2.2","SW1.1","J1.3"], "GND":["J1.4","U1.1","C1.2","C2.2","D1.K","SW1.2"]},
  board: {place:"auto", size_mm:[40,30]__HOLES__}__FINISH__};
return kelvin.build(spec);"""


def probe_surfaces(exe: Path, root: Path, env: dict[str, str]) -> dict:
    s_out = {}
    with Mcp(exe, root, env) as m:
        inst = m.init_res["result"].get("instructions", "")
        tools = m.tools_res["result"]["tools"]
        s_out["mcp_compact"] = {
            "instructions_bytes": len(inst.encode()),
            "tools_list_bytes": len(json.dumps(m.tools_res["result"]).encode()),
            "total_startup_bytes": len(inst.encode()) + len(json.dumps(m.tools_res["result"]).encode()),
            "tool_names": [t["name"] for t in tools],
            "annotations": {t["name"]: t.get("annotations", {}) for t in tools},
        }
    env_legacy = {**env, "KELVIN_MCP_TOOLS": "legacy"}
    with Mcp(exe, root, env_legacy) as m:
        inst = m.init_res["result"].get("instructions", "")
        tools = m.tools_res["result"]["tools"]
        s_out["mcp_legacy"] = {
            "instructions_bytes": len(inst.encode()),
            "tools_list_bytes": len(json.dumps(m.tools_res["result"]).encode()),
            "tool_count": len(tools),
            "tool_names": [t["name"] for t in tools],
        }
    with Mcp(exe, root, env, flags=("--full-tools",)) as m:
        all_tools = []
        cursor = None
        pages = 0
        total_bytes = 0
        first_page_bytes = 0
        while True:
            res = m.req("tools/list", {"cursor": cursor} if cursor else {})["result"]
            pages += 1
            b = len(json.dumps(res).encode())
            if pages == 1:
                first_page_bytes = b
            total_bytes += b
            all_tools.extend(res.get("tools", []))
            cursor = res.get("nextCursor")
            if not cursor:
                break
        names = {t["name"] for t in all_tools}
        long_ops = sorted(
            [(t["name"], len(t.get("description", ""))) for t in all_tools if len(t.get("description", "")) > 700],
            key=lambda x: -x[1],
        )
        s_out["mcp_full_tools"] = {
            "tool_count": len(all_tools),
            "pages": pages,
            "first_page_bytes": first_page_bytes,
            "all_pages_bytes": total_bytes,
            "has_do": "do" in names,
            "has_job_run": "job_run" in names or "job.run" in names,
            "k_op_long_over_700": len(long_ops),
            "top5_longest": long_ops[:5],
        }

    # Skill install footprint (isolated under HOME/.factory/skills/kelvin)
    sk = run_cli(exe, ["ax", "setup", "--install", "droid"], env, root)
    skill_dir = Path(env["HOME"]) / ".factory/skills/kelvin"
    skill_files = {}
    if skill_dir.exists():
        for p in sorted(skill_dir.rglob("*")):
            if p.is_file():
                skill_files[str(p.relative_to(skill_dir))] = p.stat().st_size
    s_out["skill_install"] = {
        "rc": sk["rc"],
        "file_count": len(skill_files),
        "total_bytes": sum(skill_files.values()),
        "top_files": sorted(skill_files.items(), key=lambda x: -x[1])[:8],
    }

    # Parallel read-only MCP call rejection test (-32000 a call is in progress)
    with Mcp(exe, root, env) as m:
        m.n += 1
        id1 = m.n
        m.n += 1
        id2 = m.n
        m.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": id1, "method": "tools/call", "params": {"name": "search", "arguments": {"query": "autoroute", "limit": 3}}}) + "\n")
        m.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": id2, "method": "tools/call", "params": {"name": "search", "arguments": {"query": "pour", "limit": 3}}}) + "\n")
        m.p.stdin.flush()
        msgs = [json.loads(m.p.stdout.readline()), json.loads(m.p.stdout.readline())]
        by_id = {msg.get("id"): msg for msg in msgs}
        s_out["mcp_parallel_readonly_search"] = {
            "second_call_rejected": "error" in by_id.get(id2, {}),
            "second_call_error": by_id.get(id2, {}).get("error"),
        }

    # CLI help & --attach= flag parsing
    mcp_help = run_cli(exe, ["mcp", "--help"], env, root)
    attach_eq = run_cli(exe, ["mcp", "--attach=49999"], env, root)
    s_out["cli_mcp_flags"] = {
        "help_mentions_full_tools": "--full-tools" in (mcp_help["stdout"] + mcp_help["stderr"]),
        "attach_eq_rc": attach_eq["rc"],
        "attach_eq_stderr": attach_eq["stderr"].strip()[:240],
    }
    return s_out


def probe_findings(exe: Path, root: Path, env: dict[str, str], demos: Path, stock: str) -> tuple[dict, dict, dict]:
    findings = {}
    families = {}
    negatives = {}

    # ------------------------------------------------------------------
    # R2-01: Setup + zone.fill clearance catch-22 (disk-settings deadlock)
    # ------------------------------------------------------------------
    w1 = root / "r2_01_zone_deadlock"
    w1.mkdir()
    with Mcp(exe, w1, env) as s:
        create_code = """const spec = {
  parts: [
    {ref:"J1", symbol:"Connector_Generic:Conn_01x02", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical"},
    {ref:"J2", symbol:"Connector_Generic:Conn_01x02", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical"}],
  rails: ["+5V", "GND"],
  nets: {"+5V":["J1.1","J2.1"], "GND":["J1.2","J2.2"]},
  board: {place:"auto", size_mm:[30,20]},
  finish: {pour: {net:"GND", layers:["F.Cu"]}}};
return kelvin.build(spec);"""
        b1 = s.call("do", path="z.kicad_pro", create=True, save=True, code=create_code)
        gnd_before = s.call("do", code='return {gnd_tracks: kelvin.find({kind:"track", net:"GND"}).matches, zones: kelvin.find({kind:"zone"}).matches}')
        mid = s.call("do", save=True, setup={"constraints": {"min_clearance_mm": 0.50}})
        tight = s.call("do", save=True, setup={"constraints": {"min_clearance_mm": 0.80}})
        refill = s.call("do", save=True, code='kelvin.apply("zone.fill", {}); return "refilled"')
    m_tight = re.search(r"clearance: (\d+) more", tight["text"])
    m_refill = re.search(r"clearance: (\d+) more", refill["text"])
    findings["R2-01_zone_setup_deadlock"] = {
        "reproduces": ("persisted: true" in b1["text"])
        and ("persisted: true" in mid["text"] and "z.kicad_pcb" not in mid["text"])
        and ("persisted: false" in tight["text"] and "zones: as_filled" in tight["text"])
        and ("changes: none" in refill["text"] and "persisted: false" in refill["text"]),
        "evidence": {
            "initial_persisted": "persisted: true" in b1["text"],
            "gnd_tracks_before_pour": gnd_before["text"].strip(),
            "mid_050_persisted_without_refill": "persisted: true" in mid["text"] and "z.kicad_pcb" not in mid["text"],
            "tight_080_zones_tag": "as_filled" if "zones: as_filled" in tight["text"] else "other",
            "tight_080_clearance_more": int(m_tight.group(1)) if m_tight else None,
            "tight_080_has_rules_changed": "no: rules_changed" in tight["text"],
            "refill_changes_none": "changes: none" in refill["text"],
            "refill_still_blocked": "persisted: false" in refill["text"],
            "refill_clearance_more": int(m_refill.group(1)) if m_refill else None,
        },
    }

    # ------------------------------------------------------------------
    # R2-02: kelvin.build({..., finish}) defects & Design family baseline
    # ------------------------------------------------------------------
    for tag, holes, finish in [
        ("design_no_holes", "", ", finish: true"),
        ("design_with_pour", "", ', finish: {pour: {net:"GND", layers:["F.Cu"]}}'),
        ("design_with_holes", ", holes: 2", ", finish: true"),
        ("design_plain_no_finish", ", holes: 2", ""),
    ]:
        wd = root / tag
        wd.mkdir()
        with Mcp(exe, wd, env) as s:
            r1 = s.call(
                "do",
                path="lamp.kicad_pro",
                create=True,
                save=(tag != "design_plain_no_finish"),
                code=LAMP_SPEC_TEMPLATE.replace("__HOLES__", holes).replace("__FINISH__", finish),
            )
            calls = [
                {
                    "bytes": r1["bytes"],
                    "sec": r1["sec"],
                    "imgs": r1["imgs"],
                    "persisted": "persisted: true" in r1["text"],
                    "blocked": "blocked: true" in r1["text"],
                }
            ]
            rid = re.search(r"rule_id: (\S+)", r1["text"])
            if tag == "design_with_holes" and "persisted: false" in r1["text"] and rid:
                r2 = s.call("do", save=True, expected_rules=rid.group(1))
                calls.append({"bytes": r2["bytes"], "sec": r2["sec"], "imgs": r2["imgs"], "persisted": "persisted: true" in r2["text"]})
            gnd_cnt = s.call("do", code='return {gnd_tracks: kelvin.find({kind:"track", net:"GND"}).matches, zones: kelvin.find({kind:"zone"}).matches}')
            silk_cnt = None
            if tag == "design_plain_no_finish":
                sk_r = s.call("do", code="return kelvin.drc().violations.filter(v=>v.rule==='silk_overlap').length")
                silk_cnt = sk_r["text"].strip()
            families[tag] = {
                "calls": calls,
                "total_bytes": sum(c["bytes"] for c in calls),
                "total_sec": round(sum(c["sec"] for c in calls), 3),
                "gnd_and_zones": gnd_cnt["text"].strip(),
                "r1_has_stale_save_next": 'do {save: true}' in r1["text"],
                "r1_has_rules_changed": "rules_changed" in r1["text"],
                "silk_overlap_plain": silk_cnt,
            }

    # Incremental build({finish}) explicit shove:false check
    wi = root / "r2_02_inc_shove"
    copy_rw(root / "design_no_holes", wi)
    with Mcp(exe, wi, env) as s:
        inc = s.call(
            "do",
            path="lamp.kicad_pro",
            code='return kelvin.build({parts:[{ref:"R99", pick:"res 10k 0603"}], nets:{"+3V3":["R99.1"], "GND":["R99.2"]}, board:{place:"auto"}, finish:true});',
        )
    findings["R2-02_build_finish_defects"] = {
        "reproduces": ("gnd_tracks: 0" not in families["design_with_pour"]["gnd_and_zones"])
        and families["design_no_holes"]["r1_has_stale_save_next"]
        and families["design_with_holes"]["r1_has_rules_changed"]
        and ("shove: false" in inc["text"]),
        "evidence": {
            "pour_routes_gnd_tracks_first": families["design_with_pour"]["gnd_and_zones"],
            "persisted_true_still_emits_save_next": families["design_no_holes"]["r1_has_stale_save_next"],
            "holes_blocks_one_call_build_save": families["design_with_holes"]["r1_has_rules_changed"],
            "incremental_finish_sets_shove_false": "shove: false" in inc["text"],
            "plain_build_silk_overlaps": families["design_plain_no_finish"]["silk_overlap_plain"],
        },
    }

    # ------------------------------------------------------------------
    # R2-03: In-script kelvin.drc() contradicts auto-refill + raw zone UUID
    # ------------------------------------------------------------------
    w3 = root / "r2_03_drc_vs_refill"
    copy_rw(demos / "pic_programmer", w3)
    with Mcp(exe, w3, env) as s:
        r3 = s.call(
            "do",
            path="pic_programmer.kicad_pro",
            code="""kelvin.apply("item.move", {ids: ["R1"], dx: mm(1)});
const d = kelvin.drc();
return {in_script_errors: d.errors, zones: d.coverage?.zones};""",
        )
    m_in = re.search(r"in_script_errors: (\d+)", r3["text"])
    m_ver = re.search(r"errors\[2\]: (\d+),(\d+)", r3["text"])
    has_uuid = bool(re.search(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12} \(GND\)", r3["text"]))
    findings["R2-03_in_script_drc_vs_refill"] = {
        "reproduces": bool(m_in and m_ver and int(m_in.group(1)) > int(m_ver.group(2)) and has_uuid),
        "evidence": {
            "in_script_drc_errors": int(m_in.group(1)) if m_in else None,
            "in_script_zones_tag": "as_filled" if "zones: as_filled" in r3["text"] else "other",
            "verify_drc_errors_after_refill": int(m_ver.group(2)) if m_ver else None,
            "changed_prints_raw_zone_uuid": has_uuid,
        },
    }

    # ------------------------------------------------------------------
    # R2-04: Setup schema traps, guide JS mismatch, wrapper bloat, case collision
    # ------------------------------------------------------------------
    w4 = root / "r2_04_setup"
    copy_rw(demos / "pic_programmer", w4)
    with Mcp(exe, w4, env) as s:
        bad_key = s.call("do", path="pic_programmer.kicad_pro", save=True, setup={"constraints": {"min_track_width_mm": 0.2}})
        good_tiny = s.call("do", save=True, setup={"title_block": {"revision": "R2"}})
        # Reopen fresh copy for guide JS & netclass case collision
    w4b = root / "r2_04_setup_b"
    copy_rw(demos / "pic_programmer", w4b)
    with Mcp(exe, w4b, env) as s:
        guide_js = s.call(
            "do",
            path="pic_programmer.kicad_pro",
            save=True,
            code='kelvin.setup({title_block: {title: "Amplifier"}, net_classes: {classes: [{name: "Rail5V", track_mm: 0.5}]}}); return "Setup applied in memory";',
        )
        rid = re.search(r"rule_id: (\S+)", guide_js["text"])
        chk_with_rules = s.call("do", save=True, checkpoint="cp1", expected_rules=rid.group(1)) if rid else {"text": "", "error": False}
    w4c = root / "r2_04_setup_case"
    copy_rw(demos / "pic_programmer", w4c)
    with Mcp(exe, w4c, env) as s:
        case_err = s.call("do", path="pic_programmer.kicad_pro", save=True, setup={"net_classes": {"classes": [{"name": "Power", "track_mm": 0.5}]}})
    findings["R2-04_setup_and_approval_traps"] = {
        "reproduces": ("did you mean min_track_width?" in bad_key["text"])
        and ("persisted: false" in guide_js["text"] and "rules_changed" in guide_js["text"])
        and chk_with_rules["error"]
        and ("detail_bytes:" in good_tiny["text"])
        and ("POWER" not in case_err["text"] and "__kelvinSetupBrief" in case_err["text"]),
        "evidence": {
            "min_track_width_mm_suggests_nm_key": "did you mean min_track_width?" in bad_key["text"],
            "bad_key_error_bytes": bad_key["bytes"],
            "tiny_setup_reply_bytes": good_tiny["bytes"],
            "tiny_setup_has_result_id_envelope": "result_id:" in good_tiny["text"] and "detail_bytes:" in good_tiny["text"],
            "guide_js_example_blocked_by_rules_changed": "persisted: false" in guide_js["text"] and "rules_changed" in guide_js["text"],
            "checkpoint_refused_with_expected_rules": chk_with_rules["error"],
            "case_collision_omits_existing_POWER": "POWER" not in case_err["text"],
            "case_collision_leaks_internal_helper": "__kelvinSetupBrief" in case_err["text"],
        },
    }
    families["setup"] = {
        "clean_do_setup_calls": 1,
        "clean_do_setup_bytes": good_tiny["bytes"],
        "clean_do_setup_sec": good_tiny["sec"],
        "wrong_key_penalty_bytes": bad_key["bytes"],
        "guide_js_blocked": "persisted: false" in guide_js["text"],
    }

    # ------------------------------------------------------------------
    # R2-05: Default deliver vs fab.check self-contradiction + STEP .kicad_prl
    # ------------------------------------------------------------------
    w5 = root / "r2_05_fab"
    copy_rw(root / "design_no_holes", w5)
    with Mcp(exe, w5, env) as s:
        d_kic = s.call("do", path="lamp.kicad_pro", save=True, deliver={"folder": "fab_kic"})
        c_kic = s.call("do", code='return kelvin.fab.check({folder:"fab_kic", compact:true})')
        d_jlc = s.call("do", save=True, deliver={"folder": "fab_jlc", "house": "jlcpcb"})
        c_jlc = s.call("do", code='return kelvin.fab.check({folder:"fab_jlc", compact:true})')
    w5s = root / "r2_05_step"
    copy_rw(demos / "pic_programmer", w5s)
    prl_before = (w5s / "pic_programmer.kicad_prl").exists()
    with Mcp(exe, w5s, env) as s:
        step_standalone = s.call(
            "do",
            path="pic_programmer.kicad_pro",
            plan=[{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/b.step", "pic_programmer.kicad_pcb"]}}],
        )
    prl_after = (w5s / "pic_programmer.kicad_prl").exists()
    findings["R2-05_deliver_vs_fabcheck_and_step_prl"] = {
        "reproduces": ("board_preflight: unchecked" in c_kic["text"])
        and ("board_preflight: passed" in c_jlc["text"])
        and (not prl_before and prl_after)
        and (str(w5s) in step_standalone["text"]),
        "evidence": {
            "default_kicad_deliver_preflight": "unchecked" if "board_preflight: unchecked" in c_kic["text"] else "other",
            "jlcpcb_deliver_preflight": "passed" if "board_preflight: passed" in c_jlc["text"] else "other",
            "step_standalone_bytes": step_standalone["bytes"],
            "step_standalone_abs_path_mentions": step_standalone["text"].count(str(w5s)),
            "step_created_side_effect_kicad_prl": (not prl_before and prl_after),
        },
    }
    families["fabcheck"] = {
        "kicad_deliver_bytes": d_kic["bytes"],
        "kicad_deliver_sec": d_kic["sec"],
        "kicad_check_bytes": c_kic["bytes"],
        "jlcpcb_deliver_bytes": d_jlc["bytes"],
        "jlcpcb_deliver_sec": d_jlc["sec"],
        "jlcpcb_check_bytes": c_jlc["bytes"],
    }

    # Negative control: tampered Gerber zip fails kelvin fab check (rc=5)
    m_pub = re.search(r"folder: (fab_jlc/\S+)", d_jlc["text"])
    pub_jlc = m_pub.group(1) if m_pub else None
    ok_cli = run_cli(exe, ["fab", "check", str(w5), str(w5 / pub_jlc)], env, w5) if pub_jlc else {"rc": -1}
    if pub_jlc:
        for z in sorted((w5 / pub_jlc).glob("*.zip")):
            z.write_bytes(b"TAMPERED")
            break
    bad_cli = run_cli(exe, ["fab", "check", str(w5), str(w5 / pub_jlc)], env, w5) if pub_jlc else {"rc": -1}
    negatives["nc_fab_tamper_fails"] = {
        "passed": ok_cli["rc"] == 0 and bad_cli["rc"] == 5 and "zip_differs" in bad_cli.get("stdout", ""),
        "ok_rc": ok_cli["rc"],
        "tampered_rc": bad_cli["rc"],
    }

    # ------------------------------------------------------------------
    # R2-06: Simulation surface splits & signal bloat
    # ------------------------------------------------------------------
    w6 = root / "r2_06_sim"
    copy_rw(demos / "simulation/sallen_key", w6)
    with Mcp(exe, w6, env) as s:
        sim_def = s.call("do", path="sallen_key.kicad_pro", code="return kelvin.sim.run({command:'.ac dec 20 10 100k', signals:['V(/lowpass)'], brief:true})")
    with Mcp(exe, w6, env, flags=("--level", "all")) as s:
        sim_all = s.call("do", path="sallen_key.kicad_pro", code="return kelvin.sim.run({command:'.ac dec 20 10 100k', signals:['V(/lowpass)'], brief:true})")
        sim_nocmd = s.call("do", code="return kelvin.sim.run({signals:['V(/lowpass)'], brief:true})")
    cli_nocmd = run_cli(exe, ["sch", "sim", "sallen_key.kicad_sch", "--signal", "V(/lowpass)", "--brief"], env, w6)
    cli_ok = run_cli(exe, ["sch", "sim", "sallen_key.kicad_sch", "--command", ".ac dec 20 10 100k", "--signal", "V(/lowpass) (gain)", "--brief"], env, w6)
    m_sig = re.search(r"signals\[(\d+)\]:", sim_all["text"])
    findings["R2-06_sim_surface_splits"] = {
        "reproduces": sim_def["error"]
        and ("kelvin sch sim" not in sim_def["text"])
        and (cli_nocmd["rc"] == 1)
        and ("ok: true" in sim_nocmd["text"] and "measurements: []" in sim_nocmd["text"])
        and bool(m_sig and int(m_sig.group(1)) >= 30),
        "evidence": {
            "mcp_default_refused_without_cli_hint": sim_def["error"] and "kelvin sch sim" not in sim_def["text"],
            "cli_without_command_rc": cli_nocmd["rc"],
            "cli_without_command_err": cli_nocmd["stderr"].splitlines()[0] if cli_nocmd["stderr"] else "",
            "mcp_all_without_command_silent_empty": "ok: true" in sim_nocmd["text"] and "measurements: []" in sim_nocmd["text"],
            "mcp_all_brief_bytes": sim_all["bytes"],
            "mcp_all_brief_unused_signals_count": int(m_sig.group(1)) if m_sig else 0,
            "cli_brief_bytes": cli_ok["stdout_bytes"],
            "cli_brief_sec": cli_ok["sec"],
        },
    }
    families["sim"] = {
        "mcp_default_blocked": sim_def["error"],
        "mcp_all_bytes": sim_all["bytes"],
        "mcp_all_sec": sim_all["sec"],
        "cli_brief_bytes": cli_ok["stdout_bytes"],
        "cli_brief_sec": cli_ok["sec"],
    }

    # Negative control: kelvin sim netlist refuses .include /etc/hosts with rc=3
    cir = w6 / "bad.cir"
    cir.write_text("bad\n.include /etc/hosts\nV1 in 0 AC 1\nR1 in out 1k\nC1 out 0 1u\n.ac dec 10 10 100k\n.end\n")
    sim_inc = run_cli(exe, ["sim", "netlist", str(cir), "--signal", "V(out)", "--brief"], env, w6)
    negatives["nc_sim_netlist_include_refused"] = {
        "passed": sim_inc["rc"] == 3 and ".include" in sim_inc["stderr"],
        "rc": sim_inc["rc"],
        "stderr": sim_inc["stderr"].strip()[:160],
    }

    # ------------------------------------------------------------------
    # R2-07: Vision, default picture, silent look drops, 3d side:"back" trap
    # ------------------------------------------------------------------
    w7 = root / "r2_07_vision"
    w7.mkdir()
    with Mcp(exe, w7, env) as s:
        lib_def = s.call(
            "do",
            path="lib.kicad_pro",
            create=True,
            save=True,
            look=True,
            code='return kelvin.lib.create({register:true,name:"OPA_SO8",reference:"U",package:{type:"soic",pins:8,pitch:1.27,body:[3.9,4.9],span:[5.8,6.2],lead_length:[0.4,1.27],lead_width:[0.31,0.51]},pin_type:"passive",pins:["OUT_A","IN-_A","IN+_A","V-","IN+_B","IN-_B","OUT_B","V+"]}).footprint_id',
        )
        lib_nopic = s.call(
            "do",
            code='return kelvin.lib.create({register:true,picture:false,name:"OPA_SO8_B",reference:"U",package:{type:"soic",pins:8,pitch:1.27,body:[3.9,4.9],span:[5.8,6.2],lead_length:[0.4,1.27],lead_width:[0.31,0.51]},pin_type:"passive",pins:["OUT_A","IN-_A","IN+_A","V-","IN+_B","IN-_B","OUT_B","V+"]}).footprint_id',
        )
    w7b = root / "r2_07_look"
    copy_rw(demos / "pic_programmer", w7b)
    with Mcp(exe, w7b, env) as s:
        look_ro = s.call("do", path="pic_programmer.kicad_pro", look="R1", code='return kelvin.find({kind:"part", ref:"R1"})')
        look_prev = s.call("do", preview=True, look="R1", code='kelvin.apply("item.move", {ids:["R1"], dx:mm(1)}); return 1')
        r3d_back = s.call("render", view="3d", side="back", size=480)
        r_800 = s.call("render", view="board")
        r_480 = s.call("render", view="board", size=480)
    findings["R2-07_vision_and_look_traps"] = {
        "reproduces": bool(lib_def["imgs"])
        and (not lib_nopic["imgs"])
        and (not look_ro["imgs"] and "look_failed" not in look_ro["text"])
        and (not look_prev["imgs"] and "look_failed" not in look_prev["text"])
        and r3d_back["error"],
        "evidence": {
            "lib_create_default_img_b64": lib_def["imgs"],
            "lib_create_default_sec": lib_def["sec"],
            "lib_create_picture_false_img_b64": lib_nopic["imgs"],
            "lib_create_picture_false_sec": lib_nopic["sec"],
            "speedup_ratio": round(lib_def["sec"] / max(lib_nopic["sec"], 0.001), 1),
            "look_silently_dropped_on_readonly": (not look_ro["imgs"] and "look" not in look_ro["text"]),
            "look_silently_dropped_on_preview": (not look_prev["imgs"] and "look_failed" not in look_prev["text"]),
            "render_3d_side_back_rejected": r3d_back["error"],
            "render_default_800_b64": r_800["imgs"],
            "render_480_b64": r_480["imgs"],
        },
    }
    families["library"] = {
        "default_create_bytes": lib_def["bytes"],
        "default_create_img_b64": lib_def["imgs"],
        "default_create_sec": lib_def["sec"],
        "picture_false_bytes": lib_nopic["bytes"],
        "picture_false_sec": lib_nopic["sec"],
    }

    # ------------------------------------------------------------------
    # R2-08: Python plugin env/scaffold/gate + IPC serve schematic trap
    # ------------------------------------------------------------------
    w8 = root / "r2_08_py_ipc"
    copy_rw(demos / "pic_programmer", w8)
    pcb_sha_before = sha256_file(w8 / "pic_programmer.kicad_pcb")
    run_cli(exe, ["plugin", "scaffold", "my-js", "--project", str(w8)], env, w8)
    js_files = {p.name: p.stat().st_size for p in sorted((w8 / ".kelvin/plugins/my-js").iterdir())}

    def py_plugin(name: str, body: str, trust: bool = True, subcmd: str = "test", extra: list[str] = ()):
        run_cli(exe, ["plugin", "scaffold", name, "--project", str(w8), "--python"], env, w8)
        d = w8 / ".kelvin/plugins" / name
        (d / "plugin.py").write_text(body)
        if trust:
            run_cli(exe, ["plugin", "trust", str(d)], env, w8)
        return run_cli(exe, ["plugin", subcmd, name, "--board", str(w8 / "pic_programmer.kicad_pcb"), *extra], env, w8)

    py_untrust = py_plugin("p-untrust", "def run(kelvin, p):\n    return 1\n", trust=False, subcmd="run")
    py_env = py_plugin("p-env", "import os\ndef run(kelvin, p):\n    return {'KELVIN_BINARY': os.environ.get('KELVIN_BINARY', ''), 'PYTHONPATH': os.environ.get('PYTHONPATH', '')}\n")
    py_net = py_plugin("p-net", "import socket\ndef run(kelvin, p):\n    return socket.getaddrinfo('example.com', 80)\n")
    py_move_refusal = py_plugin("p-move", 'def run(kelvin, p):\n    kelvin.apply("item.move", {"ids":["R1"], "dx":1000000})\n    return 1\n', subcmd="run", extra=["--json"])

    # IPC serve on schematic-only
    p_sch = subprocess.Popen(
        [str(exe), "api", "serve", str(demos / "simulation/sallen_key/sallen_key.kicad_sch"), "--exit-on-eof", "--socket", str(root / "sch.sock")],
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    sch_lines = [p_sch.stdout.readline().strip() for _ in range(3)]
    p_sch.stdin.close()
    p_sch.wait(5)

    py_env_parsed = json.loads(py_env["stdout"]) if py_env["rc"] == 0 else {}
    has_raw_toon = "blocked: true\\npersisted: false" in py_move_refusal["stdout"]
    findings["R2-08_python_and_ipc_gaps"] = {
        "reproduces": (py_env_parsed.get("result", {}).get("KELVIN_BINARY") == "")
        and (sum(js_files.values()) > 700_000)
        and (py_move_refusal["rc"] == 3 and has_raw_toon)
        and ("KELVIN_API_READY=1" in sch_lines),
        "evidence": {
            "python_KELVIN_BINARY": py_env_parsed.get("result", {}).get("KELVIN_BINARY"),
            "python_PYTHONPATH": py_env_parsed.get("result", {}).get("PYTHONPATH"),
            "js_scaffold_total_bytes": sum(js_files.values()),
            "js_scaffold_ops_dts_bytes": js_files.get("kelvin-operations.d.ts"),
            "plugin_run_json_refusal_rc": py_move_refusal["rc"],
            "plugin_run_json_embeds_raw_mcp_toon": has_raw_toon,
            "plugin_run_refusal_hits_stale_pour": "may_be_stale" in py_move_refusal["stdout"] or "zone GND" in py_move_refusal["stdout"],
            "plugin_run_refusal_head": py_move_refusal["stdout"][:260],
            "api_serve_sch_ready": "KELVIN_API_READY=1" in sch_lines,
        },
    }
    negatives["nc_untrusted_python_refused"] = {
        "passed": py_untrust["rc"] == 2 and "plugin not trusted" in py_untrust["stderr"],
        "rc": py_untrust["rc"],
    }
    negatives["nc_offline_python_network_refused"] = {
        "passed": py_net["rc"] == 1 and "network access is off" in py_net["stdout"],
        "rc": py_net["rc"],
    }
    negatives["nc_plugin_gate_preserves_disk"] = {
        "passed": sha256_file(w8 / "pic_programmer.kicad_pcb") == pcb_sha_before,
    }

    # ------------------------------------------------------------------
    # R2-09: Units, silent no-op defaults, CLI query --from, repeat open, stock env
    # ------------------------------------------------------------------
    w9 = root / "r2_09_misc"
    copy_rw(demos / "pic_programmer", w9)
    with Mcp(exe, w9, env) as s:
        o1 = s.call("open", path="pic_programmer.kicad_pro")
        o2 = s.call("open", path="pic_programmer.kicad_pro")
        units = s.call("do", code='const a=kelvin.footprints()[0], b=kelvin.find({kind:"part", ref:a.reference})[0]; return {ref:a.reference, footprints_x_nm:a.x, find_x_mm:b.x, ratio:Math.round(a.x/b.x)}')
        fanout = s.call("do", code='return kelvin.apply("board.fanout", {nets:["GND"], max_distance_mm:1})')
        tidy_def = s.call("do", code='return kelvin.apply("board.tidy_silkscreen", {})')
        house_def = s.call("do", code='return kelvin.apply("fab.apply_house", {stackup:"jlcpcb-4-7628"})')
        find_wire = s.call("do", code='return kelvin.find({kind:"wire"})')
    q_from = run_cli(exe, ["ax", "query", "setup", "--project", str(w9 / "pic_programmer.kicad_pro"), "--args", '{"page":"net_classes"}', "--from", "1"], env, w9)

    # Stock data home unset test (macOS)
    env_nostock = isolated_env(root / "nostock", stock=None)
    w_ns = root / "nostock/work"
    w_ns.mkdir(parents=True)
    with Mcp(exe, w_ns, env_nostock) as s:
        ns_r = s.call("do", path="ns.kicad_pro", create=True, code='return kelvin.lib.find("resistor", {kind:"symbol", limit:3})')

    findings["R2-09_units_noops_and_cli_papercuts"] = {
        "reproduces": (o2["bytes"] > 500)
        and ("ratio: 1000000" in units["text"])
        and ("preview: true" in fanout["text"] or "changes: none" in fanout["text"])
        and ("changes: none" in tidy_def["text"])
        and ("changes: none" in house_def["text"])
        and find_wire["error"]
        and ("hits: []" in ns_r["text"]),
        "evidence": {
            "open_first_bytes": o1["bytes"],
            "open_repeat_bytes": o2["bytes"],
            "units_nm_vs_mm": units["text"].strip(),
            "fanout_default_noop": "changes: none" in fanout["text"] or "preview: true" in fanout["text"],
            "tidy_silkscreen_default_noop": "changes: none" in tidy_def["text"],
            "fab_apply_house_default_noop": "changes: none" in house_def["text"],
            "find_wire_rejected": find_wire["error"],
            "ax_query_from_tail": q_from["stdout"][-200:],
            "unset_KICAD_STOCK_DATA_HOME_empty_no_diag": "hits: []" in ns_r["text"] and "KICAD_STOCK_DATA_HOME" not in ns_r["text"],
        },
    }

    # ------------------------------------------------------------------
    # Review family + remaining MCP negative controls
    # ------------------------------------------------------------------
    w_rev = root / "fam_review"
    copy_rw(demos / "video", w_rev)
    with Mcp(exe, w_rev, env) as s:
        rev_r = s.call("do", path="video.kicad_pro", code="return kelvin.inspect({refill:true})")
    families["review"] = {
        "calls": 1,
        "bytes": rev_r["bytes"],
        "sec": rev_r["sec"],
        "imgs": rev_r["imgs"],
    }

    w_nc = root / "nc_mcp"
    copy_rw(demos / "pic_programmer", w_nc)
    pcb_nc_before = sha256_file(w_nc / "pic_programmer.kicad_pcb")
    with Mcp(exe, w_nc, env) as s:
        held_plan = s.call(
            "do",
            path="pic_programmer.kicad_pro",
            code="kelvin.apply('constraints.set', {min_track_width: 400000}); return 1",
            save=True,
            plan=[{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/no.step", "pic_programmer.kicad_pcb"]}}],
        )
        mismatch = s.call("do", save=True, expected_rules="rules-deadbeef", code="return 1")
        prev = s.call("do", preview=True, code="kelvin.apply('item.move', {ids:['R1'], dx:mm(2)}); return 1")
    negatives["nc_held_save_skips_job_run"] = {
        "passed": ("persisted: false" in held_plan["text"])
        and (not (w_nc / "out/no.step").exists())
        and (sha256_file(w_nc / "pic_programmer.kicad_pcb") == pcb_nc_before),
    }
    negatives["nc_rule_mismatch_held"] = {
        "passed": ("no: rule_mismatch" in mismatch["text"]) and ("persisted: false" in mismatch["text"]),
    }
    negatives["nc_preview_zero_mutation"] = {
        "passed": ("preview" in prev["text"]) and (sha256_file(w_nc / "pic_programmer.kicad_pcb") == pcb_nc_before),
    }

    return findings, families, negatives


def probe_separated_search(exe: Path, root: Path, env: dict[str, str]) -> dict:
    """Strictly separated measurement of the in-flight discovery/search layer.
    Uses ONLY developer TSVs (`search_needs_dev.tsv`, `search_needs_script_dev.tsv`)
    and 10 synthetic OOD queries. Never reads any held-out or benchmark file.
    """
    out = {}
    with Mcp(exe, root, env) as s:
        # 1. search_needs_dev.tsv (60 rows; col 1 = query, col 3 = space-separated ops)
        dev_lines = (REPO / "crates/engine/src/ax/search_needs_dev.tsv").read_text().splitlines()
        dev_rows = [l.split("\t") for l in dev_lines if l.strip() and not l.startswith("#")]
        if dev_rows and dev_rows[0][0] == "kind":
            dev_rows = dev_rows[1:]
        t1 = t3 = t5 = 0
        dev_misses = []
        for row in dev_rows:
            q, want = row[1], row[3].split()
            r = s.call("search", query=q, limit=5)
            got = parse_search_names(r["text"])
            if any(w in got[:1] for w in want):
                t1 += 1
            if any(w in got[:3] for w in want):
                t3 += 1
            if any(w in got[:5] for w in want):
                t5 += 1
            else:
                dev_misses.append({"q": q, "want": want, "got": got[:5]})
        out["search_needs_dev"] = {"total": len(dev_rows), "top1": t1, "top3": t3, "top5": t5, "misses_top5": dev_misses}

        # 2. search_needs_script_dev.tsv (74 rows; col 0 = expected ops, col 1 = read/change, col 2 = query)
        sc_lines = (REPO / "crates/engine/src/ax/search_needs_script_dev.tsv").read_text().splitlines()
        sc_rows = [l.split("\t") for l in sc_lines if l.strip() and not l.startswith("#")]
        st1 = st3 = st5 = 0
        sc_misses = []
        for row in sc_rows:
            want, q = row[0].split(), row[2]
            r = s.call("search", query=q, limit=5)
            got = parse_search_names(r["text"])
            if any(w in got[:1] for w in want):
                st1 += 1
            if any(w in got[:3] for w in want):
                st3 += 1
            if any(w in got[:5] for w in want):
                st5 += 1
            else:
                sc_misses.append({"q": q, "want": want, "got": got[:5]})
        out["search_needs_script_dev"] = {"total": len(sc_rows), "top1": st1, "top3": st3, "top5": st5, "misses_top5": sc_misses}

        # 3. 10 out-of-distribution natural phrasing queries
        ood = [
            ("add decoupling capacitor", ["kelvin.build", "sch.add_symbol", "board.add_footprint"]),
            ("pour ground plane", ["kelvin.board.pour", "board.add_zone", "zone.fill"]),
            ("run spice simulation", ["kelvin.sim.run", "sim.run"]),
            ("export gerbers for jlcpcb", ["deliver", "job.run", "kelvin.export.fab"]),
            ("check manufacturing files", ["kelvin.fab.check", "fab.check"]),
            ("make custom footprint", ["kelvin.lib.create", "footprint.new"]),
            ("check board errors", ["kelvin.inspect", "kelvin.drc", "drc.run"]),
            ("commit to git", ["vcs.commit"]),
            ("change track width rules", ["kelvin.setup", "constraints.set", "net_classes.merge"]),
            ("route board automatically", ["board.autoroute"]),
        ]
        ood_rows = []
        for q, want in ood:
            r = s.call("search", query=q, limit=5)
            got = parse_search_names(r["text"])
            rec = re.findall(r"^recipe: (.*)$", r["text"], re.M)
            ood_rows.append(
                {
                    "q": q,
                    "top3": got[:3],
                    "recipe": rec[0] if rec else None,
                    "hit1": any(w in got[:1] for w in want),
                    "hit3": any(w in got[:3] for w in want),
                }
            )
        out["ood_natural_queries"] = {
            "total": len(ood_rows),
            "top1": sum(1 for r in ood_rows if r["hit1"]),
            "top3": sum(1 for r in ood_rows if r["hit3"]),
            "rows": ood_rows,
        }
    return out


def build_token_model() -> dict:
    """Quadratic cache-read token model grounded in the 16 Dec 4-task pilot.
    Source numbers: docs/audit/2026-12-16/token-results.md
      KiCad:  2,472,572 total (2,187,839 cache + 284,733 other, 46 responses)
      Kelvin: 5,017,867 total (4,746,134 cache + 271,733 other, 80 responses)
    Target: <= 25% of KiCad = <= 618,143 total tokens across the 4-task workload.
    """
    kicad_total = 2_472_572
    kelvin_r1_total = 5_017_867
    target_quarter = kicad_total // 4

    def sim_workload(responses_per_task: list[int], base_prefix_tok: int, delta_per_turn_tok: int, out_per_turn_tok: int) -> dict:
        cache_reads = 0
        other = 0
        total_turns = sum(responses_per_task)
        for T in responses_per_task:
            for t in range(T):
                ctx = base_prefix_tok + t * delta_per_turn_tok
                if t > 0:
                    cache_reads += ctx
                else:
                    # Turn 1 pays base prefix (typically mostly cache-created / cached harness prompt)
                    cache_reads += int(base_prefix_tok * 0.7)
                    other += int(base_prefix_tok * 0.3)
                other += delta_per_turn_tok + out_per_turn_tok
        total = cache_reads + other
        return {
            "responses_per_task": responses_per_task,
            "total_responses": total_turns,
            "base_prefix_tokens": base_prefix_tok,
            "delta_per_turn_tokens": delta_per_turn_tok,
            "out_per_turn_tokens": out_per_turn_tok,
            "est_cache_reads": cache_reads,
            "est_other_tokens": other,
            "est_total_tokens": total,
            "ratio_vs_kicad": round(total / kicad_total, 3),
            "meets_quarter_kicad": total <= target_quarter,
        }

    return {
        "pilot_baseline": {
            "kicad_total_tokens": kicad_total,
            "kicad_cache_reads": 2_187_839,
            "kicad_responses": 46,
            "kelvin_r1_total_tokens": kelvin_r1_total,
            "kelvin_r1_cache_reads": 4_746_134,
            "kelvin_r1_responses": 80,
            "quarter_kicad_ceiling": target_quarter,
        },
        "scenarios": {
            "first_checked_projected": sim_workload([14, 5, 5, 5], 26_000, 1_800, 500),
            "round2_structural_target": sim_workload([5, 3, 2, 2], 22_000, 1_100, 450),
            "round2_stretch_oneshot": sim_workload([3, 2, 2, 2], 20_000, 900, 400),
        },
    }


def main() -> int:
    if len(sys.argv) < 3:
        print("usage: probe.py KELVIN_BIN OUT_DIR", file=sys.stderr)
        return 2
    exe = Path(sys.argv[1]).resolve()
    out_dir = Path(sys.argv[2]).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    stock = os.environ.get("KICAD_STOCK_DATA_HOME", DEFAULT_STOCK)
    demos = Path(os.environ.get("KELVIN_REF", str(Path.home() / "kelvin-ref"))) / "kicad/demos"

    root = Path(tempfile.mkdtemp(prefix="kelvin-r2-neon-"))
    try:
        env = isolated_env(root, stock)
        print("[1/4] probing surfaces...", file=sys.stderr, flush=True)
        surfaces = probe_surfaces(exe, root, env)
        print("[2/4] probing findings, families, negative controls...", file=sys.stderr, flush=True)
        findings, families, negatives = probe_findings(exe, root, env, demos, stock)
        print("[3/4] probing separated in-flight search baseline...", file=sys.stderr, flush=True)
        search_sep = probe_separated_search(exe, root, env)
        print("[4/4] writing JSON outputs...", file=sys.stderr, flush=True)
        token_model = build_token_model()

        meta = {
            "binary": str(exe),
            "sha256": sha256_file(exe),
            "stock": stock,
            "offline": True,
        }
        findings_doc = {
            "meta": meta,
            "findings": findings,
            "negative_controls": negatives,
            "summary": {
                "findings_reproduced": sum(1 for v in findings.values() if v["reproduces"]),
                "findings_total": len(findings),
                "negative_controls_passed": sum(1 for v in negatives.values() if v["passed"]),
                "negative_controls_total": len(negatives),
            },
        }
        measurements_doc = {
            "meta": meta,
            "surfaces": surfaces,
            "families": families,
            "token_model": token_model,
            "separated_in_flight_search": search_sep,
        }
        (out_dir / "findings.json").write_text(json.dumps(findings_doc, indent=2, ensure_ascii=False) + "\n")
        (out_dir / "measurements.json").write_text(json.dumps(measurements_doc, indent=2, ensure_ascii=False) + "\n")
        print(json.dumps({"findings_summary": findings_doc["summary"], "token_model": token_model["scenarios"]}, indent=2))
        return 0
    finally:
        shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
