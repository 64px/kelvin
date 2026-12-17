"""Run the installed design example, review the two board-only holes and deliver."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "opus-journeys"))
from findings import Mcp, fresh


def run(exe, folder, retry=False):
    root, env, log = fresh(folder, "finished")
    work = root / "work"
    guide = subprocess.check_output([exe, "ax", "setup", "--print"], env=env, cwd=work, text=True, encoding="utf-8", timeout=20)
    section = guide.split("## New design\n", 1)[1].split("## Existing project", 1)[0]
    spec = section.split("```js\n", 1)[1].split("```", 1)[0].strip().splitlines()
    with Mcp(exe, work, env, log) as s:
        code = "\n".join(spec)
        if retry:
            assert '"R1.2"' in code
            broken = code.replace('"R1.2"', '"R1.99"').replace("return kelvin.build(", "const ignored=kelvin.build(")
            denied = s.call("do", path="lamp.kicad_pro", create=True, save=True, code=broken + "\nreturn 1", deliver={"folder":"release"})
            assert all(x in denied.text for x in ("R1 has no pin 99", "persisted: false", "no: build_failed", "retry_build:", "status: skipped")), denied.text
            assert "PinHeader" not in denied.text and not (work / "release").exists()
            saved_spec = re.search(r"snapshot: (r[0-9]+)", denied.text)[1]
            patch = "const s=params.snapshot; s.nets.LED_A[0]='R1.2'; return kelvin.build(s)"
            preview = s.call("do", snapshot=saved_spec, code=patch.replace("kelvin.build(s)", "kelvin.build({...s,dry_run:true})"))
            assert "applied: false" in preview.text and "build_failed:" not in preview.text and "retry_build:" not in preview.text, preview.text
            result = s.call("do", snapshot=saved_spec, save=True, code=patch)
            print("Corrected a", len(code.encode()), "byte spec in", len(patch.encode()), "bytes of JavaScript")
        else:
            result = s.call("do", path="lamp.kicad_pro", create=True, save=True, code=code)
        text = result.text
        assert not result.error and all(x in text for x in ("finish:", "applied: true", "board_opens: 0", "no: rules_changed", "persisted: false")), text
        assert "do {save: true}" not in text and 'render {view:' not in text, text
        assert "rule_diff[2]:" in text and "added[1]: F.Cu" in text, text
        diff = text.split("rule_diff[2]:", 1)[1].split("rule_id:", 1)[0]
        assert sorted(re.findall(r"reference: (\S+)", diff)) == ["H1", "H2"], diff
        assert diff.count("before: null") == diff.count('settings: "allowed (false, false, true)"') == 2, diff
        assert diff.count('footprint: "MountingHole:MountingHole_2.2mm_M2"') == 2, diff
        assert not list(work.glob("**/*.gbr"))
        token = re.search(r"rule_id: (\S+)", text)[1]
        reply = s.call("do", save=True, expected_rules=token, deliver={"folder": "release"})
        assert not reply.error and all(x in reply.text for x in ("persisted: true", "delivered: true", "0 errors, 0 unconnected", "0 mismatches")), reply.text
        package, = (work / "release").iterdir()
        files = list(package.iterdir())
        assert {"bom.csv", "cpl.csv", "lamp-F_Cu.gtl", "lamp-B_Cu.gbl", "lamp-NPTH.drl"} <= {f.name for f in files}
        assert all(f.stat().st_size > 0 for f in files)
        print("2 calls after correction," if retry else "2 calls,", len(files), "files,", len(text.encode()) + len(reply.text.encode()), "reply bytes")
    with Mcp(exe, work, env, log) as reopened:
        report = reopened.call("do", path="lamp.kicad_pro", code="const d=kelvin.drc({parity:true,refill:true});return [d.errors,d.warnings,d.unconnected.length,kelvin.erc().errors,d.zone_fill.complete]")
        assert "result[5]: 0,0,0,0,true" in report.text, report.text
        print("Fresh process verified DRC, ERC, parity, refill and connectivity.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        run(Path(sys.argv[1]).resolve(), Path(d), "--retry" in sys.argv)
