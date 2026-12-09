# U4d Schematic screens

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 550 changed lines |
| Depends on | U0d, U1a, U4a, U0f |
| Blocks | none |
| Owns | `crates/app/src/shell/sheet*.rs`, `shell/tools/sheet_draw.rs`, `shell/tools/block.rs`, the bus-migration and unfold cards, the symbol-simulation marking in the schematic painter (`crates/render/src/sch`) |
| Shares | `crates/render/src/sch` with U4b. |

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

- Every finding in the table below is fixed in the picture, not in the code alone: 11 findings (4 of severity S0 or S1) in the schematic editor: tables, buses, sheet tools, simulation marks, hierarchical labels. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4d/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-16 | S1 | Schematic bounding boxes render as grey blobs | `scene_table.rs:234` `sheet-bounding-boxes` | single |
| UI-b1-28 | S3 | Migrate Buses uses cryptic chips and a singular button for a table | `scene_table.rs:565` `migrate-buses` | single |
| UI-b2-15 | S2 | Selected table is a board-wide red outline; cells are indistinguishable | `scene_table.rs:796` `table-cells-selected` | single |
| UI-b2-30 | S3 | Paper-size buttons wrap raggedly; preview title block is illegible red scribble | `scene_table.rs:876` `page-settings-schematic` | single |
| UI-b2-128 | S3 | Symbol Unit submenu: letters A–D "already placed" with check only on A; inspector says Unit 1 | `scene_table.rs:1078` `context-symbol-units` | single |
| UI-b3-16 | S2 | Select-connection dialog: the only clear action is Cancel | `scene_table.rs:1129` `select-connection-pins` | single |
| UI-b3-56 | S1 | Simulation marking renders as grey ghost squares | `scene_table.rs:1434` `sheet-sim-marked` | single |
| UI-b4-08 | S1 | Design-block flow fails before it starts | `scene_table.rs:1450` `sheet-chooser-blocks` | single |
| UI-b4-10 | S1 | A thick red diagonal line crosses drag scenes unexplained | `scene_table.rs:1500` `sheet-tool-drag` | single |
| UI-b4-13 | S2 | Unfold changes tool and words mid-task | `scene_table.rs:1496` `sheet-unfold-menu` | single |
| UI-b4-21 | S2 | Synchronize dialog columns misalign; template words unexplained | `scene_table.rs:1504` `sheet-sync` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-16 | S1 | Draw boxes as unfilled outlines (1 pt, semi-transparent) with the item reference at the top-left corner; never fill. S | S |
| UI-b1-28 | S3 | Label the chips with the outcome ("Rename DATA[0..7] to DATA[7..0]"), button "Migrate 1 bus" with the count in the label, and zoom the canvas to the affected labels. No minimap. | S |
| UI-b2-15 | S2 | Selected table: hairline cell dividers and an opaque cell fill above board content, the active cell with a labelled border; the red outline is the table's own bounding box, not the board's. No dimming of the board. | M |
| UI-b2-30 | S3 | two-column fixed-width list of paper sizes with dimensions right-aligned, selection check; preview at legible scale showing border + title block lines, updating on selection. | M |
| UI-b2-128 | S3 | one notation ("Unit A (1)"), checkmark = the unit of the selected instance, "(placed)" suffix only where true. | S |
| UI-b3-16 | S2 | Primary button filled dark when enabled, pale only when disabled, plus the reason inline ("Select at least one pin"). | S |
| UI-b3-56 | S1 | Read how `ref/kicad/eeschema/sch_painter.cpp` draws a symbol excluded from simulation; if KiCad draws the same grey, keep it and add the state to the panel and to the symbol's tooltip; if not, port KiCad's drawing. Stage the scene at the symbols, not at the title block (U0d). | M |
| UI-b4-08 | S1 | empty state should be one sentence plus one primary button "Create library…" (path prefilled in the project folder); disable Save actions until a library exists and say why inline; keep one button set for sheet and board with contextual labels. | L |
| UI-b4-10 | S1 | if it is a drag vector, draw it dashed, thin, in the accent colour with the item's name; if it is a collision indicator, pair it with words ("J1 overlaps U2 — release inside the sheet"). Remove it if it is stray geometry. | S |
| UI-b4-13 | S2 | Keep the task name in the status bar ("Unfold USB.DP — place the D3 label"), a Cancel button in the popover, and collapse the bus inspector when unfolding starts. | S |
| UI-b4-21 | S2 | one table with columns Name / Pin side / Label side / State, buttons per row group under their column, rename templates to "Copy label name to pin" / "Copy pin name to label", add Esc and a footer with Undo hint. | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `sheet-bounding-boxes` | D | 8 | Debug sheet bounding boxes | - |
| `sheet-chooser-blocks` | D | 21 | Place a design block | W4B |
| `sheet-design-blocks` | C | 33 | Save or place a design block | U2b, W4B |
| `sheet-sim-marked` | D | - | Mark simulation exclusions | - |
| `sheet-tool-drop` | D | - | Drop a dragged wire | - |
| `table-cell-point-editor` | D | - | move/resize table cell point | U0d, W1A |
| `update-schematic-from-pcb` | D | - | Merge PCB changes back | - |

## How the code works today

- The schematic painter is in `crates/render/src/sch`; tools are in `shell/tools/` and `shell/sheets/`. KiCad-first decisions: UI-b3-56 (simulation marking) is read against `sch_painter.cpp`; UI-b2-15 (tables) against `sch_table.cpp`/`SCH_PAINTER::draw(SCH_TABLE)`.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 234 and 1504 (22 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 22 scenes of this package (list under Proof) into `docs/progress/u4d/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `sheet-bounding-boxes`, `migrate-buses`, `migrate-buses-accepted`, `table-cells-selected`, `table-cell-point-editor`, `page-settings-schematic`, `page-settings-board`, `context-symbol-units`, `select-connection-pins`, `import-symbols`, `schematic-setup-import`, `sheet-sim-marked`, `sheet-sim-unmarked`, `sheet-chooser-blocks`, `sheet-design-blocks`, `board-design-blocks`, `sheet-tool-drag`, `sheet-tool-drop`, `sheet-unfold-menu`, `sheet-unfold-group`, `sheet-tool-unfold`, `sheet-sync`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `sheet-bounding-boxes`, `migrate-buses`, `migrate-buses-accepted`, `table-cells-selected`, `table-cell-point-editor`, `page-settings-schematic`, `page-settings-board`, `context-symbol-units`, `select-connection-pins`, `import-symbols`, `schematic-setup-import`, `sheet-sim-marked`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Symbol-editor findings (U4e).

## Owner decisions

_None._

## Dropped

- UI-b3-14 ("Update schematic from PCB"): dropped. The picture `update-schematic-from-pcb` shows a normal dialog; the examiner's claim does not hold in the picture opened by this plan's writer. If the examiner meant the report wording, U3a covers it.
