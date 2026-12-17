"""Reproduce the 12 December release findings against local binaries, offline."""

import argparse
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from contextlib import contextmanager
from threading import Timer
from zipfile import ZipFile


@contextmanager
def session():
    proc = subprocess.Popen([args.kelvin, "mcp"], cwd=root, text=True, encoding="utf-8",
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    timeout = Timer(120, proc.kill)
    timeout.start()
    ids = iter(range(1, 100))

    def rpc(method, params, notify=False):
        request = dict(jsonrpc="2.0", method=method, params=params)
        if not notify:
            request["id"] = next(ids)
        print(json.dumps(request), file=proc.stdin, flush=True)
        if not notify:
            for line in proc.stdout:
                response = json.loads(line)
                if response.get("id") == request["id"]:
                    return response["result"]
            raise RuntimeError("MCP exited before replying")

    def call(name="do", allow_error=False, **arguments):
        reply = rpc("tools/call", dict(name=name, arguments=arguments))
        text = "\n".join(block["text"] for block in reply["content"] if block["type"] == "text")
        if reply.get("isError") and not allow_error:
            raise RuntimeError(text)
        return text

    try:
        rpc("initialize", dict(protocolVersion="2025-06-18", capabilities={},
                               clientInfo=dict(name="audit", version="1")))
        rpc("notifications/initialized", {}, True)
        yield call
    finally:
        proc.stdin.close()
        status = proc.wait()
        timeout.cancel()
        if status:
            raise RuntimeError(f"MCP exited with {status}")


def check(label, passed, detail):
    print("PASS" if passed else "FAIL", label, detail, flush=True)
    if not passed:
        failures.append(label)


def recovery(case):
    folder = root / case
    folder.mkdir()
    project = folder / "t.kicad_pro"
    project.write_text("{}")
    pcb = folder / "t.kicad_pcb"
    pcb.write_text('(kicad_pcb (version 20260206) (generator "pcbnew") (generator_version "10.0") '
                   '(general (thickness 1.6)) (paper "A4") (layers (0 "F.Cu" signal) '
                   '(2 "B.Cu" signal) (25 "Edge.Cuts" user)))')
    with session() as call:
        call(path=str(project), code='kelvin.apply("board.set_page_settings",{title:"draft"});', verify="none")
    sentinel = folder / "_restore_temp" / "notes.txt"
    with session() as call:
        if "recovery:" not in call("open", path=str(project)):
            raise RuntimeError("Recovery fixture did not produce an offer")
        if case == "collision":
            sentinel.parent.mkdir()
            sentinel.write_text("keep")
        if case == "stale":
            pcb.write_text(pcb.read_text().replace('"A4"', '"A3"'))
            external = pcb.read_bytes()
        answer = call(recover=True, allow_error=True)
    if case == "collision":
        ok = sentinel.is_file() and sentinel.read_text() == "keep"
    elif case == "stale":
        ok = pcb.read_bytes() == external
    else:
        ok = '"draft"' in pcb.read_text()
    check("restore-" + case, ok, answer.splitlines()[0])


def guide_example():
    guide = subprocess.check_output([args.kelvin, "ax", "setup", "--print"], cwd=root,
                                    text=True, encoding="utf-8", timeout=20)
    example = guide.split("## New design", 1)[1].split("## Existing project", 1)[0]
    build, route = re.findall(r"```js\n(.*?)```", example, re.S)
    build = build.rsplit("return kelvin.build", 1)[0] + "return kelvin.build(spec);"
    pour, = re.findall(r'`(kelvin[.]board[.]pour[(][^`]+)`', example)
    for variant in ["lamp", "pour"]:
        project = root / variant / "lamp.kicad_pro"
        with session() as call:
            call(path=str(project), create=True, code=build)
            code = route if variant == "lamp" else route + "\n" + pour
            reply = call(code=code, save=True, allow_error=True)
            differs = next((s for s in reply.splitlines() if s.strip().startswith("differs[")), "")
            expected = {f"H{i} carries check settings that its library footprint does not" for i in [1, 2]}
            if "rules_changed" not in reply or set(differs.partition("]:")[2].strip().split(",")) != expected:
                check(variant + "-approval", False, reply)
                continue
            answer = call(save=True, expected_rules=re.search(r"rule_id: (\S+)", reply)[1], allow_error=True)
            if "persisted: true" not in answer:
                check(variant + "-save", False, answer)
                continue
            call("open", path=str(project), discard=True, check=True)
            report = call(code="const d = kelvin.drc(); return [d.errors, d.warnings, d.unconnected.length, kelvin.erc().errors]")
            if "result[4]: 0,0,0,0" not in report:
                print("DIAG", call(code="return kelvin.drc().violations.slice(0,5)")[:1900])
            board = project.with_suffix(".kicad_pcb").read_text(encoding="utf-8")
            check(variant + "-clean", "result[4]: 0,0,0,0" in report and
                  ("(filled_polygon" in board) == (variant == "pour"), report)
            ready = call(code='const f = kelvin.fab({folder:"fab"}); return f.ready')
            with (project.parent / "fab/cpl.csv").open(encoding="utf-8", newline="") as placements:
                refs = [row["Ref"] for row in csv.DictReader(placements)]
            check(variant + "-assembly", "result: true" in ready and sorted(refs) == ["D1", "J1", "R1"], refs)
            if variant == "lamp":
                fields = call(code='const r = kelvin.find({kind:"part",ref:"R1"})[0];'
                                   'const p = kelvin.properties("pcb:R1");'
                                   'return p["Position X"] != null && p["Position X"] === kelvin.properties(r.id)["Position X"]',
                              allow_error=True)
                check("properties-by-name", "result: true" in fields, fields[:200])
                hint = call(code='return kelvin.query("board_layers.get", {})', allow_error=True)
                check("read-hint", "kelvin.layers()" in hint and ".set" not in hint, hint[:240])
                original_project = project.read_bytes()
                result = call(code='kelvin.apply("constraints.set",{min_track_mm:0.200037});'
                                   'return kelvin.rules().min_track_mm', preview=True)
                check("rule-precision", "result: 0.200037" in result and project.read_bytes() == original_project, result[:150])
                conflict = call(code='kelvin.apply("constraints.set",{min_track_width:300000,min_track_mm:0.25})',
                                allow_error=True)
                check("rule-conflict", "250000 nm" in conflict and "300000 nm" in conflict
                      and project.read_bytes() == original_project, conflict[:150])
                schematic = project.with_suffix(".kicad_sch")
                original = schematic.read_bytes()
                call(code='kelvin.apply("item.set",{id:"sch:R1",property:"Value",value:"999k"})')
                for house in ["kicad", "jlcpcb"]:
                    status = call(code=f'const f = kelvin.fab({{house:"{house}",folder:"{house}",view3d:false}});'
                                       'return [f.ready, f.preflight.find(row => row.check === "parity").status]')
                    check("unsaved-parity-" + house, "result[2]: false,FAIL" in status and
                          original == schematic.read_bytes(), status)


def refused_draft(project):
    board = project.with_suffix(".kicad_pcb")
    original = board.read_bytes()
    with session() as call:
        call("open", path=str(project))
        for mode, options in [("move", dict(code='kelvin.apply("item.move",{ids:["U1"],dx:mm(1)})')),
                              ("unchecked", dict(verify="none"))]:
            answer = call(save=True, allow_error=True, **options)
            check("reject-" + mode, "no: new_error" in answer and "persisted: false" in answer and
                  board.read_bytes() == original, answer.splitlines()[0])
    with session() as call:
        call("open", path=str(project))
        reply = call(recover=True, allow_error=True)
        bad = call(code="return kelvin.drc().errors > 0")
        check("restore-in-memory", "blocked: true" in reply and "result: true" in bad and
              board.read_bytes() == original, bad)
        saved = call(code='kelvin.apply("item.move",{ids:["U1"],dx:mm(-1)});'
                          'kelvin.apply("board.set_page_settings",{title:"Repaired draft"})', save=True)
    with session() as call:
        call("open", path=str(project))
        errors = call(code="return kelvin.drc().errors")
        check("repair-after-restart", "persisted: true" in saved and b"Repaired draft" in board.read_bytes()
              and errors.strip() == "result: 0", errors)


def stickhub():
    folder = root / "demo"
    folder.mkdir()
    for source in args.stickhub.glob("StickHub.kicad_*"):
        shutil.copyfile(source, folder / source.name)
    project = folder / "StickHub.kicad_pro"
    with session() as call:
        call("open", path=str(project))
        for label, code, expected in [
            ("control", 'return kelvin.find({kind:"part",limit:100}).length', 94),
            ("paged", '''let seen=0,from=0;
                do { const p=kelvin.find({kind:"part",from,limit:10});
                     seen+=p.length; from=p.next_from; } while(from && seen<100);
                return seen''', 94),
            ("union", 'return kelvin.find({kind:"part",ref:["C*","D*"],limit:10,from:10}).matches', 63),
            ("nets", 'return kelvin.find({kind:"net",net:["GND","+1V8"]}).map(n=>n.net).sort().join("/")', "+1V8/GND"),
        ]:
            answer = call(code=code)
            check("find-" + label, answer.strip() == f"result: {expected}", f"{answer} (expected {expected})")
    fab = folder / "fab"
    job = subprocess.run([args.kelvin, "pcb", "fab", project.with_suffix(".kicad_pcb"),
                          "--preset", "jlcpcb", "-o", fab], cwd=root, capture_output=True, timeout=420)
    if job.returncode not in (0, 5):
        raise RuntimeError(job.stderr.decode())
    archive = fab / "StickHub-jlcpcb-gerbers.zip"
    with ZipFile(archive) as original:
        if original.testzip() or len(original.namelist()) < 2:
            raise RuntimeError("Expected a readable fabrication bundle")
    with session() as call:
        call("open", path=str(project))
        code = 'return kelvin.fab.check({folder:"fab"}).ok'
        before = call(code=code)
        with ZipFile(archive, "w") as damaged:
            damaged.writestr("README", "no manufacturing files")
        after = call(code=code)
        check("archive-rejected", after.strip() == "result: false", f"{before} -> {after}")
    if args.agent_workflows:
        refused_draft(project)


def claims():
    for case in ["control", "repeats", "model", "cost", "missing", "duplicate"]:
        folder = root / ("claim-" + case)
        folder.mkdir()
        for family in ["design", "route", "review"]:
            for seed in range(1, 13):
                for arm in ["kelvin", "kicad-skill"]:
                    candidate = arm == "kelvin"
                    row = dict(arm=arm, family=family, variant="generated", seed=seed,
                               cost_usd=1 if candidate else 2, shell_calls=1, errors=0,
                               tool_calls=dict(total=3 if candidate else 5), wall_s=2,
                               model="A", kicad_version="10.0.8", grade={"pass": True, "clean_strict": True})
                    if case == "repeats":
                        row.update(seed=1, repeat=seed-1)
                    if case == "model" and not candidate:
                        row["model"] = "B"
                    if case == "cost" and candidate:
                        del row["cost_usd"]
                    name = f"{family}-{seed}-{arm}"
                    path = folder / name
                    path.mkdir()
                    (path / "run.json").write_text(json.dumps(row))
                    if case == "duplicate" and candidate:
                        duplicate = folder / ("a-" + name)
                        duplicate.mkdir()
                        row["grade"] = {"pass": False, "clean_strict": False}
                        (duplicate / "run.json").write_text(json.dumps(row))
        if case == "missing":
            extra = folder / "extra"
            extra.mkdir()
            (extra / "run.json").write_text(json.dumps({**row, "seed": 52}))
        run = subprocess.run([args.xtask, "bench-agent", "claim", "--candidate", "kelvin",
                              "--baseline", "kicad-skill", folder], cwd=root,
                             text=True, capture_output=True, timeout=60)
        result = (run.stdout + run.stderr).strip()
        expected = (run.returncode == 0 and "36 unseen" in result) if case == "control" else (
            run.returncode != 0 and "claim refused" in result)
        check("claim-" + case, expected, result[:110])


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--kelvin", required=True, type=Path)
parser.add_argument("--stickhub", required=True, type=Path, help="KiCad 10 demos/stickhub directory")
parser.add_argument("--xtask", type=Path, help="also check synthetic benchmark records, no model runs")
parser.add_argument("--agent-workflows", action="store_true", help="test the packaged guide and refused saves on disposable projects")
args = parser.parse_args()
args.kelvin = args.kelvin.resolve(strict=True)
if args.xtask:
    args.xtask = args.xtask.resolve(strict=True)
failures = []
with tempfile.TemporaryDirectory(prefix="kelvin-audit-") as tmp:
    root = Path(tmp).resolve()
    os.environ.update(KELVIN_OFFLINE="1", HOME=tmp, XDG_CONFIG_HOME=tmp, KELVIN_CONFIG_HOME=tmp,
                      USERPROFILE=tmp, APPDATA=tmp, LOCALAPPDATA=tmp, KELVIN_KICAD_CONFIG=tmp)
    for scenario in ["control", "collision", "stale"]:
        recovery(scenario)
    for name, options in [("empty", {}), ("throw", dict(code='throw Error("stop")')),
                          ("invalid", dict(plan=[dict(command="unknown")], code="return 1"))]:
        dest = root / name / "New.kicad_pro"
        with session() as call:
            call(path=str(dest), create=True, preview=True, allow_error=True, **options)
        check("preview-" + name, not dest.parent.exists(), sorted(p.name for p in dest.parent.glob("*")))
    if args.xtask:
        claims()
    if args.agent_workflows:
        guide_example()
    stickhub()
print(f"{len(failures)} failed")
raise SystemExit(bool(failures))
