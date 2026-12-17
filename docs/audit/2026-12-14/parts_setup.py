"""Offline MCP contract checks on new scratch projects. No model, network or paid runs."""

import base64
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from context_cost import traffic
from library_workflows import project
from workflows import Session, Reply, nodes, parse


def files(root):
    return {
        str(p.relative_to(root)): p.read_bytes() for p in root.rglob("*") if p.is_file() and not p.name.endswith(".lck")
    }


def check(name, passed, detail):
    print("PASS" if passed else "FAIL", name, flush=True)
    if not passed:
        failures.append(name)
        print(str(detail)[:780])


def compact(value):
    return json.dumps(value, separators=(",", ":"))


def run(api, label, **args):
    (output / (label + ".png")).unlink(missing_ok=True)
    response = api.rpc("tools/call", dict(name="do", arguments=args))
    reply = Reply(response, 0)
    (output / (label + ".txt")).write_text(reply.text, encoding="utf8")
    for row in response["content"]:
        if row["type"] == "image":
            (output / (label + ".png")).write_bytes(base64.b64decode(row["data"]))
    print(label, reply.bytes, "text bytes", reply.images, "images")
    ledger[label] = {"request_bytes": len(compact(args).encode()), "reply_bytes": reply.bytes}
    return reply.text


def new_design(root):
    root.mkdir()
    pro = root / "unit.kicad_pro"
    with Session(root, graded=True, executable=exe) as api:
        result = api.call(path=str(pro), create=True)
        if result.error or not pro.is_file():
            raise RuntimeError(result.text)
    return pro


def fresh(root):
    pro = new_design(root)
    skill = json.loads(subprocess.check_output([exe, "ax", "setup", "--print", "--json"], encoding="utf8"))["workflows"]
    code = re.search(r"(```js\nreturn kelvin.lib.create\(\{\s+register:true,.*?\n)```", skill, re.S)
    if not code:
        raise RuntimeError("the installed guide has no project registration example")
    code = code[1].split("\n", 1)[1]
    with Session(root, graded=True, executable=exe) as api:
        api.call("open", path=str(pro))
        before = files(root)
        for kind in ("QFN", "SOIC", "BGA"):
            reply = api.call("search", query=f"create a {kind} part")
            example = re.search(r"return kelvin\.lib\.create\(\{register: true, name:'Example'.*?\}\)", reply.text)
            if not example:
                check(kind + " preview recipe", False, reply.text)
                continue
            shown = run(api, kind, code=example[0], preview=True)
            check(
                kind + " preview recipe",
                f"type:'{kind.lower()}'" in example[0]
                and (output / (kind + ".png")).is_file()
                and files(root) == before,
                shown,
            )
        preview = run(api, "preview", code=code, preview=True)
        check(
            "same-call picture without registration",
            (output / "preview.png").exists() and files(root) == before,
            preview,
        )
        bad = run(api, "overlap", code=code.replace("pitch:2.54", "pitch:1.2"))
        check("geometry failure before registering", "pitch" in bad and files(root) == before, bad)
        ok = run(api, "register", code=code)
        check(
            "registration and sheet",
            (output / "register.png").exists()
            and "kelvin-parts:Probe" in ok
            and all(
                (root / f).is_file() and "kelvin-parts" in (root / f).read_text()
                for f in ("sym-lib-table", "fp-lib-table")
            ),
            ok,
        )
        written = files(root)
        duplicate = run(api, "duplicate", code=code)
        check("existing name protected", files(root) == written and "already" in duplicate, duplicate)
    with Session(root, graded=True, executable=exe) as api:
        found = run(
            api,
            "reopen",
            path=str(pro),
            code='return kelvin.lib.symbol("kelvin-parts:Probe").pins.map(p=>[p.number,p.name])',
        )
        check("read by nickname on restart", all(name in found for name in ("GND", "SDA", "SCL", "VCC")), found)


def geometry(items):
    return [
        geometry(item) if isinstance(item, list) else item
        for item in items
        if not (isinstance(item, list) and item and item[0] == "uuid")
    ]


def packages(root):
    root.mkdir()
    board = project(root)
    with Session(root, graded=True, executable=exe) as api:
        api.call("open", path=str(board))
        for name, package, numbers in [
            (
                "Matrix",
                dict(type="bga", rows=3, columns=4, pitch=0.8, body=[4, 3], ball=0.4, depopulated=["B2"]),
                [a + b for a in "ABC" for b in "1234" if a + b != "B2"],
            ),
            (
                "Leads",
                dict(
                    type="soic",
                    pins=10,
                    pitch=1.27,
                    span=[5.8, 6.2],
                    body=[3.91, 6.3],
                    lead_length=[0.4, 1.27],
                    lead_width=[0.31, 0.51],
                ),
                list(map(str, range(1, 11))),
            ),
            (
                "Thermal",
                dict(
                    type="qfn",
                    pins=16,
                    pitch=0.5,
                    span=[2.9, 3.1],
                    lead_length=[0.3, 0.5],
                    lead_width=[0.18, 0.3],
                    exposed_pad=[1.7, 1.7],
                ),
                list(map(str, range(1, 18))),
            ),
        ]:
            spec = dict(
                library="Local", name=name, package=package, pins=["P" + n for n in numbers], pin_type="passive"
            )
            code = "return kelvin.lib.create(" + compact(spec) + ")"
            response = run(api, name, code=code, save=True)
            mod = root / "Local.pretty" / (name + ".kicad_mod")
            check(name + " saved in one call", "persisted: true" in response and mod.exists(), response)
            if not mod.exists():
                continue
            pads = [
                pad for pad in nodes(parse(mod), "pad") if any(".Cu" in layer for layer in nodes(pad, "layers")[0][1:])
            ]
            symbol = next(row for row in nodes(parse(root / "Local.kicad_sym"), "symbol") if row[1] == '"' + name + '"')
            pins = {
                nodes(pin, "number")[0][1].strip('"'): nodes(pin, "name")[0][1].strip('"')
                for unit in nodes(symbol, "symbol")
                for pin in nodes(unit, "pin")
            }
            check(
                name + " pin map and copper",
                {pad[1].strip('"') for pad in pads} == set(numbers) and pins == {n: "P" + n for n in numbers},
                pins,
            )
            check(
                name + " fabrication marks",
                all(layer in mod.read_text() for layer in ("F.CrtYd", "F.SilkS", "F.Fab")),
                mod,
            )
            if package["type"] == "qfn":
                explicit = dict(spec, pins=[dict(number=n, name="P" + n, type="passive") for n in numbers])
                del explicit["pin_type"]
                other = root / "explicit"
                other.mkdir()
                with Session(other, graded=True, executable=exe) as control:
                    control.call("open", path=str(project(other)))
                    source = "return kelvin.lib.create(" + compact(explicit) + ")"
                    saved = run(control, "numbered", code=source, save=True)
                other_symbol = nodes(parse(other / "Local.kicad_sym"), "symbol")[0]
                check(
                    "same QFN pin declarations and pads with explicit numbers",
                    "persisted: true" in saved
                    and geometry(nodes(symbol, "symbol")) == geometry(nodes(other_symbol, "symbol"))
                    and geometry(nodes(parse(mod), "pad"))
                    == geometry(nodes(parse(other / "Local.pretty" / mod.name), "pad")),
                    saved,
                )
                for label in ("numbered", name):
                    print(label, traffic([ledger[label]]))
        before = files(root)
        spec.update(name="Broken", pins=[dict(name="A", number="1"), "B"])
        bad = run(api, "numbering", code="return kelvin.lib.create(" + compact(spec) + ")", save=True)
        check("mixed numbering rejected", "number" in bad and files(root) == before, bad)


def setup(root):
    pro = new_design(root)
    board = pro.with_suffix(".kicad_pcb")
    patch = dict(
        impedance_targets=[dict(netclass="Bus", ohms=50)],
        board_stackup=dict(preset="jlcpcb-4-7628"),
        net_classes=dict(classes=[dict(name="Bus")]),
    )
    with Session(root, graded=True, executable=exe) as api:
        response = run(api, "preset", path=str(pro), setup=patch, save=True)
        check(
            "checked setup and synthesis",
            "persisted: true" in response
            and "widths_mm" in response
            and "In1.Cu" in response
            and "approval: exact_setup" in response
            and "rule_diff" not in response,
            response,
        )
        data = json.loads(pro.read_text())
        named = {row["name"]: row for row in data.get("net_settings", {}).get("classes", [])}
        check(
            "disk profile and layers",
            named.get("Bus", {}).get("tuning_profile") == "50 ohm" and "In2.Cu" in board.read_text(),
            named,
        )
        before = files(root)
        refused = run(
            api, "conflict", setup=dict(patch, impedance_targets=[dict(netclass="Bus", ohms=50, typo=True)]), save=True
        )
        check("refused target leaves files intact", "typo" in refused and files(root) == before, refused)
    eight = dict(board_stackup=dict(copper_mm=[0.035] * 8, dielectric_mm=[0.18] * 7))
    for direct in [False, True]:
        site = root / ("new" if direct else "old")
        path = new_design(site)
        with Session(site, graded=True, executable=exe) as api:
            if direct:
                receipt = run(api, "direct", path=str(path), setup=eight, save=True)
                check(
                    "small unambiguous receipt",
                    "persisted: true" in receipt
                    and len(receipt) < 1500
                    and "In6.Cu" in path.with_suffix(".kicad_pcb").read_text(),
                    receipt,
                )
            else:
                held = run(api, "script", path=str(path), code="kelvin.setup(" + compact(eight) + ")", save=True)
                token = re.search("rule_id: (rules-[a-z0-9-]+)", held)
                check("script still requires approval", token and "persisted: false" in held, held)
                before = files(site)
                blocked = run(api, "dirty", setup=dict(title_block=dict(title="Q")), save=True)
                check("other edits cannot piggyback", "clean design" in blocked and before == files(site), blocked)
                if token:
                    saved = run(api, "approve", save=True, expected_rules=token[1])
                    check("explicit review path", "persisted: true" in saved, saved)

    def saved_layers(site):
        board = parse(root / site / "unit.kicad_pcb")
        return nodes(board, "layers"), nodes(nodes(board, "setup")[0], "stackup")

    layers, stack = saved_layers("new")
    thicknesses = [
        value[1]
        for section in stack
        for row in nodes(section, "layer")
        if row[1].endswith('.Cu"') or row[1].startswith('"dielectric')
        for value in nodes(row, "thickness")
    ]
    check(
        "identical layers and stackup with all fifteen thicknesses",
        (layers, stack) == saved_layers("old") and thicknesses == ["0.035", "0.18"] * 7 + ["0.035"],
        thicknesses,
    )
    if "approve" in ledger:
        for label, steps in [("script", ["script", "approve"]), ("direct", ["direct"])]:
            print(label, traffic([ledger[key] for key in steps]))


def retention(root):
    path = new_design(root)
    data = json.loads(path.read_text())
    old = dict(
        name="High voltage",
        priority=19,
        clearance=1.875,
        track_width=0.543211,
        diff_pair_via_gap=0.175,
        custom_option="keep",
    )
    pattern = dict(pattern="HV*", netclass=old["name"])
    base = data.setdefault("net_settings", {})
    base["meta"] = {"version": 5}
    base["classes"] = [dict(name="Default", priority=2147483647, track_width=0.25), old]
    base["netclass_patterns"] = [pattern]
    path.write_text(json.dumps(data))
    with Session(root, graded=True, executable=exe) as api:
        args = dict(net_classes=dict(classes=[dict(name="Trace", track_mm=0.42)]))
        r = run(api, "preserve", path=str(path), setup=args, save=True)
        settings = json.loads(path.read_text())["net_settings"]
        check(
            "preserve unrelated priority, precision and unknown fields",
            "persisted: true" in r
            and settings["classes"][:2] == base["classes"]
            and settings["netclass_patterns"] == [pattern]
            and any(row.get("track_width") == 0.42 and row.get("priority") == 20 for row in settings["classes"]),
            settings,
        )
        before = files(root)
        duplicate = dict(net_classes=dict(classes=[dict(name="Trace", track_mm=0.1), dict(name="Trace", track_mm=0.7)]))
        r = run(api, "twice", setup=duplicate, save=True)
        check("duplicate classes do not apply", "duplicate class" in r and files(root) == before, r)
        r = run(
            api,
            "replace",
            setup=dict(net_classes=dict(classes=[dict(name="Default")], replace=True, patterns=[])),
            save=True,
        )
        check("replacement needs review", "persisted: false" in r and "rule_diff" in r and files(root) == before, r)
    with Session(root, graded=True, executable=exe) as api:
        api.call("open", path=str(path))
        before = files(root)
        r = run(api, "mixed", setup=args, code="kelvin.apply('board.set_title_block',{title:'Other'})", save=True)
        check("declaration excludes arbitrary scripts", "takes one of" in r and before == files(root), r)
        now = json.loads(path.read_text())
        now["net_settings"]["classes"][1]["clearance"] = 1.625
        path.write_text(json.dumps(now))
        r = run(api, "external", setup=dict(net_classes=dict(classes=[dict(name="Trace", track_mm=0.63)])), save=True)
        check("external edits remain untouched", "persisted: true" not in r and json.loads(path.read_text()) == now, r)


if __name__ == "__main__":
    exe = str(Path(sys.argv[1]).resolve())
    output = Path(sys.argv[2])
    output.mkdir(exist_ok=True, parents=True)
    failures, ledger = [], {}
    with tempfile.TemporaryDirectory(prefix="partcheck-") as tmp:
        os.environ.update(
            KELVIN_OFFLINE="1", HOME=tmp, USERPROFILE=tmp, APPDATA=tmp, LOCALAPPDATA=tmp, XDG_CONFIG_HOME=tmp
        )
        for case in (fresh, packages, setup, retention):
            case(Path(tmp) / case.__name__)
    if failures:
        sys.exit("Failed: " + ", ".join(failures))
