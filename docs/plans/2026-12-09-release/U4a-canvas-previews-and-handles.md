# U4a Previews, carried ghosts and point-editor handles you can see

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 (it designs the shared screen-space style and the handle pass); the rest of the table is carried out by Ember 1.1 afterwards in the same package. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | L, about 900 changed lines (two shared painters 450, 17 findings 450); two commits, the first for UIT-08 and UIT-26 |
| Depends on | U0d, U0e, U0f |
| Blocks | U4c1, U4c2, U4d (they draw tools on the same previews) |
| Owns | `crates/app/src/shell/tools/` (`draw.rs`, `draw_marks.rs`, `draw_dimension.rs`, `footprint_place.rs`, `construction.rs`, `meander.rs`, `inline_drag.rs`), `shell/ghost_diff.rs`, `shell/vertex_pane.rs:250 overlay`, the point-editor painter in `shell/tools/` |
| Shares | `shell/tools/draw.rs` with U4c1; `shell/tools/construction.rs` with U4c2. |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 17 findings (6 of severity S0 or S1) in the canvas of the schematic, board and footprint editors (preview, carry and point-editor scenes). The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4a/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-15 | S1 | Keep-radius arc has no visible arc | `scene_table.rs:123` `point-editor-arc-keep-radius` | UIT-26 |
| UI-b0-29 | S2 | Point-editor construction geometry overwhelms the edited shape | `scene_table.rs:117` `point-editor` | UIT-26 |
| UI-b0-30 | S2 | Debug text leaks onto the canvas | `scene_table.rs:125` `point-editor-anchors-debug` | UIT-26 |
| UI-b1-33 | S1 | Added-item ghost is invisible | `scene_table.rs:587` `agent-ghost-added` | UIT-08 |
| UI-b1-42 | S3 | Schematic proposal ghost covers the wire it moves | `scene_table.rs:580` `proposal` | UIT-08 |
| UI-b1-56 | S2 | First-click previews for rectangle, circle and text box show no shape | `scene_table.rs:698` `draw-rectangle` | UIT-08 |
| UI-b2-02 | S1 | Carried/ghost item is invisible or stale in the inspector while carrying | `scene_table.rs:721` `paste-carry` | UIT-08 |
| UI-b2-04 | S2 | Carry dimension line spans the whole board and collides with unrelated parts | `scene_table.rs:721` `paste-carry` | UIT-08 |
| UI-b2-13 | S1 | Point-editor handles are a few screen pixels and unlabelled | `scene_table.rs:780` `reference-image-point-editor` | UIT-26 |
| UI-b2-18 | S2 | Group point editor: empty inspector, cryptic black polygon | `scene_table.rs:798` `group-point-editor` | UIT-26 |
| UI-b2-19 | S2 | Edit Corners popover floats over the work and does not link rows to vertices | `scene_table.rs:809` `edit-vertices` | UIT-26 |
| UI-b2-23 | S2 | Arc point editor draws a giant arc that dwarfs the footprint | `scene_table.rs:824` `footprint-point-editor` | UIT-26 |
| UI-b2-41 | S2 | Draw-table rubber band is invisible; only the tooltip says a corner was clicked | `scene_table.rs:907` `draw-table` | UIT-08 |
| UI-b2-58 | S1 | All four dimension tools stage the same invisible 0.381 mm preview | `scene_table.rs:941` `draw-dim-aligned` | UIT-08 |
| UI-b4-03 | S2 | Floating ghosts are unreadable at fit zoom | `scene_table.rs:1463` `sheet-tool-symbol` | UIT-08 |
| UI-b4-17 | S1 | Imported sheet ghost covers the entire sheet | `scene_table.rs:1476` `sheet-import-staged` | UIT-08 |
| UI-b4-19 | S2 | Draw previews do not show the shape being drawn | `scene_table.rs:1464` `sheet-tool-rectangle` | UIT-08 |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-15 | S1 | Draw the arc stroke for the keep-radius mode (and a test that the stroke pixels exist); draw construction geometry in a clearly secondary style only after the real shape. S | S |
| UI-b0-29 | S2 | Draw construction geometry thinner/fainter than the real shape and clip it to the canvas (UI-b0-02); put angle/length labels in small pills with a solid backing, offset from the stroke. M | S |
| UI-b0-30 | S2 | Remove from user scenes; if needed, put behind an explicit "Show snap anchors (debug)" toggle that renders a labelled overlay panel. S | S |
| UI-b1-33 | S1 | Draw added items at full ghost strength with their content legible and centre the view on them. | S |
| UI-b1-42 | S3 | Ghost with transparent fill and dashed outline so wires show through, and mark affected wire ends. | S |
| UI-b1-56 | S2 | Live shape preview from first click in every draw tool, with dimensions on the shape. | M |
| UI-b2-02 | S1 | Draw the carried item at full opacity with a dashed bounding box, an anchor cross at the cursor and a live position readout; the inspector Position shows the carried coordinates. No "carrying" row. | M |
| UI-b2-04 | S2 | dimension only from the carried item's anchor to the cursor, offset clear of the item, with the value at its midpoint and no board-crossing line. | M |
| UI-b2-13 | S1 | handles at least 10pt squares (24pt hit area) in screen space, with the image outline and a "drag a corner" hint. | S |
| UI-b2-18 | S2 | inspector lists member count, point coordinates, and a "Done" affordance; label dimmed state ("editing group — Esc to exit"). | M |
| UI-b2-19 | S2 | dock the corner list in the inspector, highlight the matching vertex on row hover/focus, add Insert/Delete row buttons and a Done button. | M |
| UI-b2-23 | S2 | stage a realistic arc within the footprint bounds and fit the view; keep a compass/centre marker so the arc's centre is findable. | S |
| UI-b2-41 | S2 | live rectangle preview with "90.0 × 20.0 mm" at the cursor, layer named in words. | S |
| UI-b2-58 | S1 | stage each tool with a human-scale dimension (≥10 mm) on a clear area, draw the full preview (extension lines, arrows, text) at screen-legible weight with endpoint markers, and name steps plainly ("click the second point", "click to place the dimension line"). | M |
| UI-b4-03 | S2 | draw ghosts at true size with the real fill/line style, dim the underlying net while a tool runs, and keep the hint only beside the pointer (remove the status-bar duplicate). Stage tool scenes zoomed to the work area. | M |
| UI-b4-17 | S1 | Draw the import ghost at 40 percent opacity in the layer colour of its target (data colour), snapped inside the page, with a bounding outline and a dimension label; dim the existing sheet while importing. | M |
| UI-b4-19 | S2 | preview the true outline from the first corner (rectangle outline, table grid, text-box frame with "Text" placeholder), draw buses thick in the bus colour, and enlarge junction/no-connect ghosts with endpoint handles. | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `point-editor-arc-keep-radius` | D | 5 | Keep radius dragging | - |
| `footprint-text-box-point-editor` | D | 16 | edit text box points/text | U4f, W1A |
| `paste-carry` | C | 26 | click to place pasted footprint | W1A, W4A |
| `paste-image-carry` | D | 27 | click to place pasted image | U0e, W1A, W4A |
| `reference-image-point-editor` | D | 31 | edit image points / scale | U4c1, W1A |
| `agent-ghost-added` | D | 50 | Review an added text segment | - |
| `point-editor-anchors-debug` | D | - | Debug snap anchors | - |
| `reference-image-carry` | D | - | click to place reference image | U0e, W1A |
| `sheet-import-staged` | D | - | Import a sheet file | - |

## How the code works today

- Previews and carried ghosts are drawn in model units: the stroke is the item's own width (0.381 mm for a schematic wire), so at fit zoom it is under a pixel (UIT-08). The ghost painter is `shell/ghost_diff.rs`; tool previews are in `shell/tools/*`.
- Point-editor handles (UIT-26): `shell/vertex_pane.rs:250 overlay` and the handle painter of `shell/tools/` size handles in model units too; construction geometry (alignment lines, arc centres) is drawn at the same weight as the item and the labels have no backing.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 117 and 1494 (51 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 51 scenes of this package (list under Proof) into `docs/progress/u4a/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Shared preview style (UIT-08).** `preview_style(zoom) -> Style` returns a 2 px screen-space outline, 50 percent fill, endpoint markers and the live coordinate label; the draw tools, `footprint_place`, the carry ghost and `ghost_diff` call it. Remove the per-tool stroke widths.
6. **Shared handle pass (UIT-26).** Handles are 10 pt drawn and 24 pt hit in screen space, construction geometry at 35 percent alpha and clipped to the view, labels in a backed pill, debug text behind a flag (`KELVIN_DEBUG_HANDLES`, default off). The hit test uses the 24 pt size (check `board_pick_tests.rs` still passes).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `point-editor-arc-keep-radius`, `point-editor`, `point-editor-angles`, `point-editor-fixed-length`, `point-editor-arc-keep-center`, `point-editor-arc-keep-endpoints`, `point-editor-snap-lines`, `point-editor-extension-snaps`, `sheet-point-editor`, `sheet-line-point-editor`, `point-editor-anchors-debug`, `agent-ghost-added`, `proposal`, `draw-rectangle`, `draw-circle`, `draw-textbox`, `route-pair`, `paste-carry`, `duplicate-carry`, `microwave-gap-carry`, `reference-image-carry`, `paste-image-carry`, `reference-image-point-editor`, `group-point-editor`, `edit-vertices`, `footprint-point-editor`, `draw-table`, `draw-dim-aligned`, `draw-dim-orthogonal`, `draw-dim-center`, `draw-dim-radial`, `sheet-tool-symbol`, `sheet-tool-rectangle`, `sheet-tool-circle`, `sheet-tool-arc`, `sheet-tool-bezier`, `sheet-tool-rule-area`, `sheet-tool-table`, `sheet-tool-text-box`, `sheet-tool-sheet`, `sheet-from-file-corner`, `sheet-tool-bus-entry`, `sheet-tool-wire-start`, `sheet-tool-wire`, `sheet-tool-wire-bent`, `sheet-tool-junction`, `sheet-tool-no-connect`, `sheet-tool-label`, `label-staged`, `sheet-import-staged`, `sheet-tool-bus`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `point-editor-arc-keep-radius`, `point-editor`, `point-editor-angles`, `point-editor-fixed-length`, `point-editor-arc-keep-center`, `point-editor-arc-keep-endpoints`, `point-editor-snap-lines`, `point-editor-extension-snaps`, `sheet-point-editor`, `sheet-line-point-editor`, `point-editor-anchors-debug`, `agent-ghost-added`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Text collisions and fit (U4b); inspector content (U4c3).

## Owner decisions

_None._

## Dropped

_None._
