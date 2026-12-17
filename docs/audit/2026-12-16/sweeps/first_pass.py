"""Check recovery, refusals and explicit grouped pin names through a real MCP process."""
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round2/opus"))
from design import SPECS, spec_js
from r2 import Mcp, fresh

def check(exe, out, case):
    root, env, log = fresh(out, case)
    work = root / "work"
    path = "part.kicad_pro"
    with Mcp(exe, work, env, log) as server:
        if case in ("rs485_badfp", "blink555_tight"):
            code = spec_js(SPECS[case]) + "\nreturn kelvin.build(spec)"
            reply = server.call("do", path=path, create=True, code=code, save=True, deliver={"folder":"fab"})
            assert not reply.error and all(x in reply.text for x in ("no: build_failed","persisted: false","status: skipped")), reply.text
            assert not (work / "fab").exists()
        elif case == "rules":
            project = work / path
            project.write_text("{}")
            (work / "part.kicad_pcb").write_text('(kicad_pcb (version 20241229) (generator pcbnew) (net 1 "+5V"))')
            reply = server.call("do", path=path, save=True, code="kelvin.apply('netclass.assign',{netclass:'Default', patterns:['+5V']});return 1")
            assert "persisted: false" in reply.text and project.read_text() == "{}", reply.text
            token = re.search(r"rule_id: (\S+)", reply.text)
            assert token and "(absent)" in reply.text and "netclass_assignments" in reply.text, reply.text
            saved = server.call("do", save=True, expected_rules=token[1])
            assert "persisted: true" in saved.text and "rule_id:" not in saved.text and "+5V" in project.read_text(), saved.text
        else:
            code = """return kelvin.build({parts:[{ref:"U1",symbol:"Sensor_Pressure:BMP280"}],
                nets:{"GND":["U1.GND[*]"],"+3V3":["U1.6","U1.8"]}, unused:"no_connect"})"""
            reply = server.call("do", path=path, create=True, code=code)
            assert not reply.error and "applied: true" in reply.text and "error: spec" not in reply.text, reply.text
            both = server.call("do",code='return kelvin.find({kind:"pin",ref:"U1",fields:["pin","net"]}).filter(p=>p.net==="GND").map(p=>p.pin).sort()')
            assert "U1.1" in both.text and "U1.7" in both.text, both.text
            ambiguous = server.call("do", code=code.replace("[*]", ""))
            assert "matches pins" in ambiguous.text and "GND[*]" in ambiguous.text, ambiguous.text
    print(case, "passed", flush=True)

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        for case in sys.argv[2:] or ["rules","pins","rs485_badfp","blink555_tight"]:
            check(Path(sys.argv[1]).resolve(), Path(folder), case)
