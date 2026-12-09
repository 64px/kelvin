# U4h 3D viewer and its dialogs

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | S, about 300 changed lines |
| Depends on | U0c, U1a, U2c, U0f |
| Blocks | none |
| Owns | `crates/app/src/viewer3d/` (`appearance.rs`, `export_dialog.rs`, `export.rs`, `look_bar.rs`, `studio.rs`, `switcher.rs`, `strip.rs`), `shell/export_3d.rs` |
| Shares | `viewer3d/studio.rs:444` with U3c (the capture error); `viewer3d/appearance.rs` with U2c. |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 3 findings (0 of severity S0 or S1) in the 3D appearance panel, the export dialog and the command palette rows of the viewer. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: 3D scenes on a machine without the stock model folders (the not-found pill is a correct state)
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b4-26 | S2 | 3D appearance controls overflow and carry three names | `scene_table.rs:1586` `3d-appearance-presets` | single |
| UI-b4-29 | S2 | Export 3D dialog omits the destination and button says OK | `scene_table.rs:1628` `3d-export` | single |
| UI-b4-35 | S2 | Duplicate palette rows and three-dot menus | `scene_table.rs:1692` `3d-palette` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b4-26 | S2 | scroll the panel body with a fade, keep Display Options pinned, unify on "Layer preset" everywhere, and label the active background/style in the bottom-right segmented cluster. | M |
| UI-b4-29 | S2 | add Destination (prefilled project folder + filename) and format fields, label the button "Export PNG", show lock state, warn on non-uniform scale, format DPI as integer. | M |
| UI-b4-35 | S2 | merge duplicate keymap rows into one command listing both shortcuts, mark the active grid state with the checkmark on its own row, convert "..." to "…" at display time. | S |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- The appearance panel (`appearance.rs`) lists presets, display options and the background and style controls; the export dialog is `export_dialog.rs` (`3d-export` scenes); the duplicate palette rows (UI-b4-35) come from the keymap rows of the 3D viewer and the grid menu.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 1581 and 1712 (12 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 12 scenes of this package (list under Proof) into `docs/progress/u4h/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `3d-appearance-presets`, `3d-viewports`, `3d-switcher`, `3d-dark-lab`, `3d-warm-desk`, `3d-cad`, `3d-diffuse`, `3d-export`, `3d-export-dialog`, `3d-palette`, `3d-menu`, `gerber-menu`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `3d-appearance-presets`, `3d-viewports`, `3d-switcher`, `3d-dark-lab`, `3d-warm-desk`, `3d-cad`, `3d-diffuse`, `3d-export`, `3d-export-dialog`, `3d-palette`, `3d-menu`, `gerber-menu`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Machine setup of the models and AA (U0c); the capture error text (U3c); dark 3D glare (U5).

## Owner decisions

_None._

## Dropped

_None._
