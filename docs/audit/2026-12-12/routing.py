"""Measure the three routing cases in routing.md on disposable boards."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
driver = here.parents[2] / "tools/ax/mcp_session.py"


def run(*command):
    result = subprocess.run(command, cwd=tmp, capture_output=True, text=True, timeout=90)
    if result.returncode or " ERROR" in result.stdout:
        raise RuntimeError(result.stdout + result.stderr)
    return result.stdout


def copy_board(name):
    board = Path(tempfile.mkdtemp(dir=tmp)) / "test.kicad_pcb"
    shutil.copyfile(here / "layout" / f"{name}.kicad_pcb", board)
    return board


def drag(name, ids, positions, mode="walkaround"):
    board = copy_board(name)
    calls = []

    def add(tool, **args):
        calls.append(dict(name=tool, label=tool, arguments=args))

    at = [[round(x * 1_000_000), 20_000_000] for x in positions]
    add("open", path=str(board))
    items = [f"dddddddd-0000-4000-8000-{i:012}" for i in ids]
    add("route_drag", items=items, at=at[0], mode=mode)
    for point in at[1:]:
        add("route_move", at=point)
    add("route_drag_fix", at=at[-1])
    add("save")
    script = board.parent / "calls.json"
    script.write_text(json.dumps(calls))
    run(sys.executable, driver, "--kelvin", binary, "--calls", script, "--flag=--full-tools", "--show")
    return " ".join(board.read_text().split())


def measure():
    for sample in (15.1, 16, 17, 17.4, 17.5, 17.6):
        data = drag("end", [5], [15, sample, 18])
        endpoints = re.findall(r"\(segment \(start 10 20\) \(end ([\d.]+) 20\)", data)
        if len(endpoints) != 1:
            raise ValueError("Track topology changed. Inspect the new segments.")
        print(f"Cursor through {sample} to 18 mm, saved endpoint {endpoints[0]} mm")
    for mode in ("walkaround", "shove", "mark_obstacles"):
        for ids in ([2], [2, 3], [3, 2]):
            data = drag("vias", ids, [20, 22], mode)
            vias = re.findall(r"\(via \(at ([\d.]+) ([\d.]+)\)", data)
            by_y = {float(y): float(x) for x, y in vias}
            print(mode, ids, "saved X at Y 18, 20, 22 mm", [by_y[y] for y in (18, 20, 22)])
    for name in ("direct", "detour", "far"):
        board = copy_board(name)
        drc, review = [json.loads(run(binary, "ax", task, "--project", board, "--json"))
                       for task in ("check", "review")]
        row = next(c for c in review["checks"] if c["check"] == "decoupling")
        print(name, "DRC errors", drc["errors"], "warnings", drc["warnings"],
              "pins checked", row["looked_at"], "decoupling findings", row["found"],
              "review warnings", review["warnings"], "advisories", review["advisories"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kelvin", type=Path, required=True)
    binary = parser.parse_args().kelvin.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="kelvin-routing-") as tmp:
        os.environ.update(KELVIN_OFFLINE="1", HOME=tmp, XDG_CONFIG_HOME=tmp, KELVIN_CONFIG_HOME=tmp,
                          USERPROFILE=tmp, APPDATA=tmp, LOCALAPPDATA=tmp, KELVIN_KICAD_CONFIG=tmp)
        measure()
