"""Inject five independent faults into a copy of pic_programmer.kicad_pcb by text edits, so the damage does not depend on Kelvin.

F1 open: delete one signal segment. F2 overlap: move R2 onto R1. F3 narrow: one signal segment at 0.15 mm (board minimum 0.25).
F4 parity: board value of C2 differs from the schematic. F5 short: a copy of a signal segment relabelled to another net.
Returns a manifest of what changed, for the grader.
"""
import re
from pathlib import Path

SEG = re.compile(r"\t\(segment\n(?:\t\t.*\n)*?\t\)\n")


def inject(pcb: Path):
    text = pcb.read_text()
    segs = list(SEG.finditer(text))
    signal = [m for m in segs if not re.search(r'\(net "(GND|VCC|VPP|/pic_sockets/VCC_PIC|.*VPP.*)"\)', m.group(0))]
    net = lambda m: re.search(r'\(net "([^"]*)"\)', m.group(0)).group(1)
    opened, narrowed, copied = signal[40], signal[80], signal[120]
    other = next(net(m) for m in signal if net(m) not in (net(copied), net(opened), net(narrowed)))
    manifest = dict(open_net=net(opened), narrow_net=net(narrowed), short_nets=[net(copied), other])
    narrow_block = re.sub(r"\(width [\d.]+\)", "(width 0.15)", narrowed.group(0))
    short_block = copied.group(0).replace(f'(net "{net(copied)}")', f'(net "{other}")')
    short_block = re.sub(r'\(uuid "[^"]+"\)', '(uuid "0badc0de-0000-4000-8000-000000000005")', short_block)
    edits = sorted([(opened.start(), opened.end(), ""), (narrowed.start(), narrowed.end(), narrow_block), (copied.end(), copied.end(), short_block)], reverse=True)
    for start, end, new in edits:
        text = text[:start] + new + text[end:]
    r1 = re.search(r'\(footprint "[^"]+"\n(?:\t\t.*\n)*?\t\t\(at ([\d.]+) ([\d.]+)[^)]*\)\n(?:\t\t.*\n)*?\t\t\(property "Reference" "R1"', text)
    x1, y1 = float(r1.group(1)), float(r1.group(2))
    r2 = re.search(r'(\(footprint "[^"]+"\n(?:\t\t.*\n)*?\t\t\(at )([\d.]+) ([\d.]+)([^)]*\)\n(?:\t\t.*\n)*?\t\t\(property "Reference" "R2")', text)
    manifest["r2_was"] = [float(r2.group(2)), float(r2.group(3))]
    manifest["r2_now"] = [x1 + 1.0, y1]
    text = text[:r2.start()] + r2.group(1) + f"{x1 + 1.0:g} {y1:g}" + r2.group(4) + text[r2.end():]
    c2 = re.search(r'(\(property "Reference" "C2"\n(?:\t\t\t.*\n)*?\t\t\)\n\t\t\(property "Value" ")([^"]*)(")', text)
    manifest["c2_value"] = [c2.group(2), "4.7uF"]
    text = text[:c2.start()] + c2.group(1) + "4.7uF" + c2.group(3) + text[c2.end():]
    pcb.write_text(text)
    return manifest
