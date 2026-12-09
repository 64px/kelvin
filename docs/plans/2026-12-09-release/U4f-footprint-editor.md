# U4f Footprint editor, wizard, pad table

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 500 changed lines |
| Depends on | U0d, U1a, U4b, U0f |
| Blocks | none |
| Owns | `crates/app/src/footprint_editor/` (`mod.rs`, `libraries.rs`), `dialogs/pcb/footprint_wizard.rs`, `fp_fields/`, `pad_table/`, `footprint_assignment/`, `footprint_viewer/` |
| Shares | `dialogs/pcb/footprint_wizard.rs` with U1b (the frame). |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 9 findings (3 of severity S0 or S1) in the footprint editor, its libraries panel, the wizard and the pad table. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: the footprint wizard's live preview if Kelvin has none (a feature, not in this release: written as `unverified:` in the progress file)
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b1-05 | S2 | Footprint Associations has Close and Cancel doing the same thing, swapped sides | `scene_table.rs:344` `footprint-associations` | single |
| UI-b1-19 | S2 | Footprint Wizard has two footers and nonsense parameter labels | `scene_table.rs:460` `footprint-wizard` | single |
| UI-b2-25 | S1 | Inspector title text overlaps itself in the text box editor | `scene_table.rs:842` `footprint-text-box-point-editor` | single |
| UI-b2-26 | S2 | Dimension editor: units say Inches while every number is mm, and text collides with value | `scene_table.rs:850` `footprint-dimension-point-editor` | single |
| UI-b2-28 | S1 | Footprint text table is drawn off-screen below the viewport | `scene_table.rs:864` `footprint-text-table` | single |
| UI-b2-81 | S3 | 3D preview: model sits on a cropped board fragment with an unexplained gizmo | `scene_table.rs:966` `place-footprint-chooser-3d` | single |
| UI-b6-18 | S2 | Assign Footprints: seven actions in the header, three save paths in the footer, no primary hierarchy | `scene_table.rs:1991` `footprint-assignment` | single |
| UI-b6-22 | S2 | Assigned state is visually identical to unassigned, and "0 changed" contradicts the scene name | `scene_table.rs:1995` `footprint-assignment-assigned` | single |
| UI-b7-11 | S1 | Field Layer dropdown lists copper layers only | `scene_table.rs:2231` `footprint-fields-layers` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b1-05 | S2 | Remove "Cancel". Keep a single "Close" button at bottom right. | S |
| UI-b1-19 | S2 | Labels "Exposed pad on/off" and "Width" with "mm" inside the field (U2f); one footer (Back, Next, Cancel, primary) through U1b; remove "139 added" from the dialog. The live preview exists in KiCad's wizard: the executor checks whether Kelvin draws it; if it does, only the layout changes, if not, the gap is written as `unverified:` in the progress file (a new feature, not in this release). | M |
| UI-b2-25 | S1 | single-line header with ellipsis ("‘TO-92 pin 1 left’ on F.Fab") and the kind ("Text Box") as a fixed right-aligned subtitle. | S |
| UI-b2-26 | S2 | show the measured value in both units in the inspector ("0.2000 in · 5.0800 mm"), rename Units Format rows to KiCad's exact terms, and offset dimension text clear of the value text. | S |
| UI-b2-28 | S1 | Frame the new table in the view after drawing it; label the two origins "Table origin" and "Cursor start". | S |
| UI-b2-81 | S3 | fit the model (not the host board) in the pane with margin; label the gizmo "drag to rotate" on hover. | S |
| UI-b6-18 | S2 | One primary "Save to Schematic" (writes file too, stated in subtext); OK removed. "Remove all 63 assignments" with count + confirm. | M |
| UI-b6-22 | S2 | "1 changed" in footer, changed rows get a dot/marker, toast "C1 → CP_Axial… Undo" per principles §4. | M |
| UI-b7-11 | S1 | list all board layers with the current value pinned first and checked; allow free angle entry with "°" in the cell. | S |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `footprint-text-box-point-editor` | D | 16 | edit text box points/text | U4a, W1A |
| `footprint-text-table` | D | 25 | draw/edit footprint table | U4b, W1A |
| `footprint-assignment-pins` | D | - | Search footprints by pin functions | U0d |
| `footprint-fields-layers` | D | - | Put field on correct layer | - |

## How the code works today

- The footprint editor is `footprint_editor/mod.rs` and `libraries.rs`; the wizard dialog is `dialogs/pcb/footprint_wizard.rs` (KiCad's footprint wizard port); `scene_table.rs` entries `footprint-*`. The text table tool is drawn by the board tool `draw_table.rs`.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 344 and 2232 (16 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 16 scenes of this package (list under Proof) into `docs/progress/u4f/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `footprint-associations`, `footprint-wizard`, `footprint-wizard-page-2`, `footprint-text-box-point-editor`, `footprint-dimension-point-editor`, `footprint-text-table`, `place-footprint-chooser-3d`, `footprint-assignment`, `footprint-assignment-loading`, `footprint-assignment-equ`, `footprint-assignment-filtered`, `footprint-assignment-assigned`, `footprint-assignment-3d`, `footprint-assignment-pins`, `footprint-fields-layers`, `footprint-fields-orientation`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `footprint-associations`, `footprint-wizard`, `footprint-wizard-page-2`, `footprint-text-box-point-editor`, `footprint-dimension-point-editor`, `footprint-text-table`, `place-footprint-chooser-3d`, `footprint-assignment`, `footprint-assignment-loading`, `footprint-assignment-equ`, `footprint-assignment-filtered`, `footprint-assignment-assigned`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Fit (U4b), dialog frame (U1b), confirm and checker buttons (U2e).

## Owner decisions

_None._

## Dropped

_None._
