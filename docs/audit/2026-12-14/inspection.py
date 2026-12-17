"""Exercise review and result selection through a local MCP session on copies."""
import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from finish import files
from workflows import Session


def snapshot(reply):
    match = re.search(r"^result_id: (r[0-9]+)$", reply.text, re.M)
    if reply.error or not match:
        raise AssertionError(reply.text[:1000])
    return match[1]


def review(exe, project, folder):
    shutil.copytree(project.parent, folder)
    before = files(folder)
    with Session(folder, graded=True, executable=exe) as session:
        first = session.call(path=project.name, code="return kelvin.inspect()")
        job = snapshot(first)
        assert first.has("input: live", "parity: compared", "tracks: all", "zones: as_filled"), first.text
        for section in ("drc", "erc", "review"):
            assert re.search(rf"^  {section}:$", first.text, re.M), first.text
        assert not first.images and "summary_cut" not in first.text, first.text
        rules = re.findall(r"^ +rule: ([a-z_0-9]+)$", first.text.partition("  erc:")[0], re.M)
        path = "/drc/" + rules[0] + "/0" if rules else "/summary/board/parts"
        page = session.call(job=job, select=path)
        assert page.has(f"result_id: {job}", f"select: {path}"), page.text
        if rules:
            assert page.value()["rule"] == rules[0], page.text
        else:
            assert int(page.value()) > 0
        assert session.call(job=job, select="/missing").error
        print(project.name, "review bytes", first.bytes, path, "bytes", page.bytes)
        read = session.call(code='return kelvin.query("items",{kind:"gr_text"}).document')
        assert read.has("result: " + project.with_suffix(".kicad_pcb").name), read.text
        custom = session.call(code="""const parts=kelvin.footprints();
            return kelvin.brief(parts.length, {parts, other:"unrelated".repeat(4000)})""")
        selected = session.call(job=snapshot(custom), select="/parts/0")
        assert selected.bytes < 6000 and "unrelated" not in selected.text and selected.value()["reference"], selected.text[:500]
        if project.stem == "multichannel_mixer":
            assert session.call(code='return kelvin.properties("C1").Reference').has("result: C1")
    assert before == files(folder), "review changed project files"


def fabrication(exe, project, folder, compact):
    shutil.copytree(project.parent, folder)
    before = files(folder)
    options = '{folder:"fab",compact:true}' if compact else '{folder:"fab"}'
    with Session(folder, graded=True, executable=exe) as session:
        reply = session.call(path=project.name, code=f"return kelvin.fab.check({options})")
        assert not reply.error and reply.has("ok: false", "folder_check: failed"), reply.text[:1000]
        assert "layer_empty" in reply.text and "B_Silkscreen.gbo" in reply.text, reply.text[:1000]
        if compact:
            assert "files[1]" in reply.text and "other_files:" in reply.text
        print(project.name, "compact", compact, "bytes", reply.bytes)
    assert before == files(folder), "inspection changed package or project files"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("projects", nargs="+", type=Path)
    parser.add_argument("--damaged-video", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        os.environ.update({k: tmp for k in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA",
                                             "XDG_CONFIG_HOME", "KELVIN_CONFIG_HOME", "KELVIN_KICAD_CONFIG")})
        os.environ["KELVIN_OFFLINE"] = "1"
        exe = args.exe.resolve()
        guide = subprocess.check_output([exe, "ax", "setup", "--print", "--json"], cwd=root, encoding="utf-8")
        print("entry bytes", len(json.loads(guide)["skill"].encode()))
        for index, project in enumerate(args.projects):
            review(exe, project, root / str(index))
        if args.damaged_video:
            for compact in (False, True):
                fabrication(exe, args.damaged_video, root / f"fab-{compact}", compact)
