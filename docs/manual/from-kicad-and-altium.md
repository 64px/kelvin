# Coming from KiCad and Altium

## From KiCad

Kelvin opens the project files of KiCad 10 as they are (`.kicad_pro`, `.kicad_sch`, `.kicad_pcb`, `.kicad_sym`, `.kicad_mod`) and saves them in the same format, so a project moves between Kelvin and KiCad 10 with no export step. Kelvin ports KiCad 10.0.8 and keeps KiCad's names for commands, so the menus, dialogs and the router are the ones you know. The differences are in the window, the default keys and the navigation.

### What is where

| In KiCad | In Kelvin |
| --- | --- |
| Project Manager | The start screen, and the project menu in the title bar. **Switch to Project Manager** (`Alt+M`) returns to it |
| Schematic Editor, PCB Editor, Footprint Editor, Symbol Editor, Gerber Viewer, 3D Viewer | The **Schematic**, **Board**, **Footprint**, **Symbol**, **Gerber** and **3D** views of one window. Open several in a [split view](window.md#split-view) |
| Toolbars at the left, right and top | The tool strip at the bottom of the canvas. Each editor's **Toolbars** page in **Preferences** still edits it |
| Appearance panel (layers, objects, nets) | The left sidebar of the board view. `Alt+L` shows or hides it |
| Properties panel | **Properties** (`Alt+I`). `E` on a selection opens its dialog |
| DRC and ERC dialogs | The **Checks** panel on the right (`Alt+C`). See [Checks](checks.md) |
| Python scripting console | **Console** in the bottom panel of the board view, and **Tools > Scripting Console** |
| Plugin and Content Manager | Run **Plugin and Content Manager** from the command palette. Kelvin also has built-in plugins in the palette: Part Import, Fab Bundle, Interactive Assembly BOM, Panelizer, Via Stitching and Open in Blender |
| `kicad-cli` | `kelvin`, which takes the same `pcb`, `sch`, `fp`, `sym`, `jobset` and `version` commands. See [Command line](command-line.md) |
| KiCad IPC API and Python action plugins | Supported. Existing action plugins appear in the board toolbar and under **Tools > External Plugins** |

All of KiCad's menus are present: **File**, **Edit**, **View**, **Place**, **Route**, **Inspect**, **Tools**, **Preferences** and **Help**. Every command is also in the command palette (`Ctrl+K`), which searches by name, and `Ctrl+K` followed by `/` searches menu paths.

### Use KiCad's shortcuts

Kelvin ships two key sets. **Kelvin keys** are the default and follow KiCad's keys for almost everything. The few differences are listed in [Keyboard shortcuts](keyboard-shortcuts.md#where-kelvin-keys-differ-from-kicad-10-keys), and **Help > Coming from KiCad** lists them for your system. To switch:

- `Alt+K` (**Switch between Kelvin and KiCad keys**) toggles the key set.
- **Work like KiCad** (command palette) changes three things together: the keys, how the scroll wheel and trackpad behave, and the smooth motion of the canvas. **Work like Kelvin** undoes it.
- **Preferences > Common > Hotkeys** edits single shortcuts and can import a hotkeys file. The first run brings your KiCad `user.hotkeys` across with the rest of your settings.

Kelvin's default navigation differs from KiCad's in three ways, which **Work like KiCad** turns off: a two-finger drag on a trackpad pans instead of zooming, the canvas pans and zooms with a short animation, and the same scroll distance always gives the same zoom. **Preferences > Common > Mouse and Touchpad** has the full set of options.

### Settings and libraries

The first run finds the KiCad installations on the computer and offers to bring their settings, keys, colors and libraries across. Your KiCad folders are only read. Kelvin keeps its own settings in its own folder: `~/Library/Preferences/kelvin/10.0` on macOS, `%APPDATA%\kelvin\10.0` on Windows and `~/.config/kelvin/10.0` on Linux. **Preferences > Program > Maintenance** has **Bring in KiCad settings again**, **Remove what was brought over**, **Show the first run screen** and **Save my setup report**.

Kelvin includes KiCad's stock symbol and footprint libraries and project templates. It leaves out the 3D models: install KiCad's to see exact part shapes, or let the **3D** view fetch what a board needs and draw stand-in bodies for the rest.

### Files and going back

Kelvin keeps KiCad's formatting, field order and rounding. KiCad 10 files of the test corpus re-save byte-identical, so a git diff holds only your edits. A project from an older KiCad opens and is saved in the KiCad 10 format, which older KiCad versions cannot open. With backups on, Kelvin keeps a copy before the first save. Go back by opening the same project in KiCad 10. Each place where Kelvin's behavior differs from KiCad 10.0.8 on purpose is listed in [deviations.md](https://github.com/hridaya423/kelvin/blob/main/docs/deviations.md). Kelvin and KiCad can flag different items on the same design, so run both checks before fabrication on an important board.

## From Altium Designer

Kelvin imports Altium projects, and the vocabulary maps closely.

### Open an Altium design

In the schematic editor choose **File > Import > Non-KiCad Schematic...**, and in the board editor choose **File > Import > Import Non-KiCad Board File...**. From the shell, `kelvin pcb import` converts a board. Kelvin also imports Allegro, CADSTAR, Eagle, EasyEDA, EasyEDA Pro, Fabmaster, gEDA, LTspice, PADS and P-CAD files. Check an imported design: the import maps Altium's objects and rules to KiCad's, and some rules have no KiCad equivalent.

### Terms

| Altium | Kelvin (KiCad) |
| --- | --- |
| Project (`.PrjPcb`) | Project (`.kicad_pro`) |
| Schematic document (`.SchDoc`), sheet symbol | Schematic sheet (`.kicad_sch`), hierarchical sheet |
| PCB document (`.PcbDoc`) | Board (`.kicad_pcb`) |
| Component | Symbol in the schematic, footprint on the board |
| Net label, port, power port | Label, global or hierarchical label, power symbol |
| Polygon pour | Filled zone |
| Room | Rule area |
| Net class, differential pair | Net class, differential pair |
| Design rules | Constraints and custom rules in **Board Setup**, edited in the **DRC Rule Editor** |
| Design Rule Check | DRC in the Checks panel |
| Layer Stack Manager | **File > Board Setup... > Board Stackup** |
| Interactive routing | Push-and-shove routing |
| Output job (`.OutJob`) | Fabrication outputs, the fab bundle and jobsets. See [Fabrication output](fabrication.md) |
| Cross probe | Select in one view and it is selected in the other when the selection is linked |

### Shortcuts

Altium's key sequences such as `P` then `T` have no equivalent. Press a single key or use the palette.

| In Altium | In Kelvin |
| --- | --- |
| `Space` rotate while placing | `R` rotates counterclockwise and `Shift+R` clockwise |
| `X`, `Y` mirror in the schematic | `X`, `Y` mirror horizontally and vertically in the schematic |
| `L` flip a component to the other side | `F` (**Change Side / Flip**) |
| Route a track (`P` then `T`) | `X` (**Route Single Track**), or **Route** in the tool strip |
| Place a via | `V` while routing, or `Ctrl+Shift+X` for the **Place Vias** tool |
| Cycle the router mode | `Shift+R` while routing (**Cycle Router Mode**) |
| Measure (`Ctrl+M`) | `Ctrl+Shift+M` |
| Toggle units (`Q`) | `Ctrl+U` |
| Zoom to fit | `Ctrl+0` or `Shift+1` |
| Next and previous layer (`+`, `-`) | `+`, `-` |
| Single layer mode (`Shift+S`) | `H` cycles how inactive layers show: normal, dimmed, hidden |
| Properties while placing (`Tab`) | `E` on a selection |
| Repour all polygons | `B` (**Fill All Zones**) |
| Highlight a net (`Ctrl` and click) | `` ` `` (backquote) over a pad or track |

Altium's keys come from its default setup, and Kelvin's from the [shortcut list](keyboard-shortcuts.md). **Preferences > Common > Hotkeys** rebinds any Kelvin command to the key you are used to.
