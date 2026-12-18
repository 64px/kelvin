# Schematic editing

Open the **Schematic** view of a project to edit its `.kicad_sch` sheets. The tool strip at the bottom of the canvas holds the placing tools, the **Sheets** tree on the left lists the hierarchy, and Checks on the right runs ERC. The editor has KiCad's schematic menus (**File**, **Edit**, **View**, **Place**, **Inspect**, **Tools**, **Preferences**) and KiCad's commands, so every command here is also in the [command palette](window.md#search-and-the-command-palette).

## Place and wire

Each placing tool has a key. Press `Esc` to cancel the active tool.

| Tool | Key | Notes |
| --- | --- | --- |
| Place Symbols | `A` | Opens the symbol chooser. Search by name or value, then click to place |
| Place Power Symbols | `P` | Power and ground symbols that make a net global |
| Draw Wires | `W` | Click to start and to bend. Press `End` to finish |
| Draw Buses | `B` | |
| Place Wire to Bus Entries | `Z` | |
| Unfold from Bus | `C` | Pulls a member off a bus |
| Place Junctions | `J` | |
| Place No Connect Flags | `Q` | |
| Place Net Labels | `L` | |
| Place Global Labels | `Ctrl+L` | |
| Place Hierarchical Labels | `H` | |
| Place Directive Labels | Run it by name | |
| Draw Text | `T` | **Text Box** and **Table** are in the same tool |
| Draw Hierarchical Sheets | `S` | |
| Draw Lines | `I` | Graphic lines, not wires |
| Place Design Block | `Shift+B` | Places a saved design block |

While drawing a wire or bus, `Backspace` removes the last segment, `/` switches the bend direction, and `Shift+Space` cycles the line mode between free, 90 degrees and 45 degrees.

## Edit

| To | Do this |
| --- | --- |
| Move | `M` |
| Drag, keeping connections | `G` |
| Rotate counterclockwise or clockwise | `R`, `Shift+R` |
| Mirror horizontally or vertically | `X`, `Y` |
| Edit the properties of the selection | `E` opens the item's properties dialog, or the **Properties** panel (`Alt+I`) for items that have none |
| Edit the reference, the value or the footprint | `U`, `V`, `F` |
| Autoplace the fields of a symbol | `O` |
| Duplicate | `Ctrl+D` |
| Repeat the last placed item | `Insert` |
| Select the connection under the cursor | `Ctrl+4` |
| Find and replace | `Ctrl+Alt+F` |
| Swap two symbols | `Alt+S` |

The **Selection Filter** (`Alt+F`) limits what a click selects. **Tools > Bulk Edit Symbol Fields...** opens a table of the fields of every symbol, and **Tools > Annotate Schematic...** numbers references. Wires follow a symbol you move.

## Sheets

The **Sheets** tree on the left shows the root sheet and its sub-sheets with the number of items on each. Click a sheet to open it.

| To | Do this |
| --- | --- |
| Enter the selected sheet symbol | `Enter` |
| Leave a sheet | `Alt+Backspace` |
| Go to the parent sheet | `Alt+Up` |
| Go back or forward through the sheets you opened | `Alt+Left`, `Alt+Right` |
| Go to the previous or next sheet | `Page Up`, `Page Down` |
| Show the hierarchy navigator | `Alt+H` |

## Libraries and symbols

**Tools > Symbol Editor** opens the **Symbol** view, where you edit library symbols. **Edit Library Symbol...** (`Ctrl+Shift+E`) opens the selected symbol's library entry. **Preferences > Manage Symbol Libraries...** edits the library table. Kelvin includes KiCad's stock symbol and footprint libraries. To import a part by LCSC number or from a datasheet, run **Part Import** from the palette.

## Check the schematic

**Inspect > Electrical Rules Checker** runs ERC, and so does **Run ERC** in the Checks panel. **Next Marker** and **Previous Marker** in the **Inspect** menu step through the findings. See [Checks](checks.md).

## Send the schematic to the board

**Tools > Update PCB from Schematic...** (`F8` in the schematic editor, also available in the board editor) updates the board from the schematic: it adds new footprints, replaces changed ones and, when the option is on, deletes footprints that have no symbol. Existing placement and routing stay. New footprints arrive beside the board, unrouted.

In [split view](window.md#split-view) with the schematic and the board side by side, Kelvin compares the board with the schematic after each edit and offers **Update board (N)** when something differs. The **Check the board after each edit** switch turns that off, and **Check now** compares on demand.

To reuse a circuit, select it in the schematic and run **Copy the selected circuit with its board layout** (`Ctrl+Alt+C`). **Paste the copied circuit with its board layout** (`Ctrl+Alt+V`) pastes it into a project that has a schematic and a board.

## Simulate

**Inspect > Simulator** opens the SPICE simulator, which uses ngspice. **Probe Schematic...** (`Shift+P`) and **Add Tuned Value...** (`Shift+T`) act on the schematic. Windows and macOS packages include ngspice; on Linux install `libngspice`.

## Bill of materials

`Alt+B` hides or shows the bill of materials. **Tools > Generate Bill of Materials...** opens KiCad's BOM generator, and **Fabrication Outputs > Bill of Materials...** on the board creates it from the board. See [Fabrication output](fabrication.md).
