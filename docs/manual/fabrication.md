# Fabrication output

This page lists the files Kelvin writes for a board house, an assembler or a 3D tool, and where each one is in the app and on the command line. Run the checks first: see [Checks](checks.md).

## Gerbers and drill files

Open the board, then use **File > Fabrication Outputs**:

| Menu entry | Writes |
| --- | --- |
| **Gerbers (.gbr)...** | One Gerber file per layer you select |
| **Drill Files (.drl)...** | Excellon or Gerber drill files, with an optional map and report |
| **IPC-2581 File (.xml)...** | One IPC-2581 file |
| **ODB++ Output File...** | One ODB++ archive |
| **Component Placement (.pos, .gbr)...** | A placement file for pick and place, as text, CSV or Gerber |
| **Footprint Report (.rpt)...** | A report of the footprints and their pads |
| **IPC-D-356 Netlist File...** | An IPC-D-356 netlist for bare board testing |
| **Bill of Materials...** | A bill of materials from the board |

**File > Plot...** and **File > Print...** are also in the **File** menu. The schematic editor has **Plot...**, **Print...** and **Generate Bill of Materials...** for the schematic sheets and its bill of materials.

The same files come from the command line. Each command takes the board file as its last argument, and `-o` names the output folder or file.

```text
kelvin pcb export gerbers -o gerbers/ board.kicad_pcb
kelvin pcb export drill -o gerbers/ board.kicad_pcb
kelvin pcb export pos --format csv --units mm --side both -o board-pos.csv board.kicad_pcb
kelvin pcb export ipc2581 -o board.xml board.kicad_pcb
kelvin pcb export odb -o board.zip board.kicad_pcb
kelvin pcb export ipcd356 -o board.d356 board.kicad_pcb
kelvin pcb jobfile --gerber F.Cu=board-F_Cu.gtl --output board.gbrjob board.kicad_pcb
```

Useful flags:

- `--layers F.Cu,B.Cu` limits the Gerber layers to the ones you name.
- `--board-plot-params` uses the plot settings stored in the board file.
- `--check-zones` refills zones that need it before plotting.
- `--format excellon|gerber`, `--excellon-separate-th` and `--generate-map` shape the drill output.
- `--smd-only`, `--exclude-dnp` and `--variant NAME` filter the placement file.

[Command line](command-line.md#fabrication-files) lists every export command.

## The fab bundle

The Fab Bundle plugin writes everything one board house asks for in a single folder and checks it against the house limits. It supports JLCPCB, PCBWay and OSH Park.

1. Press `Ctrl+K`, type `Fab Bundle` and pick it. It opens a panel with its options.
2. Choose the **Board house**. The other options are the **Output folder** (inside the project, `fab/<house>` when empty), **SMD parts only**, **Run DRC**, **Check zone fills** and **3D view on the sheet**.
3. Run it.

The folder holds the Gerbers and drill files (also zipped), a BOM and a placement CSV, a preflight sheet that draws every layer it produced, and a report. Each preflight row reads `pass`, `info`, `warn` or `FAIL`. A DRC error under the project's own rules, or anything beyond the house's published limits, is `FAIL`. Advice rows (reference text, vias in pads, copper balance) read `info` or `warn` and never fail.

From the command line:

```text
kelvin pcb fab board.kicad_pcb --preset jlcpcb
kelvin pcb fab board.kicad_pcb --preset pcbway -o out/pcbway --smd-only
```

`--no-refill` skips the zone refill and `--no-drc` skips the checks. The command exits with 0 when no row failed and with 5 when it wrote the files and at least one row failed.

To verify a folder you already have, for example one that came from another tool, run `kelvin fab check PROJECT FOLDER`. It reads the saved board and the folder and writes nothing. It reports Gerbers that claim the same layer, copper layers that disagree with the board stack, drill coordinates that do not use the board origin, and missing files that the job file lists. Add `--bare-board` for an order without paste layers and `--json` for machine output. It exits with 0 for no problem, 5 for at least one problem and 3 when it cannot read the project or the folder.

## Assembly files

- **Interactive HTML BOM.** Press `Ctrl+K` and pick **Interactive Assembly BOM**, or run `kelvin pcb ibom board.kicad_pcb`. It writes one HTML file, `board-bom.html` next to the board by default, with the BOM beside the front and back views, search, pin 1 marks and check boxes. The file needs no network. `--tracks` adds the outer tracks and vias, and `-o FILE.html` names the file.
- **Placement file.** `kelvin pcb place` has the options of the placement export in one place: `--units mm|in`, `--only-smd`, `--exclude-th`, `--exclude-dnp`, `--top`, `--bottom`, `--csv`, `--aux-origin`, `--negate-bottom-x` and `--variant NAME`, with `-o FILE`.
- **Schematic BOM.** `kelvin sch export bom schematic.kicad_sch -o bom.csv` takes `--fields`, `--labels`, `--group-by`, `--sort-field`, `--exclude-dnp` and the delimiter options.
- **Panels.** The **Panelizer** plugin makes a panel of one board or a mix of two, with mouse-bite tabs or V-score lines, rails, fiducials and tooling holes. It writes a KiCad board beside the original and checks it with DRC.

## Stack-up and impedance

`kelvin pcb stackup --list` lists the board house stack-ups. `kelvin pcb stackup --preset ID` prints the track widths for 50 ohm single-ended and 90 and 100 ohm differential lines on each signal layer. With a board file, the stack-up is written into the board setup, in place or to the file named by `-o`. `--target CLASS=OHMS` binds a net class to an impedance so that routing takes that width on each layer, for example `--target USB=90d`.

## 3D and image output

| Output | In the app | Command line |
| --- | --- | --- |
| STEP, GLB, BREP, XAO, PLY, STL | **File > Export > STEP/GLB/BREP/XAO/PLY/STL...** | `kelvin pcb export step`, `glb`, `brep`, `xao`, `ply`, `stl`, `stpz` |
| VRML | **File > Export > VRML...** | `kelvin pcb export vrml` or `kelvin pcb vrml --scale FACTOR --origin X,Y` |
| GLB with studio materials, for Blender and web viewers | **File > Export > STEP/GLB/BREP/XAO/PLY/STL...**, format **GLB for Blender and web viewers** | `kelvin pcb export glb --studio BOARD` |
| pcb2blender file | The same dialog, format **PCB3D for pcb2blender** | `kelvin pcb export pcb3d BOARD` |
| Rendered picture | The 3D viewer, `Alt+3` | `kelvin pcb render BOARD`, or `kelvin pcb render --studio BOARD` for studio lighting |
| Turntable | | `kelvin pcb render --studio --turntable 120 BOARD`, and an MP4 when `ffmpeg` is on the path |
| Blender | The **Open in Blender** plugin from the command palette | |

The 3D viewer and the exports use the 3D models that exist on your machine. `kelvin pcb models BOARD` lists the models that the board names and that are missing, and `--fetch` downloads those that KiCad's model library holds. The files are checked against the library's SHA-256 and size and kept in Kelvin's own cache, not in your project.

Other KiCad exports are in **File > Export**: Specctra DSN, GenCAD, VRML, IDFv3, Footprint Association (.cmp) File, Hyperlynx and Footprints. Import has Netlist, Specctra Session and Graphics.

## Looking at Gerbers

Switch to the Gerber viewer to check what you are about to send. In it, **File > Open Autodetected File(s)...**, **Open Gerber Job File...** and **Open Zip Archive File...** load the files, and **Export to PCB Editor...** sends the loaded layers to a board. The viewer has its own page of shortcuts in [Keyboard shortcuts](keyboard-shortcuts.md).
