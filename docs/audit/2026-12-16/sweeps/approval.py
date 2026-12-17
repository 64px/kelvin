"""Check the approval on a real project, including stale, changed and reused offers."""
from pathlib import Path
import re
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "opus-journeys"))
from findings import Mcp, fresh, SPEC, ROUTE_POUR


def run(exe, out, case):
    root, env, log = fresh(out, case)
    work = root / "work"
    with Mcp(exe, work, env, log) as m:
        built = m.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return 'built'")
        match = re.search(r"rule_id: (\S+)", built.text)
        assert match, built.text
        project = work / "lamp.kicad_pcb"
        before = project.read_bytes()
        if case == "stale":
            edited = m.call("do", code='return kelvin.apply("board.set_title_block",{revision:"B"})')
            assert not edited.error and "applied: true" in edited.text, edited.text
        extra = 'kelvin.apply("constraints.set", {min_clearance_mm:0.11});' if case == "changed" else ""
        result = m.call("do", code=ROUTE_POUR + "\n" + extra + "\nreturn 1", expected_rules=match[1], checkpoint="placed", save=True)
        assert not result.error, result.text
        if case == "exact":
            assert "persisted: true" in result.text and before != project.read_bytes(), result.text
            again = m.call("do", expected_rules=match[1], checkpoint="placed", save=True)
            assert "rule_mismatch" in again.text, again.text
        else:
            assert "rule_mismatch" in result.text and before == project.read_bytes(), result.text
        print(case, "passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        for case in ("exact", "stale", "changed"):
            run(Path(sys.argv[1]).resolve(), Path(d), case)
