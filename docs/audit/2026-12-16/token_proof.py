"""Check the installed guide and real MCP on scratch boards. Pass a Kelvin binary and a scratch output directory."""
import base64
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-14"))
from workflows import Session

exe = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(exist_ok=True)
source = Path("crates/plugins/src/tests_agent.rs").read_text()
board = source.split('const BOARD: &str = r#"', 1)[1].split('"#;', 1)[0].replace('(at 110 110)', '(at 110 110) (attr smd)')
board = board.replace('(25 ', '(5 "F.SilkS" user) (7 "B.SilkS" user) (25 ', 1)
report = {}


def install(root):
    profile = root / "client" / ".claude"
    profile.mkdir(parents=True)
    env = dict(os.environ, CLAUDE_CONFIG_DIR=str(profile))
    for key in ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_CONFIG_HOME", "KELVIN_CONFIG_HOME", "KELVIN_KICAD_CONFIG"]:
        env[key] = str(root)
    def run():
        subprocess.run([exe, "ax", "setup", "--install", "claude-code"], cwd=root, env=env, capture_output=True, check=True)
        return {p.name: p.read_bytes() for p in (profile / "skills" / "kelvin").iterdir() if p.is_file()}
    first = run()
    assert first == run(), "reinstall changed files"
    links = re.findall(r"\]\((kelvin-[\w-]+\.md)\)", first["SKILL.md"].decode())
    assert all(topic in first for topic in links), links
    for name, content in first.items():
        (out / name).write_bytes(content)
    report["installed"] = {key: len(data) for key, data in first.items()}


def run(root):
    path = root / "r.kicad_pcb"
    path.write_text(board)
    with Session(root, graded=True, executable=exe) as s:
        def log(name, **args):
            response = s.rpc("tools/call", dict(name="do", arguments=args))
            text = []
            for block in response["content"]:
                if block["type"] == "image":
                    (out / (name + ".png")).write_bytes(base64.b64decode(block["data"]))
                else:
                    text.append(block["text"])
            report[name] = "\n".join(text)
        s.call("open", path=str(path))
        for face in ("front", "back"):
            got = s.call("render", side=face, layers=["F.SilkS","Edge.Cuts"], size=480)
            report[face] = [got.error, got.images, got.text]
        log("keepouts", code='return kelvin.lib.footprint("RF_Module:ESP32-C6-MINI-1").keepouts')
        layouts = """const text = x => ({at:[mm(x),mm(118)],layer:"F.SilkS",text:"IN"});
        return kelvin.tryLabels({candidates:[[text(106),text(106)],[text(115),text(125)]]})"""
        count = 'return kelvin.find({kind:"text",text:"IN"}).length'
        log("preview", code=layouts.replace("{candidates:", "{preview:true,candidates:"))
        log("preview_count", code=count)
        log("labels", code=layouts, look=True)
        log("count", code=count)
        log("undo", undo="undo")
        log("undo_count", code=count)
        move = 'return kelvin.apply("item.move",{ids:["R1"],dx:mm(1)})'
        log("malformed", code=move, look=12)
        log("focus", code=move, look="R1")
        log("missing", code=move, look="R404")
        log("at", code='return kelvin.footprints().map(f=>f.x)')
    assert path.read_text() == board
    sibling = root / "other.kicad_pcb"
    sibling.write_text(board)
    with Session(root, graded=True, executable=exe) as s:
        s.call("open", path=str(sibling))
        log("sibling", recover="load")
    with Session(root, graded=True, executable=exe) as s:
        s.call("open", path=str(path))
        log("recover", recover="load")
        log("draft", code='return kelvin.footprints().map(f=>f.x)')
    assert path.read_text() == sibling.read_text() == board
    folder = root / "fab"
    folder.mkdir()
    (folder / "bom.csv").write_text('Ref,Val\nR1,"Value, tolerance"\n')
    for name, attrs, cpl in [("fitted", "smd", "R1,10k\n"), ("missing_smd", "smd", ""), ("dnp", "smd dnp", "")]:
        path.write_text(board.replace("(attr smd)", "(attr " + attrs + ")"))
        (folder / "cpl.csv").write_text("Ref,Val\n" + cpl)
        got = subprocess.run([exe, "fab", "check", path, "fab", "--json"], cwd=root, capture_output=True, text=True)
        result = json.loads(got.stdout)
        report[name] = [result.get("assembly_files"), [p["check"] for p in result["problems"] if p["check"] == "missing_placements"]]


with TemporaryDirectory() as directory:
    root = Path(directory).resolve()
    install(root)
    for key in ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_CONFIG_HOME", "KELVIN_CONFIG_HOME", "KELVIN_KICAD_CONFIG"]:
        os.environ[key] = str(root)
    run(root)
(out / "observed.json").write_text(json.dumps(report, indent=2))
for key, value in report.items():
    print(key, str(value)[:140].replace("\n", " "))

if "--check" in sys.argv:
    assert report["front"][:2] == [False, 1]
    assert report["back"][:2] == [True, 0] and "outside" in report["back"][2]
    assert "-21.6,-26,21.6,-5.6" in report["keepouts"] and "tracks,vias,pads,copperpour,footprints" in report["keepouts"]
    assert "accepted: 1" in report["preview"] and "applied: false" in report["preview"]
    assert report["preview_count"] == "result: 0"
    assert "reason: checks_failed" in report["labels"] and "accepted: 1" in report["labels"]
    assert report["count"] == "result: 2" and "removed: 2" in report["undo"] and report["undo_count"] == "result: 0"
    assert "look takes" in report["malformed"] and "109,108,113,112" in report["focus"]
    assert "look_failed" in report["missing"] and "applied: true" in report["missing"]
    assert report["at"] == report["draft"] == "result[1]: 112000000"
    assert "nothing to recover" in report["sibling"] and "written: false" in report["recover"]
    assert report["fitted"] == [[{"file": "bom.csv", "rows": 1}, {"file": "cpl.csv", "rows": 1}], []]
    assert report["missing_smd"][1] == ["missing_placements"] and report["missing_smd"][0][1]["missing_smd"] == ["R1"]
    assert report["dnp"][1] == []
