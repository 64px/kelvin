"""Exercise MCP edit receipts and Git effects on disposable project copies."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent / "opus-journeys"))
from findings import Log, Mcp, copy_demo, fresh, title_block, undo_after_noop


def git_effects(exe, out):
    root, env, log = fresh(out, "git_effects")
    project = root / "work" / "pic_programmer"
    copy_demo("pic_programmer", project)
    name = "pic_programmer.kicad_pcb"
    with Mcp(exe, root / "work", env, log, flags=["--level", "all"]) as s:
        first = s.call("do", path="pic_programmer/pic_programmer.kicad_pro", plan=[
            {"command":"vcs.init"}, {"command":"vcs.commit", "args":{"message":"baseline"}}])
        assert "Pass paths" in first.text, first.text
        read = s.call("do", plan=[{"command":"vcs.status"}])
        assert name in read.text and "files_written" not in read.text and "may_have_changed" not in read.text, read.text
        commit = s.call("do", plan=[{"command":"vcs.commit", "args":{
            "message":"baseline", "paths":[name], "author_name":"Offline test", "author_email":"fixture@example.invalid"}}])
        assert not commit.error and "head:" in commit.text, commit.text
        files = subprocess.check_output(["git","ls-tree","-r","--name-only","HEAD"], cwd=project, env=env, text=True)
        assert files.splitlines() == [name], files
        print("Git status listed the project. The first commit contains only the chosen file.")


def main(exe, out):
    root, env, log = fresh(out, "access")
    with Mcp(exe, root / "work", env, log) as s:
        assert "Initial level: project." in s.instructions, s.instructions
        print("Default access level visible")
    calls, _, _ = title_block(exe, out)
    edit, after = calls.rows[-2:]
    assert not edit["error"] and not after["error"]
    assert 'SERIAL PIC PROGRAMMER' in edit["text"] and "revision: E" in after["text"] and "SERIAL PIC PROGRAMMER" not in after["text"]
    print("Title removal reported and revision verified")
    calls, _, _ = undo_after_noop(exe, out)
    initial, retry, undo = calls.rows[-3:]
    assert not any(row["error"] for row in (initial, retry, undo))
    assert "changes: none" in retry["text"] and "earlier step" in retry["text"] and "Agent script" in retry["text"], retry["text"]
    assert "removed: 113" in undo["text"] and "Undo Agent script" in undo["text"], undo["text"]
    print("Retry warns that Undo targets the preceding 113-item edit")
    git_effects(exe, out)


if __name__ == "__main__":
    with TemporaryDirectory() as folder:
        main(Path(sys.argv[1]).resolve(), Path(folder))
