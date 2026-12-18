# Kelvin manual

Kelvin is an editor for KiCad 10 projects. It opens and saves `.kicad_pro`, `.kicad_sch` and `.kicad_pcb` files as KiCad 10 writes them, and puts the schematic, board, Gerber, 3D, footprint and symbol editors in one window. This manual describes the app and the `kelvin` command line of the version in this repository.

Each page covers one topic. Every shortcut, menu name, command and flag on these pages exists in the code of this repository. If something differs from what you see, [open an issue](https://github.com/hridaya423/kelvin/issues/new?template=bug.yml).

## Pages

| Page | What it covers |
| --- | --- |
| [The window](window.md) | Views, split view, the tool strip at the bottom, Checks on the right, search and the command palette, menus, projects |
| [Schematic editing](schematic.md) | Placing symbols, wiring, labels, power, sheets, annotation, ERC, sending changes to the board |
| [Board layout and routing](board.md) | Placing footprints, routing, vias, zones, length tuning, the autorouter, layers and display |
| [Checks](checks.md) | DRC, ERC and schematic parity in the Checks panel, markers, exclusions and reports |
| [Fabrication output](fabrication.md) | Gerbers, drill files, placement, BOM, the fab bundle for JLCPCB, PCBWay and OSH Park, 3D and image export |
| [Working with AI](ai.md) | The agent bar inside Kelvin, an outside agent over MCP, the headless command line, and how review, accept, reject and undo work |
| [Coming from KiCad and Altium](from-kicad-and-altium.md) | Terms and shortcut differences |
| [Keyboard shortcuts](keyboard-shortcuts.md) | Every default shortcut, generated from the keymap |
| [Command line](command-line.md) | `kelvin` commands and flags, exit codes, the MCP server |

## Find it fast

| I want to | Go to |
| --- | --- |
| Rotate a part by 90 degrees | Select it and press `R` (counterclockwise) or `Shift+R` (clockwise). See [Board layout and routing](board.md#move-rotate-and-flip) |
| Rotate by an exact angle | [Board layout and routing](board.md#move-rotate-and-flip) |
| Switch the active layer | [Board layout and routing](board.md#layers) |
| Fill zones | `B` fills all zones, `Ctrl+B` unfills them. See [Zones](board.md#zones) |
| Run design rule checks | [Checks](checks.md#run-a-check) |
| Find an item, net or command | [The window](window.md#search-and-the-command-palette) |
| Show the schematic and the board side by side | [The window](window.md#split-view) |
| Send schematic changes to the board | [Schematic editing](schematic.md#send-the-schematic-to-the-board) |
| Connect Claude Code, Codex or Cursor | [Working with AI](ai.md#an-outside-agent-over-mcp) |
| Ask an agent from inside Kelvin | [Working with AI](ai.md#the-agent-bar-inside-kelvin) |
| Review, accept or undo what an agent did | [Working with AI](ai.md#review-accept-reject-and-undo) |
| Turn AI off | [Working with AI](ai.md#turn-ai-on-or-off) |
| Export Gerbers and drill files | [Fabrication output](fabrication.md#gerbers-and-drill-files) |
| Make one zip for JLCPCB, PCBWay or OSH Park | [Fabrication output](fabrication.md#the-fab-bundle) |
| Run checks and exports in CI | [Command line](command-line.md#run-checks-and-exports-without-the-app) |
| Use KiCad's shortcuts | [Coming from KiCad and Altium](from-kicad-and-altium.md#use-kicads-shortcuts) |
| See every shortcut | [Keyboard shortcuts](keyboard-shortcuts.md) |

## Conventions

- `Ctrl` on Windows and Linux is `Cmd` on macOS, and `Alt` is `Option`. The [shortcut list](keyboard-shortcuts.md) shows both.
- Menu paths use `>`: **File > Fabrication Outputs > Gerbers (.gbr)...**. On macOS the menus are in the system menu bar. On Windows and Linux they are behind the **Menu** button in the title bar.
- A command in the command palette is written by its name, for example **Fill All Zones**.
