"""Offline MCP checks for paired library edits, including persisted KiCad files."""
import base64
import json
import os
import sys
import tempfile
from pathlib import Path

from workflows import Session, nodes, parse, prop


def project(root):
    board = root / "test.kicad_pcb"
    board.write_text('(kicad_pcb (version 20260206) (generator "pcbnew") (layers (0 "F.Cu" signal) (2 "B.Cu" signal)))')
    for kind, ext in [("sym", "kicad_sym"), ("fp", "pretty")]:
        (root / f"{kind}-lib-table").write_text(
            f'({kind}_lib_table (version 7) (lib (name "Local")(type "KiCad")(uri "${{KIPRJMOD}}/Local.{ext}")(options "")(descr "")))\n')
    (root / "Local.kicad_sym").write_text('(kicad_symbol_lib (version 20251024) (generator "kicad_symbol_editor"))\n')
    return board


def check(label, passed, detail):
    if not passed:
        raise RuntimeError(f"{label} failed\n{str(detail)[:1500]}")
    print("PASS", label)


def picture(api, view, output):
    result = api.rpc("tools/call", dict(name="render", arguments=dict(view=view, of="Local:Header3", size=550)))
    images = [base64.b64decode(block["data"]) for block in result["content"] if block["type"] == "image"]
    check(view, len(images) == 1 and images[0].startswith(b"\x89PNG"), result)
    if output:
        (output / f"{view}.png").write_bytes(images[0])


def protected_saves(exe, root, code):
    for case in ("shared-symbol", "shared-footprint", "late-footprint", "modified-symbol"):
        folder = root / case
        folder.mkdir()
        board = project(folder)
        symbols = folder / "Local.kicad_sym"
        pretty = folder / "Local.pretty"
        if case.startswith("shared"):
            kind = "sym" if case == "shared-symbol" else "fp"
            table = folder / f"{kind}-lib-table"
            table.write_text(table.read_text().replace("/Local.", "/../Shared."))
            if kind == "sym":
                symbols = symbols.rename(root / "Shared.kicad_sym")
            else:
                pretty = root / "Shared.pretty"
        pretty.mkdir()
        header = pretty / "Header3.kicad_mod"
        with Session(folder, graded=True, executable=exe) as api:
            draft = api.call(path=str(board), code=code)
            check(case + " draft", not draft.error and "Local:Header3" in draft.text, draft.text)
            if case == "late-footprint":
                header.write_bytes(b"existing file")
            if case == "modified-symbol":
                symbols.write_text(symbols.read_text().replace("20251024", "20231120"))
            before = symbols.read_bytes(), header.read_bytes() if header.exists() else None
            reply = api.call(save=True)
            after = symbols.read_bytes(), header.read_bytes() if header.exists() else None
            check(case + " held", "persisted: false" in reply.text and "no_check" in reply.text and before == after, reply.text)


def run(exe, root, output):
    import re
    import subprocess
    printed = subprocess.check_output([exe, "ax", "setup", "--print", "--json"], cwd=root, encoding="utf-8")
    guide = json.loads(printed)["workflows"]
    example = re.search(r"## New library part.*?```js\n(.*?)\n```", guide, re.S)
    board = project(root)
    symbols = root / "Local.kicad_sym"
    pretty = root / "Local.pretty"
    original = symbols.read_bytes()
    with Session(root, graded=True, executable=exe) as api:
        second = root / "other.kicad_pcb"
        second.write_bytes(board.read_bytes())
        answer = api.call("open", path=str(root))
        check("ambiguous folder", answer.error and all(f.name in answer.text for f in [board, second]), answer.text)
        second.unlink()
        for phrase, wanted in [("create a library part with symbol and footprint", "kelvin.lib.create"),
                               ("move a library pad by number", "footprint.edit_pads"),
                               ("kelvin.lib.create", "size_mm")]:
            answer = api.call("search", query=phrase, detail=True)
            check(phrase, wanted in answer.text, answer.text)
        code = example[1]
        response = api.call(path=str(root), code=code)
        check("draft", "Local:Header3" in response.text and not pretty.exists() and symbols.read_bytes() == original, response.text)
        for view in ["symbol", "footprint"]:
            picture(api, view, output)
        result = api.call(code='return JSON.stringify(kelvin.find({kind:"pad",document:"Local:Header3"}).map(p=>[p.number,p.y,p.w,p.drill_mm[0]]))')
        check("open pads in mm", result.value() == [["1",0,1.6,0.8],["2",2.54,1.6,0.8],["3",5.08,1.6,0.8]], result.text)
        result = api.call(code="""const pads = kelvin.find({kind:"pad",document:"Local:Header3",ref:["1","3"],limit:1});
            return JSON.stringify([pads.matches,pads.next_from,pads[0].number])""")
        check("filtered pad page", result.value() == [2,1,"1"], result.text)
        moved = api.call(preview=True, code="""
            const document = "Local:Header3";
            const id = kelvin.find({kind:"pad", document, ref:2})[0].id;
            for (const row of [{id,pad_to_die_length:51000}, {number:2,x:mm(3)}, {id,y:mm(4)}])
                kelvin.apply("footprint.edit_pads", {document, rows:[row]});
            const p = kelvin.query("footprint.pad_table", {document}).pads.find(p => p.id === id);
            return JSON.stringify([p.x,p.y,p.pad_to_die_length]);""")
        check("moves preserve package length", moved.value() == [3000000,4000000,51000], moved.text)
        response = api.call(save=True)
        check("save both", "persisted: true" in response.text, response.text)
    header = pretty / "Header3.kicad_mod"
    check("checked files", "library_additions" in response.text and "no_check" not in response.text, response.text)
    footprint = parse(header)
    symbol = nodes(parse(symbols), "symbol")[0]
    pins = [pin for unit in nodes(symbol, "symbol") for pin in nodes(unit, "pin")]
    check("symbol link", prop(symbol, "Footprint")[2] == '"Local:Header3"', symbol)
    check("pins", {nodes(pin, "number")[0][1]:nodes(pin, "name")[0][1] for pin in pins}
          == {'"1"':'"SIG"', '"2"':'"GND"', '"3"':'"VCC"'}, pins)
    pads = nodes(footprint, "pad")
    check("drilled positions", [(p[1],p[2],float(nodes(p,"at")[0][2]),float(nodes(p,"drill")[0][1])) for p in pads]
          == [('"1"',"thru_hole",0,0.8),('"2"',"thru_hole",2.54,0.8),('"3"',"thru_hole",5.08,0.8)], pads)
    prior = (header.read_bytes(), symbols.read_bytes())
    smd = """return kelvin.lib.create({library:"Local",name:"Dual",footprint_name:"LP",
      pins:[{number:"A",name:"Enable",type:"input"},{number:"B",name:"Ready",type:"output"}],
      pad:{size_mm:[1.3,0.7]},pads:[{number:"A",at_mm:[-1,0]},{number:"B",at_mm:[1,0]}]})"""
    with Session(root, graded=True, executable=exe) as api:
        for label, bad, reason in [
            ("duplicate footprint", code, "already exists"),
            ("duplicate symbol", smd.replace('"Dual"', '"Header3"'), "already exists"),
            ("mismatched pads", smd.replace('number:"A",at', 'number:"C",at'), "no pad"),
            ("shorted pads", smd.replace("[1,0]", "[-1,0]"), "shorting_items"),
            ("undersized pad", smd.replace("1.3,0.7]", "1.3,0.7],drill_mm:0.8"), "drill_mm"),
        ]:
            response = api.call(path=str(board), code=bad, save=True)
            check(label, reason in response.text and prior == (header.read_bytes(), symbols.read_bytes()) and not (pretty / "LP.kicad_mod").exists(), response.text)
        response = api.call(path=str(board), code=smd, save=True)
        check("one call SMT", "persisted: true" in response.text and prior[0] == header.read_bytes(), response.text)
        for name in ["Adapter", "Socket"]:
            response = api.call(code=smd.replace('"Dual"', f'"{name}"').replace('"LP"', f'"{name}"'), save=True)
            check("append " + name, "persisted: true" in response.text and (pretty / f"{name}.kicad_mod").exists(), response.text)
        check("retained all symbols", sorted(row[1] for row in nodes(parse(symbols), "symbol")) ==
              ['"Adapter"', '"Dual"', '"Header3"', '"Socket"'], symbols.read_text())
    with Session(root, graded=True, executable=exe) as api:
        response = api.call(path=str(board), code='kelvin.apply("lib_symbol.create",{library:"Local",name:"Unlinked"})', save=True)
        check("unlinked symbol still held", "no_check" in response.text and "persisted: false" in response.text
              and b"Unlinked" not in symbols.read_bytes(), response.text)
    pads = nodes(parse(pretty / "LP.kicad_mod"), "pad")
    check("independent pad geometry", [(p[1], p[2], p[3], nodes(p,"size")[0][1:], nodes(p,"at")[0][1]) for p in pads] ==
          [('"A"', "smd", "rect", ["1.3","0.7"], "-1"), ('"B"', "smd", "rect", ["1.3","0.7"], "1")], pads)
    protected_saves(exe, root, code)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="library-workflows-") as tmp:
        os.environ.update(KELVIN_OFFLINE="1", HOME=tmp, USERPROFILE=tmp, APPDATA=tmp, LOCALAPPDATA=tmp, XDG_CONFIG_HOME=tmp)
        run(str(Path(sys.argv[1]).resolve()), Path(tmp), Path(sys.argv[2]) if len(sys.argv) > 2 else None)
