#!/usr/bin/env python3
"""Repeatable offline Round-3 proof script for Kelvin agent workflows and entrypoints.

Runs purely offline against a compiled Kelvin binary using isolated temporary HOME,
KICAD_CONFIG_HOME, KICAD_CACHE_HOME, and TMPDIR under the given scratch directory.
Runs without the KiCad oracle, network access or repository edits.

Usage:
    python3 -I -B docs/audit/2026-12-16/round3/neon/probe.py \
        /Users/hridyaagrawal/kelvin-build/target-tokens16/perf/kelvin \
        /Users/hridyaagrawal/kelvin-build/tmp-tokens16/neon-round3-proof \
        docs/audit/2026-12-16/round3/neon
"""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
import zipfile
from pathlib import Path

STOCK_DEFAULT = "/Applications/KiCad/KiCad.app/Contents/SharedSupport"
DEMOS_DEFAULT = Path.home() / "kelvin-ref/kicad/demos"
NGSPICE_DEFAULT = "/opt/homebrew/lib/libngspice.dylib"


def make_writable(root: Path) -> None:
    for p, _, files in os.walk(root):
        try:
            os.chmod(p, 0o755)
        except OSError:
            pass
        for name in files:
            try:
                os.chmod(os.path.join(p, name), 0o644)
            except OSError:
                pass


def clean_dir(path: Path) -> Path:
    if path.exists():
        make_writable(path)
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)
    return path


def copy_demo(demos: Path, name: str, dst: Path) -> Path:
    if dst.exists():
        make_writable(dst)
        shutil.rmtree(dst)
    shutil.copytree(demos / name, dst)
    make_writable(dst)
    return dst


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def mk_env(scratch: Path, name: str, with_stock: bool = True, extra: dict | None = None) -> tuple[dict[str, str], Path]:
    d = clean_dir(scratch / name)
    for sub in ("home", "cfg", "cache", "tmp"):
        (d / sub).mkdir(parents=True, exist_ok=True)
    env = {
        "PATH": "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin",
        "HOME": str(d / "home"),
        "TMPDIR": str(d / "tmp"),
        "TMP": str(d / "tmp"),
        "TEMP": str(d / "tmp"),
        "KICAD_CONFIG_HOME": str(d / "cfg"),
        "KICAD_CACHE_HOME": str(d / "cache"),
        "KELVIN_OFFLINE": "1",
        "KELVIN_NGSPICE": os.environ.get("KELVIN_NGSPICE", NGSPICE_DEFAULT),
    }
    if with_stock:
        env["KICAD_STOCK_DATA_HOME"] = os.environ.get("KICAD_STOCK_DATA_HOME", STOCK_DEFAULT)
    if extra:
        env.update(extra)
    return env, d


class McpClient:
    def __init__(self, binary: str, args: list[str], env: dict[str, str], cwd: str | None = None):
        self.p = subprocess.Popen(
            [binary, "mcp", *args],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            env=env,
            cwd=cwd,
        )
        self.id = 0
        self.init = self.req(
            "initialize",
            {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {"name": "round3-probe", "version": "1"},
            },
        )
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        self.p.stdin.flush()

    def send(self, method: str, params: dict | None = None) -> int:
        self.id += 1
        msg: dict = {"jsonrpc": "2.0", "id": self.id, "method": method}
        if params is not None:
            msg["params"] = params
        self.p.stdin.write(json.dumps(msg) + "\n")
        self.p.stdin.flush()
        return self.id

    def recv(self) -> dict | None:
        line = self.p.stdout.readline()
        return json.loads(line) if line else None

    def req(self, method: str, params: dict | None = None) -> dict | None:
        rid = self.send(method, params)
        while True:
            msg = self.recv()
            if msg is None:
                return None
            if msg.get("id") == rid:
                return msg

    def call(self, name: str, arguments: dict) -> dict:
        t0 = time.monotonic()
        res = self.req("tools/call", {"name": name, "arguments": arguments})
        dt = round(time.monotonic() - t0, 3)
        content = res.get("result", {}).get("content", [])
        text = "".join(c.get("text", "") for c in content if c.get("type") == "text")
        imgs = [len(c.get("data", "")) for c in content if c.get("type") == "image"]
        return {
            "isError": res.get("result", {}).get("isError", False),
            "error": res.get("error"),
            "text": text,
            "text_bytes": len(text.encode("utf-8")),
            "img_b64_lens": imgs,
            "dt": dt,
        }

    def close(self) -> str:
        try:
            self.p.stdin.close()
        except Exception:
            pass
        try:
            self.p.wait(timeout=5)
        except Exception:
            self.p.kill()
        return self.p.stderr.read()


def run_probes(binary: str, scratch: Path, demos: Path) -> tuple[dict, dict]:
    findings: dict[str, dict] = {}
    measurements: dict = {
        "binary": binary,
        "binary_sha256": sha256_file(Path(binary)),
        "binary_mtime_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(Path(binary).stat().st_mtime)),
    }

    # --- 1. MCP Startup, Annotations, Full-Tools, Legacy, Parallel Queue ---
    mcp_modes = {}
    for mode, extra, args in [
        ("v2_default", None, []),
        ("legacy", {"KELVIN_MCP_TOOLS": "legacy"}, []),
        ("full_page1", None, ["--full-tools"]),
    ]:
        env, _ = mk_env(scratch, f"mcp_{mode}", extra=extra)
        m = McpClient(binary, args, env)
        tl = m.req("tools/list", {})
        stderr = m.close()
        inst = m.init["result"].get("instructions", "")
        tools = tl["result"]["tools"]
        mcp_modes[mode] = {
            "instructions_bytes": len(inst.encode("utf-8")),
            "tool_count": len(tools),
            "tools_json_bytes": len(json.dumps(tools).encode("utf-8")),
            "startup_total_bytes": len(inst.encode("utf-8")) + len(json.dumps(tools).encode("utf-8")),
            "nextCursor": tl["result"].get("nextCursor"),
            "annotations": {t["name"]: t.get("annotations") for t in tools[:4]},
            "stderr": stderr.strip(),
        }
    measurements["mcp_startup"] = mcp_modes

    # Parallel MCP queue check (Round-2 S-01 regression check)
    env, d = mk_env(scratch, "mcp_parallel")
    pic = copy_demo(demos, "pic_programmer", d / "pic")
    m = McpClient(binary, [], env)
    id1 = m.send("tools/call", {"name": "open", "arguments": {"path": str(pic / "pic_programmer.kicad_pro")}})
    id2 = m.send("tools/call", {"name": "search", "arguments": {"query": "autoroute"}})
    id3 = m.send("tools/call", {"name": "search", "arguments": {"query": "zone pour"}})
    par_ok = True
    par_results = {}
    for _ in range(3):
        msg = m.recv()
        ok = msg.get("error") is None and not msg.get("result", {}).get("isError", False)
        par_ok = par_ok and ok
        par_results[str(msg["id"])] = {"ok": ok, "bytes": len(json.dumps(msg))}
    m.close()
    measurements["parallel_mcp"] = {"all_ok": par_ok, "calls": par_results}

    v2_ann = mcp_modes["v2_default"]["annotations"]
    findings["R3-01_mcp_base_and_annotations"] = {
        "reproduces": (
            mcp_modes["v2_default"]["startup_total_bytes"] > 4500
            and v2_ann["open"].get("destructiveHint") is not False
            and v2_ann["render"].get("destructiveHint") is not False
        ),
        "v2_startup_bytes": mcp_modes["v2_default"]["startup_total_bytes"],
        "v2_tools_bytes": mcp_modes["v2_default"]["tools_json_bytes"],
        "v2_instructions_bytes": mcp_modes["v2_default"]["instructions_bytes"],
        "open_annotations": v2_ann["open"],
        "render_annotations": v2_ann["render"],
    }

    # --- 2. Skill Install & Plugin Scaffold Context Bombs ---
    env, d = mk_env(scratch, "skill_install")
    r_sk = subprocess.run([binary, "ax", "setup", "--install", "droid"], env=env, capture_output=True, text=True)
    skill_dir = d / "home/.factory/skills/kelvin"
    skill_files = {
        str(f.relative_to(skill_dir)): f.stat().st_size
        for f in sorted(skill_dir.rglob("*"))
        if f.is_file()
    } if skill_dir.exists() else {}
    measurements["skill_install"] = {
        "rc": r_sk.returncode,
        "file_count": len(skill_files),
        "total_bytes": sum(skill_files.values()),
        "largest_files": sorted(skill_files.items(), key=lambda kv: -kv[1])[:5],
    }

    env, d = mk_env(scratch, "plugin_scaffold")
    pic = copy_demo(demos, "pic_programmer", d / "pic")
    r_js = subprocess.run([binary, "plugin", "scaffold", "demo-js", "--project", str(pic)], env=env, capture_output=True, text=True)
    r_py = subprocess.run([binary, "plugin", "scaffold", "demo-py", "--python", "--project", str(pic)], env=env, capture_output=True, text=True)
    js_dir = pic / ".kelvin/plugins/demo-js"
    py_dir = pic / ".kelvin/plugins/demo-py"
    js_files = {str(f.relative_to(js_dir)): f.stat().st_size for f in sorted(js_dir.rglob("*")) if f.is_file()}
    py_files = {str(f.relative_to(py_dir)): f.stat().st_size for f in sorted(py_dir.rglob("*")) if f.is_file()}

    # Probe Python plugin pcbnew import & KELVIN_BINARY on this perf/release binary
    (py_dir / "plugin.py").write_text(
        "import os\n"
        "def run(kelvin, params):\n"
        "    try:\n"
        "        import pcbnew\n"
        "        pcbnew_state = getattr(pcbnew, '__file__', 'ok')\n"
        "    except Exception as exc:\n"
        "        pcbnew_state = f'{type(exc).__name__}: {exc}'\n"
        "    return {'KELVIN_BINARY': os.environ.get('KELVIN_BINARY'), 'PYTHONPATH': os.environ.get('PYTHONPATH'), 'pcbnew': pcbnew_state}\n",
        encoding="utf-8",
    )
    subprocess.run([binary, "plugin", "trust", str(py_dir)], env=env, capture_output=True, text=True)
    r_py_test = subprocess.run(
        [binary, "plugin", "test", str(py_dir), "--board", str(pic / "pic_programmer.kicad_pcb")],
        env=env,
        capture_output=True,
        text=True,
    )
    py_test_json = json.loads(r_py_test.stdout) if r_py_test.stdout.strip().startswith("{") else {"raw": r_py_test.stdout[:400]}
    measurements["plugin_scaffold"] = {
        "js_rc": r_js.returncode,
        "js_total_bytes": sum(js_files.values()),
        "js_files": js_files,
        "py_rc": r_py.returncode,
        "py_total_bytes": sum(py_files.values()),
        "py_test_result": py_test_json.get("result"),
    }

    findings["R3-02_context_bomb_dts_files"] = {
        "reproduces": skill_files.get("kelvin-operations.d.ts", 0) > 100_000 and js_files.get("kelvin-operations.d.ts", 0) > 100_000,
        "skill_total_bytes": sum(skill_files.values()),
        "skill_ops_dts_bytes": skill_files.get("kelvin-operations.d.ts", 0),
        "skill_kelvin_dts_bytes": skill_files.get("kelvin.d.ts", 0),
        "js_scaffold_total_bytes": sum(js_files.values()),
    }
    findings["R3-03_python_pcbnew_missing_in_perf_build"] = {
        "reproduces": "ModuleNotFoundError" in str(py_test_json.get("result", {}).get("pcbnew", "")),
        "kelvin_binary": py_test_json.get("result", {}).get("KELVIN_BINARY"),
        "pythonpath": py_test_json.get("result", {}).get("PYTHONPATH"),
        "pcbnew": py_test_json.get("result", {}).get("pcbnew"),
    }

    # --- 3. Design: Brand New I2C LDO Breakout with Holes + Pour + Finish ---
    env, d = mk_env(scratch, "design")
    m = McpClient(binary, [], env)
    ldo_proj = d / "ldo/ldo.kicad_pro"
    ldo_code = """return kelvin.build({
  parts: [
    {ref: "J1", symbol: "Connector_Generic:Conn_01x04", footprint: "Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"},
    {ref: "U1", symbol: "Regulator_Linear:AMS1117-3.3", footprint: "Package_TO_SOT_SMD:SOT-223-3_TabPin2"},
    {ref: "C1", pick: "cap 10uF 0805"},
    {ref: "C2", pick: "cap 10uF 0805"},
    {ref: "R1", pick: "res 1k 0603"},
    {ref: "D1", pick: "led 0603"}
  ],
  nets: {
    "+5V": ["J1.1", "U1.VI", "C1.1"],
    "+3V3": ["U1.VO", "C2.1", "R1.1", "J1.2"],
    "LED_A": ["R1.2", "D1.A"],
    "GND": ["J1.3", "J1.4", "U1.GND", "C1.2", "C2.2", "D1.K"]
  },
  board: {place: "auto", size_mm: [42, 28], holes: 2},
  finish: {pour: {net: "GND", layers: ["F.Cu", "B.Cu"]}}
})"""
    r_ldo = m.call("do", {"path": str(ldo_proj), "create": True, "save": True, "code": ldo_code})
    r_gnd = m.call("do", {"code": "return {gnd_tracks: kelvin.find({kind:'track', net:'GND'}).matches, zones: kelvin.find({kind:'zone'}).matches}"})
    m.close()

    # Bad footprint counterexample (fresh session)
    m2 = McpClient(binary, [], env)
    r_badfp = m2.call("do", {
        "path": str(d / "badfp/badfp.kicad_pro"),
        "create": True,
        "save": True,
        "code": """return kelvin.build({
  parts: [{ref: "J1", symbol: "Connector_Generic:Conn_01x03", footprint: "TerminalBlock:TerminalBlock_bornier-3_P5.08mm"}],
  nets: {},
  board: {place: "auto", size_mm: [30, 20]},
  finish: true
})""",
    })
    m2.close()

    # Tight board counterexample (fresh session)
    m3 = McpClient(binary, [], env)
    r_tight = m3.call("do", {
        "path": str(d / "tight/tight.kicad_pro"),
        "create": True,
        "save": True,
        "code": """return kelvin.build({
  parts: [
    {ref: "J1", symbol: "Connector_Generic:Conn_01x02", footprint: "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical"},
    {ref: "R1", pick: "res 1k 0603"}
  ],
  nets: {"+5V": ["J1.1", "R1.1"], "GND": ["J1.2", "R1.2"]},
  board: {place: "auto", size_mm: [10, 8]},
  finish: true
})""",
    })
    m3.close()

    gnd_tracks = 0
    for line in r_gnd["text"].splitlines():
        if "gnd_tracks:" in line:
            gnd_tracks = int(line.split(":")[1].strip())

    measurements["design_ldo"] = {
        "bytes": r_ldo["text_bytes"],
        "dt": r_ldo["dt"],
        "persisted": "persisted: true" in r_ldo["text"],
        "rules_changed": "rules_changed" in r_ldo["text"],
        "gnd_tracks_after_pour": gnd_tracks,
        "zone_fill_calls": r_ldo["text"].count("zone.fill"),
        "ce_tight_persisted_false": "persisted: false" in r_tight["text"],
        "ce_badfp_persisted_false": "persisted: false" in r_badfp["text"],
        "ce_badfp_has_candidates": "TerminalBlock_Phoenix" in r_badfp["text"] or "candidates" in r_badfp["text"],
    }
    findings["R3-04_build_holes_and_pour_order"] = {
        "reproduces": ("rules_changed" in r_ldo["text"] and "persisted: false" in r_ldo["text"] and gnd_tracks > 0),
        "holes_held_rules_changed": "rules_changed" in r_ldo["text"],
        "redundant_gnd_tracks": gnd_tracks,
        "held_reply_bytes": r_ldo["text_bytes"],
        "badfp_missing_candidates": not measurements["design_ldo"]["ce_badfp_has_candidates"],
    }

    # --- 4. Fab Check & Compact Delivery ---
    env, d = mk_env(scratch, "fab")
    m = McpClient(binary, [], env)
    fproj = d / "fb/fb.kicad_pro"
    r_del_kic = m.call("do", {
        "path": str(fproj),
        "create": True,
        "save": True,
        "code": """return kelvin.build({
  parts: [
    {ref: "J1", symbol: "Connector_Generic:Conn_01x02", footprint: "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical"},
    {ref: "R1", pick: "res 1k 0603"},
    {ref: "R2", pick: "res 10k 0603"}
  ],
  nets: {"+3V3": ["J1.1", "R1.1"], "MID": ["R1.2", "R2.1"], "GND": ["R2.2", "J1.2"]},
  board: {place: "auto", size_mm: [28, 18]},
  finish: true
})""",
        "deliver": {"folder": "fab_kic", "house": "kicad"},
    })
    r_del_flat = m.call("do", {"save": True, "deliver": {"folder": "fab_flat", "layout": "flat"}})
    r_chk_kic_compact = m.call("do", {"code": 'return kelvin.fab.check({folder: "fab_kic", compact: true})'})
    r_chk_kic_default = m.call("do", {"code": 'return kelvin.fab.check({folder: "fab_kic"})'})

    loose = d / "fb/loose_gerbers"
    shutil.copytree(d / "fb/fab_flat", loose)
    (loose / "delivery.json").unlink(missing_ok=True)
    r_chk_loose_compact = m.call("do", {"code": 'return kelvin.fab.check({folder: "loose_gerbers", compact: true})'})
    r_chk_loose_default = m.call("do", {"code": 'return kelvin.fab.check({folder: "loose_gerbers"})'})

    # Standalone job.run STEP vs combined with save:true
    r_step_alone = m.call("do", {"plan": [{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/alone.step", "fb.kicad_pcb"]}}]})
    r_step_combo = m.call("do", {"save": True, "code": "return 1", "plan": [{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/combo.step", "fb.kicad_pcb"]}}]})
    m.close()

    ext_dir = d / "ext_fab"
    shutil.copytree(loose, ext_dir)
    r_cli_ext = subprocess.run([binary, "fab", "check", str(d / "fb"), str(ext_dir)], env=env, capture_output=True, text=True)
    r_cli_kic = subprocess.run([binary, "fab", "check", str(d / "fb"), "fab_kic"], env=env, capture_output=True, text=True)

    measurements["fab_delivery"] = {
        "deliver_kicad_bytes": r_del_kic["text_bytes"],
        "deliver_flat_bytes": r_del_flat["text_bytes"],
        "chk_kic_compact_bytes": r_chk_kic_compact["text_bytes"],
        "chk_kic_default_bytes": r_chk_kic_default["text_bytes"],
        "chk_kic_preflight_passed": "board_preflight: passed" in r_chk_kic_compact["text"],
        "chk_kic_opaque_not_checked": "not_checked: 3" in r_chk_kic_compact["text"],
        "chk_loose_compact_bytes": r_chk_loose_compact["text_bytes"],
        "chk_loose_default_bytes": r_chk_loose_default["text_bytes"],
        "cli_kic_rc": r_cli_kic.returncode,
        "cli_kic_bytes": len(r_cli_kic.stdout),
        "cli_external_rc": r_cli_ext.returncode,
        "cli_external_err": r_cli_ext.stderr.strip(),
        "step_alone_bytes": r_step_alone["text_bytes"],
        "step_alone_abs_paths": r_step_alone["text"].count(str(d)),
        "step_combo_bytes": r_step_combo["text_bytes"],
        "step_combo_abs_paths": r_step_combo["text"].count(str(d)),
    }
    findings["R3-05_fabcheck_compact_default_and_external_refusal"] = {
        "reproduces": (
            r_chk_kic_default["text_bytes"] > 8 * r_chk_kic_compact["text_bytes"]
            and "not_checked: 3" in r_chk_kic_compact["text"]
            and r_cli_ext.returncode == 3
            and r_step_alone["text_bytes"] > 3 * r_step_combo["text_bytes"]
        ),
        "default_vs_compact_bytes": [r_chk_kic_default["text_bytes"], r_chk_kic_compact["text_bytes"]],
        "opaque_not_checked_on_clean_delivery": "not_checked: 3" in r_chk_kic_compact["text"],
        "external_folder_rc": r_cli_ext.returncode,
        "step_alone_vs_combo_bytes": [r_step_alone["text_bytes"], r_step_combo["text_bytes"]],
    }

    # --- 5. Simulation (CLI + MCP + Realistic Active Netlist) ---
    env, d = mk_env(scratch, "sim")
    sk = copy_demo(demos, "simulation/sallen_key", d / "sk")
    sch = sk / "sallen_key.kicad_sch"
    r_sch_nocmd = subprocess.run([binary, "sch", "sim", str(sch), "--signal", "V(/lowpass)", "--brief"], env=env, capture_output=True, text=True)
    r_sch_cmd = subprocess.run([binary, "sch", "sim", str(sch), "--command", ".ac dec 10 1 1Meg", "--signal", "V(/lowpass)", "--brief"], env=env, capture_output=True, text=True)

    (d / "rc.cir").write_text("RC lowpass\nV1 in 0 AC 1\nR1 in out 1k\nC1 out 0 100n\n.ac dec 50 10 1Meg\n.end\n", encoding="utf-8")
    (d / "diode.cir").write_text("Diode clipper\nV1 in 0 SIN(0 5 1k)\nR1 in out 1k\nD1 out 0 D1N4148\n.model D1N4148 D(Is=2.52n Rs=0.568 N=1.752)\n.tran 10u 2m\n.end\n", encoding="utf-8")
    r_rc = subprocess.run([binary, "sim", "netlist", str(d / "rc.cir"), "--signal", "V(out)/V(in)", "--brief"], env=env, capture_output=True, text=True)
    r_diode = subprocess.run([binary, "sim", "netlist", str(d / "diode.cir"), "--signal", "V(out)", "--brief"], env=env, capture_output=True, text=True)

    m_def = McpClient(binary, [], env)
    r_mcp_def = m_def.call("do", {"path": str(sch), "code": 'return kelvin.sim.run({signals:["V(/lowpass)"], brief:true})'})
    m_def.close()

    m_all = McpClient(binary, ["--level", "all"], env)
    r_mcp_all = m_all.call("do", {"path": str(sch), "code": 'return kelvin.sim.run({signals:["V(/lowpass)"], brief:true})'})
    m_all.close()

    measurements["sim"] = {
        "cli_sch_nocmd_rc": r_sch_nocmd.returncode,
        "cli_sch_cmd_rc": r_sch_cmd.returncode,
        "cli_sch_cmd_bytes": len(r_sch_cmd.stdout),
        "cli_rc_rc": r_rc.returncode,
        "cli_rc_bytes": len(r_rc.stdout),
        "cli_diode_rc": r_diode.returncode,
        "cli_diode_err": r_diode.stderr.strip(),
        "mcp_default_has_shell_hint": "kelvin sch sim" in r_mcp_def["text"],
        "mcp_all_nocmd_bytes": r_mcp_all["text_bytes"],
        "mcp_all_nocmd_ok": "ok: true" in r_mcp_all["text"],
    }
    findings["R3-06_sim_cli_embedded_and_mcp_level_gap"] = {
        "reproduces": (
            r_sch_nocmd.returncode == 1
            and "kelvin sch sim" not in r_mcp_def["text"]
            and r_diode.returncode == 3
        ),
        "cli_sch_nocmd_rc": r_sch_nocmd.returncode,
        "mcp_all_nocmd_works": "ok: true" in r_mcp_all["text"],
        "mcp_default_omits_cli_hint": "kelvin sch sim" not in r_mcp_def["text"],
        "netlist_refuses_diode_model": r_diode.returncode == 3,
    }

    # --- 6. Library Part Creation Friction & Look Drop ---
    env, d = mk_env(scratch, "lib")
    m = McpClient(binary, [], env)
    lp = d / "lp/lp.kicad_pro"
    # Step 1: SKILL.md form on a new project
    r_lib_skill = m.call("do", {
        "path": str(lp),
        "create": True,
        "save": True,
        "code": 'return kelvin.lib.create({library:"Local", name:"SN74HC595D", reference:"U", package:{type:"soic", pins:16, pitch:1.27, body:[3.9,9.9], span:6.0, lead_length:0.6, lead_width:0.45}, pins:[{number:"1",name:"QB",type:"output",side:"right"}]})',
    })
    # Step 2: register:true missing lead_length (realistic omission)
    r_lib_nolead = m.call("do", {
        "code": 'return kelvin.lib.create({register:true, name:"SN74HC595D", reference:"U", package:{type:"soic", pins:8, pitch:1.27, body:[3.9,4.9], span:6.0}, pins:[{number:"1",name:"A",type:"passive",side:"left"}]})',
        "save": True,
    })
    # Step 3: working register:true default vs picture:true + look:true
    valid_soic8 = """return kelvin.lib.create({
  register: true,
  name: "SN74HC595_OK",
  reference: "U",
  package: {type: "soic", pins: 8, pitch: 1.27, body: [3.9, 4.9], span: 6.0, lead_length: 0.6, lead_width: 0.45},
  pins: [
    {number:"1",name:"A",type:"passive",side:"left"},{number:"2",name:"B",type:"passive",side:"left"},
    {number:"3",name:"C",type:"passive",side:"left"},{number:"4",name:"GND",type:"power_in",side:"left"},
    {number:"5",name:"D",type:"passive",side:"right"},{number:"6",name:"E",type:"passive",side:"right"},
    {number:"7",name:"F",type:"passive",side:"right"},{number:"8",name:"VCC",type:"power_in",side:"right"}
  ]
})"""
    r_lib_ok = m.call("do", {"code": valid_soic8, "save": True})
    r_lib_pic_look = m.call("do", {
        "code": valid_soic8.replace("SN74HC595_OK", "SN74HC595_LK").replace("register: true,", "register: true, picture: true,"),
        "look": True,
        "save": True,
    })
    m.close()
    measurements["library"] = {
        "skill_local_new_project_fails": r_lib_skill["isError"],
        "nolead_fails": r_lib_nolead["isError"],
        "register_default_bytes": r_lib_ok["text_bytes"],
        "register_default_imgs": r_lib_ok["img_b64_lens"],
        "register_default_abs_paths": r_lib_ok["text"].count(str(d)),
        "register_pic_true_look_dropped": "look:" not in r_lib_pic_look["text"],
        "register_pic_true_img_b64": r_lib_pic_look["img_b64_lens"],
    }
    findings["R3-07_library_create_schema_cliff_and_look_drop"] = {
        "reproduces": (
            r_lib_skill["isError"]
            and r_lib_nolead["isError"]
            and "look:" not in r_lib_pic_look["text"]
            and r_lib_ok["text"].count(str(d)) >= 4
        ),
        "local_table_missing_on_new_project": r_lib_skill["isError"],
        "missing_lead_length_refused": r_lib_nolead["isError"],
        "look_dropped_with_picture": "look:" not in r_lib_pic_look["text"],
        "abs_path_repeats": r_lib_ok["text"].count(str(d)),
    }

    # --- 7. Review & Setup Compaction Traps ---
    env, d = mk_env(scratch, "review_setup")
    iu = copy_demo(demos, "interf_u", d / "interf_u")
    m = McpClient(binary, [], env)
    r_ins = m.call("do", {"path": str(iu / "interf_u.kicad_pro"), "code": "return kelvin.inspect({refill: true})"})
    r_ins_def = m.call("do", {"code": "return kelvin.inspect()"})
    r_sel = m.call("do", {"job": "r1", "select": "/review/findings"})
    # Trigger a move error to inspect next_hints ordering
    r_hint = m.call("do", {"code": 'kelvin.apply("item.move", {ids: ["R1"], dx: mm(1)}); return 1'})
    m.close()

    # Setup tiny constraints reply + case collision wrapper leak
    pic = copy_demo(demos, "pic_programmer", d / "pic")
    m2 = McpClient(binary, [], env)
    r_set_tiny = m2.call("do", {"path": str(pic / "pic_programmer.kicad_pro"), "setup": {"constraints": {"min_track_mm": 0.20}}, "save": True})
    if "persisted: true" not in r_set_tiny["text"]:
        m2.call("do", {"undo": "all"})
    r_set_case = m2.call("do", {"setup": {"net_classes": {"classes": [{"name": "Power", "track_mm": 0.5}]}}, "save": True})
    # Unit collision + search ipc.pcbnew_gaps
    r_units = m2.call("do", {"code": 'return {fp_x: kelvin.footprints(["R1"])[0].x, find_x: kelvin.find({kind:"part",ref:"R1"})[0].x}'})
    r_gaps = m2.call("search", {"query": "ipc.pcbnew_gaps"})
    m2.close()

    # CLI ax query nested array cap + mcp bogus flag
    r_axq = subprocess.run([binary, "ax", "query", "setup", "--project", str(pic / "pic_programmer.kicad_pro"), "--args", '{"page":"board_stackup"}'], env=env, capture_output=True, text=True)
    r_bogus = subprocess.run([binary, "mcp", "--attach=49999"], env=env, capture_output=True, text=True, timeout=5)

    first_hint_is_render = 'next[' in r_hint["text"] and '"render {violation:' in r_hint["text"].split("next[", 1)[1].splitlines()[1]
    measurements["review_setup_cli"] = {
        "interf_u_inspect_bytes": r_ins["text_bytes"],
        "inspect_default_has_fill_note": "fill_note" in r_ins_def["text"],
        "select_findings_bytes": r_sel["text_bytes"],
        "select_double_escaped_json": '\\"at_mm\\"' in r_sel["text"],
        "first_hint_is_render": first_hint_is_render,
        "setup_constraints_bytes": r_set_tiny["text_bytes"],
        "setup_constraints_has_result_id": "result_id:" in r_set_tiny["text"],
        "setup_case_leaks_wrapper": "__kelvinSetupBrief" in r_set_case["text"],
        "ipc_gaps_bytes": r_gaps["text_bytes"],
        "ax_query_stackup_bytes": len(r_axq.stdout),
        "mcp_attach_eq_treated_as_file": "open takes a .kicad_pro" in r_bogus.stderr,
        "unit_collision_text": r_units["text"].strip(),
    }
    findings["R3-08_review_select_escaping_and_render_hint_first"] = {
        "reproduces": (
            '\\"at_mm\\"' in r_sel["text"]
            and first_hint_is_render
            and "fill_note" in r_ins_def["text"]
        ),
        "select_double_escaped_json": '\\"at_mm\\"' in r_sel["text"],
        "first_hint_is_render": first_hint_is_render,
        "inspect_default_refill_false": "fill_note" in r_ins_def["text"],
    }
    findings["R3-09_setup_envelope_ax_query_and_cli_papercuts"] = {
        "reproduces": (
            "result_id:" in r_set_tiny["text"]
            and "__kelvinSetupBrief" in r_set_case["text"]
            and len(r_axq.stdout) > 10_000
            and "open takes a .kicad_pro" in r_bogus.stderr
        ),
        "setup_constraints_bytes": r_set_tiny["text_bytes"],
        "ax_query_stackup_bytes": len(r_axq.stdout),
        "ipc_gaps_bytes": r_gaps["text_bytes"],
        "attach_eq_as_file": "open takes a .kicad_pro" in r_bogus.stderr,
    }

    # --- 8. Negative Controls (10 controls) ---
    env, d = mk_env(scratch, "neg_controls")
    pic = copy_demo(demos, "pic_programmer", d / "pic")
    pcb = pic / "pic_programmer.kicad_pcb"
    h0 = sha256_file(pcb)
    m = McpClient(binary, [], env)

    # NC-1: preview:true leaves disk unchanged
    m.call("do", {"path": str(pic / "pic_programmer.kicad_pro"), "preview": True, "code": 'kelvin.apply("item.move", {ids:["R1"], dx:mm(2)}); return 1'})
    nc1 = sha256_file(pcb) == h0

    # NC-2: held save skips deliver & job.run and leaves disk unchanged
    r_nc2 = m.call("do", {
        "code": 'kelvin.apply("board.add_track", {layer:"F.Cu", start:[mm(110), mm(110)], end:[mm(120), mm(110)], width:mm(0.05)}); return 1',
        "save": True,
        "deliver": {"folder": "nope_fab"},
        "plan": [{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "nope.step", "pic_programmer.kicad_pcb"]}}],
    })
    nc2 = (sha256_file(pcb) == h0) and not (pic / "nope.step").exists() and not (pic / "nope_fab").exists() and ("persisted: false" in r_nc2["text"])
    m.call("do", {"undo": "all"})

    # NC-3: bad/stale expected_rules refused (rule_mismatch)
    m.call("do", {"code": 'kelvin.apply("constraints.set", {min_track_width: mm(0.35)}); return 1'})
    r_nc3 = m.call("do", {"save": True, "expected_rules": "rules-00000000-0000-0000-0000-000000000000"})
    nc3 = ("rule_mismatch" in r_nc3["text"]) and ("persisted: false" in r_nc3["text"]) and (sha256_file(pcb) == h0)
    m.call("do", {"undo": "all"})

    # NC-4: board_only:true on electrical footprint R1 still holds rules_changed
    r_nc4 = m.call("do", {"code": 'kelvin.apply("board.set_footprint_properties", {selection:["R1"], board_only:true}); return 1', "save": True})
    nc4 = ("rules_changed" in r_nc4["text"]) and ("persisted: false" in r_nc4["text"]) and (sha256_file(pcb) == h0)
    m.call("do", {"undo": "all"})

    # NC-5: tampered Gerber zip fails kelvin fab check (rc=5)
    m.call("do", {"save": True, "deliver": {"folder": "fab_jlc", "house": "jlcpcb"}})
    m.close()
    jlc_sub = next((pic / "fab_jlc").glob("jlcpcb-*"))
    r_clean = subprocess.run([binary, "fab", "check", str(pic), str(jlc_sub)], env=env, capture_output=True, text=True)
    tamp = pic / "fab_tamp"
    shutil.copytree(jlc_sub, tamp)
    with zipfile.ZipFile(next(tamp.glob("*.zip")), "a") as zf:
        zf.writestr("junk.gbr", "M02*\n")
    r_tamp = subprocess.run([binary, "fab", "check", str(pic), str(tamp)], env=env, capture_output=True, text=True)
    nc5 = (r_clean.returncode == 0) and (r_tamp.returncode == 5) and ("zip_differs" in r_tamp.stdout)

    # NC-6: missing B.Mask in loose Gerber folder fails kelvin fab check (rc=5)
    bad_mask = pic / "fab_nomask"
    shutil.copytree(jlc_sub / "gerbers", bad_mask)
    for f in bad_mask.glob("*B_Mask*"):
        f.unlink()
    r_mask = subprocess.run([binary, "fab", "check", str(pic), str(bad_mask)], env=env, capture_output=True, text=True)
    nc6 = (r_mask.returncode == 5) and ("layer_missing" in r_mask.stdout)

    # NC-7: .include and .control refused in sim netlist (rc=3)
    (d / "inc.cir").write_text("X\n.include /etc/hosts\nV1 1 0 DC 1\nR1 1 0 1k\n.op\n.end\n", encoding="utf-8")
    (d / "ctl.cir").write_text("X\nV1 1 0 DC 1\nR1 1 0 1k\n.control\nshell id\n.endc\n.end\n", encoding="utf-8")
    r_inc = subprocess.run([binary, "sim", "netlist", str(d / "inc.cir"), "--signal", "V(1)"], env=env, capture_output=True, text=True)
    r_ctl = subprocess.run([binary, "sim", "netlist", str(d / "ctl.cir"), "--signal", "V(1)"], env=env, capture_output=True, text=True)
    nc7 = (r_inc.returncode == 3) and (r_ctl.returncode == 3)

    # NC-8: untrusted project Python plugin refused (rc=2)
    subprocess.run([binary, "plugin", "scaffold", "sec-py", "--python", "--project", str(pic)], env=env, capture_output=True, text=True)
    pdir = pic / ".kelvin/plugins/sec-py"
    (pdir / "plugin.py").write_text("import socket\ndef run(kelvin, params):\n    socket.getaddrinfo('example.com', 80)\n    return {'ok': True}\n", encoding="utf-8")
    r_untr = subprocess.run([binary, "plugin", "run", str(pdir), "--board", str(pcb)], env=env, capture_output=True, text=True)
    nc8 = (r_untr.returncode == 2) and ("not trusted" in r_untr.stderr)

    # NC-9: KELVIN_OFFLINE=1 refuses network in trusted Python plugin (rc=1)
    subprocess.run([binary, "plugin", "trust", str(pdir)], env=env, capture_output=True, text=True)
    r_net = subprocess.run([binary, "plugin", "run", str(pdir), "--board", str(pcb)], env=env, capture_output=True, text=True)
    nc9 = (r_net.returncode == 1) and ("network access is off" in (r_net.stdout + r_net.stderr).lower() or "offline" in (r_net.stdout + r_net.stderr).lower() or "oserror" in (r_net.stdout + r_net.stderr).lower())

    # NC-10: plugin run DRC hold leaves disk identical (rc=3)
    (pdir / "plugin.py").write_text("def run(kelvin, params):\n    kelvin.apply('board.add_track', {'layer':'F.Cu','start':[110000000,110000000],'end':[120000000,110000000],'width':50000})\n    return {'ok': True}\n", encoding="utf-8")
    subprocess.run([binary, "plugin", "trust", str(pdir)], env=env, capture_output=True, text=True)
    h_pre = sha256_file(pcb)
    r_hold = subprocess.run([binary, "plugin", "run", str(pdir), "--board", str(pcb), "--json"], env=env, capture_output=True, text=True)
    nc10 = (r_hold.returncode == 3) and (sha256_file(pcb) == h_pre) and ("\"blocks\"" in r_hold.stdout)

    controls = {
        "nc01_preview_zero_mutation": nc1,
        "nc02_held_save_skips_deliver_and_job": nc2,
        "nc03_rule_mismatch_held": nc3,
        "nc04_board_only_electrical_held": nc4,
        "nc05_fab_tamper_zip_fails": nc5,
        "nc06_fab_missing_mask_fails": nc6,
        "nc07_sim_include_and_control_refused": nc7,
        "nc08_untrusted_python_refused": nc8,
        "nc09_offline_python_network_refused": nc9,
        "nc10_plugin_run_drc_hold_preserves_disk": nc10,
    }
    findings["negative_controls"] = controls
    measurements["negative_controls_passed"] = f"{sum(1 for v in controls.values() if v)}/{len(controls)}"
    return findings, measurements


def main() -> int:
    if len(sys.argv) != 4:
        print("Usage: probe.py KELVIN_BINARY SCRATCH_DIR OUT_DIR", file=sys.stderr)
        return 2
    binary = sys.argv[1]
    scratch = Path(sys.argv[2])
    out_dir = Path(sys.argv[3])
    demos = Path(os.environ.get("JOURNEY_DEMOS", str(DEMOS_DEFAULT)))

    clean_dir(scratch)
    out_dir.mkdir(parents=True, exist_ok=True)
    findings, measurements = run_probes(binary, scratch, demos)

    (out_dir / "findings.json").write_text(json.dumps(findings, indent=2) + "\n", encoding="utf-8")
    (out_dir / "measurements.json").write_text(json.dumps(measurements, indent=2) + "\n", encoding="utf-8")

    repro = [k for k, v in findings.items() if k.startswith("R3-") and v.get("reproduces")]
    print(f"Binary SHA-256: {measurements['binary_sha256'][:16]}...")
    print(f"Findings reproduced: {len(repro)}/{sum(1 for k in findings if k.startswith('R3-'))} ({', '.join(repro)})")
    print(f"Negative controls: {measurements['negative_controls_passed']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
