"""Route a stripped demo, then retry only the failed nets under each router option set, undoing between tries.

python3 -I -B route_ladder.py KELVIN OUT_DIR [DEMO]

Answers one question: after a route with failures, would an engine-side strategy ladder find a fix that the
model now searches for one response at a time? Writes OUT_DIR/ladder.json with every reply in full.
Only OUT_DIR is written.
"""
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from harness import Log, Mcp, isolated_env

LADDER = [
    {"shove": True},
    {"plane_cost": False},
    {"shove": True, "plane_cost": False},
    {"preset": "thorough", "max_seconds": 120},
]
SUMMARY = "return {routed:r.routed, of:r.of, status:r.status}"


def drc(text):
    block = text.split("\nverify:", 1)[1] if "\nverify:" in text else ""
    errors = re.search(r"errors\[2\]: (\d+),(\d+)", block)
    worse = block.split("worse[", 1)[1].split("\n  erc:", 1)[0] if "worse[" in block else ""
    return dict(errors=[int(errors.group(1)), int(errors.group(2))] if errors else None,
                worse=re.findall(r"- more: (\d+)\n\s+rule: (\w+)\n\s+severity: (\w+)", worse))


def route_block(text):
    return text.split("autoroute:", 1)[1].split("\nchanges:", 1)[0] if "autoroute:" in text else ""


def outcome(text):
    found = lambda pattern: re.search(pattern, text, re.M)
    return dict(routed=found(r"^  routed: (\d+)") and int(found(r"^  routed: (\d+)").group(1)),
                of=found(r"^  of: (\d+)") and int(found(r"^  of: (\d+)").group(1)),
                failed_kinds=re.findall(r"^\s+kind: (\w+)", route_block(text), re.M),
                router_next=route_block(text).split("open_by:", 1)[1].split("untried:", 1)[0].strip() if "open_by:" in route_block(text) else None,
                hints=re.findall(r'^  "([^"]+)",', text.split("\nnext[", 1)[1], re.M) if "\nnext[" in text else [],
                board_opens=found(r"^  board_opens: (\d+)") and int(found(r"^  board_opens: (\d+)").group(1)),
                vias=found(r"^    vias: (\d+)") and int(found(r"^    vias: (\d+)").group(1)),
                length_mm=found(r"^  length_mm: ([\d.]+)") and float(found(r"^  length_mm: ([\d.]+)").group(1)),
                **drc(text))


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    demo = sys.argv[3] if len(sys.argv) > 3 else "pic_programmer"
    out.mkdir(parents=True, exist_ok=True)
    (out / "work").mkdir(exist_ok=True)
    env = isolated_env(out)
    stripped = subprocess.run([sys.executable, "-I", "-B", str(HERE / "strip.py"), demo, demo, str(out / "work" / demo)], capture_output=True, text=True, env=env)
    stripped.check_returncode()
    log = Log("ladder")
    rows = []
    with Mcp(exe, out / "work", env, log) as s:
        first = s.call("do", path=f"{demo}/{demo}.kicad_pro", wait=300, limit=300,
                       code="const r=kelvin.apply('board.autoroute',{max_seconds:240,retry:true}); " + SUMMARY)
        if first.error or outcome(first.text)["of"] is None or outcome(first.text)["errors"] is None:
            raise RuntimeError(first.text[:750])
        nets = sorted(set(re.findall(r'^\s+net: "?([^"\n]+?)"?$', route_block(first.text), re.M)))
        rows.append(dict(options="board, max_seconds 240, retry", seconds=first.seconds, nets=nets, **outcome(first.text), reply=first.text))
        for options in LADDER if nets else []:
            args = dict(scope="nets", nets=nets, max_seconds=60) | options
            tried = s.call("do", wait=300, limit=300, code=f"const r=kelvin.apply('board.autoroute',{json.dumps(args)}); " + SUMMARY)
            if tried.error or outcome(tried.text)["of"] is None:
                raise RuntimeError(tried.text[:750])
            changed = "applied: true" in tried.text.splitlines()
            rows.append(dict(options=options, seconds=tried.seconds, changed=changed, **outcome(tried.text), reply=tried.text))
            if changed:
                undone = s.call("do", undo="undo")
                if undone.error:
                    raise RuntimeError(undone.text[:750])
    report = dict(binary=str(exe), stripped=stripped.stdout.strip(), failed_nets=nets, rows=rows)
    (out / "ladder.json").write_text(json.dumps(report, indent=1, ensure_ascii=False))
    for row in rows:
        print(json.dumps({k: v for k, v in row.items() if k != "reply"}))


if __name__ == "__main__":
    main()
