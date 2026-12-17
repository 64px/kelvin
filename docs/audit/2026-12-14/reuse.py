"""Run real offline workflow checks against copies of the archived pilot inputs."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from inspection import Session, files, snapshot
from workflows import nodes, parse


def readback(api, key, expression):
    result = api.call(snapshot=key, code="return JSON.stringify(" + expression + ")")
    return result.value()


def reuse(api, project):
    first = api.call(path=project, code="return kelvin.inspect({samples:0,per_rule:3})")
    key = snapshot(first)
    paths = ["/drc/ignored_rules", "/drc/rules", "/drc/errors", "/drc/coverage"]
    batch = api.call(job=key, select=paths)
    ignored, rules, errors, coverage = batch.value()
    assert ignored and coverage["tracks"] == "all" and errors > 0, batch.text
    counts = {row["rule"]: row["count"] for row in rules if row["count"] > 3}
    detail = api.call(snapshot=key, code="""const {drc,more}=params.snapshot;
      return JSON.stringify(Object.fromEntries(drc.rules.filter(r=>r.count>3).map(({rule})=>
        [rule,drc[rule].length+(more?.drc?.[rule]?.length??0)])))""")
    assert counts and detail.value() == counts, (counts, detail.text)
    page = readback(api, key, "[params.snapshot.review.total,params.snapshot.review.findings.length,params.snapshot.review.next_from]")
    total, shown, cursor = page
    assert cursor == (shown if total > shown else None) and shown == min(20,total), page
    past = api.call(code='return JSON.stringify(kelvin.inspect({checks:["review"], from:99999}).details.review.total)')
    assert past.value() == total, past.text
    parts = api.call(code='return kelvin.find({kind:"part"})')
    assert parts.bytes < 3000, parts.bytes
    total, count, last = readback(api, snapshot(parts), "[params.snapshot.matches,params.snapshot.parts.length,params.snapshot.parts.at(-1).ref]")
    assert total == count > 50 and last
    for source, endpoints in [("schematic",803),("board",810)]:
        query = 'const c=kelvin.connections({source:"'+source+'"});return JSON.stringify([c.length,c.reduce((sum,x)=>sum+x.ends.length,0)])'
        observed = api.call(code=query).value()
        assert observed == [278,endpoints], observed
    print("parts", count, "rows,", parts.bytes, "preview bytes")
    print("review", len(ignored), "ignored rules,", len(rules), "groups,", sum(counts.values()),
          "markers in larger groups, follow-up bytes", detail.bytes, "ms", round(detail.seconds * 1000))


def snapshots(api, project):
    large = api.call(path=project, code='return Array.from({length:4096},(_,i)=>({id:i,value:i*2}))')
    key = snapshot(large)
    assert large.bytes < 3000, large.bytes
    print("array preview", large.bytes, "bytes")
    assert readback(api, key, "[params.snapshot.length,params.snapshot[4095].value]") == [4096, 8190]
    missing = api.call(snapshot="r9999", code='throw Error("ALREADY RAN")')
    assert missing.error and "no kept result" in missing.text and "ALREADY RAN" not in missing.text, missing.text
    untrusted = '");throw Error("injected"); //'
    key = snapshot(api.call(code="return kelvin.brief(1,{data:" + json.dumps(untrusted) + "})"))
    assert readback(api, key, "[params.snapshot.data]") == [untrusted]
    setup = api.call(preview=True, setup={"board_stackup":{"copper_mm":[.035,.035],"dielectric_mm":[1.43]},
                                          "net_classes":{"classes":[{"name":"Measurement","track_mm":.51}]}})
    assert not setup.error and "0.51" in setup.text and "1.43" in setup.text and "0.035" in setup.text, setup.text
    assert readback(api, snapshot(setup), 'params.snapshot.net_classes.classes.find(x=>x.name==="Measurement").track_width') == 510000
    print("setup", setup.bytes, "bytes, thickness and class width agree with raw units")
    same = snapshot(api.call(code='return kelvin.brief("version",{version:2})'))
    assert api.call(snapshot=same, code="return ++params.snapshot.version").value() == 3
    assert readback(api, same, "params.snapshot.version") == 2
    original = api.call(code='return kelvin.find({kind:"pin",fields:["ref","pin","name","net"],limit:3})')
    assert not original.error and "pins[3]{name,net,pin,ref}" in original.text and "every field" not in original.text, original.text
    invalid = api.call(code='return kelvin.find({kind:"pin",fields:["bad1","bad2"]})')
    assert invalid.error and "bad1" in invalid.text and "bad2" in invalid.text and "fields are pin" in invalid.text, invalid.text
    for source in ("board", "schematic"):
        ends = api.call(code='return JSON.stringify(kelvin.connections({source:"' + source + '",ref:"R1"}))').value()
        assert any(set(row["ends"]) == {"R1.2","R2.1","C2.1","U1.41"} for row in ends), ends
        assert all(any(pin.startswith("R1.") for pin in row["ends"]) for row in ends)
    for i in range(8):
        snapshot(api.call(code=f"return kelvin.brief(0,{{i:{i}}})"))
    gone = api.call(snapshot=key, code='throw Error("ALREADY RAN")')
    assert gone.error and "no kept result" in gone.text and "ALREADY RAN" not in gone.text, gone.text
    for options, reason in [({"layers":["In1.Cu"]},"disabled"), ({"house":"jlcpcb","layers":["F.Cu"]},"preset")]:
        refused = api.call(preview=True,code="return kelvin.fab("+json.dumps(options)+")")
        assert refused.error and reason in refused.text, refused.text[:400]
    with tempfile.TemporaryDirectory(dir=api.folder) as d:
        other = Path(d)
        for path in api.folder.glob("*.kicad_*"):
            if path.is_file() and not path.name.endswith(".lck"):
                shutil.copy2(path, other / path.name)
        prior = snapshot(api.call(code='return kelvin.brief("version",{version:2})'))
        opened = api.call("open",path=str(other / project))
        assert not opened.error, opened.text
        refused = api.call(snapshot=prior,code='throw Error("ALREADY RAN")')
        assert refused.error and "no kept result" in refused.text and "ALREADY RAN" not in refused.text, refused.text
        assert not api.call("open",path=project).error
    print("design and session", original.bytes, "pin bytes, complete cross-document endpoints, expired key refused")


def package(api, project):
    spec = dict(register=True, name="Octal", package=dict(type="dip",pins=8,pitch=2.54,row_spacing=7.62,
                drill=.8,pad=[1.6,1.6],body=[6.4,9.8]),pin_type="passive",pins=list("ABCDEFGH"))
    code = "return kelvin.lib.create(" + json.dumps(spec) + ")"
    root = api.folder
    opened = api.call(path=project, code="return kelvin.summary().revision")
    assert not opened.error, opened.text
    before = files(root)
    preview = api.call(preview=True, code=code)
    assert not preview.error and preview.images == 1 and before == files(root), preview.text
    result = api.call(code=code)
    assert not result.error, result.text
    land, = root.rglob("DIP-8*.kicad_mod")
    by_pad = {int(row[1].strip('"')):tuple(map(float,nodes(row,"at")[0][1:3])) for row in nodes(parse(land),"pad")}
    assert by_pad == {1:(0,0),2:(0,2.54),3:(0,5.08),4:(0,7.62),5:(7.62,7.62),6:(7.62,5.08),7:(7.62,2.54),8:(7.62,0)}, by_pad
    lib = parse(next(root.rglob("kelvin-parts.kicad_sym")))
    symbol, = [s for s in nodes(lib,"symbol") if s[1]=='"Octal"']
    pins = {int(nodes(pin,"number")[0][1].strip('"')):pin for unit in nodes(symbol,"symbol") for pin in nodes(unit,"pin")}
    assert [nodes(pins[i],"name")[0][1].strip('"') for i in range(1,9)] == list("ABCDEFGH")
    position = lambda i: nodes(pins[i],"at")[0][1:3]
    for i in range(1,5):
        assert position(i)[1] == position(9-i)[1] and float(position(i)[0]) < float(position(9-i)[0])
    print("library",len(by_pad),"pads, pin names and opposite symbol positions match")


def route(api, project):
    plan = api.call(path=project, code="""const p=kelvin.apply("board.autoroute",{plan_only:true}).output[0];
        return JSON.stringify([p.connections,p.nets.find(r=>r.net==="Net-(D202-K)")?.connections,p.skipped.filter(r=>JSON.stringify(r).includes("ends in a copper zone")).length])""")
    total, requested, skipped = plan.value()
    assert requested == 2 and total == 64 and skipped == 0, plan.text
    run = api.call(wait=120, save=True, code='return kelvin.apply("board.autoroute",{nets:["Net-(D202-K)"],max_seconds:20})')
    assert not run.error and "routed: 2" in run.text and "status: complete" in run.text, run.text[:750]
    assert run.has("persisted: false") and "new_error" in run.text, run.text[:1600]
    print("route",total,"planned, two routed, stale board held for review")


def run(exe, runs, tmp):
    for case, seed, index in [(reuse,"pins-four-1215",4),(snapshots,"pins-four-1215",1),
                               (package,"pins-four-1215",3),(route,"parts-four-1214",4)]:
        root = tmp / case.__name__
        shutil.copytree(runs/seed/"pilot"/"specs"/f"{index:02}"/"input", root)
        before = files(root)
        with Session(root, graded=True, executable=exe) as api:
            case(api, next(root.glob("*.kicad_pro")).name)
        if case != package:
            after = files(root)
            if case == route:
                after = {name:value for name,value in after.items() if name.parts[0] != ".history"}
            assert before == after, case.__name__
    check = subprocess.run([exe,"fab","check",".","fab"], cwd=tmp/"snapshots",capture_output=True,text=True)
    assert check.returncode == 5 and "StickHub-F_Silkscreen.gto" in check.stdout, check.stdout
    print("fab",next(row for row in check.stdout.splitlines() if "layer_missing" in row))
    circuit = tmp/"edge.cir"
    circuit.write_text("High pass\nV1 in 0 AC 1\nC1 in out 4.7n\nR1 out 0 1k\n.ac dec 100 10 10k\n.end\n")
    for extra in ([],["--brief"]):
        ac = subprocess.check_output([exe,"sim","netlist",circuit,"--signal","V(out)",*extra],cwd=tmp,text=True)
        assert "6921" in ac and "Peak at sweep edge" in ac and "measured peak only" in ac, ac
    print("sim bounded sweep", ac.strip())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("runs", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        os.environ.update({key:tmp for key in ("HOME","USERPROFILE","APPDATA","LOCALAPPDATA","XDG_CONFIG_HOME","KELVIN_CONFIG_HOME")})
        os.environ["KELVIN_OFFLINE"]="1"
        run(str(args.exe.resolve()),args.runs,Path(tmp))
