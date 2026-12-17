"""Incremental change on a saved design: add two parts with kelvin.build and save, offline, isolated settings.

python3 -I -B change.py KELVIN OUT_DIR

Counterexample for "a second build only adds what is new": the rail nets of the change already carry a
PWR_FLAG from the first build, and the save is held by ERC errors the change itself created.
"""
import hashlib
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import Mcp, fresh, kicad_check  # noqa: E402
from design import SPECS, spec_js  # noqa: E402

FLAGS = 'return kelvin.symbols().filter(s => /PWR_FLAG/.test(s.lib_id || s.symbol || "")).map(s => s.ref || s.reference)'
ADD = '''const spec = {parts: [{ref:"R3", pick:"res 10k 0603"}, {ref:"D1", pick:"led 0603"}],
  nets: {"+12V":["R3.1"], "LED":["R3.2","D1.A"], "GND":["D1.K"]}, board:{place:"auto"}, finish:true};
return kelvin.build(spec).finish;'''


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    root, env, log = fresh(out, "change")
    with Mcp(exe, root / "work", env, log) as s:
        first = s.call("do", path="opamp2.kicad_pro", create=True, save=True, code=spec_js(SPECS["opamp2"], pad_connection="full") + "\nreturn kelvin.build(spec).finish;")
        before = s.call("do", code=FLAGS)
        change = s.call("do", save=True, code=ADD)
        after = s.call("do", code=FLAGS)
    holds = re.findall(r"^\s*(?:- )?no: (\S+)", change.text, re.M)
    report = dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(),
                  first_persisted="persisted: true" in first.text, flags_before=before.text.strip(), flags_after=after.text.strip(),
                  change_persisted="persisted: true" in change.text, change_holds=holds,
                  change_differs=re.findall(r'differs\[\d+\]: "?([^\n]+)', change.text), erc_spots=re.findall(r"Pins of type[^\n]+", change.text),
                  next=re.findall(r'^\s+"((?:render|do) [^"]*)"', change.text, re.M), change_reply=change.text[:3500])
    (out / "change.json").write_text(json.dumps(report, indent=1))
    print(json.dumps({k: v for k, v in report.items() if k != "change_reply"}, indent=1))


if __name__ == "__main__":
    main()
