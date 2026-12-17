"""Reproduce each journey finding on one Kelvin binary, offline, with isolated settings.

python3 -I findings.py KELVIN OUT_DIR [NAME...]

Each check prints `reproduces: true` while the friction is present, so a fix flips it to false.
It writes OUT_DIR/findings.json with the evidence lines and every call. Only OUT_DIR is written.
Stock libraries come from JOURNEY_STOCK (default: the KiCad.app bundle), read only.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from harness import Log, Mcp, copy_demo, isolated_env, shell

CHECKS = {}
SPEC = """const spec = {
  parts: [
    {ref:"J1", symbol:"Connector_Generic:Conn_01x04", footprint:"Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical"},
    {ref:"U1", symbol:"Regulator_Linear:AMS1117-3.3", footprint:"Package_TO_SOT_SMD:SOT-223-3_TabPin2"},
    {ref:"C1", pick:"cap 10uF 0805"}, {ref:"C2", pick:"cap 10uF 0805"},
    {ref:"R1", pick:"res 1k 0603"}, {ref:"D1", pick:"led 0603"},
    {ref:"R2", pick:"res 10k 0603"}, {ref:"SW1", symbol:"Switch:SW_Push", footprint:"Button_Switch_SMD:SW_Push_1TS009xxxx-xxxx-xxxx_6x6x5mm"}],
  nets: {"+5V":["J1.1","U1.3","C1.1"], "+3V3":["U1.2","C2.1","R1.1","R2.1","J1.2"], "LED_A":["R1.2","D1.A"],
         "BTN":["R2.2","SW1.1","J1.3"], "GND":["J1.4","U1.1","C1.2","C2.2","D1.K","SW1.2"]},
  board: {place:"auto", size_mm:[40,30], holes:2}};"""
ROUTE_POUR = """kelvin.apply("board.autoroute", {max_seconds: 60});
kelvin.apply("board.add_zone", {layer: "F.Cu", net: "GND", points: kelvin.board.outline().polygons[0].outline});
kelvin.apply("zone.fill", {});"""


def check(fn):
    CHECKS[fn.__name__] = fn
    return fn


def lines(text, *patterns):
    return [l.strip() for l in text.splitlines() if any(re.search(p, l) for p in patterns)][:12]


def fresh(out, name):
    root = out / name
    root.mkdir(parents=True)
    (root / "work").mkdir()
    return root, isolated_env(root), Log(name)


@check
def rule_approval(exe, out):
    """A build with holes:2 holds the next save for rules the build itself declared; a rule_id cannot ride with the edit, the exact array can, and blanket accept can."""
    root, env, log = fresh(out, "rule_approval")
    with Mcp(exe, root / "work", env, log) as s:
        built = s.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return 'built'")
        seen = re.search(r"rule_id: (\S+)", built.text)
        held = s.call("do", save=True, code=ROUTE_POUR + "\nreturn 1")
        with_id = s.call("do", save=True, expected_rules=seen.group(1) if seen else "rules-none", code="return 2")
        undo_all = s.call("do", undo="undo")
    root2, env2, log2 = fresh(out, "rule_approval_blanket")
    with Mcp(exe, root2 / "work", env2, log2) as s:
        s.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return 'built'")
        blanket = s.call("do", save=True, accept=["rules"], code=ROUTE_POUR + "\nreturn 1")
    log.rows += log2.rows
    reproduces = bool(seen) and "rules_changed" in held.text and "persisted: false" in held.text and with_id.error and "persisted: true" in blanket.text
    return log, reproduces, dict(build_offers_rule_id=bool(seen), held=lines(held.text, r"^\s*no: ", r"rule_id"), rule_id_with_code=with_id.text[:120],
                                 blanket_accept_with_code=lines(blanket.text, r"^persisted", r"accepted"))


@check
def stale_fill(exe, out):
    """Moving a part near a pour is refused for errors that a refill removes; the refill costs a separate call."""
    root, env, log = fresh(out, "stale_fill")
    copy_demo("pic_programmer", root / "work" / "pic_programmer")
    with Mcp(exe, root / "work", env, log) as s:
        moved = s.call("do", path="pic_programmer/pic_programmer.kicad_pro", save=True, code="return kelvin.apply('item.move',{ids:['R1'],dx:mm(1)}).revision")
        refilled = s.call("do", save=True, code="kelvin.apply('zone.fill',{}); return 'refilled'")
    count = lambda t: int(re.search(r"errors\[2\]: \d+,(\d+)", t).group(1)) if re.search(r"errors\[2\]: \d+,(\d+)", t) else None
    if moved.error or refilled.error or "applied: true" not in moved.text or count(moved.text) is None or count(refilled.text) is None:
        raise RuntimeError(f"Expected a completed move and two DRC results. Move {moved.text[:500]} Refill {refilled.text[:500]}")
    reproduces = "persisted: false" in moved.text and (count(moved.text) or 0) > (count(refilled.text) or 0)
    return log, reproduces, dict(errors_before_refill=count(moved.text), errors_after_refill=count(refilled.text), zone_spots=len(re.findall(r"zone GND", moved.text)))


@check
def label_identity(exe, out):
    """tryLabels rejects a label far from any silk because a pre-existing overlap's marker moved (try_copper.rs keys findings by exact x,y)."""
    root, env, log = fresh(out, "label_identity")
    with Mcp(exe, root / "work", env, log) as s:
        s.call("do", path="lamp.kicad_pro", create=True, accept=["rules"], save=True, code=SPEC + "\nkelvin.build(spec);\n" + ROUTE_POUR + "\nreturn 1")
        baseline = s.call("do", code="return kelvin.drc().violations.filter(v=>v.rule==='silk_overlap').length")
        far = s.call("do", code="return kelvin.tryLabels({labels:[{text:'lamp v1',layer:'F.SilkS',positions_mm:[[120,127]]}]})")
    pre_existing = [v for v in re.findall(r"existing\[(\d)\]", far.text)]
    reproduces = "accepted: null" in far.text and "existing[2]" in far.text
    return log, reproduces, dict(silk_overlaps_before=baseline.text.strip(), far_label=lines(far.text, r"accepted", r"items:", r"at\["))


@check
def build_silk(exe, out):
    """The design page tidies only H1,H2; build-placed parts keep silk warnings that tidy without refs clears."""
    root, env, log = fresh(out, "build_silk")
    with Mcp(exe, root / "work", env, log) as s:
        s.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return 1")
        guide = s.call("do", code="kelvin.apply('board.tidy_silkscreen',{refs:['H1','H2'],apply:true}); return kelvin.drc().rules.filter(r=>r.severity==='warning').map(r=>r.rule+':'+r.count)")
        every = s.call("do", code="kelvin.apply('board.tidy_silkscreen',{apply:true}); return kelvin.drc().rules.filter(r=>r.severity==='warning').map(r=>r.rule+':'+r.count)")
    reproduces = "silk_overlap" in guide.text and re.search(r"^result: \[\]$", every.text, re.M) is not None
    return log, reproduces, dict(after_guide_tidy=lines(guide.text, r"silk"), after_full_tidy=every.text.strip()[:200])


@check
def deliver_folder(exe, out):
    """deliver {folder:'fab'} publishes into fab/<house>-<id>; the documented check of folder 'fab' then fails without naming that subfolder."""
    root, env, log = fresh(out, "deliver_folder")
    with Mcp(exe, root / "work", env, log) as s:
        s.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return 1")
        done = s.call("do", save=True, accept=["rules"], deliver={"folder": "fab", "house": "kicad"}, code=ROUTE_POUR + "\nreturn 1")
        checked = s.call("do", code="return kelvin.fab.check({folder:'fab',compact:true})")
    got = shell(log, env, root / "work", [exe, "fab", "check", ".", "fab"])
    folder = re.search(r"folder: (fab/\S+)", done.text)
    reproduces = bool(folder) and "no_fab_files" in checked.text and folder.group(1) not in checked.text
    return log, reproduces, dict(published=folder.group(1) if folder else None, script_check=lines(checked.text, r"no_fab|ok:|folder"), shell_check=got.stdout.splitlines()[:2])


@check
def default_wait(exe, out):
    """The routing page's call (limit 180, no wait) returns a running job at 45 s, so the agent spends a poll."""
    root, env, log = fresh(out, "default_wait")
    env.setdefault("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos"))
    run = subprocess.run([sys.executable, "-I", str(HERE / "strip.py"), "pic_programmer", "pic_programmer", str(root / "work" / "pic_programmer")], capture_output=True, text=True, env=env)
    run.check_returncode()
    with Mcp(exe, root / "work", env, log) as s:
        first = s.call("do", path="pic_programmer/pic_programmer.kicad_pro", save=True, limit=180,
                       code="const r=kelvin.apply('board.autoroute',{max_seconds:120,retry:true}); return {routed:r.routed, of:r.of}")
        job = re.search(r"^job: (j\d+)", first.text, re.M)
        polled = s.call("do", job=job.group(1), wait=300) if job and "state: running" in first.text else None
        hints = lines(polled.text if polled else first.text, r'"do \{undo', r'"render \{violation', r"^stopped", r"plane_split", r"narrowed")
    if "autoroute" not in (polled or first).text and "routed" not in (polled or first).text:
        raise RuntimeError((polled or first).text[:400])
    reproduces = "state: running" in first.text
    return log, reproduces, dict(stripped=run.stdout.strip(), first_reply=lines(first.text, r"^state", r"^phase", r"^next"), after_poll=hints)


@check
def code_and_plan(exe, out):
    """An edit with save and a job.run export cannot share one do."""
    root, env, log = fresh(out, "code_and_plan")
    copy_demo("pic_programmer", root / "work" / "pic_programmer")
    with Mcp(exe, root / "work", env, log) as s:
        both = s.call("do", path="pic_programmer/pic_programmer.kicad_pro", save=True, code="kelvin.setup({title_block:{revision:'D'}}); return 1",
                      plan=[{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/board.step", "pic_programmer.kicad_pcb"]}}])
        exported = s.call("do", plan=[{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/board.step", "pic_programmer.kicad_pcb"]}}])
    reproduces = both.error and "code and plan" in both.text
    return log, reproduces, dict(combined=both.text[:140], export_reply_bytes=len(exported.text.encode()), absolute_path_mentions=exported.text.count(str(root)))


@check
def level_split(exe, out):
    """At the default level the script simulation is refused, while the shell simulates the same schematic with model libraries."""
    root, env, log = fresh(out, "level_split")
    copy_demo("simulation/sallen_key", root / "work" / "sallen_key")
    with Mcp(exe, root / "work", env, log) as s:
        refused = s.call("do", path="sallen_key/sallen_key.kicad_pro", code="return kelvin.sim.run({command:'.ac dec 20 10 100k', signals:['V(/lowpass)']})")
    ran = shell(log, env, root / "work" / "sallen_key", [exe, "sch", "sim", "sallen_key.kicad_sch", "--command", ".ac dec 20 10 100k", "--signal", "V(/lowpass) (gain)"])
    brief = shell(log, env, root / "work" / "sallen_key", [exe, "sch", "sim", "sallen_key.kicad_sch", "--command", ".ac dec 20 10 100k", "--signal", "V(/lowpass) (gain)", "--brief"])
    reproduces = refused.error and "level" in refused.text and ran.returncode == 0
    return log, reproduces, dict(mcp=refused.text[:160], shell_exit=ran.returncode, shell_rows=len(ran.stdout.splitlines()), shell_brief_exit=brief.returncode, shell_brief=brief.stdout[:120] + brief.stderr[:120])


@check
def lookup_gaps(exe, out):
    """resolve says needs_footprint without candidates; a footprint id guessed from the symbol name fails with a generic hint."""
    root, env, log = fresh(out, "lookup_gaps")
    with Mcp(exe, root / "work", env, log) as s:
        resolved = s.call("do", path="amp.kicad_pro", create=True, code='return kelvin.lib.resolve(["Switch:SW_Push"])')
        made = s.call("do", code='return kelvin.lib.create({register:true,name:"OPA_SO8",reference:"U",package:{type:"soic",pins:8,pitch:1.27,body:[3.9,4.9],span:[5.8,6.2],lead_length:[0.4,1.27],lead_width:[0.31,0.51]},pin_type:"passive",pins:["OUT_A","IN-_A","IN+_A","V-","IN+_B","IN-_B","OUT_B","V+"]}).footprint_id')
        guessed = s.call("render", view="footprint", of="kelvin-parts:OPA_SO8", size=480)
    reproduces = "needs_footprint" in resolved.text and "candidates" not in resolved.text and guessed.error
    return log, reproduces, dict(resolve=lines(resolved.text, r"status", r"candidates"), created=made.text.strip()[:120], picture_with_create=made.sizes, guessed_render=guessed.text[:200])


@check
def hint_direction(exe, out):
    """The next hints after a rules-only hold point at a warning and at undo, not at the approval that unblocks the save."""
    root, env, log = fresh(out, "hint_direction")
    with Mcp(exe, root / "work", env, log) as s:
        s.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return 1")
        held = s.call("do", save=True, code=ROUTE_POUR + "\nreturn 1")
    hints = re.findall(r'^\s+"([^"]+)",([^\n]+)$', held.text.split("next[", 1)[1] if "next[" in held.text else "", re.M)
    only_rules = re.search(r"^\s+no: (\S+)", held.text, re.M)
    reproduces = bool(only_rules) and only_rules.group(1) == "rules_changed" and any("undo" in h[0] or "render" in h[0] for h in hints)
    return log, reproduces, dict(hold=only_rules.group(1) if only_rules else None, hints=hints[:3])


@check
def title_block(exe, out):
    """board.set_title_block({revision}) clears the title; the edit reply says only 'settings: 1'."""
    root, env, log = fresh(out, "title_block")
    copy_demo("pic_programmer", root / "work" / "pic_programmer")
    with Mcp(exe, root / "work", env, log) as s:
        edit = s.call("do", path="pic_programmer/pic_programmer.kicad_pro", code="kelvin.apply('board.set_title_block',{revision:'E'}); return 1")
        after = s.call("do", code="return kelvin.setup(['title_block'])")
    reproduces = "title:" not in after.text and "SERIAL PIC PROGRAMMER" not in edit.text
    return log, reproduces, dict(edit_reply=lines(edit.text, r"settings", r"changed"), title_block_after=after.text.strip()[:160])


@check
def git_first_commit(exe, out):
    """vcs.init then vcs.commit {message} commits nothing; read-only Git steps report files_written."""
    root, env, log = fresh(out, "git_first_commit")
    copy_demo("pic_programmer", root / "work" / "pic_programmer")
    with Mcp(exe, root / "work", env, log, flags=["--level", "all"]) as s:
        first = s.call("do", path="pic_programmer/pic_programmer.kicad_pro", plan=[{"command": "vcs.init", "args": {}}, {"command": "vcs.commit", "args": {"message": "baseline"}}])
        status = s.call("do", plan=[{"command": "vcs.status", "args": {}}])
        named = s.call("do", plan=[{"command": "vcs.commit", "args": {"message": "baseline", "paths": ["pic_programmer.kicad_pcb"]}}])
    reproduces = "Nothing to commit" in first.text and "files_written" in status.text
    return log, reproduces, dict(first=lines(first.text, r"error"), status_claims_writes=lines(status.text, r"files_written", r"files: may"), named_commit=lines(named.text, r"error", r"head"))


@check
def undo_after_noop(exe, out):
    """A retry that changes nothing adds no undo step and says nothing about it, so the undo a model sends next takes back the earlier route."""
    root, env, log = fresh(out, "undo_after_noop")
    with Mcp(exe, root / "work", env, log) as s:
        s.call("do", path="lamp.kicad_pro", create=True, code=SPEC + "\nkelvin.build(spec); return kelvin.apply('board.autoroute',{max_seconds:60}).routed")
        again = s.call("do", code="return kelvin.apply('board.autoroute',{max_seconds:60}).routed")
        undone = s.call("do", undo="undo")
    removed = re.search(r"^removed: (\d+)", undone.text, re.M)
    silent = "\nchanges:" not in "\n" + again.text and "undo" not in again.text
    return log, silent and bool(removed) and int(removed.group(1)) > 0, dict(retry_reply=again.text.strip()[:300], undo=lines(undone.text, r"^description", r"^removed", r"segment"))


@check
def rails_build(exe, out):
    """Control: build with rails gives power symbols and a clean ERC in the same call (the pilot spent 12 responses on power symbols)."""
    root, env, log = fresh(out, "rails_build")
    spec = SPEC.replace("board: {", 'rails: ["+5V","+3V3","GND"], board: {')
    with Mcp(exe, root / "work", env, log) as s:
        built = s.call("do", path="lamp.kicad_pro", create=True, code=spec + "\nconst r=kelvin.build(spec); return {power_symbols:r.power_symbols, labels:r.labels, rails:r.rails, unresolved:r.unresolved}")
    erc = re.search(r"erc:\n(?:.*\n)*?\s+errors\[2\]: (\d+),(\d+)", built.text)
    symbols = re.search(r"power_symbols: (\d+)", built.text)
    clean = bool(erc) and erc.group(2) == "0" and bool(symbols) and int(symbols.group(1)) > 0
    return log, not clean, dict(power_symbols=symbols.group(1) if symbols else None, erc_errors=erc.group(2) if erc else None, result=lines(built.text, r"labels:", r"rails", r"unresolved"))


@check
def review_one_call(exe, out):
    """Control: one inspect call surfaces the four injected faults (expected not to need a fix)."""
    root, env, log = fresh(out, "review_one_call")
    run = subprocess.run([sys.executable, "-I", str(HERE / "inject.py"), "video", "video", str(root / "work" / "video")], capture_output=True, text=True, env=env)
    wanted = json.loads(run.stdout)
    with Mcp(exe, root / "work", env, log) as s:
        got = s.call("do", path="video/video.kicad_pro", code="return kelvin.inspect({refill:true})")
    rules = {"narrow_track": "track_width", "small_drill": "drill_out_of_range", "close_track": "clearance", "missing_decap": "missing_footprint"}
    found = {w["kind"]: rules[w["kind"]] in got.text for w in wanted}
    return log, not all(found.values()), dict(found=found, reply_bytes=len(got.text.encode()))


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    names = sys.argv[3:] or list(CHECKS)
    report = dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), stock=os.environ.get("JOURNEY_STOCK", "/Applications/KiCad/KiCad.app/Contents/SharedSupport"), checks={})
    for name in names:
        log, reproduces, evidence = CHECKS[name](exe, out)
        calls = [r for r in log.rows if r["kind"] in ("mcp", "shell")]
        report["checks"][name] = dict(doc=CHECKS[name].__doc__, reproduces=bool(reproduces), evidence=evidence, calls=len(calls),
                                      rows=[{k: r.get(k) for k in ("n", "kind", "tool", "args", "argv", "error", "reply_bytes", "images", "seconds", "text")} for r in calls])
        print(f"{name}: reproduces: {str(bool(reproduces)).lower()}  {json.dumps(evidence)[:400]}")
        (out / "findings.json").write_text(json.dumps(report, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
