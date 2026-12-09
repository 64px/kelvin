# U4c1 Board: drawing, placing, arrays, zones

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1 (every row has its decision). The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | L, about 800 changed lines; two commits (zones and dimensions first) |
| Depends on | U1a, U4a, U4b, U0f |
| Blocks | none |
| Owns | `crates/app/src/shell/tools/draw*.rs`, `shell/tools/footprint_place.rs`, `shell/tools/draw_table.rs`, `shell/tools/draw_import.rs`, `shell/palette/form_zone.rs`, the array and barcode dialogs (`shell/palette/form*.rs`), `shell/tools/hint.rs` (lines of hints only) |
| Shares | `shell/tools/draw.rs` with U4a; `shell/tools/hint.rs` with W4A (which owns the hint mechanism). |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 19 findings (3 of severity S0 or S1) in the board editor tools that create items: lines, polygons, zones, vias, dimensions, barcodes, arrays, imported graphics. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4c1/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-42 | S2 | Create Array dialogs cover the board and preview nothing | `scene_table.rs:200` `create-array` | single |
| UI-b1-45 | S2 | Move courtyard conflict floods the screen red with no resolution affordance | `scene_table.rs:633` `move-courtyard-conflict` | single |
| UI-b1-48 | S2 | Ratsnest lines are hair-thin grey and the move scene carries a Delete toast | `scene_table.rs:639` `move-ratsnest` | single |
| UI-b1-57 | S2 | Characteristics and stackup tables overflow the board and overlap tracks | `scene_table.rs:711` `draw-characteristics` | single |
| UI-b1-59 | S3 | Placed barcode defaults to a 40 by 40 mm QR covering the board centre | `scene_table.rs:710` `draw-barcode-placed` | single |
| UI-b2-05 | S2 | Duplicate copy is clipped off the board edge with no warning | `scene_table.rs:731` `duplicate-carry` | single |
| UI-b2-07 | S2 | Re-hatch result covers components with no feedback at all | `scene_table.rs:742` `rehatch` | single |
| UI-b2-09 | S3 | Offset dialog fields float far from their labels; Esc chip unexplained | `scene_table.rs:749` `offset-tool` | single |
| UI-b2-14 | S2 | Error toast numbers contradict the inspector and offer no recovery | `scene_table.rs:780` `reference-image-point-editor` | single |
| UI-b2-37 | S3 | Import dialog section labels float far from fields; dropdown is a detached chevron button | `scene_table.rs:900` `draw-import-form` | single |
| UI-b2-39 | S3 | "Place at position" reveals unexplained magic X/Y defaults and shifts the whole dialog | `scene_table.rs:904` `draw-import-position` | single |
| UI-b2-42 | S2 | Committed table is a small thick black grid stamped over components; inspector duplicates Position and Start | `scene_table.rs:908` `draw-table-commit` | single |
| UI-b2-56 | S1 | Via tools run on the F.Silkscreen layer (black square in status bar) instead of copper | `scene_table.rs:938` `draw-via` | single |
| UI-b2-65 | S2 | Committed aligned dimension: black diagonal slashes the board, its value hides under the next tooltip | `scene_table.rs:947` `draw-dim-aligned-commit` | single |
| UI-b2-67 | S1 | Committed graphic polygon is a solid black opaque blob hiding the board | `scene_table.rs:952` `draw-polygon-commit` | single |
| UI-b2-68 | S1 | Zone tool starts with "no net" and never asks for one — a netless zone can be drawn to completion | `scene_table.rs:953` `draw-zone-idle` | single |
| UI-b2-69 | S2 | Netless zone commits happily and restarts with the same warning as a hint | `scene_table.rs:955` `draw-zone-commit` | single |
| UI-b2-75 | S3 | Rule-area preview is pixel-identical in style to the zone preview | `scene_table.rs:956` `draw-rule-area` | single |
| UI-b2-87 | S2 | Zone/rule-area settings dialogs open mid-draw; required Net/Name fields look disabled while empty | `scene_table.rs:973` `draw-zone-settings` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-42 | S2 | Keep the dialog (U1e decision) in the side-pane form of U1d, placed at the right edge so the board stays visible, and draw the live ghost of the array on the canvas as fields change; counts validated inline under the field. | S |
| UI-b1-45 | S2 | Courtyard conflict as outline + hatch (not solid flood), label "Overlapping C2 courtyard by 5.06 mm — move right to clear", and tint only the overlapping region. | M |
| UI-b1-48 | S2 | Ratsnest in a distinct dashed style with more contrast, never grey-on-grey; suppress stale toasts in staged move scenes and in general show toasts only for the action just taken. | S |
| UI-b1-57 | S2 | Constrain tables to the sheet, wrap/scale columns to fit, and place at a sane default size inside the board outline with a move handle. | M |
| UI-b1-59 | S3 | Read KiCad's default barcode size in `D:/kelvin/ref/kicad` (`grep -rn barcode pcbnew/tools`); keep KiCad's default and show the size in the idle hint with the field in the inspector. If KiCad's default is smaller than 40 mm, use it. | S |
| UI-b2-05 | S2 | Label the ghost "copy of U1" (the reference) and, when the copy falls outside the board outline, say so in the hint line. The copy position stays KiCad's offset. | S |
| UI-b2-07 | S2 | show a one-line summary ("Zone re-hatched · Undo") and render fresh hatch at zone opacity so contents stay legible; name the History entry "Re-hatch zone". | S |
| UI-b2-09 | S3 | left-align fields 16pt right of labels in a fixed two-column grid; drop the Esc chip (keep it only in the Cancel button tooltip). | S |
| UI-b2-14 | S2 | one consistent size everywhere, inline error under the Scale field with a "Set minimum size" button. | S |
| UI-b2-37 | S3 | A two-column grid of label and field rows (the inspector's `field_row`, U1a), section titles at 12 pt weight 500 muted with space above (no small caps, no letter-spacing), the chevron inside the field. | S |
| UI-b2-39 | S3 | Default X/Y to the board centre with a "Centre" reset button; reserve the space of the Options row so it does not jump; show the resulting bounding box once the file parses. | S |
| UI-b2-42 | S2 | draw new tables at silkscreen weight with a fill tint; keep one coordinate pair (origin) in the inspector; use a dropdown for colour with "Default" as its first item. | S |
| UI-b2-56 | S1 | entering Place Vias activates the current copper layer pair and says so ("Vias · top_layer/bottom_layer"); warn if the active layer is non-copper. | S |
| UI-b2-65 | S2 | Committed dimensions draw with extension lines, arrowheads and the value in the dimension layer colour at legible weight, value clear of the line. The tool stays active as in KiCad; the hint reads "click for another · Esc to finish". | M |
| UI-b2-67 | S1 | graphic polygons default to outline-only (fill none) with fill style in the tool options; preview must render the exact fill that will commit. | S |
| UI-b2-68 | S1 | entering Draw Filled Zones opens the net picker (anchored at cursor, as UI-b2-57) defaulting to the net under the pointer; the hint then reads "GND zone · click the first corner". | M |
| UI-b2-69 | S2 | KiCad allows a zone without a net: the commit stays allowed. The zone settings dialog's net picker defaults to the net under the first click; after commit a netless zone gives one status message with an "Assign net…" action (W4A routes it), not a repeated warning. | S |
| UI-b2-75 | S3 | rule areas preview with dashed outline + hatch tint and a "Rule area" tag at the cursor; zones keep solid red. | S |
| UI-b2-87 | S2 | collect name/net in the cursor-anchored picker before drawing (UI-b2-68); in dialogs, required empty fields are white with placeholder text; move Zone Manager to a menu command. | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `draw-polygon-commit` | C | 6 | place next polygon | W4A |
| `draw-zone-settings` | C | 23 | set zone name/net/fill | U2b |
| `reference-image-point-editor` | D | 31 | edit image points / scale | U4a, W1A |

## How the code works today

- Each tool is an `Edit` state in `shell/tools/`; the idle hint and the on-canvas card come from `tools/hint.rs` and the per-tool card files; zone creation opens the zone settings dialog at the first click as KiCad does (`shell/palette/form_zone.rs`). Dialogs come from the palette form (U1a's frame) or from hand-built views.
- KiCad first: UI-b2-67 (polygon fill), UI-b2-56 (via on F.Silkscreen), UI-b2-68 and UI-b2-87 (zone flow) are checked against KiCad's tools before any change (see the table).
- The scenes of this package are registered in `shell/scene_table.rs` between lines 200 and 974 (34 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 34 scenes of this package (list under Proof) into `docs/progress/u4c1/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Zone flow (UI-b2-68, UI-b2-87, UI-b2-69).** Keep KiCad's order (the settings dialog opens at the first click). Inside the dialog: the net picker defaults to the net under the click, required fields are not drawn disabled, one warning instead of two.
6. **Polygon fill (UI-b2-67).** Read the default in `ref/kicad/pcbnew/tools/drawing_tool.cpp`; if KiCad's polygon is filled by default, Kelvin matches and the finding is closed as parity; otherwise the table row stands.
7. **Via on F.Silkscreen (UI-b2-56).** Place a via with the drawing tool in KiCad's logic (`ref/kicad/pcbnew/tools/drawing_tool.cpp` via layer rules); if KiCad also puts the via on the active layer's silk, close as parity, else fix the layer the tool uses.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `create-array`, `create-array-circular`, `create-array-error`, `move-courtyard-conflict`, `move-ratsnest`, `move-track-ratsnest`, `draw-characteristics`, `draw-stackup`, `draw-characteristics-commit`, `draw-stackup-commit`, `draw-barcode-placed`, `duplicate-carry`, `rehatch`, `offset-tool`, `reference-image-point-editor`, `draw-import-form`, `draw-import-dxf`, `draw-import-error`, `draw-import-browse`, `draw-import-position`, `draw-table-commit`, `draw-via`, `draw-via-nets`, `draw-via-commit`, `draw-via-track`, `draw-dim-aligned-commit`, `draw-polygon-commit`, `draw-polygon`, `draw-zone-idle`, `draw-zone`, `draw-zone-commit`, `draw-rule-area`, `draw-zone-settings`, `draw-rule-area-settings`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `create-array`, `create-array-circular`, `create-array-error`, `move-courtyard-conflict`, `move-ratsnest`, `move-track-ratsnest`, `draw-characteristics`, `draw-stackup`, `draw-characteristics-commit`, `draw-stackup-commit`, `draw-barcode-placed`, `duplicate-carry`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Routing and tuning (U4c2); inspector (U4c3); preview style (U4a).

## Owner decisions

_None._

## Dropped

_None._
