"""Execute examples returned by search. Check a saved delivery and a schematic edit on a scratch copy."""
import ast
import base64
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-14"))
from workflows import Session

binary = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
demo = Path(os.environ["KELVIN_REF"]) / "kicad/demos/stickhub"
source = Path("crates/ax/src/cli/bounded_tests.rs").read_text()
checks = {}


def check(name, ok, detail):
    checks[name] = {"pass": bool(ok), "evidence": str(detail)[:500]}
    print(name, bool(ok), flush=True)


def search(session, question):
    response = session.call("search", query=question, format="json")
    return json.loads(response.text)


def exports(folder):
    folder.mkdir()
    (folder / "design.kicad_pcb").write_text(source.split('const BOARD: &str = r#"', 1)[1].split('"#;', 1)[0])
    (folder / "design.kicad_sch").write_text(ast.literal_eval(source.split("const SCHEMATIC: &str = ", 1)[1].split(";\n", 1)[0]))
    project = folder / "design.kicad_pro"
    project.write_text("{}")
    with Session(folder, graded=True, executable=binary) as session:
        assert not session.call("open", path=str(project)).error
        parts = session.call(code="""
          const [choice,invalid]=kelvin.lib.resolve([{symbol:"Switch:SW_Push",footprint_query:"SW_Push"},
            {symbol:"Switch:SW_Push",footprint_query:"SW_Push",footprint:"X:Y"}]);
          return choice.status==="needs_footprint" && !choice.footprint &&
            choice.candidates?.some(name=>name.includes("SW_Push")) && invalid.status==="error" ? "choices only" : choice;
        """)
        check("footprint choices", not parts.error and "choices only" in parts.text, parts.text)
        for verb in ("status", "diff", "log"):
            top = search(session, "git " + verb)["results"]
            check("git " + verb, any(row.startswith("vcs." + verb) for row in top[:3]), top)
        for fmt, question in [
            ("step", "export 3D STEP file of board"), ("odb", "export ODB++ manufacturing archive"),
            ("ipc2581", "export IPC-2581 file"), ("ipcd356", "export IPC-D-356 netlist test file"),
            ("gencad", "export GenCAD file"), ("pos", "export component placement pos file"),
            ("stats", "export board statistics json"), ("netlist", "export schematic netlist"),
            ("bom", "export schematic BOM csv"), ("python-bom", "export BOM with python script"),
            ("pdf", "export schematic to PDF"),
        ]:
            reply = search(session, question)
            recipe = reply.get("recipe", "")
            if 'command:"job.run",args:' not in recipe:
                check(fmt, False, reply.get("results"))
                continue
            args, _ = json.JSONDecoder().raw_decode(recipe.split('command:"job.run",args:', 1)[1])
            argv = args["argv"]
            assert argv[2] == fmt
            file = folder / argv[argv.index("-o") + 1]
            assert file.resolve().is_relative_to(folder.resolve()) and not file.exists()
            run = session.call(plan=[{"command":"job.run", "args":args}])
            check(fmt, not run.error and file.is_file() and file.stat().st_size and
                  any(row.startswith("job.run(") for row in reply["results"][:5]), run.text)
        for question in ("export PCB PDF", "generate schematic STEP", "read a BOM", "generate placement areas for these sheets"):
            check(question, 'command:"job.run"' not in search(session, question).get("recipe",""), "no incompatible plan")


def scratch(folder):
    shutil.copytree(demo, folder)
    folder.chmod(folder.stat().st_mode | 0o700)
    for path in folder.rglob("*"):
        path.chmod(path.stat().st_mode | 0o200)
    return folder / "StickHub.kicad_pro"


def inspect(folder):
    project = scratch(folder)
    with Session(folder, graded=True, executable=binary) as session:
        assert not session.call("open", path=str(project)).error
        invalid = session.call(code="return kelvin.tryLabels(null)")
        check("label guidance", invalid.error and "candidates" in invalid.text and "TypeError" not in invalid.text, invalid.text)
        setup = session.call(code="return Object.keys(kelvin.setup())")
        check("setup", "constraints" in setup.text and "board_layers" in setup.text, setup.text)
        code = 'const r=kelvin.symbols().find(s=>s.reference==="R1"); kelvin.apply("item.move",{ids:[r.id],dx:mm(20),dy:0}); return r.reference;'
        answer = session.rpc("tools/call", dict(name="do", arguments=dict(code=code, look="R1")))
        text = "\n".join(item["text"] for item in answer["content"] if item["type"]=="text")
        (out / "schematic.txt").write_text(text)
        images = [item["data"] for item in answer["content"] if item["type"]=="image"]
        if images:
            (out / "schematic.png").write_bytes(base64.b64decode(images[0]))
        check("schematic", images and "drc.local" not in text and "view: schematic" in text and "erc:" in text, text)
        assert not session.call(undo="undo").error


def delivery(folder):
    project = scratch(folder)
    with Session(folder, graded=True, executable=binary) as session:
        assert not session.call("open", path=str(project)).error
        result = session.call(save=True, deliver={"folder":"fab_out","house":"kicad"})
        deliveries = folder / "fab_out"
        assert deliveries.exists(),result.text
        sub, = deliveries.iterdir()
        def verify():
            return session.call(code='const r=kelvin.fab.check({folder:"fab_out"}); return {path:r.folder,ok:r.ok,issues:r.problems.map(p=>p.check)};')
        checked = verify()
        check("parent", "ok: true" in checked.text and sub.name in checked.text, checked.text)
        def cli(path):
            return subprocess.run([binary,"fab","check",project,path,"--json"], cwd=folder, text=True, capture_output=True, timeout=60)
        absolute = cli(sub)
        check("absolute", absolute.returncode==0 and json.loads(absolute.stdout)["ok"], absolute.stderr or absolute.stdout)
        check("outside", cli(folder.parent).returncode==3, "outside project refused")
        other = deliveries / "kicad-111111111111"
        shutil.copytree(sub, other)
        multi = verify()
        check("ambiguous", multi.error and sub.name in multi.text and other.name in multi.text, multi.text)
        other.rename(folder / "second")
        next(sub.glob("*.gtl")).unlink()
        changed = verify()
        check("tamper", "ok: false" in changed.text and "no_fab_files" not in changed.text, changed.text)


with tempfile.TemporaryDirectory() as name:
    for key in ("HOME","USERPROFILE","APPDATA","LOCALAPPDATA","XDG_CONFIG_HOME","KELVIN_CONFIG_HOME","KELVIN_KICAD_CONFIG"):
        os.environ[key] = name
    os.environ["KELVIN_OFFLINE"] = "1"
    exports(Path(name) / "exports")
    inspect(Path(name) / "change")
    delivery(Path(name) / "deliver")
(out / "checks.json").write_text(json.dumps(checks, indent=2))
if "--check" in sys.argv:
    assert all(row["pass"] for row in checks.values()), [key for key,row in checks.items() if not row["pass"]]
