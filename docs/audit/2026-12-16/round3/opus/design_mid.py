"""A mid-size design written for this audit: ATmega328P on USB-C power, 23 parts and 4 holes, built, poured, saved and delivered.

python3 -I -B design_mid.py KELVIN OUT [variant ...]
Variants: guide (the guide's single call), names (pin names a model writes from memory: XTAL1, ~{RESET}), noholes, solid (noholes with pad_connection full).
Recovery for a starved thermal is round 2's: solid pad connection on the GND zones.
Policy after the first call: approve only the build's own rule rows; otherwise stop. KiCad then checks the saved files.
"""
import json, re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, dump, field, fresh, holds, kicad_check, row  # noqa: E402

PARTS = [
    {"ref": "J1", "symbol": "Connector:USB_C_Receptacle_PowerOnly_6P", "footprint": "Connector_USB:USB_C_Receptacle_GCT_USB4135-GF-A_6P_TopMnt_Horizontal"},
    {"ref": "R1", "pick": "res 5.1k 0603"}, {"ref": "R2", "pick": "res 5.1k 0603"},
    {"ref": "U1", "symbol": "Regulator_Linear:AMS1117-3.3", "footprint": "Package_TO_SOT_SMD:SOT-223-3_TabPin2"},
    {"ref": "C1", "pick": "cap 10uF 0805"}, {"ref": "C2", "pick": "cap 10uF 0805"},
    {"ref": "U2", "symbol": "MCU_Microchip_ATmega:ATmega328P-A", "footprint": "Package_QFP:TQFP-32_7x7mm_P0.8mm"},
    {"ref": "C3", "pick": "cap 100nF 0603"}, {"ref": "C4", "pick": "cap 100nF 0603"}, {"ref": "C5", "pick": "cap 100nF 0603"}, {"ref": "C6", "pick": "cap 100nF 0603"},
    {"ref": "Y1", "symbol": "Device:Crystal", "footprint": "Crystal:Crystal_SMD_3215-2Pin_3.2x1.5mm"},
    {"ref": "C7", "pick": "cap 22pF 0603"}, {"ref": "C8", "pick": "cap 22pF 0603"},
    {"ref": "R3", "pick": "res 10k 0603"},
    {"ref": "SW1", "symbol": "Switch:SW_Push", "footprint": "Button_Switch_SMD:SW_SPST_TL3342"},
    {"ref": "J2", "symbol": "Connector_Generic:Conn_02x03_Odd_Even", "footprint": "Connector_PinHeader_2.54mm:PinHeader_2x03_P2.54mm_Vertical"},
    {"ref": "J3", "symbol": "Connector_Generic:Conn_01x04", "footprint": "Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"},
    {"ref": "R4", "pick": "res 4.7k 0603"}, {"ref": "R5", "pick": "res 4.7k 0603"},
    {"ref": "D1", "pick": "led 0603"}, {"ref": "R6", "pick": "res 1k 0603"},
    {"ref": "D2", "pick": "led 0603"}, {"ref": "R7", "pick": "res 1k 0603"},
]
NETS = {
    "VBUS": ["J1.A9", "J1.B9", "U1.3", "C1.1"],
    "GND": ["J1.A12", "J1.B12", "J1.SH", "R1.2", "R2.2", "U1.1", "C1.2", "C2.2", "U2.3", "U2.5", "U2.21", "C3.2", "C4.2", "C5.2", "C6.2", "C7.2", "C8.2", "SW1.2", "J2.6", "J3.2", "D1.K", "D2.K"],
    "CC1": ["J1.A5", "R1.1"], "CC2": ["J1.B5", "R2.1"],
    "+3V3": ["U1.2", "C2.1", "U2.4", "U2.6", "U2.18", "C3.1", "C4.1", "C5.1", "R3.1", "J2.2", "J3.1", "R4.1", "R5.1", "R6.1"],
    "AREF": ["U2.20", "C6.1"], "XTAL1": ["U2.7", "Y1.1", "C7.1"], "XTAL2": ["U2.8", "Y1.2", "C8.1"],
    "RESET": ["U2.29", "R3.2", "SW1.1", "J2.5"], "MOSI": ["U2.15", "J2.4"], "MISO": ["U2.16", "J2.1"], "SCK": ["U2.17", "J2.3", "R7.1"],
    "LED_PWR": ["R6.2", "D1.A"], "LED_SCK": ["R7.2", "D2.A"], "SDA": ["U2.27", "J3.3", "R4.2"], "SCL": ["U2.28", "J3.4", "R5.2"],
}
NAMES = {"U2.7": "U2.XTAL1", "U2.8": "U2.XTAL2", "U2.29": "U2.~{RESET}", "U2.20": "U2.AREF", "U2.18": "U2.AVCC"}


FIX_POUR = 'const z=kelvin.find({kind:"zone",fields:["id","net"]}).filter(z=>z.net==="GND").map(z=>z.id); kelvin.apply("board.edit_zone",{selection:z,pad_connection:"full"}); kelvin.apply("zone.fill",{}); return z.length;'


def spec(variant):
    nets = {k: [NAMES.get(p, p) if variant == "names" else p for p in v] for k, v in NETS.items()}
    holes = 0 if variant in ("noholes", "solid") else 4
    return {"parts": PARTS, "nets": nets, "board": {"place": "auto", "size_mm": [50, 40], "holes": holes}}


def code(variant):
    return ("const spec = " + json.dumps(spec(variant)) + ";\n"
            'return kelvin.build({...spec, finish:{pour:{net:"GND", layers:["F.Cu","B.Cu"]' + (', pad_connection:"full"' if variant == "solid" else "") + '}}});')


def journey(exe, out, variant):
    root, env, log = fresh(out, f"m328-{variant}")
    steps = []
    with Mcp(exe, root / "work", env, log) as s:
        first = s.call("do", path="m328.kicad_pro", create=True, save=True, deliver={"folder": "fab"}, code=code(variant))
        steps.append(row("build+finish+save+deliver", first))
        reply = first
        for _ in range(3):
            rid = field(reply.text, "rule_id")
            if "persisted: true" in reply.text:
                break
            if rid and "rules_changed" in holds(reply.text):
                reply = s.call("do", save=True, expected_rules=rid, deliver={"folder": "fab"})
                steps.append(row("expected_rules+save+deliver", reply))
            elif "new_error" in holds(reply.text) and "starved_thermal" in reply.text:
                reply = s.call("do", save=True, deliver={"folder": "fab"}, code=FIX_POUR)
                steps.append(row("solid-pour+save+deliver", reply))
            else:
                break
    work = root / "work"
    saved = "persisted: true" in reply.text
    check = kicad_check(env, work, "m328") if saved else {}
    fab = sorted(p.name for p in (work / "fab").rglob("*") if p.is_file()) if (work / "fab").exists() else []
    return dict(variant=variant, steps=steps, saved=saved, delivered="delivered: true" in reply.text, fab_files=len(fab), kicad=check,
                first_reply=first.text, last_reply=reply.text if reply is not first else None)


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    runs = []
    for variant in sys.argv[3:] or ["guide", "names", "noholes"]:
        run = journey(exe, out, variant)
        runs.append(run)
        print(variant, [(st["step"], st["bytes"], st["holds"], st["persisted"], st["seconds"]) for st in run["steps"]], run["kicad"], run["fab_files"], flush=True)
        dump(out, "design_mid.json", runs)


if __name__ == "__main__":
    main()
