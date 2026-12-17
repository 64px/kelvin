"""Review and repair on pic_programmer with five injected faults (faults.py), through the shortest path the guide allows.

python3 -I -B review_fix.py KELVIN OUT
C1 inspect; C2 the per-rule details the inspect hint names; C3 its next page; C4 one repair script with save.
The repair uses only operations the guide or search names. Every later call is logged with its hold. KiCad checks the result.
"""
import json, re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, demo, dump, field, fresh, holds, kicad_check, row  # noqa: E402
from faults import inject  # noqa: E402

FIX = r"""
const drc = kelvin.drc({});
const ids = rule => (drc.rules.find(r => r.rule === rule)?.violations ?? []).flatMap(v => v.items ?? []).map(i => i.id);
const narrow = ids("track_width");
const r2 = kelvin.find({kind:"part", ref:"R2"})[0];
const out = {};
out.place = kelvin.apply("board.autoplace_selected", {ids:[r2.id]}).output;
out.moved = kelvin.apply("board.autoroute", {moved:["R2"], max_seconds:60}).output?.[0];
out.width = kelvin.apply("board_item.set_track_via_properties", {selection: narrow, width: mm(0.5)}).diff?.modified?.length;
out.open = kelvin.apply("board.autoroute", {nets:["/DATA-RB7"], max_seconds:30}).output?.[0];
out.parity = kelvin.apply("board.update_from_schematic", {}).diff?.modified?.length;
return out;
"""


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    root, env, log = fresh(out, "review_fix")
    folder = demo(root, "pic_programmer")
    manifest = inject(folder / "pic_programmer.kicad_pcb")
    before = kicad_check(env, folder, "pic_programmer")
    steps, texts = [], []
    with Mcp(exe, folder, env, log) as s:
        def call(step, **a):
            r = s.call("do", **a)
            steps.append(row(step, r)); texts.append(r.text)
            return r
        call("inspect", path="pic_programmer.kicad_pro", code="return kelvin.inspect({refill:true});")
        sel = ["/drc/rules", "/drc/unconnected", "/drc/parity", "/drc/shorting_items", "/drc/track_width", "/drc/courtyards_overlap"]
        r = call("details", job="r1", select=sel)
        nf = field(r.text, "next_from")
        while nf:
            r = call("details-page", job="r1", select=sel, **{"from": int(nf)})
            nf = field(r.text, "next_from")
        r = call("repair+save", save=True, limit=180, code=FIX)
        for _ in range(3):
            if "persisted: true" in r.text:
                break
            rid = field(r.text, "rule_id")
            if rid and "rules_changed" in holds(r.text):
                r = call("expected_rules+save", save=True, expected_rules=rid)
            elif "unconnected_items" in r.text and "new_error" in holds(r.text):
                r = call("route-opens+save", save=True, limit=120, code="return kelvin.apply('board.autoroute',{max_seconds:60}).output[0];")
            else:
                break
    after = kicad_check(env, folder, "pic_programmer") if "persisted: true" in texts[-1] else {}
    data = dict(manifest=manifest, kicad_before=before, steps=steps, kicad_after=after, replies=texts)
    dump(out, "review_fix.json", data)
    print(json.dumps(dict(steps=[(x["step"], x["bytes"], x["holds"], x["persisted"], x["seconds"]) for x in steps], before=before, after=after)))


if __name__ == "__main__":
    main()
