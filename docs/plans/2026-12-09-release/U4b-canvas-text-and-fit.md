# U4b Text that does not collide, and fit that includes the text

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 builds the collision pass and the fit; Ember 1.1 carries out the per-finding rows. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 650 changed lines (collision pass 250, fit 120, 15 findings 280) |
| Depends on | U0d, U0e, U0f |
| Blocks | U4c1, U4e, U4f |
| Owns | `crates/render/src/scene/` (text layer order, halo), `crates/render/src/sch`, `crates/render/src/pcb`, `crates/app/src/canvas/mod.rs:135 fit`, `shell/pcb.rs:693 zoom_to_fit_extent`, `shell/stage.rs fit`, `footprint_viewer/`, `shell/chooser.rs` previews |
| Shares | `crates/render` with the render lane (smallest edits), `shell/pcb.rs` with U4c1. |

## Ruling of 2026-12-09: words changed by the window revision

This package was written before the window track was revised to the approved layout. Read it with these changes; nothing else in it changes.

- "Status bar" means the readout rail (W3D): 26 pt, at the bottom of the window between the side panels.
- "Checks card" and "Checks panel" mean the Checks tab of the bottom dock (W3B).
- The History pill is on the rail (W4A).
- A mode chip sits on the rail, left of the last action (W3D).
- The footprint editor's toolbar is docked in the title bar band like the board's tool strip, not in a row of its own (W1A).
- Scene names of the split view are those that W5A registers; the old names stay as aliases.
- There is no second window per editor (W2A to W2C are deleted); a scene that showed one is replaced by a split-view scene.

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 15 findings (1 of severity S0 or S1) in the symbol, footprint and board canvases and the library previews. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4b/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-32 | S2 | Symbol editor ghost text and stray glyphs compete with the symbol | `scene_table.rs:130` `symbol-point-editor` | UIT-13 |
| UI-b0-44 | S2 | Net-colour text is printed inside the copper | `scene_table.rs:255` `net-colors-shape` | UIT-13 |
| UI-b2-21 | S2 | Footprint editor zoom (2469%) clips REF** under the floating toolbar | `scene_table.rs:815` `footprint-dimensions` | UIT-21 |
| UI-b2-31 | S3 | Page-fit view wastes the window and leaves the board unreadable, with no fit-to-board cue | `scene_table.rs:880` `board-page-fit` | UIT-21 |
| UI-b2-79 | S2 | Footprint preview is zoomed past fit: REF** and value are cropped at the pane edges | `scene_table.rs:965` `place-footprint-chooser` | UIT-21 |
| UI-b3-57 | S3 | Hidden fields pile into an unreadable micro-text stack | `scene_table.rs:1436` `sheet-hidden` | UIT-13 |
| UI-b4-18 | S2 | Symbol-editor text overlaps the symbol it labels | `scene_table.rs:1477` `symbol-text-follows` | UIT-13 |
| UI-b4-24 | S2 | Edge-on 3D views frame mostly empty space | `scene_table.rs:1562` `3d-front` | UIT-21 |
| UI-b5-05 | S3 | Red silkscreen text sits on filled blue copper with poor contrast | `scene_table.rs:1772` `gerber-sketch-lines` | UIT-13 |
| UI-b5-10 | S2 | Fit-to-page zooms put the board tiny in a corner of a mostly empty page | `scene_table.rs:1809` `gerber-page-zoom` | UIT-21 |
| UI-b6-14 | S2 | Footprint viewer preview is zoomed past usefulness; footprint overflows its frame | `scene_table.rs:1985` `footprint-viewer` | UIT-21 |
| UI-b6-16 | S3 | 3D previews are tiny, off-centre, with a stray thumbnail gizmo at bottom-left | `scene_table.rs:1987` `footprint-viewer-3d` | UIT-21 |
| UI-b7-08 | S1 | Hidden symbol fields render on canvas and collide with the drawing | `scene_table.rs:2209` `symbol-export-view` | UIT-13 |
| UI-b7-14 | S2 | Pad numbers are punched through by drill holes | `scene_table.rs:2295` `footprint-edit-library` | UIT-13 |
| UI-b7-30 | S2 | Value and reference text sits behind the symbol drawing | `scene_table.rs:2208` `symbol-open` | UIT-13 |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-32 | S2 | Reference and value at annotation size with a halo that knocks out the strokes behind the text; the pin table shows the pin's electrical type name as KiCad names it (no "— passive" prefix, no empty type cell). | S |
| UI-b0-44 | S2 | Never text inside tracks: label nets beside the track in a pill with halo, once per net segment cluster; keep pad fill = layer colour, and use colour only as a thin net outline/badge. M | S |
| UI-b2-21 | S2 | dock the footprint toolbar in the top bar (no floating pill over canvas), and frame the staged footprint to fit with its labels inside the viewport. | M |
| UI-b2-31 | S3 | label the view state in the status bar ("Page ‹ US Letter › · 88%") with a one-click "Fit board" segment beside Zoom %. | S |
| UI-b2-79 | S2 | Fit-to-pane with padding (the shared fit of U4b step 1); text keeps its real size. | S |
| UI-b3-57 | S3 | Hidden fields stay where KiCad draws them (parity); draw them dimmed with the halo of U4b step 3 and list them in the inspector. They are not moved. | S |
| UI-b4-18 | S2 | render the dragging text with a solid backing/outline, hide the field it replaces while dragging, and show guides to the symbol anchor. | S |
| UI-b4-24 | S2 | fit the board's projected bounds on every preset view change (front/ortho fit width, centre vertically), and sync layer-eye defaults to the side shown (underside shows bottom layers). | M |
| UI-b5-05 | S3 | Keep the Gerber layer colours (KiCad parity); add the text halo of U4b step 3 to silk text over fills, so the text reads on blue copper. | M |
| UI-b5-10 | S2 | Fit to artwork ∩ page, centre artwork in the page view, and offer "fit page" vs "fit artwork" as two labelled commands. | S |
| UI-b6-14 | S2 | Fit whole footprint including silkscreen with 16px padding; overlay dimension lines (body WxL, pitch) in mm; add Fit/100% zoom buttons. | M |
| UI-b6-16 | S3 | Fit-to-view on open and on candidate change, model centred; remove the stray thumbnail gizmo from previews (the 3D viewer keeps its own triad). | M |
| UI-b7-08 | S1 | never draw hidden fields; draw shown Description/Datasheet only in a quiet caption under the symbol, and default many-pin symbols to fit-with-pin-table-open. | M |
| UI-b7-14 | S2 | Pad numbers are drawn above the drill hole with the halo of U4b step 3; their position stays KiCad's. | S |
| UI-b7-30 | S2 | draw field texts above graphics with a halo, positioned clear of the body bbox; investigate the R glyph at 2× (extra render) — it looks like a rotated/mirrored text item. | S |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `symbol-open` | C | 12 | Inspect symbol drawing | W3A |
| `footprint-text-table` | D | 25 | draw/edit footprint table | U4f, W1A |
| `symbol-de-morgan` | D | 34 | Switch De Morgan body style | - |
| `symbol-export-view` | C | 35 | Export symbol view PNG | U2a, U3c |
| `symbol-selected-field` | D | 38 | Select the reference field | U2b |
| `gerber-page-zoom` | D | - | Zoom to fit the whole page | U2g |
| `net-colors-shape` | D | - | See net colour on tracks | - |
| `symbol-hidden-shown` | D | - | Show hidden fields | - |
| `symbol-units` | D | - | Switch symbol unit | - |

## How the code works today

- Text pass (UIT-13): symbol and footprint text is drawn in the same pass as the graphics, so fields cross bodies and net names sit inside pads; hidden fields are filtered in the symbol editor scene builder only.
- Fit (UIT-21): `zoom_to_fit_extent` (`shell/pcb.rs:693`), `stage.rs fit` and `canvas/mod.rs:135 fit` use the graphics extent without text and fields, so previews and edge-on views are cropped or off-centre; previews in `footprint_viewer/` and the chooser use their own margin.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 130 and 2295 (51 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 51 scenes of this package (list under Proof) into `docs/progress/u4b/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Fit (step 1 of the table's S rows).** One `fit_extent(items, texts, margin)` that includes text and fields with a margin of 6 percent and a minimum of 12 px; `zoom_to_fit_extent`, `stage.rs fit`, `canvas fit` and the preview widgets call it. Previews use the same function.
6. **Collision pass (UIT-13).** Fields above graphics, drawn with a 2 px halo in the sheet colour; text offset outside a body or pad bounding box when it overlaps it and the item allows it; hidden fields never drawn unless the "show hidden fields" option is on (then dimmed, step in UI-b3-57's row); the halo is also used by UI-b5-05 and UI-b7-14.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `symbol-point-editor`, `chooser-header`, `net-colors-shape`, `layer-viewports`, `layer-viewport-switcher`, `net-colors`, `net-colors-all`, `net-colors-many`, `net-colors-highlight`, `footprint-dimensions`, `footprint-point-editor`, `footprint-text-box-point-editor`, `footprint-dimension-point-editor`, `footprint-rule-area`, `board-page-fit`, `place-footprint-chooser`, `place-footprint-chooser-recent`, `place-footprint-chooser-browse`, `sheet-hidden`, `inspect-symbol`, `symbol-text-follows`, `3d-front`, `3d-bottom`, `3d-ortho`, `gerber-sketch-lines`, `gerber-sketch-flashed`, `gerber-sketch-all`, `gerber-dcode-text`, `gerber-flip`, `gerber-flip-dcode-text`, `gerber-cleared`, `gerber-cleared-undo`, `gerber-page-zoom`, `gerber-page-a3`, `footprint-viewer`, `footprint-viewer-filtered`, `footprint-viewer-3d`, `footprint-assignment-3d`, `symbol-export-view`, `symbol-units`, `symbol-hidden-shown`, `symbol-de-morgan`, `symbol-derived`, `symbol-many-pins`, `footprint-edit-library`, `footprint-edited`, `symbol-open`, `symbol-selected-field`, `symbol-edited`, `symbol-tool-pin`, `footprint-open`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `symbol-point-editor`, `chooser-header`, `net-colors-shape`, `layer-viewports`, `layer-viewport-switcher`, `net-colors`, `net-colors-all`, `net-colors-many`, `net-colors-highlight`, `footprint-dimensions`, `footprint-point-editor`, `footprint-text-box-point-editor`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Preview and handle painting (U4a); the Gerber colours (U4g).

## Owner decisions

_None._

## Dropped

_None._
