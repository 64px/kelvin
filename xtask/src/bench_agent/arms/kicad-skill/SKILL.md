---
name: kicad
description: KiCad 10 without its GUI, through kicad-cli and KiCad's Python (kipython, with the pcbnew module), for agents that must design, route, review or change KiCad projects by editing files and running commands. Use it whenever the tools on PATH are kicad-cli and kipython and no board editor is open.
---

# KiCad 10 from the shell

You work inside one project folder. Files keep their names (`<name>.kicad_pro`, `<name>.kicad_sch`, `<name>.kicad_pcb`): save in place, never rename, and never write a generated file (netlists, reports, Gerbers) by hand as if it were a design file. Your instructions name the stock folder (`symbols/`, `footprints/`, `template/`); do not guess it from `sys.prefix`, which in the macOS bundle points inside the Python framework.

## Set up a project

Copy the template project file and the library files you will use into the project, then write project tables pointing at the copies. Stock nicknames also resolve through the global tables, so a project without tables still finds stock parts; the project tables pin the local copies. For a private KiCad config (never the user's), copy `template/sym-lib-table` and `template/fp-lib-table` into `$KICAD_CONFIG_HOME/10.0/` and export `KICAD_CONFIG_HOME`.

```python
import os, shutil
STOCK = os.environ.get("KICAD_STOCK_DIR") or "<stock folder from your instructions>"
NAME = "design1"
os.makedirs("symbols", exist_ok=True); os.makedirs("footprints", exist_ok=True)
shutil.copy(os.path.join(STOCK, "template", "kicad.kicad_pro"), NAME + ".kicad_pro")
for lib in ["Device", "Connector_Generic"]:
    shutil.copy(os.path.join(STOCK, "symbols", lib + ".kicad_sym"), "symbols/" + lib + ".kicad_sym")
for lib in ["Resistor_SMD", "LED_SMD", "Connector_PinHeader_2.54mm"]:
    shutil.copytree(os.path.join(STOCK, "footprints", lib + ".pretty"), "footprints/" + lib + ".pretty", dirs_exist_ok=True)
open("sym-lib-table", "w").write('(sym_lib_table\n\t(version 7)\n\t(lib (name "Device")(type "KiCad")(uri "${KIPRJMOD}/symbols/Device.kicad_sym")(descr ""))\n\t(lib (name "Connector_Generic")(type "KiCad")(uri "${KIPRJMOD}/symbols/Connector_Generic.kicad_sym")(descr ""))\n)\n')
open("fp-lib-table", "w").write('(fp_lib_table\n\t(version 7)\n\t(lib (name "Resistor_SMD")(type "KiCad")(uri "${KIPRJMOD}/footprints/Resistor_SMD.pretty")(descr "")(options ""))\n\t(lib (name "LED_SMD")(type "KiCad")(uri "${KIPRJMOD}/footprints/LED_SMD.pretty")(descr "")(options ""))\n\t(lib (name "Connector_PinHeader_2.54mm")(type "KiCad")(uri "${KIPRJMOD}/footprints/Connector_PinHeader_2.54mm.pretty")(descr "")(options ""))\n)\n')
```

## Read a symbol's pins before you place it

Library pins span lines: `(pin passive line`, `(at x y rot)`, `(name "...")`, `(number "...")`. List them over the whole symbol stanza:

```python
import re
pin_re = re.compile(r'\(pin\s+\w+\s+\w+\s*\(at\s+([-\d.]+)\s+([-\d.]+)\s+\d+\)\s*\(length\s+[-\d.]+\)\s*\(name\s+"([^"]*)".*?\(number\s+"([^"]*)"', re.S)
def stanza(text, start):
    depth = 0
    for j in range(start, len(text)):
        if text[j] == '(': depth += 1
        elif text[j] == ')':
            depth -= 1
            if depth == 0: return text[start:j + 1]
    raise ValueError("unbalanced stanza")
def pins_of(libfile, name):
    text = open(os.path.join(STOCK, "symbols", libfile + ".kicad_sym")).read()
    block = stanza(text, text.index(f'(symbol "{name}"'))
    return [(num, nm, float(x), float(y)) for x, y, nm, num in pin_re.findall(block)]
# pins_of("Device", "R") -> [('1', '', 0.0, 3.81), ('2', '', 0.0, -3.81)]
```

Never guess pin numbers: schematic wires and board pads both key on them, and pad numbers must exist in the footprint.

## A schematic KiCad 10 opens

The smallest opening schematic is the header, an empty `(lib_symbols)`, and the sheet tail. Keep the version stamps exactly as KiCad 10 writes them; older files upgrade on save, unknown versions are rejected.

```scheme
(kicad_sch (version 20250114) (generator "eeschema") (generator_version "9.0") (uuid "11111111-2222-4333-8444-555555555555") (paper "A4")
	(title_block (title "mini")) (lib_symbols) (sheet_instances (path "/" (page "1"))) (embedded_fonts no))
```

Fill `(lib_symbols)` with copies of the library symbols you place, renamed to `Lib:Name` (the whole stanza, units included), then place instances. A placed pin's connection point is `(sx + dx, sy - dy)`: library y is up, schematic y is down, so the y offset flips. Place symbols on the 1.27 mm grid; put a label exactly on the point, or a wire between points:

```python
import uuid
SHEET = str(uuid.uuid4())
def lib_block(libfile, name, lib):
    text = open(os.path.join(STOCK, "symbols", libfile + ".kicad_sym")).read()
    return stanza(text, text.index(f'(symbol "{name}"')).replace(f'(symbol "{name}"', f'(symbol "{lib}:{name}"', 1)
def prop(name, value, x, y, size="1.27 1.27", hide=False):
    h = "\n\t\t\t\t(hide yes)" if hide else ""
    return f'\t\t(property "{name}" "{value}"\n\t\t\t(at {x} {y} 0)\n\t\t\t(effects\n\t\t\t\t(font\n\t\t\t\t\t(size {size})\n\t\t\t\t){h}\n\t\t\t)\n\t\t)\n'
def instance(lib_id, ref, value, footprint, x, y, pins):
    fmt = lambda v: "%g" % v
    x, y = float(x), float(y)
    out = [f'\t(symbol\n\t\t(lib_id "{lib_id}")\n\t\t(at {fmt(x)} {fmt(y)} 0)\n\t\t(unit 1)\n\t\t(exclude_from_sim no)\n\t\t(in_bom yes)\n\t\t(on_board yes)\n\t\t(dnp no)\n\t\t(uuid "{uuid.uuid4()}")\n']
    for nm_, val, dy, sz, hd in [("Reference", ref, -2.54, "1.27 1.27", False), ("Value", value, 2.54, "1.27 1.27", False), ("Footprint", footprint, 0, "0.762 0.762", True), ("Datasheet", "", 0, "1.524 1.524", True), ("Description", "", 0, "1.27 1.27", True)]:
        out.append(prop(nm_, val, fmt(x), fmt(y + dy), sz, hide=hd))
    for p in pins: out.append(f'\t\t(pin "{p}"\n\t\t\t(uuid "{uuid.uuid4()}")\n\t\t)\n')
    out.append(f'\t\t(instances\n\t\t\t(project "{NAME}"\n\t\t\t\t(path "/{SHEET}"\n\t\t\t\t\t(reference "{ref}")\n\t\t\t\t\t(unit 1)\n\t\t\t\t)\n\t\t\t)\n\t\t)\n\t)\n')
    return "".join(out)
def label(net, x, y):
    return f'\t(label "{net}"\n\t\t(at {x} {y} 0)\n\t\t(effects\n\t\t\t(font\n\t\t\t\t(size 1.27 1.27)\n\t\t\t)\n\t\t\t(justify left bottom)\n\t\t)\n\t\t(uuid "{uuid.uuid4()}")\n\t)\n'
def wire(points):
    pts = " ".join(f"(xy {x} {y})" for x, y in points)
    return f'\t(wire\n\t\t(pts\n\t\t\t{pts}\n\t\t)\n\t\t(stroke\n\t\t\t(width 0)\n\t\t\t(type solid)\n\t\t)\n\t\t(uuid "{uuid.uuid4()}")\n\t)\n'
```

Worked example — connector, resistor, LED in series (comments show the `(sx + dx, sy - dy)` arithmetic):

```python
parts = [instance("Connector_Generic:Conn_01x02", "J1", "Conn_01x02", "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical", "50.8", "50.8", ["1", "2"]),
    instance("Device:R", "R1", "220", "Resistor_SMD:R_0603_1608Metric", "76.2", "50.8", ["1", "2"]), instance("Device:LED", "D1", "LED", "LED_SMD:LED_0603_1608Metric", "101.6", "50.8", ["1", "2"])]
links = [label("VCC", "45.72", "50.8"), label("GND", "45.72", "53.34"),  # J1.1 (-5.08,0), J1.2 (-5.08,-2.54 flips)
    label("VCC", "76.2", "46.99"), label("MID", "76.2", "54.61"),        # R1.1 (0,3.81 flips), R1.2 (0,-3.81)
    label("GND", "97.79", "50.8"), label("MID", "105.41", "50.8")]       # D1.1 K (-3.81,0), D1.2 A (3.81,0)
sch = '(kicad_sch\n\t(version 20250114)\n\t(generator "eeschema")\n\t(generator_version "9.0")\n'
sch += f'\t(uuid "{SHEET}")\n\t(paper "A4")\n\t(title_block\n\t\t(title "{NAME}")\n\t)\n\t(lib_symbols\n'
for libfile, sym, lib in [("Connector_Generic", "Conn_01x02", "Connector_Generic"), ("Device", "R", "Device"), ("Device", "LED", "Device")]:
    sch += "\t\t" + lib_block(libfile, sym, lib).replace("\n", "\n\t\t") + "\n"
sch += "\t)\n" + "".join(parts) + "".join(links)
sch += '\t(sheet_instances\n\t\t(path "/"\n\t\t\t(page "1")\n\t\t)\n\t)\n\t(embedded_fonts no)\n)\n'
open(NAME + ".kicad_sch", "w").write(sch)
```

## A board KiCad 10 opens, built from the schematic

An empty board saved by `pcbnew` is a valid skeleton:

```python
import pcbnew
pcbnew.SaveBoard(NAME + ".kicad_pcb", pcbnew.BOARD())
board = pcbnew.LoadBoard(NAME + ".kicad_pcb")
FOOTPRINTS = os.path.join(STOCK, "footprints")
def nm(mm):
    return int(mm * 1e6)
def net(name):
    found = board.FindNet(name)
    if found is not None: return found
    board.Add(pcbnew.NETINFO_ITEM(board, name))
    return board.FindNet(name)

def load(lib, fpname, ref, value, x_mm, y_mm):
    fp = pcbnew.FootprintLoad(os.path.join(FOOTPRINTS, lib + ".pretty"), fpname)
    fp.SetFPIDAsString(f"{lib}:{fpname}"); fp.SetPath(pcbnew.KIID_PATH("/" + SHEET))
    fp.SetReference(ref); fp.SetValue(value)
    fp.SetPosition(pcbnew.VECTOR2I(nm(x_mm), nm(y_mm)))
    board.Add(fp)
    return fp
def assign(fp, mapping):
    for pad in fp.Pads():
        if pad.GetNumber() in mapping: pad.SetNet(net(mapping[pad.GetNumber()]))
def edge(x1, y1, x2, y2):
    seg = pcbnew.PCB_SHAPE(board, pcbnew.S_SEGMENT); seg.SetStart(pcbnew.VECTOR2I(nm(x1), nm(y1)))
    seg.SetEnd(pcbnew.VECTOR2I(nm(x2), nm(y2))); seg.SetLayer(pcbnew.Edge_Cuts); seg.SetWidth(nm(0.1))
    board.Add(seg)
def track(points, netname, layer):
    for (x1, y1), (x2, y2) in zip(points, points[1:]):
        t = pcbnew.PCB_TRACK(board); t.SetStart(pcbnew.VECTOR2I(nm(x1), nm(y1)))
        t.SetEnd(pcbnew.VECTOR2I(nm(x2), nm(y2))); t.SetWidth(nm(0.25)); t.SetLayer(layer); t.SetNet(net(netname))
        board.Add(t)
def via(x, y, netname):
    v = pcbnew.PCB_VIA(board); v.SetPosition(pcbnew.VECTOR2I(nm(x), nm(y)))
    v.SetWidth(nm(0.8)); v.SetDrill(nm(0.4)); v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu); v.SetNet(net(netname))
    board.Add(v)
```

Load footprints by `.pretty` folder path: a bare nickname finds no plugin outside KiCad's own Python console. Board net names for root-sheet labels carry the sheet prefix (`/VCC`, not `VCC`); parity compares them literally. Every track and via needs `SetNet` or it lands on net 0. Worked example, with a GND zone (note `NewOutline()` before appending points):

```python
j1 = load("Connector_PinHeader_2.54mm", "PinHeader_1x02_P2.54mm_Vertical", "J1", "Conn_01x02", 10, 10)
r1 = load("Resistor_SMD", "R_0603_1608Metric", "R1", "220", 22, 12)
d1 = load("LED_SMD", "LED_0603_1608Metric", "D1", "LED", 32, 12)
d1.SetOrientationDegrees(180)
assign(j1, {"1": "/VCC", "2": "/GND"})
assign(r1, {"1": "/VCC", "2": "/MID"})
assign(d1, {"1": "/GND", "2": "/MID"})
for a, b in [((0, 0), (40, 0)), ((40, 0), (40, 25)), ((40, 25), (0, 25)), ((0, 25), (0, 0))]:
    edge(*a, *b)
track([(10, 10), (21.175, 10), (21.175, 12)], "/VCC", pcbnew.F_Cu)
track([(22.825, 12), (31.2125, 12)], "/MID", pcbnew.F_Cu)
track([(32.7875, 12), (32.7875, 20)], "/GND", pcbnew.F_Cu)
via(32.7875, 20, "/GND")
track([(32.7875, 20), (10, 20)], "/GND", pcbnew.B_Cu)
via(10, 20, "/GND")
track([(10, 20), (10, 12.54)], "/GND", pcbnew.F_Cu)
zone = pcbnew.ZONE(board); zone.SetLayer(pcbnew.B_Cu); zone.SetNet(net("/GND"))
zone.SetLocalClearance(nm(0.2)); zone.SetMinThickness(nm(0.15))
outline = zone.Outline(); outline.NewOutline()
for x, y in [(2, 2), (38, 2), (38, 23), (2, 23)]: outline.Append(nm(x), nm(y))
board.Add(zone)
pcbnew.ZONE_FILLER(board).Fill([zone])
pcbnew.SaveBoard(NAME + ".kicad_pcb", board)
```

## Checking and exporting with kicad-cli

Run from the project folder. Check `kicad-cli <command> --help` for flag spellings on this install before scripting an export you have not run.

```sh
kicad-cli pcb drc --format json --severity-all --all-track-errors --schematic-parity --refill-zones --output drc.json design1.kicad_pcb
kicad-cli sch erc --format json --severity-all --output erc.json design1.kicad_sch
kicad-cli sch export netlist --format kicadsexpr --output netlist.txt design1.kicad_sch
kicad-cli pcb export gerbers --output fab/ design1.kicad_pcb
kicad-cli pcb export drill --output fab/ --format excellon design1.kicad_pcb
kicad-cli sch export bom --output bom.csv design1.kicad_sch
kicad-cli pcb export pos --format csv --units mm --output positions.csv design1.kicad_pcb
```

Fixes that recur: `pos` writes ASCII unless `--format csv` is given; parity `net_conflict` warnings mean the board net lacks the `/` sheet prefix; `lib_*` warnings mean the library tables do not resolve.

## The mistakes that cost the most

1. **Invented pin numbers, or endpoints with the wrong y sign.** Read pins from the library (above) and flip dy when you place the label or wire. A label 2×dy away from the pin connects nothing and ERC says so.
2. **Tracks and vias without `SetNet`.** They land on net 0: DRC then reports shorts to pad 1 of everything, or no connection at all.
3. **Moving what the job did not ask you to move.** Routing a board means tracks and vias only: footprints stay put, the schematic stays unchanged, file names stay the same.
4. **Not refilling zones, or not checking.** After any board edit, refill zones and run DRC and ERC; read the errors, not just the exit code. Watch units: design files carry millimetres, `pcbnew` Python carries integer nanometres — a factor of a million is a board-sized rectangle.
