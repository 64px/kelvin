"""Run the same read and edit requests against a specified Kelvin, without a model."""
import hashlib
import json
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-14"))
from workflows import Session

def replay(exe, folder):
    path = folder / "probe.kicad_pro"
    records = {}
    with Session(folder, graded=True, executable=exe) as s:
        def call(name, **args):
            r = s.call(**args)
            records[name] = dict(text=r.text, failed=r.error, images=r.image_bytes)
        call("create", path=str(path), create=True)
        call("outline", code='return kelvin.apply("board.add_rectangle",{layer:"Edge.Cuts",start:[0,0],end:[mm(60),mm(60)]})')
        call("rules", code='return kelvin.apply("constraints.set",{min_clearance_mm:0.15})')
        for i in range(3):
            call("label" + str(i), code='return kelvin.apply("board.add_text",{text:"DATA",at:[mm(10),mm(%s)],layer:"F.SilkS"})' % (10 + i * 5))
        if "--check" in sys.argv:
            returned = records["label2"]["text"]
            assert "rule_diff_unchanged" in returned and "rule_id: rules-" in returned
            page = re.search(r"job: (r[0-9]+)", returned).group(1)
            call("rule_page", job=page, **{"from": 0})
            assert "min_clearance" in records["rule_page"]["text"]
        call("setup", code='return kelvin.setup({constraints:{min_clearance_mm:0.18}})')
        call("find", code='return kelvin.find({kind:"text",layer:"F.SilkS",text:"DATA"}).map(t=>[t.x,t.y])')
        call("inspect", code='return kelvin.inspect({checks:["drc"]}).drc.errors')
        call("wait", code="return 7", wait=600)
        call("invalid", code='return kelvin.apply("board.add_text",{position:[0,0],layer:"F.SilkS"})')
        call("setup_pages", code='return kelvin.query("setup")')
        call("snapshot", code='return kelvin.brief({count:120},Array.from({length:120},(_,i)=>i))')
        if "--check" in sys.argv:
            assert {k for k,v in records.items() if v["failed"]} == {"invalid"}
            assert "min_clearance: 180000" in records["setup"]["text"]
            assert "pages[" in records["setup_pages"]["text"] and "constraints" in records["setup_pages"]["text"]
            assert "10,20" in records["find"]["text"] and "result[3]" in records["find"]["text"]
            assert records["inspect"]["text"] == "result: 0" and records["wait"]["text"] == "result: 7"
            bad = json.loads(records["invalid"]["text"])
            assert bad["total"] == 3 and bad["effects"]["memory"] == "unchanged" and "at: [x,y] nm" in bad["hint"]
            stale = re.search(r"rule_id: (rules-[^\n]+)", returned).group(1)
            call("blocked", save=True, expected_rules=stale)
            assert "persisted: false" in records["blocked"]["text"] and "rule_mismatch" in records["blocked"]["text"]
    with Session(folder, graded=True, executable=exe) as s:
        init = s.rpc("initialize", dict(protocolVersion="2025-06-18", capabilities={}, clientInfo=dict(name="agent-text", version="0")))
        tools = json.dumps(s.rpc("tools/list", {}),ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()
        instructions = init["instructions"].encode()
        records["startup"] = dict(tools=len(tools), instructions=len(instructions), sha256=hashlib.sha256(tools+instructions).hexdigest())
    full = Session(folder, graded=True, executable=exe)
    full.flags = ["--full-tools"]
    with full:
        page = full.rpc("tools/list", {})
        records["first_page"] = dict(bytes=len(json.dumps(page,separators=(",",":")).encode()), count=len(page["tools"]))
        names = []
        pages = set()
        records["catalog_bytes"] = 0
        while True:
            records["catalog_bytes"] += len(json.dumps(page, separators=(",", ":")).encode())
            names.extend(t["name"] for t in page["tools"])
            if "nextCursor" not in page:
                break
            cursor = page["nextCursor"]
            if cursor in pages:
                raise RuntimeError("catalogue cursor loop")
            pages.add(cursor)
            page = full.rpc("tools/list", dict(cursor=cursor))
        if len(set(names)) != len(names):
            raise RuntimeError("duplicate tool")
        records["tools"] = names
    return records

if __name__ == "__main__":
    with TemporaryDirectory() as root:
        print(json.dumps(replay(Path(sys.argv[1]).resolve(), Path(root)), ensure_ascii=False))
