"""Run read, edit, recovery and preview contracts through a real standalone Kelvin MCP server."""
import base64
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-14"))
from workflows import Session

exe = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
record = {}
source = Path("crates/plugins/src/tests_agent.rs").read_text()
board = source.split('const BOARD: &str = r#"', 1)[1].split('"#;', 1)[0]
guide = Path("crates/ax/src/ax/shell.rs").read_text()


def run(s, tag, **args):
    result = s.rpc("tools/call", dict(name="do", arguments=args))
    text = []
    for block in result["content"]:
        if block["type"] == "image":
            (out / (tag + ".png")).write_bytes(base64.b64decode(block["data"]))
        else:
            text.append(block["text"])
    record[tag] = dict(error=bool(result.get("isError")), text="\n".join(text),
                       images=len(result["content"]) - len(text))
    print(tag, "refused" if record[tag]["error"] else "ok", record[tag]["images"], flush=True)


def contents(folder):
    return {p.relative_to(folder): p.read_bytes() for p in folder.rglob("*") if p.is_file() and p.suffix in
            [".kicad_pcb", ".kicad_pro", ".kicad_mod", ".kicad_sym", ".kicad_sch"]}


def design(folder):
    example = guide.split("## New design\n", 1)[1].split("```js\n", 1)[1].split("```", 1)[0]
    with Session(folder, graded=True, executable=exe) as s:
        run(s, "build", path=str(folder / "test.kicad_pro"), create=True, code=example, wait=180)
        run(s, "power", code="""const ground=kelvin.find("power","GND");
          const first=ground[0];
          const near=kelvin.find("power",{value:"GND",near:[first.x,first.y],radius:0});
          const flags=kelvin.find("powers",{name:"PWR_FLAG"});
          const other=kelvin.find("symbol");
          const labels=kelvin.find("label","LED_A");
          return [ground.length,flags.length,other.length,labels.length,near.length,
             Number(near[0].id===first.id && first.id.length===36 && first.sheet==="/"),
             kelvin.find("symbol",{near:"R1",radius:0})[0].ref==="R1"?1:0];""")


def library(folder):
    (folder / "libs.pretty").mkdir()
    (folder / "test.kicad_pro").write_text("{}")
    (folder / "test.kicad_pcb").write_text(board)
    (folder / "libs.kicad_sym").write_text('(kicad_symbol_lib (version 20241209) (generator "kicad_symbol_editor"))')
    for kind, ext in [("fp","pretty"),("sym","kicad_sym")]:
        (folder / (kind+"-lib-table")).write_text('('+kind+'_lib_table (version 7) (lib (name "Local") (type "KiCad") (uri "${KIPRJMOD}/libs.'+ext+'") (options "") (descr "")))')
    before = contents(folder)
    spec = guide.split("## New library part\n", 1)[1].split("```js\n", 1)[1].split("```", 1)[0].replace('library: "Local"', 'library: "Local", picture:true')
    with Session(folder, graded=True, executable=exe) as s:
        assert not s.call("open", path=str(folder / "test.kicad_pro")).error
        run(s, "preview", preview=True, code=spec)
        run(s, "library", code=spec)
        run(s, "pads", code='return kelvin.find({kind:"pad",document:"Local:Header3"}).map(p=>p.y)')
        run(s, "duplicate", code=spec)
    assert contents(folder) == before


def lettering(folder):
    path = folder / "labels.kicad_pcb"
    original = board.replace('(25 ', '(5 "F.SilkS" user) (7 "B.SilkS" user) (25 ', 1)
    path.write_text(original)
    with Session(folder, graded=True, executable=exe) as s:
        assert not s.call("open", path=str(path)).error
        statement = """const place=(x,y)=>[x,y];
          const labels = [{text:"OUT",layer:"F.SilkS",positions_mm:[place(115,118)]},
                          {text:"IN",layer:"F.SilkS",positions_mm:[place(115,118),place(125,118)]}];
          return kelvin.tryLabels({labels})"""
        count = 'return kelvin.find("text").length'
        run(s, "blocked", code=statement.replace(",place(125,118)", ""))
        run(s, "after_block", code=count)
        run(s, "trial", code=statement.replace("{labels}", "{labels,preview:true}"))
        run(s, "after_trial", code=count)
        run(s, "placed", code=statement)
        run(s, "positions", code='return kelvin.find("text").map(row=>row.x).sort()')
        run(s, "undo_text", undo="undo")
        run(s, "after_undo", code=count)
    assert path.read_text() == original


def teardrop(folder):
    path = folder / "drop.kicad_pcb"
    path.write_text(board.rstrip()[:-1] + """
      (zone (net 1) (net_name "VCC") (layer "F.Cu") (uuid "eeeeeeee-0000-4000-8000-000000000001")
        (hatch none 0.1) (attr (teardrop (type padvia))) (connect_pads yes (clearance 0)) (min_thickness 0.0254)
        (fill yes) (polygon (pts (xy 110 120) (xy 111 120) (xy 111 121)))))""")
    before = contents(folder)
    with Session(folder, graded=True, executable=exe) as s:
        assert not s.call("open", path=str(path)).error
        drops = 'return kelvin.find({kind:"zone", fields:["teardrop"]}).map(z=>+z.teardrop).sort()'
        run(s, "drop_before", code=drops)
        run(s, "over_drop", code='return kelvin.board.pour({net:"VCC",layers:["F.Cu"]})')
        run(s, "drop_zones", code=drops)
        run(s, "drop_undo", undo="undo")
        run(s, "drop_restored", code=drops)
    assert contents(folder) == before


def routing(folder):
    path = folder / "layout.kicad_pcb"
    path.write_text(board.rstrip()[:-1] + """
      (segment (start 110 120) (end 113 124) (width 0.25) (layer "F.Cu") (net 1) (uuid "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"))
      (segment (start 113 124) (end 113 126) (width 0.25) (layer "B.Cu") (net 1) (uuid "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"))
      (segment (start 113 126) (end 113.1 126) (width 0.25) (layer "B.Cu") (net 1) (uuid "cccccccc-cccc-cccc-cccc-cccccccccccc"))
      (via (at 113 124) (size 0.8) (drill 0.4) (layers "F.Cu" "B.Cu") (net 1) (uuid "dddddddd-dddd-dddd-dddd-dddddddddddd"))
    )""")
    before = contents(folder)
    with Session(folder, graded=True, executable=exe) as s:
        assert not s.call("open", path=str(path)).error
        run(s, "routing", code="""const review=kelvin.inspect({checks:["routing","drc"],samples:1});
          const r=review.routing, n=review.details.routing.by_net[0];
          return [r.length_mm,r.layers_mm["F.Cu"],r.layers_mm["B.Cu"],r.off_45,r.shorter_than_width,r.vias,r.examples.length,
            n.length_mm,n.vias,Number(n.net==="VCC" && r.examples[0].id.startsWith("aaaaaaaa") && !!review.drc)]""")
        run(s, "zero", code='return kelvin.inspect({checks:["routing"],samples:0})')
        pour = 'return kelvin.board.pour({net:"VCC",layers:["F.Cu","B.Cu"],clearance_mm:0.31,min_width_mm:0.2,pad_connection:"full"})'
        run(s, "bad_layer", code=pour.replace("B.Cu","In5.Cu"))
        run(s, "bad_width", code=pour.replace("width_mm:0.2","width_mm:0.001"))
        run(s, "empty", code='return kelvin.find("zone").length')
        run(s, "pour", code=pour)
        run(s, "repeat", code=pour)
        run(s, "copper", code='return kelvin.find("zone","VCC").map(z=>kelvin.properties(z.id).Clearance)')
        run(s, "undo", undo="undo")
        run(s, "restored", code='return kelvin.find("zone").length')
    assert contents(folder) == before


with TemporaryDirectory() as tmp:
    root=Path(tmp)
    for key in ["HOME","USERPROFILE","APPDATA","LOCALAPPDATA","XDG_CONFIG_HOME","KELVIN_CONFIG_HOME","KELVIN_KICAD_CONFIG"]:
        os.environ[key] = tmp
    for check in [teardrop, lettering, routing, library, design]:
        sub = root / ("case-" + check.__name__)
        sub.mkdir()
        check(sub)

(out / "replies.json").write_text(json.dumps(record, indent=2))
if "--check" in sys.argv:
    refused = {"bad_layer","bad_width","repeat","duplicate"}
    assert {key for key,row in record.items() if row["error"]} == refused, record.keys()
    for key, value in {"power":"2,2,3,2,1,1,1", "routing":"7.1,5,2.1,1,1,1,1,7.1,1,1",
                       "empty":"result: 0", "restored":"result: 0","copper":"310000,310000","pads":"0,2.54,5.08"}.items():
        assert value in record[key]["text"], (key,record[key])
    assert "examples: []" in record["zero"]["text"] and "longest: []" in record["zero"]["text"]
    assert all(record[key]["images"] == 1 for key in ("library","preview"))
    assert record["drop_before"]["text"] == record["drop_restored"]["text"] == "result[1]: 1"
    assert record["drop_zones"]["text"] == "result[1]: 0"
    assert "refilled: 2" in record["pour"]["text"]
    assert "blocked_label: 1" in record["blocked"]["text"]
    for key in ("after_block","after_trial","after_undo"):
        assert record[key]["text"] == "result: 0", record[key]
    assert "accepted[2]: 0,1" in record["trial"]["text"]
    assert "accepted[2]: 0,1" in record["placed"]["text"]
    assert "115,125" in record["positions"]["text"]
