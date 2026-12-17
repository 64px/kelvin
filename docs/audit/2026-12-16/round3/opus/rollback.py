"""Rollback contract: a script that edits then throws, and a failed build after a successful edit in the same script.
python3 -I -B rollback.py KELVIN OUT"""
import json, re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, demo, dump, fresh, row  # noqa: E402

exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
root, env, log = fresh(out, "rollback")
folder = demo(root, "pic_programmer")
pos = 'const f=kelvin.footprint("R1"); return [f.x,f.y];'
rows = []
with Mcp(exe, folder, env, log) as s:
    a = s.call("do", path="pic_programmer.kicad_pro", code=pos)
    b = s.call("do", code='kelvin.apply("item.move",{ids:[kelvin.footprint("R1").id],dx:mm(5)}); throw new Error("stop");')
    c = s.call("do", code=pos)
    d = s.call("do", save=True, code='kelvin.apply("item.move",{ids:[kelvin.footprint("R1").id],dx:mm(5)}); return kelvin.build({parts:[{ref:"U9",symbol:"MCU_Microchip_ATmega:ATmega328P-AU"}],nets:{}});')
    e = s.call("do", code=pos)
    for name, r in zip("abcde", (a, b, c, d, e)):
        rows.append(dict(call=name, **row(name, r), text=r.text[:1500]))
on_disk = re.search(r'\(property "Reference" "R1"', (folder / "pic_programmer.kicad_pcb").read_text()) is not None
dump(out, "rollback.json", rows)
for r in rows:
    print(r["call"], r["bytes"], r["persisted"], r["holds"], r["text"][:600].replace("\n", " | "))
