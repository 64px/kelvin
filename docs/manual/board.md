# Board layout and routing

Open the **Board** view of a project to edit its `.kicad_pcb`. The sidebar holds the appearance panel (**Layers**, **Objects**, **Nets**), the tool strip sits at the bottom of the canvas, and Checks opens on the right. The editor has KiCad's board menus (**File**, **Edit**, **View**, **Place**, **Route**, **Inspect**, **Tools**, **Preferences**), so every command here is also in the [command palette](window.md#search-and-the-command-palette).

## Get the netlist onto the board

Run **Update PCB from Schematic...** (`F8`) after you change the schematic. New footprints arrive beside the board, unrouted. Existing placement and routing stay. See [Schematic editing](schematic.md#send-the-schematic-to-the-board).

## Place footprints

| To | Do this |
| --- | --- |
| Place a footprint | **Place** in the tool strip, or `A`. The chooser searches the footprint libraries |
| Move the selection | `M` |
| Find a footprint and pick it up | `T` (**Get and Move Footprint**) |
| Select every unconnected footprint, or grab the nearest | `O` (**Select All Unconnected Footprints**), `Shift+O` (**Grab Nearest Unconnected Footprints**) |
| Pack and move footprints | `P` (**Pack and Move Footprints**) |
| Create an array | `Ctrl+T` (**Create Array...**) |
| Duplicate, or duplicate and increment the pad numbers | `Ctrl+D`, `Ctrl+Shift+D` |
| Lock or unlock the selection | `L` (**Toggle Lock**) |
| Measure between two points | **Measure** in the tool strip, or `Ctrl+Shift+M` |

### Move, rotate and flip

| To | Do this |
| --- | --- |
| Rotate 90 degrees counterclockwise | `R` |
| Rotate 90 degrees clockwise | `Shift+R` |
| Rotate by an exact angle | **Move Exactly...** (`Shift+M`). The **Move Item** dialog has a **Rotate** field and a **Rotate around** choice: **Item anchor**, **Selection center**, **Drill/place origin** or **Local coordinates origin** |
| Change the angle of each `R` press | **Preferences > PCB Editor > Editing Options > Step for rotate commands**. The default is 90 degrees |
| Flip to the other side of the board | `F` (**Change Side / Flip**) |
| Move by a distance or to coordinates | **Move Exactly...** (`Shift+M`) or **Position Relative To...** (`Shift+P`) |
| Move each selected item one at a time | **Move Individually** (`Ctrl+M`) |
| Constrain moves to horizontal, vertical and 45 degrees | **Preferences > PCB Editor > Editing Options > Constrain actions to H, V, 45 degrees**. `Shift+Space` cycles the line mode while drawing |

Items snap to the grid. `N` and `Shift+N` switch to the next and previous grid, and `Ctrl+U` switches units.

## Route

Select **Route** in the tool strip, or press `X` for a single track and `6` for a differential pair, then click a pad or a track end to start and click to place corners. Kelvin runs KiCad's push-and-shove router.

A readout beside the track shows the length of the segment, the length of the whole net, the width, and an estimated impedance with the stack-up it assumes, for example **Microstrip over bottom_layer**. The sidebar shows the layer, width, corner mode and router mode of the current route.

| To | Do this |
| --- | --- |
| Place a via and switch layers while routing | `V` |
| Place a blind or buried via, or a microvia | `Alt+Shift+V`, `Ctrl+V` |
| Pick the via layer from a list | `Shift+,` |
| Remove the last segment | `Backspace` |
| Finish the route | `End`. **Attempt Finish** (`F`) tries to complete the route to the target |
| Continue from the other end of a track | `Ctrl+E` |
| Switch the bend direction | `/` |
| Change the corner style: 45 degrees, 90 degrees, arcs | `Ctrl+W`, `Ctrl+Alt+W`, `Ctrl+Shift+W`, `Alt+W`. `Ctrl+/` cycles them |
| Pick the next or previous track width | `W`, `Shift+W` |
| Increase or decrease the via size | `'` and `\` |
| Enter a custom track and via size | `Q` |
| Cycle the router mode: shove, walkaround, highlight collisions | `Shift+R` |
| Open the router settings | **Interactive Router Settings...** (`Ctrl+Shift+,`) |

Track widths and via sizes come from the net class of the net and the pre-defined sizes in **File > Board Setup...**. **Router Shove Mode**, **Router Walkaround Mode** and **Router Highlight Mode** set the mode directly. **Differential Pair Dimensions...** sets the width, gap and via gap of a pair.

To drag a track, select it and press `D` (**Drag 45 Degree Mode**) or `G` (**Drag Free Angle**). **Unroute Segment** (`Backspace`) and **Delete Full Track** (`Shift+Delete`) remove copper from a selected track.

**Route Selected** (`Shift+X`) routes the selected connection, and `Shift+E` routes it from the other end.

### Tune length

**Route > Tune Length of a Single Track** (`7`), **Tune Length of a Differential Pair** (`8`) and **Tune Skew of a Differential Pair** (`9`) add a meander to a track. `1` and `2` increase and decrease the spacing, and `3` and `4` increase and decrease the amplitude. **Length Tuning Settings** (`Ctrl+L`) opens the tuner's settings.

### Autoroute

Run **Attempt Finish Selected (Autoroute)** (`Shift+F`) to open the **Autoroute** tab of the bottom panel. It routes the whole board, the selected items or a list of nets in the background. You can stop it, see the routed and failed connections, choose which nets to keep, and press **Keep** (`Ctrl+Enter`) or **Discard** (`Ctrl+Backspace`). One undo removes everything the run added. Existing tracks and vias stay unless you allow Kelvin to move them.

The autorouter uses through vias, and it targets small and medium two-layer boards and selected nets. Dense or multilayer boards can leave connections open, and Kelvin does not plan BGA escapes. Check its report, refill the zones and run DRC before you fabricate. The [router guide](https://github.com/hridaya423/kelvin/blob/main/docs/release/0.2.0-router.md) lists the checks and the limits.

## Zones

| To | Do this |
| --- | --- |
| Draw a filled zone | **Zone** in the tool strip, or `Alt+Z` |
| Draw a rule area | **Draw Rule Areas** (`Ctrl+Shift+K`), or the second command under **Zone** |
| Cut a hole in a zone | **Add a Zone Cutout** (`Shift+C`) |
| Manage the zones of the board | **Tools > Zone Manager...** |
| Fill all zones | `B` (**Fill All Zones**) |
| Unfill all zones | `Ctrl+B` (**Unfill All Zones**) |

Filling runs beside the window, shows its progress and can be cancelled. **Tools > Cleanup Tracks & Vias...**, **Tools > Remove Unused Pads...** and **Edit Teardrops...** change copper in bulk.

## Layers

The **Layers** tab of the appearance panel (`Alt+L`) lists the layers with their visibility, opacity and color. Click a layer to make it active.

| To | Do this |
| --- | --- |
| Switch to the next or previous layer | `+`, `-` |
| Switch to the front or back copper layer | `Page Up` (`F.Cu`), `Page Down` (`B.Cu`) |
| Switch layers and place a via while routing | `V` |
| Raise or lower the opacity of the layer | `Shift+]`, `Shift+[` |
| Cycle how inactive layers show: normal, dimmed or hidden | `H` (**Inactive Layer View Mode**) |
| Sketch tracks as outlines | `K` |
| Switch to a layer preset | `Ctrl+Tab` |
| Switch to a viewport | `Shift+Tab` |
| Highlight a net | `` ` `` (backquote), over a track or pad. `Shift+` clears it |

**Layer Presets** and **Viewports** at the bottom of the sidebar store sets of visible layers and views. The **Objects** tab shows and hides item types such as tracks, vias, pads, zones and the ratsnest, and the **Nets** tab lists the nets and sets their colors.

## Inspect

| To | Do this |
| --- | --- |
| Run design rule checks | **Run DRC** in the Checks panel. See [Checks](checks.md) |
| Explain the clearance between two items | **Inspect > Clearance Resolution** |
| Explain which constraints apply to an item | **Inspect > Constraints Resolution** |
| List board statistics | **Inspect > Show Board Statistics** |
| Edit custom design rules | **Tools > DRC Rule Editor** |
| Compare a footprint with its library | **Inspect > Compare Footprint with Library** |
| Update footprints from the library | **Tools > Update Footprints from Library...** |
| Hide a net's ratsnest lines | **Hide Net in Ratsnest**, and **Show Net in Ratsnest** shows it again |
| Open the selected footprint in the footprint editor | `Ctrl+E` (**Open in Footprint Editor**) |

The ratsnest shows unrouted connections as thin lines. **Show Ratsnest** and **Curved Ratsnest Lines** control it, and **Local Ratsnest** shows the lines of one footprint.

## Board setup

**File > Board Setup...** holds the board stack-up, the net classes, the design rule constraints, the pre-defined track and via sizes and the severity of each DRC rule. The setup is saved in the project files, and KiCad 10 reads it. For house stack-ups and the track width that gives a target impedance, see `kelvin pcb stackup` in the [command line](command-line.md).
