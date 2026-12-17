"""Copy a KiCad demo and remove every track, arc and via, like the benchmark route family.

python3 -I strip.py DEMO_FOLDER BOARD_STEM DEST
"""
import json
import os
from pathlib import Path
import re
import shutil
import sys

source = Path(os.environ.get("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos"))) / sys.argv[1]
stem, dest = sys.argv[2], Path(sys.argv[3])
shutil.copytree(source, dest, ignore=shutil.ignore_patterns("*-backups", "*.kicad_prl", "fp-info-cache"))
for path in [dest, *dest.rglob("*")]:
    path.chmod(path.stat().st_mode | 0o200)
board = dest / (stem + ".kicad_pcb")
text = board.read_text(encoding="utf-8")
out, i, removed, length = [], 0, {"segment": 0, "arc": 0, "via": 0}, 0.0
while True:
    m = re.compile(r"\n\t\((segment|arc|via)\s").search(text, i)
    if not m:
        out.append(text[i:])
        break
    out.append(text[i:m.start()])
    depth, j = 0, m.start() + 2
    while True:
        c = text[j]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                break
        elif c == '"':
            j += 1
            while text[j] != '"':
                j += 2 if text[j] == "\\" else 1
        j += 1
    item = text[m.start():j + 1]
    removed[m.group(1)] += 1
    if m.group(1) == "segment":
        s = [float(v) for v in re.search(r"\(start ([-\d.]+) ([-\d.]+)\)", item).groups()]
        e = [float(v) for v in re.search(r"\(end ([-\d.]+) ([-\d.]+)\)", item).groups()]
        length += ((s[0] - e[0]) ** 2 + (s[1] - e[1]) ** 2) ** 0.5
    i = j + 1
board.write_text("".join(out), encoding="utf-8")
(dest / "original.json").write_text(json.dumps(dict(removed=removed, track_mm=round(length, 1))))
print(json.dumps(dict(removed=removed, track_mm=round(length, 1))))
