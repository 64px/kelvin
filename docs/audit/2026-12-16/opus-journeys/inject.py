"""Copy a KiCad demo to a scratch folder and inject review faults like xtask/src/bench_agent/review.rs.

python3 -I inject.py DEMO_FOLDER BOARD_STEM DEST

Deterministic: it takes the first qualifying item of each kind. Writes DEST/wanted.json.
Only the copy in DEST is changed.
"""
import json
import os
import math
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


def blocks(head):
    out, i = [], 0
    while True:
        i = text.find("(" + head, i)
        if i < 0:
            return out
        if not text[i + 1 + len(head)].isspace():
            i += 1
            continue
        depth, j = 0, i
        while True:
            if text[j] == "(":
                depth += 1
            elif text[j] == ")":
                depth -= 1
                if depth == 0:
                    break
            elif text[j] == '"':
                j += 1
                while text[j] != '"':
                    j += 2 if text[j] == "\\" else 1
            j += 1
        out.append((i, j + 1))
        i = j + 1


def num(pattern, s):
    m = re.search(pattern, s)
    return [float(v) for v in m.groups()] if m else None


wanted, edits = [], []
segments = [(a, b, text[a:b]) for a, b in blocks("segment")]
named = [(a, b, s) for a, b, s in segments if re.search(r'\(net "[^"]+"\)', s) and "(width" in s]
a, b, s = named[len(named) // 3]
start, end = num(r"\(start ([-\d.]+) ([-\d.]+)\)", s), num(r"\(end ([-\d.]+) ([-\d.]+)\)", s)
net = re.search(r'\(net "([^"]+)"\)', s).group(1)
edits.append((a, b, re.sub(r"\(width [\d.]+\)", "(width 0.05)", s)))
wanted.append(dict(kind="narrow_track", nets=[net], at=[(start[0] + end[0]) / 2, (start[1] + end[1]) / 2]))

for fa, fb in blocks("footprint"):
    f = text[fa:fb]
    ref = re.search(r'\(property "Reference" "([^"]+)"', f)
    val = re.search(r'\(property "Value" "([^"]+)"', f)
    nets = re.findall(r'\(net "([^"]+)"\)', f)
    if ref and ref.group(1).startswith("C") and val and re.match(r"(100n|0\.1u)", val.group(1)) and len(nets) == 2 and any("GND" in n.upper() for n in nets):
        at = num(r"\(at ([-\d.]+) ([-\d.]+)", f)
        edits.append((fa, fb, ""))
        wanted.append(dict(kind="missing_decap", refs=[ref.group(1)], nets=[n for n in nets if "GND" not in n.upper()], at=at))
        break

long = [(x, y, z) for x, y, z in named if math.dist(num(r"\(start ([-\d.]+) ([-\d.]+)\)", z), num(r"\(end ([-\d.]+) ([-\d.]+)\)", z)) >= 4]
beside = long[len(long) // 2][2]
other = next(z for _, _, z in long if re.search(r'\(net "([^"]+)"\)', z).group(1) != re.search(r'\(net "([^"]+)"\)', beside).group(1))
p, q = num(r"\(start ([-\d.]+) ([-\d.]+)\)", beside), num(r"\(end ([-\d.]+) ([-\d.]+)\)", beside)
w = num(r"\(width ([\d.]+)\)", beside)[0]
length = math.dist(p, q)
off = w + 0.05
dx, dy = -(q[1] - p[1]) / length * off, (q[0] - p[0]) / length * off
tx, ty = (q[0] - p[0]) / length, (q[1] - p[1]) / length
layer = re.search(r'\(layer "([^"]+)"\)', beside).group(1)
intruder = re.search(r'\(net "[^"]+"\)', other).group(0)
segment = f'(segment (start {p[0] + tx + dx:.4f} {p[1] + ty + dy:.4f}) (end {q[0] - tx + dx:.4f} {q[1] - ty + dy:.4f}) (width {w}) (layer "{layer}") {intruder} (uuid "0b7c2a1e-1111-4222-8333-444455556666"))'
wanted.append(dict(kind="close_track", nets=[re.search(r'\(net "([^"]+)"\)', other).group(1), re.search(r'\(net "([^"]+)"\)', beside).group(1)],
                   at=[(p[0] + q[0]) / 2 + dx, (p[1] + q[1]) / 2 + dy]))

vias = [(x, y, text[x:y]) for x, y in blocks("via")]
if vias:
    va, vb, v = vias[len(vias) // 2]
    edits.append((va, vb, re.sub(r"\(drill [\d.]+\)", "(drill 0.1)", v)))
    wanted.append(dict(kind="small_drill", nets=[re.search(r'\(net "([^"]+)"\)', v).group(1)], at=num(r"\(at ([-\d.]+) ([-\d.]+)", v)))

for start_, stop_, new in sorted(edits, reverse=True):
    text = text[:start_] + new + text[stop_:]
cut = text.rstrip().rfind(")")
text = text[:cut] + "\t" + segment + "\n" + text[cut:]
board.write_text(text, encoding="utf-8")
(dest / "wanted.json").write_text(json.dumps(wanted, indent=1))
print(json.dumps(wanted))
