import json, os, re, shutil, subprocess, sys, tempfile
from workflows import Session, nodes, parse
from contextlib import contextmanager
from pathlib import Path

exe = str(Path(sys.argv[1]).resolve())
failed = []

def check(name, ok, detail=""):
    print("PASS" if ok else "FAIL", name, "" if ok else detail[:1500])
    if not ok:
        failed.append(name)

def cell(raw):
    try:
        return json.loads(raw)
    except json.JSONDecodeError:
        return raw


def stack_changes(text):
    receipt = re.search(r"^rule_diff\[(\d+)\]:\n((?:  [^\n]+\n)+)", text, re.M)
    if not receipt:
        raise RuntimeError("Missing stackup changes: " + text[:1400])
    changes = []
    for row in receipt[2].splitlines():
        if row.startswith("  - "):
            changes.append({})
            row = "    " + row[4:]
        if row.startswith("        "):
            nested["sublayers"].append(dict(zip(columns, map(cell, row.strip().split(",")), strict=True)))
            continue
        field, _, value = row.strip().partition(":")
        value = value.strip()
        if row.startswith("      "):
            if field.startswith("sublayers["):
                columns = field.split("{")[1].rstrip("}").split(",")
                nested["sublayers"] = []
            else:
                nested[field] = cell(value)
        elif not value:
            nested = changes[-1][field] = {}
        elif "[" in field:
            changes[-1][field.split("[")[0]] = list(map(cell, value.split(",")))
        else:
            changes[-1][field] = cell(value)
    if len(changes) != int(receipt[1]) or any(set(c) != {"path", "after", "before"} for c in changes):
        raise RuntimeError("Incomplete stackup changes")
    return changes


@contextmanager
def session():
    with Session(root, graded=True, executable=exe) as server:
        yield lambda *a, **kw: server.call(*a, **kw).text

with tempfile.TemporaryDirectory(prefix="kelvin-guide-") as tmp:
    root = Path(tmp).resolve()
    os.environ.update(KELVIN_OFFLINE="1", HOME=str(root), USERPROFILE=str(root), APPDATA=str(root),
                      LOCALAPPDATA=str(root), XDG_CONFIG_HOME=str(root), KELVIN_CONFIG_HOME=str(root),
                      KELVIN_KICAD_CONFIG=str(root))
    package = root / "Kelvin CLI"
    package.mkdir()
    exe = str(shutil.copy2(exe, package / Path(exe).name))
    profile = root / "client" / ".claude"
    profile.mkdir(parents=True)
    os.environ["CLAUDE_CONFIG_DIR"] = str(profile)
    install = [exe, "ax", "setup", "--install", "claude-code"]
    subprocess.run(install, cwd=root, check=True, capture_output=True)
    skill = profile / "skills" / "kelvin"
    entry = (skill / "SKILL.md").read_text(encoding="utf-8")
    guide = (skill / "kelvin-workflows.md").read_text(encoding="utf-8")
    reference = (skill / "kelvin.d.ts").read_text(encoding="utf-8")
    printed = subprocess.check_output([exe, "ax", "setup", "--print", "--json"], cwd=root, encoding="utf-8")
    check("installed-guide", entry == json.loads(printed)["skill"] and guide == json.loads(printed)["workflows"] and "kelvin-workflows.md" in entry and "all_track_errors?: boolean" in reference)
    registration = json.loads((profile / ".claude.json").read_text(encoding="utf-8"))["mcpServers"]["kelvin"]
    check("installed-server", Path(registration["command"]).samefile(exe) and "mcp" in registration["args"], str(registration))
    snapshot = {p: p.read_bytes() for p in profile.rglob("*") if p.is_file()}
    subprocess.run(install, cwd=root, check=True, capture_output=True)
    check("reinstall", snapshot == {p: p.read_bytes() for p in profile.rglob("*") if p.is_file()})

    def blocks(title):
        part = guide.split(f"\n## {title}\n", 1)[1].split("\n## ", 1)[0]
        found = re.findall("`" * 3 + r"js\n(.*?)" + "`" * 3, part, re.S)
        for old, new in [('"pcb:R2"', '"pcb:D1"'), ('["/SDA", "/SCL"]', '["/LED_A"]'), ('"U1"', '"R1"')]:
            found = [b.replace(old, new) for b in found]
        return found

    project = root / "lamp" / "lamp.kicad_pro"
    board = project.with_suffix(".kicad_pcb")
    build, route = blocks("New design")
    with session() as call:
        call(path=str(project), create=True, code=build)
        held = call(code=route, save=True)
        differs = next((s for s in held.splitlines() if s.strip().startswith("differs[")), "")
        intended = {f"H{i} carries check settings that its library footprint does not" for i in [1, 2]}
        if "rules_changed" not in held or set(differs.partition("]:")[2].strip().split(",")) != intended:
            raise RuntimeError("Unexpected changes on first save: " + held[:1800])
        holes = re.findall(
            r'  - after:\n      footprint: "MountingHole:MountingHole_2.2mm_M2"\n'
            r'      reach_nm: \[\]\n      reference: (H[12])\n      settings: "allowed \(false, false, true\)"\n'
            r'    before: null\n    path: (footprint\.[a-f0-9-]{36}\.check_settings)\n', held)
        if "rule_diff[2]:" not in held or sorted(ref for ref, _ in holes) != ["H1", "H2"]:
            raise RuntimeError("Unexpected mounting-hole overrides: " + held[:2000])
        check("specific-approval", "expected_rules" in held and "accept: [" not in held, held)
        changes = [dict(path=path, before=None, after=dict(footprint="MountingHole:MountingHole_2.2mm_M2",
                        reach_nm=[], reference=ref, settings="allowed (false, false, true)")) for ref, path in holes]
        r = call(save=True, expected_rules=changes)
        check("new-design", "persisted: true" in r, r)

        value, hide = blocks("Existing project")
        before = board.read_bytes()
        r = call(code=hide, preview=True)
        check("preview-writes-nothing", board.read_bytes() == before, r)
        r = call(code=hide, save=True)
        after = board.read_bytes()
        check("hide-labels", "persisted: true" in r and after != before, r)
        r = call(code=hide, save=True)
        check("hide-again-same", board.read_bytes() == after, r)
        r = call(code=hide.replace("shown: false", "shown: true", 1).replace('field: "Reference"', 'layer: "x"'), save=True)
        check("bad-list-refused", board.read_bytes() == after and "unknown key" in r, r)
        r = call(code=value, save=True)
        check("value-edit", "persisted: true" in r, r)

        files = {p: p.read_bytes() for p in project.parent.glob("lamp.kicad_*")}
        r = call(code=blocks("Review without writing")[0])
        check("review-coverage", all(line in r for line in ("input: live", "parity: compared", "tracks: all", "zones: refilled", "zone_fill:", "complete: true", "refused: 0")), r)
        check("review-writes-nothing", all(p.read_bytes() == b for p, b in files.items()), r)

        rules, = blocks("Rules and layers")
        r = call(code=rules.replace("min_track_mm: 0.2", "min_track_mm: 0.19"), save=True)
        check("rule-held", "rules_changed" in r and "persisted: false" in r, r)
        table = re.search(r"^rule_diff\[(\d+)\]\{([^}]+)\}:\n((?:  [^\n]+(?:\n|$))+)", r, re.M)
        if not table:
            raise RuntimeError("Missing exact rule changes: " + r[:1800])
        changes = []
        for row in table[3].splitlines():
            change = {}
            for key, raw in zip(table[2].split(","), row.strip().split(","), strict=True):
                change[key] = raw if key == "path" else json.loads(raw)
            changes.append(change)
        check("rule-paths", len(changes) == int(table[1]) and all("track" in c["path"].lower() for c in changes), r)
        wrong = [dict(c, path=c["path"] + ".other") for c in changes]
        r = call(save=True, expected_rules=wrong)
        check("rule-mismatch", "persisted: false" in r and "expected_rules" in r, r)
        r = call(save=True, expected_rules=changes)
        check("rule-accepted", "persisted: true" in r, r)
        r = call(code='kelvin.apply("board_layers.set",{layers:[{id:"B.Cu",type:"power"}]}); return kelvin.query("setup",{page:"board_layers"})', preview=True)
        check("layer-set", "power" in r and "error" not in r.split("\n")[0], r)

        r = call(code=blocks("Library lookup")[0])
        check("library", "symbol" in r and "pads" in r, r)
        r = call(code=blocks("Simulation")[0])
        check("sim-needs-level-all", "level" in r, r)

        first, repair = blocks("Routing and repair")
        for name, code in [("route-nets", first), ("repair-moved", repair)]:
            r = call(code=code, preview=True, limit=180)
            check(name, "routed" in r, r)

        r = call("open", path=str(project))
        check("plain-open-keeps-memory", "already open" in r, r)
        r = call(code="const r = kelvin.fab({folder: 'fab'}); return {ready: r.ready, preflight: r.preflight};")
        check("fab", "ready: true" in r, r)

    with session() as call:
        call(path=str(project), code='kelvin.apply("board.set_page_settings",{title:"draft"});', verify="none")
    with session() as call:
        before = board.read_bytes()
        r = call(path=str(project), recover="load")
        check("load-writes-nothing", board.read_bytes() == before and "persisted: true" not in r, r)
        r = call(code="return kelvin.changes()")
        check("load-visible", board.read_bytes() == before and ("lamp.kicad_pcb" in r or "modified" in r), r)
        r = call(save=True)
        check("load-then-save", "persisted: true" in r and b'"draft"' in board.read_bytes(), r)

    with session() as call:
        r = call(path=str(project), code=blocks("Four-layer setup")[0], save=True)
        changes = stack_changes(r)
        paths = {c["path"]: c["after"] for c in changes}
        if set(paths["board_setup.enabled_layers"]) - {"In1.Cu", "In2.Cu"} != set(next(c["before"] for c in changes if c["path"] == "board_setup.enabled_layers")):
            raise RuntimeError("Unexpected layer edits")
        if any(key not in ("board_setup.enabled_layers", "board_setup.has_stackup") and not key.startswith("board_setup.stackup.") for key in paths):
            raise RuntimeError("Unexpected settings in stackup change")
        check("stack-approval", paths.get("board_setup.has_stackup") is True and "StackupItem" not in r, r)
        r = call(save=True, expected_rules=changes)
        check("stack-save", "persisted: true" in r, r)
        if "persisted: true" not in r:
            print("Compared stack", json.dumps(changes)[:4000])
        saved = parse(board)
        layers = [row[1].strip('"') for row in nodes(saved, "layers")[0][1:] if row[1].strip('"').endswith(".Cu")]
        check("copper", layers == ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"], str(layers))
        stack = nodes(nodes(saved, "setup")[0], "stackup")
        insulation = [row[1] for data in stack for layer in nodes(data, "layer") if layer[1].startswith('"dielectric')
                      for row in nodes(layer, "thickness")]
        check("dielectric", insulation == ["0.2104", "1.065", "0.2104"], str(insulation))
        settings = json.loads(project.read_text(encoding="utf-8"))["board"]["design_settings"]
        check("drill", {"diameter": 1.1, "drill": 0.55} in settings.get("via_dimensions", []), r)
        check("minimum", settings["rules"]["min_track_width"] == 0.19, str(settings["rules"]))

    with session() as call:
        before = board.read_bytes()
        r = call(path=str(project), code='kelvin.apply("board_layers.set", kelvin.query("setup", {page:"board_layers"}))', save=True)
        check("layers-unchanged", "persisted: true" in r and before == board.read_bytes(), r)
        for name, field, value in [("typo", "enableds", "false"), ("wrong-type", "enabled", '"false"'),
                                    ("read-only", "mandatory", "false")]:
            code = 'kelvin.apply("board_layers.set",{layers:[{id:"F.Cu",name:"Partial"},{id:"B.Cu",' + field + ':' + value + '}]})'
            r = call(code=code, preview=True)
            check("layer-" + name, "layers[1]." + field in r and before == board.read_bytes(), r)

    with session() as call:
        snapshot = [project.read_bytes(), board.read_bytes()]
        setup, = blocks("Project setup")
        held = call(path=str(project), code=setup, save=True)
        token = re.search(r'^rule_id: "?(rules-[a-f0-9-]+)', held, re.M)
        check("setup-held", token and "rule_diff[" in held and "persisted: false" in held
              and snapshot == [project.read_bytes(), board.read_bytes()], held)
        if token:
            wrong = call(save=True, expected_rules=token[1] + "0")
            check("setup-wrong-approval", "persisted: false" in wrong and snapshot == [project.read_bytes(), board.read_bytes()], wrong)
            edited = call(code='kelvin.setup({title_block:{revision:"X"}}); return null')
            stale = call(save=True, expected_rules=token[1])
            current = re.search(r'^rule_id: "?(rules-[a-f0-9-]+)', stale, re.M)
            check("setup-stale-approval", current and current[1] != token[1] and "persisted: false" in stale
                  and snapshot == [project.read_bytes(), board.read_bytes()], edited + stale)
            if current:
                saved = call(save=True, expected_rules=current[1])
                data = json.loads(project.read_text(encoding="utf-8"))
                power = next((row for row in data["net_settings"]["classes"] if row["name"] == "Power"), {})
                check("setup-saved", "persisted: true" in saved and "rule_diff[" not in saved
                      and data["text_variables"]["REV"] == "B" and power.get("track_width") == 0.5 and power.get("clearance") == 0.25
                      and all(tag in board.read_bytes() for tag in [b'(title "Amplifier")', b'(rev "X")', b'(thickness 1)']), saved)

    with session() as call:
        replace, = blocks("Replace setup lists")
        held = call(path=str(project), code=replace, save=True)
        token = re.search(r'^rule_id: "?(rules-[a-f0-9-]+)', held, re.M)
        saved = call(save=True, expected_rules=token[1]) if token else held
        data = json.loads(project.read_text(encoding="utf-8"))
        settings = data["net_settings"]
        classes = {row["name"]: row for row in settings["classes"]}
        check("setup-replace", token and "persisted: true" in saved and set(classes) == {"Default", "Clock"}
              and classes["Clock"]["track_width"] == 0.4 and not settings.get("netclass_patterns")
              and data["text_variables"] == {"SITE": "Lab"}, saved)

    with session() as call:
        code = """kelvin.setup({title_block:{revision:"D"},text_variables:{FAB:"Rev D"},
          net_classes:{classes:[{name:"Sensor",track_mm:0.32}]},
          board_stackup:{copper_mm:[0.035,0.018,0.018,0.018,0.018,0.035],
                         dielectric_mm:[0.13,0.24,0.718,0.24,0.13]}});
          return null"""
        held = call(path=str(project), code=code, save=True)
        token = re.search(r'^rule_id: "?(rules-[a-f0-9-]+)', held, re.M)
        check("setup-six-held", token and "persisted: false" in held and "rule_diff[" in held, held)
        saved = call(save=True, expected_rules=token[1]) if token else held
        stack = nodes(nodes(parse(board), "setup")[0], "stackup")
        thicknesses = [float(row[1]) for data in stack for layer in nodes(data, "layer")
                       if layer[1].endswith('.Cu"') or layer[1].startswith('"dielectric') for row in nodes(layer, "thickness")]
        data = json.loads(project.read_text(encoding="utf-8"))
        widths = {row["name"]:row.get("track_width") for row in data["net_settings"]["classes"]}
        check("setup-six-saved", "persisted: true" in saved and data["text_variables"] == {"SITE":"Lab","FAB":"Rev D"}
              and widths.get("Clock") == 0.4 and widths.get("Sensor") == 0.32 and b'(rev "D")' in board.read_bytes()
              and thicknesses == [0.035,0.13,0.018,0.24,0.018,0.718,0.018,0.24,0.018,0.13,0.035],
              str((widths,thicknesses,saved)))
        before = project.read_bytes(), board.read_bytes()
        over = call(code='kelvin.setup({title_block:{revision:"Overflow"},board_stackup:{copper_mm:[800,800,800,800,800,800],dielectric_mm:[1,1,1,1,1]}})',save=True)
        check("setup-overflow", "total board thickness" in over and before == (project.read_bytes(), board.read_bytes()), over)

    print("failed", len(failed))
    raise SystemExit(bool(failed))
