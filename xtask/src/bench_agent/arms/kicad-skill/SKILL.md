---
name: kicad
description: KiCad 10 without its GUI, through kicad-cli and KiCad's Python (kipython, with the pcbnew module), for agents that must design, route, review or change KiCad projects by editing files and running commands. Use it whenever the tools on PATH are kicad-cli and kipython and no board editor is open.
---

# KiCad 10 from the shell

You work inside one project folder. The project files keep their names:
`<name>.kicad_pro`, `<name>.kicad_sch`, `<name>.kicad_pcb`. Save in place,
never rename them, and never write a generated file (netlists, reports,
Gerbers) by hand as if it were a design file.

Your tools on PATH are `kicad-cli` (DRC, ERC, exports) and `kipython`
(KiCad's own Python, with `pcbnew` for boards). Your instructions name the
folder with KiCad's stock libraries: symbols in `symbols/`, footprints in
`footprints/`, 3D models in `3dmodels/`, templates in `template/`.

## Where things are

- Stock symbols: one `<lib>.kicad_sym` file per library in `symbols/`.
- Stock footprints: one `<lib>.pretty/` folder per library, one
  `<name>.kicad_mod` file per footprint.
- Project library tables: `sym-lib-table` and `fp-lib-table` in the project
  folder. Without them KiCad treats every library reference as missing.
- Global library tables: in the stock `template/` folder
  (`sym-lib-table`, `fp-lib-table`). Copy the two lines you need from there
  into the project tables; do not point a project at the global tables only.

From Python, the stock folder is next to the interpreter:

```python
import os, sys
stock = os.path.join(sys.prefix, "share", "kicad")  # or SharedSupport on macOS bundles
```

## Read a symbol's pins before you place it

Never guess pin numbers or names. List them from the library text:

```python
import re
text = open("Device.kicad_sym").read()          # the symbol's library file
block = text.split('(symbol "R"', 1)[1]          # first symbol named R
pins = re.findall(r'\(pin\s+\w+\s+\w+\s+\d+\s+"([^"]+)"', block)
numbers = re.findall(r'\(number\s+"([^"]+)"', block)
for pin, number in zip(pins, numbers):
    print(number, pin)
```

Adjust the split to the symbol you want. `pin` lines give the pin name, the
`number` property inside the pin gives the number your schematic wires must
use. Check a footprint the same way: pads are `(pad "1" smd rect ...)` lines
in its `.kicad_mod` file, and pad numbers must exist in the symbol.

## Project files KiCad 10 opens

Start from a file KiCad 10 wrote — the stock `template/` project or a
project already in the folder — and keep its header lines (the
`(kicad_sch (version ...) (generator ...))` and
`(kicad_pcb (version ...) (generator ...))` stamps). KiCad upgrades older
files on save, and a header with a version KiCad 10 does not know is
rejected. Replace the title block and contents; keep the stamps.

Project library tables look like this (copy the stock originals and edit):

```scheme
(sym_lib_table
  (version 7)
  (lib (name "Device") (type "KiCad") (uri "${KIPRJMOD}/symbols/Device.kicad_sym") (descr ""))
)
(fp_lib_table
  (version 7)
  (lib (name "Resistor_SMD") (type "KiCad") (uri "${KIPRJMOD}/footprints/Resistor_SMD.pretty") (descr "") (options ""))
)
```

Use `${KIPRJMOD}` for folders inside the project. A library folder you copy
into the project must be listed here, with the uri spelled exactly as
KiCad's own tables spell it, or the references become warnings.

## Editing a board with pcbnew

Boards are S-expressions on disk and `pcbnew` objects in Python. Prefer
`pcbnew` for placement and routing; edit the text file only for things the
Python API does not reach, and re-run DRC after every change.

Positions and widths in the `pcbnew` Python API are integer nanometres:
100 mm is `100_000_000`. Helpers such as `pcbnew.ToMM` convert back.

```python
import pcbnew

board = pcbnew.LoadBoard("myboard.kicad_pcb")
for fp in board.GetFootprints():
    print(fp.GetReference(), fp.GetValue())
# place:  fp.SetPosition(pcbnew.VECTOR2I(int(50*1e6), int(30*1e6)))
# route:  track = pcbnew.PCB_TRACK(board)
#         track.SetStart(pcbnew.VECTOR2I(x1, y1)); track.SetEnd(pcbnew.VECTOR2I(x2, y2))
#         track.SetWidth(int(0.25*1e6)); track.SetLayer(pcbnew.F_Cu); board.Add(track)
pcbnew.SaveBoard("myboard.kicad_pcb", board)
```

Zones: create the zone, give it an outline polygon and a layer, add it to
the board, then refill before you check anything:

```python
zone = pcbnew.ZONE(board)
zone.SetLayer(pcbnew.F_Cu)
zone.SetClearance(int(0.2*1e6))
zone.SetMinThickness(int(0.15*1e6))
# outline: zone.Outline().Append(x, y) in nanometres, closed polygon
board.Add(zone)
pcbnew.ZONE_FILLER(board).Fill([zone])
```

Schematics have no `pcbnew` editor: edit the `.kicad_sch` text, keeping
every `(symbol ...)` block's pin instances consistent with the library
pin numbers you read above. If the structure is unfamiliar, copy a similar
symbol block from a working schematic in the project instead of inventing
one.

## Checking and exporting with kicad-cli

Run these from the project folder with the board and schematic names as
given. Check `kicad-cli <command> --help` for flag spellings on this
install before scripting an export.

```sh
kicad-cli pcb drc --format json --severity-all --all-track-errors myboard.kicad_pcb
kicad-cli sch erc --format json --severity-all myschematic.kicad_sch
kicad-cli sch export netlist --format kicadsexpr --output netlist.txt myschematic.kicad_sch
kicad-cli pcb export gerbers --output fab/ myboard.kicad_pcb
kicad-cli pcb export drill --output fab/ --format excellon myboard.kicad_pcb
kicad-cli sch export bom --output bom.csv myschematic.kicad_sch
kicad-cli pcb export pos --output positions.csv myboard.kicad_pcb
kicad-cli pcb export svg --output board.svg myboard.kicad_pcb
kicad-cli pcb export stats --format json myboard.kicad_pcb
```

Put fabrication output in a `fab/` folder. A finished board has Gerbers
for every copper layer, a drill file, and CSV tables for the BOM and the
placement positions.

## The mistakes that cost the most

1. **Missing library tables.** A schematic whose symbols cannot be found
   still opens, and the board still routes — until DRC reports dozens of
   library warnings and the netlist is empty. Write the project
   `sym-lib-table` and `fp-lib-table` first, then check with a DRC run
   that `lib_*` warnings are zero.
2. **Invented pin numbers.** Wires connected to pins that do not exist in
   the symbol produce a clean-looking schematic and a board that cannot
   be built. Read the pin numbers from the `.kicad_sym` file (above)
   every time, and confirm pad numbers exist in the footprint.
3. **Moving what the job did not ask you to move.** Routing a board means
   tracks and vias only: footprints stay put, the schematic stays
   unchanged, file names stay the same. Every extra edit is a new way to
   fail the check that grades you.
4. **Checking before refilling, or not checking at all.** After any board
   edit, refill zones and run DRC and ERC; read the errors (not just the
   exit code) and fix them before you finish. An empty zone, a stale
   copper pour or an unconnected pin are invisible until you check.
   Watch units while you are at it: design files carry millimetres,
   `pcbnew` Python carries integer nanometres — a factor of a million is
   the difference between a track and a board-sized rectangle.
