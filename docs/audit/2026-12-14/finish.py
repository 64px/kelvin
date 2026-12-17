"""Offline MCP regression on a scratch copy of the completed room-node design."""
import argparse
import csv
import hashlib
import re
import shutil
import tempfile
from decimal import Decimal
from pathlib import Path

from workflows import Session, nodes, parse


def files(root):
    return {path.relative_to(root): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in root.rglob("*") if path.is_file()}


def inspect_copper(project, saved, added):
    before, after = (parse(path.with_suffix(".kicad_pcb")) for path in (project, saved))

    def zones(board):
        return [zone for owner in [board, *nodes(board, "footprint")]
                for zone in nodes(owner, "zone") if nodes(zone, "keepout")]

    def copper(board):
        return {nodes(row, "uuid")[0][1]: row for kind in ("segment", "arc", "via") for row in nodes(board, kind)}

    limits = zones(before)
    assert limits == zones(after)
    old, new = copper(before), copper(after)
    assert all(new.get(key) == row for key, row in old.items())
    additions = [new[key] for key in new.keys() - old.keys()]
    assert len([row for row in additions if row[0] == "via"]) == sum(item["to"] == "new via" for item in added)
    for zone in limits:
        pts = nodes(nodes(zone, "polygon")[0], "pts")[0]
        corners = [tuple(map(Decimal, xy[1:])) for xy in nodes(pts, "xy")]
        for row in additions:
            via = row[0] == "via"
            assert via or row[0] == "segment"
            radius = Decimal(nodes(row, "size" if via else "width")[0][1]) / 2
            ends = [nodes(row, key)[0] for key in (["at"] if via else ["start", "end"])]
            gaps = []
            for axis in (0, 1):
                edge = [point[axis] for point in corners]
                centre = [Decimal(point[axis + 1]) for point in ends]
                gaps.append(max(min(centre) - max(edge), min(edge) - max(centre)) - radius)
            assert max(gaps) >= 0, row
    print(len(old), "original copper items intact,", len(additions), "new,", len(limits), "keepouts checked")


def exercise(executable, project, oracle):
    with tempfile.TemporaryDirectory(prefix="finish-") as scratch:
        root = Path(scratch) / "design"
        shutil.copytree(project.parent, root, ignore=shutil.ignore_patterns("fab", "finish-out", ".git", ".claude", ".kelvin"))
        checks = []
        with Session(root, graded=True, executable=executable) as session:
            def expect(label, reply, *markers, refused=False):
                passed = all(marker in reply.text for marker in markers) and (refused or not reply.error)
                checks.append(passed)
                print("PASS" if passed else "FAIL", label, reply.bytes, "" if passed else reply.line()[:480], flush=True)
                return reply

            expect("open", session.call("open", path=project.name))
            for query, name in [("connect power pads to a plane", "board.fanout"),
                                ("try alternative tracks", "kelvin.tryCopper"),
                                ("stitch ground vias along the board edge", "board.stitch_vias")]:
                expect(query, session.call("search", query=query, limit=1), name)
            for code, hint in [('kelvin.apply("undo",{})', 'undo:'),
                               ('kelvin.query("board.texts")', "gr_text"),
                               ('kelvin.setup({title_block:{rev:"C"}})', "revision")]:
                expect(code, session.call(code=code), hint, refused=True)
            expect("read board text", session.call(code='return kelvin.items({kind:"gr_text"}).length'), "result:")
            expect("plan undo", session.call(plan=[dict(command="undo")]), "undo:", refused=True)
            before = files(root)
            shortcut = session.call(code="""return JSON.stringify(kelvin.tryCopper({candidates:[[
                {command:"board.add_track",args:{layer:"F.Cu",start:"J1.A9",end:"J1.B9",net:"VBUS"}}
            ]]}))""")
            rejected = expect("reject USB short", shortcut, "result:").value()
            assert rejected["accepted"] is None and not rejected["applied"], rejected
            attempt = rejected["tried"][0]
            assert attempt["reason"] == "checks_failed" and attempt["violations_total"] > 0, attempt
            assert before == files(root), "a rejected shortcut touched disk"
            code = """return JSON.stringify(kelvin.apply("board.fanout",
                {nets:["GND"],max_distance_mm:1,preview:true}).output)"""
            fanout = expect("fanout", session.call(code=code), "result:")
            assert before == files(root), "preview changed files"
            if not fanout.error and "result:" in fanout.text:
                preview = fanout.value()[0]
                assert preview["preview"] and not preview["applied"]
                assert preview["pads"] == sum(preview[k + "_count"] for k in ("covered", "added", "unresolved"))
                assert preview["added_count"] > 0
                if oracle:
                    shutil.copytree(root, oracle / "before")
                saved = expect("apply fanout", session.call(code=code.replace("preview:true", "preview:false"),
                                                           save=True), "persisted: true")
                applied = saved.value()[0]
                assert applied["applied"] and not applied["preview"]
                assert applied["added"] == preview["added"]
                for key in ("violations", "unconnected"):
                    assert applied[key + "_after"] <= applied[key + "_before"]
                inspect_copper(project, root / project.name, applied["added"])
                print("fanout", applied["added_count"], "added,", applied["unresolved_count"], "unresolved,",
                      applied["unresolved"])
                if oracle:
                    shutil.copytree(root, oracle / "after")
            request = dict(folder="finish-out", layout="flat",
                           bom_fields=["Reference", "Value", "Footprint", "Manufacturer", "MPN", "${QUANTITY}"])
            published_reply = expect("publish", session.call(save=True, deliver=request), "delivered: true", "published")
            package = root / "finish-out"
            bom = package / "bom.csv"
            if bom.exists():
                request["expected_digest"] = re.search(r'source_digest: "?([0-9a-f]{64})', published_reply.text)[1]
                with bom.open(encoding="utf-8-sig", newline="") as csvfile:
                    rows = list(csv.reader(csvfile))
                assert rows[0] == request["bom_fields"][:-1] + ["QUANTITY"] and len(rows) > 1
                assert all(len(row) == 6 and len(row[0].split(",")) == int(row[-1]) for row in rows[1:])
                assert any(row[3] and row[4] for row in rows[1:])
                print("verified", len(rows) - 1, "BOM groups", len(files(package)), "package files", flush=True)
                published = files(package)
                expect("reuse", session.call(deliver=request), "reused")
                expect("edit", session.call(code='kelvin.apply("board.set_page_settings",{title:"unsaved-local"})'))
                expect("refuse unsaved", session.call(deliver=request), "unsaved", refused=True)
                expect("undo", session.call(undo="undo"))
                expect("reuse after undo", session.call(deliver=request), "reused")
                assert files(package) == published
                bom.write_text("user edit", encoding="utf-8")
                expect("refuse replaced BOM", session.call(deliver=request), "delivered: false", refused=True)
                assert bom.read_text() == "user edit"
                change = """kelvin.setup({net_classes:{classes:Array.from({length:12},
                            (_,i)=>({name:"Spare"+i,track_mm:0.31}))}})"""
                first = expect("hold rules", session.call(code=change, save=True), "rule_id:", "Spare0", refused=True)
                repeat = expect("compact rules", session.call(save=True), "rule_diff_unchanged:", refused=True)
                job = re.search(r'job: "?(r\d+)', repeat.text)
                assert job and repeat.bytes < first.bytes and "Spare0" not in repeat.text
                expect("read retained rules", session.call(job=job[1], **{"from":0}), "Spare0", "Spare11")
                reviewed = re.search(r'rule_id: "?([^"\s]+)', first.text)[1]
                previous = project.with_suffix(".kicad_pro").name
                saved_settings = (root / previous).read_bytes()
                expect("change revision", session.call(code='kelvin.apply("board.set_page_settings",{title:"new revision"})'), "rule_id:", refused=True)
                stale = session.call(expected_rules=reviewed, save=True)
                expect("refuse stale approval", stale, "rule_mismatch", refused=True)
                assert (root / previous).read_bytes() == saved_settings
        print(sum(checks), "passed of", len(checks))
        return all(checks)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("kelvin", type=Path)
    parser.add_argument("project", type=Path)
    parser.add_argument("--oracle", type=Path)
    args = parser.parse_args()
    raise SystemExit(0 if exercise(args.kelvin.resolve(), args.project.resolve(), args.oracle) else 1)
