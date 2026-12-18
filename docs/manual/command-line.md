# Command line

`kelvin` is the command-line program that ships with the app. It takes KiCad's `kicad-cli` commands (`fp`, `jobset`, `pcb`, `sch`, `sym`, `version`) with the same arguments, and adds commands of its own. Run `kelvin --help` to list them and `kelvin COMMAND --help` for the flags of one. The commands in this page are the ones in that help.

The program is `/Applications/Kelvin.app/Contents/MacOS/kelvin` on macOS, `Kelvin\bin\kelvin.exe` in the Windows folder and `Kelvin/bin/kelvin` on Linux. The installer does not put it on your `PATH`.

`kelvin version` prints the version. `--format commit` and `--format about` print more.

## Run checks and exports without the app

Every command here reads files and writes files. None of them needs the app to be open.

| Task | Command |
| --- | --- |
| Run DRC | `kelvin pcb drc -o drc.rpt board.kicad_pcb` |
| Run DRC and fail the build on violations | `kelvin pcb drc --exit-code-violations --severity-all -o drc.rpt board.kicad_pcb` |
| Run DRC with the schematic parity check, as JSON | `kelvin pcb drc --schematic-parity --format json -o drc.json board.kicad_pcb` |
| Run ERC and fail on violations | `kelvin sch erc --exit-code-violations -o erc.rpt schematic.kicad_sch` |
| Update the board from its schematic | `kelvin pcb update board.kicad_pcb` |
| Upgrade a file to the current format | `kelvin pcb upgrade board.kicad_pcb`, `kelvin sch upgrade`, `kelvin sym upgrade`, `kelvin fp upgrade` |
| Run a jobset | `kelvin jobset run -f outputs.kicad_jobset project.kicad_pro` |
| Import a board from another tool | `kelvin pcb import --format altium -o board.kicad_pcb input.PcbDoc` |

The `--format` of `kelvin pcb import` is one of `auto`, `pads`, `altium`, `eagle`, `cadstar`, `fabmaster`, `pcad` and `solidworks`. `--report-format json|text` writes an import report.

`kelvin pcb drc` and `kelvin sch erc` take `--severity-error`, `--severity-warning`, `--severity-exclusions` and `--severity-all`, and `--units in|mm|mils`. `--refill-zones` refills the zones before the check, and with `--save-board` saves the result. `-D KEY=VALUE` overrides a project variable.

`kelvin pcb update` does not save the board when a row of its report is an error or when Kelvin's checks hold the change back. `--dry-run` only reports, and `--force` saves anyway. The other flags are `--relink-footprints`, `--no-replace-footprints`, `--delete-extra-footprints`, `--override-locks`, `--no-update-fields`, `--remove-extra-fields` and `--transfer-groups`.

### Compare two versions

```text
kelvin pcb diff board.kicad_pcb
kelvin pcb diff main board.kicad_pcb --format markdown
kelvin sch diff v1.0 v1.1 schematic.kicad_sch -o changes.png
```

`FILE` alone compares `HEAD` with the saved file. `REV FILE` compares a commit, branch or tag with the saved file, and `REV1 REV2 FILE` compares two revisions. `-o OUT.png` also draws the document and a before and after crop of each changed area. `--format` is `text`, `markdown` (for a pull request comment) or `json`. `--exit-code` exits with 1 when the versions differ.

### Simulate

```text
kelvin sch sim schematic.kicad_sch --signal 'V(/out)' --brief
kelvin sim netlist filter.cir --signal 'V(out)' --analysis '.ac dec 100 10 1Meg' --brief
```

`kelvin sch sim` runs the schematic's simulation with ngspice. `--command` replaces the analysis, `--tune R1=4.7k` changes a value for the run, `--multi-run R1=1k:10k:4` sweeps a value, `--fourier 'V(/out)' 1k` adds a Fourier analysis, and `--at` and `--cross` read values at a point or at a threshold. `--brief` prints min, max and final values, or the peak and half-power points of an AC sweep. `--json` prints one JSON object. `--signal` alone writes the plot as CSV. Without `--signal`, each analysis tab of the project's workbook runs.

`kelvin sim netlist` measures a standalone SPICE file made of `R`, `C`, `L`, `V` and `I` elements. Its help lists the lines it accepts. It writes no file.

## Fabrication files

All of these take the board as the last argument. [Fabrication output](fabrication.md) explains what each file is for.

| Output | Command |
| --- | --- |
| Gerbers | `kelvin pcb export gerbers -o DIR BOARD` |
| Drill files | `kelvin pcb export drill -o DIR BOARD`, or `kelvin pcb drill` with `--drill-offset X,Y` |
| Placement file | `kelvin pcb export pos` or `kelvin pcb place` |
| Gerber job file | `kelvin pcb jobfile --gerber LAYER=FILE --output FILE BOARD` |
| IPC-2581, ODB++, IPC-D-356 | `kelvin pcb export ipc2581`, `odb`, `ipcd356` |
| Statistics report | `kelvin pcb export stats` |
| PDF, SVG, DXF, PostScript | `kelvin pcb export pdf`, `svg`, `dxf`, `ps` |
| One image of several layers | `kelvin pcb plot --output FILE --layers F.Cu,Edge.Cuts BOARD` |
| 3D | `kelvin pcb export step`, `glb`, `brep`, `xao`, `ply`, `stl`, `stpz`, `u3d`, `3dpdf`, `vrml`, `pcb3d` |
| 3D picture | `kelvin pcb render BOARD`, `kelvin pcb render --studio BOARD` |
| Board house package | `kelvin pcb fab BOARD --preset jlcpcb\|pcbway\|oshpark` |
| Interactive HTML BOM | `kelvin pcb ibom BOARD` |
| Check a fab folder | `kelvin fab check PROJECT FOLDER` |
| Stack-ups and impedance widths | `kelvin pcb stackup --list` |
| 3D models | `kelvin pcb models BOARD --fetch` |
| Schematic BOM, netlist, PDF, SVG | `kelvin sch export bom`, `netlist`, `pdf`, `svg`, `dxf`, `ps` |
| Symbol or footprint picture | `kelvin render --symbol LIB_ID --snap out.png`, `kelvin render --footprint LIB_ID --snap out.png` |

`kelvin pcb export hpgl` is listed for compatibility only. KiCad 10 no longer supports HPGL for boards.

## Edit a board from the shell

```text
kelvin pcb autoroute board.kicad_pcb --require-complete
kelvin pcb stitch board.kicad_pcb --net GND --along edge --spacing 2
```

- `kelvin pcb autoroute BOARD` routes the open connections and saves the board in place, or to `-o FILE`. `--net NAME` (repeatable) limits it, `--dry-run` writes nothing, `--max-seconds N` sets a time limit, `--retry` tries checked alternatives within it, and `--json` prints the full result. With `--require-complete` it exits with 2 when a connection stays open. Ctrl-C ends the run and leaves the file untouched.
- `kelvin pcb stitch BOARD --net NAME` places stitching vias along the board edge or a zone (`--along edge|zone`), 2 mm apart by default (`--spacing MM`). A via that would break a design rule is skipped.

Both commands refuse to save when Kelvin's checks hold the change back (new DRC or ERC errors, changed rules, pads off their nets) and exit with 1. `--force` saves anyway.

## Libraries and parts

- `kelvin parts search KEYWORDS` searches LCSC parts.
- `kelvin parts import C12345` imports a part into the project library `kelvin-parts`. `--project DIR`, `--replace` and `--refresh` adjust it.
- `kelvin parts create-part --spec part.json` makes a part from dimensions.
- `kelvin parts check [LIBRARY.kicad_sym] [FOOTPRINT.kicad_mod]` checks local files and compares pin and pad numbers. It exits with 0 for clean checks, 5 for findings, 3 for unreadable input and 1 for bad usage.
- `kelvin lib` is a deprecated alias for `kelvin parts`.

## Plugins

```text
kelvin plugin list
kelvin plugin scaffold my-plugin --name "My plugin"
kelvin plugin test fab-bundle --board board.kicad_pcb --png before-after.png
kelvin plugin run via-stitch --board board.kicad_pcb --param net=GND --param spacing_mm=2
```

`kelvin plugin test` runs a plugin on a copy of the board and reports errors, the change in DRC results and a before and after picture. It exits with 3 when the change adds DRC or ERC errors. `kelvin plugin run` saves only after the design checks pass. `trust DIR` lets a project's plugin run and `untrust DIR` takes that back. `kelvin plugin api` prints the script API.

## Agents

| Command | What it does |
| --- | --- |
| `kelvin mcp [PROJECT]` | An MCP server over stdio for one project on disk |
| `kelvin mcp --attach [PORT]` | An MCP server that talks to the design open in the app |
| `kelvin do PROJECT CODE` | One script on one project, without MCP |
| `kelvin ax` | Commands that print the state of the project in this folder |
| `kelvin ax setup --print` | Prints a `SKILL.md` and the MCP registration |
| `kelvin ax setup --install CLIENT` | Writes the registration into an agent's own configuration |
| `kelvin api serve FILE` | KiCad's IPC API for one project |

`kelvin mcp` takes `--level read|design|project|all` and `--full-tools`. The stricter of `--level` and the `KELVIN_LEVEL` environment variable wins, and a `.kelvin/agent-level` file in the project can only lower it. [Working with AI](ai.md#an-outside-agent-over-mcp) explains how to connect an agent.

`kelvin do PROJECT CODE [--save] [--json] [--level LEVEL]` runs the script, the body of a JavaScript function, with `kelvin.*` available as in the `do` tool of `kelvin mcp`. `CODE` of `-` reads the script from standard input. Without `--save` the script is a preview and nothing is written. A script runs at most 120 seconds. The exit code is 0 when done, 1 when it failed, 2 for a bad command line and 3 when `--save` did not save. A save that Kelvin's checks hold back is refused, and `kelvin do` has no way to accept the findings. Use `kelvin mcp` for that.

`kelvin ax` has these subcommands, and `--project PATH` and `--json` apply to all of them:

| Subcommand | What it prints |
| --- | --- |
| `kelvin ax search QUERY` | The API calls for a task, without opening a project |
| `kelvin ax summary` | Board size, layers, counts, unrouted connections, DRC and ERC totals and sheets |
| `kelvin ax inspect NAME` | One part (`U1`), pad (`U1.3`), net (`GND`) or symbol in detail |
| `kelvin ax find` | Items filtered by kind, field, text, net or position |
| `kelvin ax query NAME` | Design data, for example `setup --args '{"page":"constraints"}'` |
| `kelvin ax check` | DRC on the board, a box, an area or named parts, or ERC with `--erc` |
| `kelvin ax review` | A design review: power rails, decoupling, crystals, differential pairs, thermal reliefs |
| `kelvin ax render` | A PNG of the board or a sheet, with `--out` naming the file |
| `kelvin ax diff [REV[..REV]] [FILE]` | What changed since `HEAD`, or between revisions or files |

`kelvin api serve FILE [--socket PATH]` serves KiCad's IPC API for one project, so that KiCad-compatible plugins and Python action plugins can connect. It prints `KICAD_API_SOCKET=`, `KICAD_API_TOKEN=` and `KELVIN_API_READY=1` once it listens. Save your changes before you stop it.

For long jobs and the tool arguments, see the [MCP reference](https://github.com/hridaya423/kelvin/blob/main/docs/ax/mcp.md) and [long jobs](https://github.com/hridaya423/kelvin/blob/main/docs/ax/long-jobs.md).

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command finished and found nothing to report |
| 1 | The command failed or was used wrongly, or a save was held back by the checks |
| 2 | A bad command line for `kelvin do`, or an incomplete autoroute with `--require-complete` |
| 3 | A project or folder could not be read, or `--save` did not save |
| 5 | The command wrote its output and found problems: failed rows of `kelvin pcb fab`, problems from `kelvin fab check`, findings from `kelvin parts check` |

The meaning of 1, 2 and 3 depends on the command. Each command's `--help` says which codes it uses. The commands that take `--exit-code-violations` or `--exit-code` return a nonzero code when they find violations or differences.
