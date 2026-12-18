# The window

Kelvin has one window. The title bar holds the project name and the view switch, the center is the canvas of the active view, the editing tools sit in a strip at the bottom of the canvas, and Checks opens on the right.

![The Board view of a demo project: the appearance panel at the left, the Board, Schematic and 3D switch in the title bar, the tool strip at the bottom of the canvas and the Checks button at the top right.](images/window-board.png)

## Projects and tabs

Start Kelvin and the start screen lists **Recent projects**, or **Demo projects** when there are none. **New project** and **Open Project** create or open a `.kicad_pro` file. Each project opens in its own tab. The project name in the title bar opens the project menu, which switches between open projects and holds **Open Recent**, **Open Project...**, **New Project...**, **Editors**, **Show in Finder** (**Show in File Manager** on Windows and Linux) and **Close Project**. It also shows **Edit history** and the current git **Branch** when the project is under version control.

| To | Do this |
| --- | --- |
| Open another project in a new tab | Run **Open Another Project** (`Ctrl+Alt+T`) |
| Show the next or previous project | `Ctrl+Shift+]` and `Ctrl+Shift+[` |
| Return to the start screen | Run **Switch to Project Manager** (`Alt+M`) |

Kelvin opens and saves the KiCad 10 files of the project. If another program changes an open project file, for example an agent that edited it through `kelvin mcp`, a dialog says `<file> changed on disk` with two choices: **Reload** loads the project from disk, and **Keep this copy** keeps what the tab holds, so the next save writes over the change on disk.

## Views

The view switch in the title bar shows one of six editors for the open project:

| View | What it edits |
| --- | --- |
| Board | The PCB (`.kicad_pcb`) |
| Schematic | The schematic sheets (`.kicad_sch`) |
| 3D | The board in 3D |
| Gerber | Gerber and drill files, for inspecting fabrication output |
| Footprint | Library footprints |
| Symbol | Library symbols |

`Ctrl+1` switches from the schematic to the board, and `Ctrl+2` from the board to the schematic. `Alt+3` opens the 3D view and `Ctrl+3` opens the Gerber viewer. Run **Footprint Editor** or **Symbol Editor** from the palette for the other two. In a narrow window the view switch collapses into one **Views** menu.

## Split view

Split view shows two editors side by side, each with its own camera. The toggle is the split icon in the title bar, or `Ctrl+Shift+\`. A chevron beside it opens the split menu:

- **Split with Schematic**, **Split with Board**, **Split with 3D Viewer** choose the partner of the active view.
- **Link Selection** keeps one selection in both editors, so selecting `U3` in the schematic selects it on the board.
- **Swap Sides** exchanges the two editors (`Ctrl+Alt+Shift+\`).
- **Close Split** returns to one editor.

`Ctrl+Alt+Left` and `Ctrl+Alt+Right` move focus between the two sides. `Ctrl+Alt+\` gives the focused side the whole width. A window too narrow for two editors keeps one and says so on the split button.

## The tool strip

Editing tools sit in a strip at the bottom of the canvas. The strip changes with the view and is not drawn while the agent bar is open (see [Working with AI](ai.md#the-agent-bar-inside-kelvin)).

On the board the strip holds **Select**, **Place** (footprints and vias), **Route** (single track, differential pair and the three length tuners), **Zone** (filled zones and rule areas), **Draw** (line, rectangle, circle, arc, Bezier, polygon, text, text box and table) and **Measure**. On the schematic it holds **Select**, **Symbol**, **Wire** (wires, buses, bus entries, junctions and no-connect flags), **Power**, **Label** (label, global label, hierarchical label, directive label), **Text** and **Draw** (sheets, sheet pins, lines, rectangles, circles, arcs, Bezier curves, rule areas and images).

A tool with a small chevron holds more than one command. Hover a button to see its name and shortcut. When the window is too narrow for the strip, the rest of the tools go under a **More tools** button. Each editor has a **Toolbars** page in **Preferences** (for example **PCB Editor > Toolbars**) where you choose the buttons and their order.

## Panels

| Panel | Where | Open or close |
| --- | --- | --- |
| Sidebar | Left. On the board: **Layers**, **Objects** and **Nets** (the appearance panel), layer presets, viewports and the selection. On the schematic: the **Sheets** tree | The sidebar button in the title bar, or **Show Sidebar** |
| Checks | Right. DRC, ERC and schematic parity | `Alt+C`, or the **Checks** button in the title bar. See [Checks](checks.md) |
| Properties | Edits the selected item in place | `Alt+I` |
| Net inspector | Bottom | Run **Net Inspector** |
| Search | Bottom. Lists footprints, zones, nets, ratsnest, text, groups and drills on the board, and symbols, power, text, labels and groups on the schematic | `Ctrl+G` in the board and schematic editors |
| Hide or show all panels | | `Ctrl+\` |

The **Selection Filter** at the bottom of the sidebar limits what a click selects (`Alt+F`). The footer of the canvas shows the grid size and the zoom.

## Search and the command palette

The magnifier in the title bar, or `Ctrl+K` (`Cmd+K` on macOS), opens one search box. A prefix narrows it:

| Type | To search |
| --- | --- |
| `>` | Commands |
| `@` | Parts, by reference or value |
| `#` | Nets |
| `!` | Check findings (DRC and ERC) |
| `/` | Menu items, by their path |

With no prefix the box searches commands, parts, nets and check findings together, and an empty box lists your recent commands and suggestions. Choose a part or net to select it and bring it into view, and choose a command to run it. Every command named in this manual can be run from the palette by name.

`Ctrl+F` opens **Find** for the open editor, `F3` and `Shift+F3` step to the next and previous match, and `Ctrl+Alt+F` opens **Find and Replace** in the schematic.

## Menus

KiCad's menus are all there. On macOS they are in the system menu bar. On Windows and Linux they open from the **Menu** button in the title bar. Each editor has its own set: **File**, **Edit**, **View**, **Place**, **Route** (board only), **Inspect**, **Tools** and **Preferences**, and **Help** in all of them.

**Help > Getting Started with KiCad** opens the manual's first page, and **Help > Help** opens the page for the editor you are in: Board, Schematic, or Fabrication for the Gerber viewer. Both need an internet connection. **Help > Coming from KiCad** explains the differences for KiCad users, **Help > List Hotkeys** shows the shortcuts, and **Help > Report Bug** opens a new issue on GitHub with the version text filled in.

## View controls

| To | Do this |
| --- | --- |
| Zoom to fit the board or sheet | `Ctrl+0` or `Shift+1` |
| Zoom in and out | The scroll wheel, a pinch on a trackpad, or `Ctrl++` and `Ctrl+-` |
| Pan | Drag with the middle or right mouse button, or scroll with two fingers on a trackpad |
| Cycle the grid size | `N` |
| Switch between inches, mils and millimeters | `Ctrl+U` |
| Highlight the net under the cursor | `` ` `` (backquote) |

The full list is in [Keyboard shortcuts](keyboard-shortcuts.md).
