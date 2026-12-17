"""Independent design journeys through kelvin.build({finish}) on one binary, offline, isolated settings.

python3 -I -B design.py KELVIN OUT_DIR [SPEC...]

Specs are written for this audit (no benchmark prompt). Each spec runs the guide's one-call path
(build with finish and save) and then a fixed recovery policy: approve the build's own rule rows,
and for a self-inflicted pour error set solid pad connections on the build's zones. Every call is
logged; KiCad's own KiCad CLI then checks the saved files with isolated settings.
"""
import hashlib
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import Mcp, fresh, field, kicad_check  # noqa: E402

CONN2 = 'symbol:"Connector_Generic:Conn_01x02", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical"'
SPECS = {
    "blink555": dict(parts=[
        '{ref:"U1", symbol:"Timer:NE555P", footprint:"Package_DIP:DIP-8_W7.62mm"}',
        '{ref:"R1", pick:"res 1k 0603"}', '{ref:"R2", pick:"res 47k 0603"}', '{ref:"R3", pick:"res 330 0603"}',
        '{ref:"C1", pick:"cap 10uF 0805"}', '{ref:"C2", pick:"cap 10nF 0603"}', '{ref:"C3", pick:"cap 100nF 0603"}',
        '{ref:"D1", pick:"led 0603"}', '{ref:"J1", ' + CONN2 + '}'],
        nets='{"+5V":["J1.1","U1.8","U1.4","R1.1","C3.1"], "DIS":["U1.7","R1.2","R2.1"], "THR":["U1.6","U1.2","R2.2","C1.1"], "CV":["U1.5","C2.1"], "OUT":["U1.3","R3.1"], "LED":["R3.2","D1.A"], "GND":["J1.2","U1.1","C1.2","C2.2","C3.2","D1.K"]}',
        size=[40, 30], holes=2),
    "rs485": dict(parts=[
        '{ref:"U1", symbol:"Interface_UART:MAX485E", footprint:"Package_SO:SOIC-8_3.9x4.9mm_P1.27mm"}',
        '{ref:"J1", symbol:"Connector_Generic:Conn_01x04", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"}',
        '{ref:"J2", symbol:"Connector_Generic:Conn_01x03", footprint:"TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-3_1x03_P5.00mm_Horizontal"}',
        '{ref:"R1", pick:"res 120 0805"}', '{ref:"R2", pick:"res 680 0603"}', '{ref:"R3", pick:"res 680 0603"}',
        '{ref:"C1", pick:"cap 100nF 0603"}'],
        nets='{"+5V":["J1.1","U1.8","R2.1","C1.1"], "RO":["U1.1","J1.2"], "DE":["U1.2","U1.3","J1.3"], "DI":["U1.4","J1.4"], "A":["U1.6","J2.1","R1.1","R2.2"], "B":["U1.7","J2.2","R1.2","R3.1"], "GND":["U1.5","J2.3","R3.2","C1.2"]}',
        size=[45, 30], holes=4),
    "opamp2": dict(parts=[
        '{ref:"U1", symbol:"Amplifier_Operational:LM358", footprint:"Package_SO:SOIC-8_3.9x4.9mm_P1.27mm"}',
        '{ref:"J1", symbol:"Connector_Generic:Conn_01x06", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x06_P2.54mm_Vertical"}',
        '{ref:"R1", pick:"res 10k 0603"}', '{ref:"R2", pick:"res 10k 0603"}', '{ref:"C1", pick:"cap 100nF 0603"}', '{ref:"C2", pick:"cap 10uF 0805"}'],
        nets='{"+12V":["J1.1","U1.8","C1.1","C2.1"], "INA":["J1.2","R1.1"], "INA_F":["R1.2","U1.3"], "OUTA":["U1.1","U1.2","J1.3"], "INB":["J1.4","R2.1"], "INB_F":["R2.2","U1.5"], "OUTB":["U1.7","U1.6","J1.5"], "GND":["J1.6","U1.4","C1.2","C2.2"]}',
        size=[35, 25], holes=0),
    "ldo_usb": dict(parts=[
        '{ref:"J1", symbol:"Connector:USB_B_Micro", footprint:"Connector_USB:USB_Micro-B_Molex-105017-0001"}',
        '{ref:"U1", symbol:"Regulator_Linear:AP2112K-3.3", footprint:"Package_TO_SOT_SMD:SOT-23-5"}',
        '{ref:"C1", pick:"cap 1uF 0603"}', '{ref:"C2", pick:"cap 1uF 0603"}', '{ref:"R1", pick:"res 1k 0603"}', '{ref:"D1", pick:"led 0603"}',
        '{ref:"J2", symbol:"Connector_Generic:Conn_01x03", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x03_P2.54mm_Vertical"}'],
        nets='{"VBUS":["J1.1","U1.1","U1.3","C1.1"], "+3V3":["U1.5","C2.1","R1.1","J2.1"], "LED":["R1.2","D1.A"], "GND":["J1.5","J1.SH","U1.2","C1.2","C2.2","D1.K","J2.3"], "SIG":["J2.2","J1.4"]}',
        size=[30, 25], holes=2),
}
SPECS["rs485_badfp"] = dict(SPECS["rs485"], parts=[p.replace("TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-3_1x03_P5.00mm_Horizontal", "TerminalBlock:TerminalBlock_bornier-3_P5.08mm") for p in SPECS["rs485"]["parts"]])
SPECS["blink555_tight"] = dict(SPECS["blink555"], size=[18, 14])


def spec_js(spec, pour_layers=("F.Cu", "B.Cu"), pad_connection=None):
    pour = {"net": "GND", "layers": list(pour_layers)}
    if pad_connection:
        pour["pad_connection"] = pad_connection
    return ("const spec = {parts: [" + ", ".join(spec["parts"]) + "], nets: " + spec["nets"] +
            f', board: {{place:"auto", size_mm:{json.dumps(spec["size"])}, holes:{spec["holes"]}}}, finish: {{pour: {json.dumps(pour)}}}}};')


FIX_POUR = 'const z=kelvin.find({kind:"zone",fields:["id","net"]}).filter(z=>z.net==="GND").map(z=>z.id); kelvin.apply("board.edit_zone",{selection:z,pad_connection:"full"}); kelvin.apply("zone.fill",{}); return z.length;'


def holds(text):
    return re.findall(r"^\s*(?:- )?no: (\S+)", text, re.M)


def journey(exe, out, name, variant):
    spec = SPECS[name]
    root, env, log = fresh(out, f"{name}-{variant}")
    stem = name
    pad = "full" if variant == "solid" else None
    calls = []
    with Mcp(exe, root / "work", env, log) as s:
        startup = dict(instructions=len(s.instructions.encode()), tools=s.tools_bytes)
        first = s.call("do", path=f"{stem}.kicad_pro", create=True, save=True, code=spec_js(spec, pad_connection=pad) + "\nreturn kelvin.build(spec);")
        calls.append(("build+finish+save", first))
        reply = first
        for _ in range(4):
            if reply.error or re.search(r"^result:\n  error: ", reply.text, re.M) or re.search(r"^\s+applied: false", reply.text, re.M):
                break
            if "persisted: true" in reply.text:
                break
            held = holds(reply.text)
            rid = field(reply.text, "rule_id")
            code = FIX_POUR if "new_error" in held and re.search(r"starved_thermal|isolated_copper|zone", reply.text) else None
            args = dict(save=True)
            if rid and "rules_changed" in held:
                args["expected_rules"] = rid
            if code:
                args["code"] = code
            if len(args) == 1:
                break
            reply = s.call("do", **args)
            calls.append(("+".join(k for k in args if k != "save") + "+save", reply))
    work = root / "work"
    built = "persisted: true" in reply.text and not re.search(r"^result:\n  error: ", first.text, re.M) and not re.search(r"^\s+applied: false", first.text, re.M)
    check = kicad_check(env, work, stem) if built else {}
    finish = re.search(r"  finish:\n((?:    .*\n)+)", first.text)
    return dict(spec=name, variant=variant, startup=startup,
                calls=[dict(step=step, bytes=len(r.text.encode()), error=r.error, holds=holds(r.text), persisted="persisted: true" in r.text,
                            differs=re.findall(r'differs\[\d+\]: "?([^\n]+)', r.text)[:3], next=re.findall(r'^\s+"((?:render|do) [^"]*)"', r.text, re.M)[:3]) for step, r in calls],
                finish=finish.group(1) if finish else None, persisted="persisted: true" in reply.text, built=built, kicad=check,
                spec_error=re.findall(r"^  problems\[\d+\][^\n]*\n((?:    .*\n)+)", first.text, re.M)[:1],
                rows=[dict(tool=r.get("tool"), request_bytes=r.get("request_bytes"), reply_bytes=r["reply_bytes"], image_tokens=r.get("image_tokens", 0)) for r in log.rows if r["kind"] == "mcp"],
                first_reply=first.text)


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    names = sys.argv[3:] or list(SPECS)
    report = dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), runs=[])
    for name in names:
        for variant in ("guide", "solid"):
            run = journey(exe, out, name, variant)
            report["runs"].append(run)
            print(name, variant, "calls", len(run["calls"]), "built", run["built"], "persisted", run["persisted"], [c["holds"] for c in run["calls"]], run["kicad"], flush=True)
            (out / "design.json").write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
