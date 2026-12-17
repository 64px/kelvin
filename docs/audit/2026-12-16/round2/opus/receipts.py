"""What does a successful call tell the model to do next? Analyse replies that end a task, offline, isolated settings.

python3 -I -B receipts.py KELVIN OUT_DIR

Each case completes its task in one call (KiCad's KiCad CLI confirms the saved files where there are any).
For each reply: bytes, failure words outside the check results, `next` calls offered after success, and the
line on which `persisted: true` appears.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import Mcp, fresh, kicad_check, copy_demo  # noqa: E402
from design import SPECS, spec_js  # noqa: E402
import harness  # noqa: E402

harness.CALL_SECONDS = 900
ALARM = re.compile(r"(?i)\b(violation|failed|failure|undone|rejected|refused|ripped|error)\b")


def analyse(name, text, kicad):
    lines = text.splitlines()
    verify_at = next((i for i, l in enumerate(lines) if l.startswith("verify:")), len(lines))
    alarms = [l.strip() for l in lines[:verify_at] if ALARM.search(l) and not re.search(r":\s*(\[\]|0|null|false)\s*$", l)]
    offered = re.findall(r'"((?:render|do|search|open) \{[^"]*)"', text)
    persisted_line = next((i + 1 for i, l in enumerate(lines) if l.startswith("persisted: true")), None)
    return dict(case=name, bytes=len(text.encode()), lines=len(lines), persisted_line=persisted_line, alarm_lines=alarms[:8], alarm_count=len(alarms),
                next_offered_after_success=offered[:4], kicad=kicad)


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    cases = []
    root, env, log = fresh(out, "route-ecc83")
    env["JOURNEY_DEMOS"] = os.environ.get("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos"))
    strip = Path(__file__).resolve().parents[2] / "opus-journeys" / "strip.py"
    subprocess.run([sys.executable, "-I", str(strip), "ecc83", "ecc83-pp", str(root / "work" / "ecc83")], check=True, capture_output=True, text=True, env=env)
    with Mcp(exe, root / "work", env, log) as s:
        r = s.call("do", path="ecc83/ecc83-pp.kicad_pro", save=True, limit=120, code="kelvin.apply('board.autoroute',{max_seconds:60,retry:true}); return 'routed'")
    cases.append(analyse("route ecc83 (stripped), save", r.text, kicad_check(env, root / "work" / "ecc83", "ecc83-pp")))
    root, env, log = fresh(out, "design-opamp2")
    with Mcp(exe, root / "work", env, log) as s:
        r = s.call("do", path="opamp2.kicad_pro", create=True, save=True, code=spec_js(SPECS["opamp2"], pad_connection="full") + "\nreturn kelvin.build(spec);")
    cases.append(analyse("design opamp2, build+finish+save", r.text, kicad_check(env, root / "work", "opamp2")))
    root, env, log = fresh(out, "setup")
    copy_demo("stickhub", root / "work" / "stickhub")
    with Mcp(exe, root / "work", env, log) as s:
        r = s.call("do", path="stickhub/StickHub.kicad_pro", save=True, setup={"board_stackup": {"preset": "jlcpcb-4-7628"}, "title_block": {"revision": "C"}})
    cases.append(analyse("setup stickhub, do {setup}", r.text, kicad_check(env, root / "work" / "stickhub", "StickHub")))
    report = dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), cases=cases)
    (out / "receipts.json").write_text(json.dumps(report, indent=1))
    for case in cases:
        print(json.dumps(case)[:900])


if __name__ == "__main__":
    main()
