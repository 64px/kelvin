# U4c3

Board and schematic designers inspect selections throughout a layout session. They need to see which objects will change, narrow a selection in one click and edit common properties without leaving the canvas. A group should keep its name and member count visible until Done.

Existing pictures inspected in ~/kelvin-build/u3-before/ before editing
- batch2/table-cells-selected.png and batch2/table-cell-point-editor.png show a dash for cell text and separate geometry, lock and text sections.
- all/layer-viewports.png and all/layer-viewport-switcher.png show Connector applied while the switcher highlights Power section. Mask percentages and Technical counts lack units.

The switch function draws a Boolean control. Dock placement already belongs to each editor in dock.rs. U4b clips the canvas in stage.rs. U-3 handles the after pictures and grading under EXECUTION §4.
- u4b/symbol-point-editor.png shows a separate symbol inspector with dashes beside the empty Footprint, Datasheet and pin names. It now shares the empty-field toggle and spelling. Tab can reveal a field while it is being edited.

## Implementation

All rows await after pictures. No grade has been assigned. U-3 should record any misses in below-a.md after comparing the batch renders.

| Finding | Commit | Check in the picture |
| --- | --- | --- |
| UI-b0-17 | 73527e061, ee0787346 | Bounds and footprint labels stay inside the canvas, including after a flip. |
| UI-b0-24 | 73527e061 | Layer counts and opacity have hover text. The eye target uses the 24 pt field height. |
| UI-b0-26 | 73527e061 | Current and New have separate swatches. The grid, hex and sliders fit above Cancel and Use colour. |
| UI-b0-48 | 73527e061, ee0787346 | The picker and panel agree on order. The tick marks the applied preset. Only the latest layer count and Show all layers remain. |
| UI-b0-50 | 23aeaf923, ee0787346 | Empty fields expand on request and Boolean controls follow their labels. |
| UI-b1-03 | ee0787346 | All managed copper zones fit to their outlines. Selection, name, net, layer and fill order remain legible. |
| UI-b1-10 | ee0787346 | Find has labelled modes, a Scope popover and an undimmed match ring. Regex is available for schematics. |
| UI-b1-12 | 73527e061 | Matches for R1 leads with R1. The placement hint sits below the matches. |
| UI-b1-18 | 23aeaf923, ee0787346 | Board and group name, count and Done sit above the canvas. Group properties remain visible after clearing the selection. |
| UI-b1-25 | ee0787346 | Netclass opens with the effective class and widths. The edit button opens Net Classes in the active editor's Setup. |
| UI-b1-36 | ee0787346 | Check reference, value and ordinary text in both built-in legacy palettes. |
| UI-b1-38 | ee0787346 | Through vias alone take the old colour. Pad numbers stay legible over the copper halo in both modes. |
| UI-b2-16 | 23aeaf923 | Table includes editable cell text. Text style follows it. |
| UI-b2-52 | 23aeaf923 | Ten members at most precede the shared fields. Select one member by clicking its row. |
| UI-b2-126 | 23aeaf923 | The empty zone name shows (none) and truncated labels retain help. |

## Evidence and remaining work

A Python calculation read the two built-in palettes and the BGR colour table from the engine. It checked F/B silk, fabrication and copper against the board background with WCAG relative luminance. KiCad had B_FAB 3.02 and F_CU 3.64 below 4.5. Classic had B_SILKS 2.31, B_FAB 1.33, F_CU 1.98 and B_CU 4.30. The projected minimum after correction was 4.69 for KiCad and 4.63 for Classic. Black or white over front and back copper yielded 5.15 and 4.88 respectively. This calculation excludes the GPU, blending with artwork, custom themes and high-contrast modes.

U-3 owns the build, mutation runs, scene comparison and grades. The package record gives the four mutations, commands, scene names, sizes and integration notes. All 31 scenes have registrations. Three have extra rules in scene-contract.tsv, which does not enumerate the full scene list.
