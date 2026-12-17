"""Exercise fabrication, measurements and review on copies, without a model."""
import argparse
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from inspection import Session, files, snapshot


def run(exe, cwd, *args, status=0):
    result = subprocess.run([exe, *args], cwd=cwd, capture_output=True, encoding="utf-8", timeout=90)
    assert result.returncode == status, (args, result.returncode, result.stdout[:600], result.stderr[:600])
    return result.stdout


def fabrication(exe, source, folder, layer):
    shutil.copytree(source, folder)
    before = files(folder)
    args = ("fab", "check", ".", "fab")
    text = run(exe, folder, *args, status=5)
    print(source.name, text)
    data = json.loads(run(exe, folder, *args, "--json", status=5))
    assert not data["ok"] and any(p["check"] == "layer_empty" for p in data["problems"]), data
    assert layer in text and any(layer in row["file"] for row in data["files"]), text
    assert before == files(folder), "project or fabrication files changed"


def house(exe, project, folder, bad):
    shutil.copytree(project.parent, folder, ignore=shutil.ignore_patterns(".git", ".kelvin", ".claude", "fab"))
    board = folder / project.with_suffix(".kicad_pcb").name
    if bad:
        text, n = re.subn(r"(\(segment\s+\(start[^)]+\)\s+\(end[^)]+\)\s+\(width )[^)]+",
                          r"\g<1>0.02", board.read_text(encoding="utf-8"), count=1)
        assert n == 1
        board.write_text(text, encoding="utf-8")
    status = 5 if bad else 0
    run(exe, folder, "pcb", "fab", board.name, "--preset", "jlcpcb", "-o", "house", status=status)
    before = files(folder)
    report = json.loads(run(exe, folder, "fab", "check", ".", "house", "--json", status=status))
    assert report["ok"] == (not bad) and report["export_drc_run"], report
    assert report["zip_check"] == report["folder_check"] == "passed", report
    assert report["board_preflight"] == ("failed" if bad else "passed")
    if bad:
        assert any("Track width" in row["detail"] for row in report["problems"]), report
    with Session(folder, graded=True, executable=exe) as session:
        reply = session.call(path=project.name, code='return kelvin.fab.check({folder:"house",compact:true})')
        assert reply.has("ok: " + str(not bad).lower(), "zip_check: passed", "folder_check: passed"), reply.text
        assert ("Track width" in reply.text) == bad, reply.text
    assert before == files(folder)
    print("house CLI and MCP", report["board_preflight"], "matching archive, exit", status)
    if not bad:
        archive, = (folder / "house").glob("*.zip")
        archive.write_bytes(b"bad zip")
        damaged = files(folder)
        advice = run(exe, folder, "fab", "check", ".", "house", status=5)
        assert 'house: "jlcpcb"' in advice and "new folder" in advice and "zip_differs" in advice, advice
        assert damaged == files(folder)
        run(exe, folder, "pcb", "fab", board.name, "--preset", "jlcpcb", "-o", "rebuilt")
        fixed = json.loads(run(exe, folder, "fab", "check", ".", "rebuilt", "--json"))
        assert fixed["ok"] and fixed["zip_check"] == "passed" and archive.read_bytes() == b"bad zip"
        print("rebuilt JLCPCB archive passed, original preserved")


def measurements(exe, baseline, folder):
    for kind, network, expected in [
        ("low", "R1 in out 2k\nC1 out 0 200n", 1 / (2 * math.pi * 2000 * 200e-9)),
        ("band", "L1 in a 20m\nC1 a out 2u\nR1 out 0 20", 20 / (2 * math.pi * 0.02)),
    ]:
        circuit = folder / f"{kind}.cir"
        circuit.write_text(f"{kind}\nV1 in 0 AC 1\n{network}\n.ac dec 300 1 100k\n.end\n")
        args = ("sim", "netlist", circuit.name, "--signal", "V(out)")
        full = run(exe, folder, *args)
        if baseline:
            assert full == run(baseline, folder, *args), "default measurement changed"
        brief = run(exe, folder, *args, "--brief")
        print(kind, "full/brief bytes", len(full.encode()), len(brief.encode()), brief)
        match = re.search(r"falling ([\d.]+) Hz" if kind == "low" else r"width ([\d.]+) Hz", brief)
        assert match and math.isclose(float(match[1]), expected, rel_tol=0.003), (expected, brief)
        assert ("lower edge unresolved" in brief) == (kind == "low")
        assert len(brief) < len(full)


def evidence(session):
    one = session.call(code="return kelvin.inspect({samples:1})")
    job = snapshot(one)
    assert one.has("next_from: 1", "total: 13"), one.text
    ids = session.call(code="return JSON.stringify(kelvin.review({limit:20}).findings.map(f=>f.id))").value()
    assert len(set(ids)) == len(ids) == 13
    assert session.call(code="return kelvin.inspect({samples:0})").has("next_from: 0")
    cursor = 1
    while cursor < len(ids):
        page = session.call(code=f"const r=kelvin.review({{from:{cursor},limit:5}}); return JSON.stringify([r.findings.map(f=>f.id),r.next_from,r.left_undone])")
        found, offset, left = page.value()
        assert found == ids[cursor:cursor + 5], page.text
        cursor += len(found)
        assert offset == (cursor if cursor < len(ids) else None) and left == len(ids) - cursor
    for n in [0, 65]:
        assert session.call(code=f"return kelvin.review({{limit:{n}}})").error
    order = [12, 1, 0]
    paths = [f"/review/findings/{i}/id" for i in order]
    separate = [session.call(job=job, select=path) for path in paths]
    batch = session.call(job=job, select=paths)
    assert batch.value() == [ids[i] for i in order]
    assert batch.bytes < sum(r.bytes for r in separate)
    print("finding IDs, separate and combined bytes", sum(r.bytes for r in separate), batch.bytes)
    all_ids = session.call(job=job, select="/review/findings/*/id")
    assert all_ids.value() == ids
    paths = [f"/review/findings/{i}/id" for i in range(len(ids))]
    batches = [session.call(job=job, select=paths[i:i + 8]) for i in range(0, len(paths), 8)]
    assert [item for reply in batches for item in reply.value()] == ids
    assert all_ids.bytes < sum(reply.bytes for reply in batches)
    print("all finding IDs, batches and column bytes", sum(reply.bytes for reply in batches), all_ids.bytes)
    rows = session.call(job=job, select="/review/findings").value()
    pair = session.call(job=job, select=["/review/findings/*/id", "/review/findings/*/what"])
    assert pair.value() == [ids, [row["what"] for row in rows]]
    bad = session.call(job=job, select=["/review/finding", "/review/findings/*/typo", "/drc/zzz"])
    assert bad.error and all(f"select[{i}]" in bad.text for i in range(3)) and "/review/findings/0/typo" in bad.text, bad.text
    miss = session.call(job=job, select="/review/findings/0/where")
    assert miss.error and "/review/findings/0:" in miss.text and "at_mm" in miss.text, miss.text


def scoped_inspections(session, full):
    original = snapshot(full)
    paths = ["/drc/clearance", "/erc", "/review/findings"]
    for check, path in zip(("drc", "erc", "review"), paths):
        reply = session.call(code=f'return kelvin.inspect({{checks:["{check}"]}})')
        scoped = snapshot(reply)
        assert reply.bytes < full.bytes and "summary_cut" not in reply.text, reply.text
        rows = session.call(job=scoped, select=path).value()
        assert rows == session.call(job=original, select=path).value(), check
        omitted = "/review" if check == "drc" else "/drc"
        assert session.call(job=scoped, select=omitted).error, check
        assert omitted + "/" not in reply.text, reply.text
        if check == "drc":
            assert len(rows) == 12
            assert [54.894, 144.945] in [row["at"] for row in rows]
            ignored = session.call(job=scoped, select="/ignored_rules/drc").value()
            assert ignored and reply.has(f"ignored_rules: {len(ignored)}"), reply.text
        print(check, "bytes", reply.bytes, "full", full.bytes, "seconds", round(reply.seconds, 3))


def review(exe, source, folder, before_fix):
    shutil.copytree(source.parent, folder)
    before = files(folder)
    with Session(folder, graded=True, executable=exe) as session:
        pair = session.call(path=source.name, code="return {i:kelvin.inspect(),r:kelvin.rules()}")
        assert not pair.error, pair.text[:500]
        print("combined inspection and rules", pair.bytes)
        if not before_fix:
            part = session.call(job=snapshot(pair), select="/i/details/summary/board/parts")
            assert int(part.value()) > 0, part.text
            evidence(session)
        string = session.call(code="return JSON.stringify(kelvin.inspect()).slice(0,9000)")
        print("string hint", [line for line in string.text.splitlines() if line.startswith("hint:")])
        if not before_fix:
            assert "without JSON.stringify" in string.text
        for refill in ([False] if before_fix else [False, True]):
            code = "return kelvin.inspect(" + ("{refill:true}" if refill else "") + ")"
            reply = session.call(code=code)
            job = snapshot(reply)
            drc = reply.text.partition("  erc:")[0]
            print("refill", refill, "bytes", reply.bytes, "rules", re.findall(r"rule: ([a-z_]+)", drc))
            assert ("rule: clearance" in drc) != refill, drc
            if not refill and not before_fix:
                scoped_inspections(session, reply)
            if refill:
                assert reply.has("zones: refilled", "unconnected: 9"), drc
                fill = session.call(job=job, select="/zone_fill").value()
                assert fill["complete"] and fill["zones"] > 0 and not fill["refused"], fill
                first = session.call(job=job, select="/review/findings/0").value()
                assert first["id"] and first["what"], first
                again = session.call(code="return kelvin.inspect()")
                assert "rule: clearance" in again.text.partition("  erc:")[0]
    assert before == files(folder), "review changed design"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("exe", "video", "front", "back"):
        parser.add_argument(arg, type=Path)
    parser.add_argument("--house-project", type=Path)
    parser.add_argument("--baseline", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        os.environ.update({key: tmp for key in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA",
                                                "XDG_CONFIG_HOME", "KELVIN_CONFIG_HOME", "KELVIN_KICAD_CONFIG")})
        os.environ["KELVIN_OFFLINE"] = "1"
        exe = args.exe.resolve()
        old = args.baseline.resolve() if args.baseline else None
        measurements(exe, old, root)
        fabrication(exe, args.front, root / "pic", "F_Silkscreen.gto")
        fabrication(exe, args.back, root / "video", "B_Silkscreen.gbo")
        if args.house_project:
            for bad in [False, True]:
                house(exe, args.house_project, root / f"house-{bad}", bad)
        if old:
            review(old, args.video, root / "prior", True)
        review(exe, args.video, root / "current", False)
