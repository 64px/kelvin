# U4g Gerber viewer

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 650 changed lines |
| Depends on | U0e, U2c, U2g, U3c, U0f |
| Blocks | none |
| Owns | `crates/app/src/gerbview/` (`display.rs`, `panel.rs:139`, `measure.rs`, `inspect.rs`, `load.rs`, `list.rs`, `print.rs`, `strip.rs`, `zoom.rs`) |
| Shares | `gerbview/print.rs` with U2c (controls); `gerbview/load.rs` with U3c (reload errors). |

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

- Every finding in the table below is fixed in the picture, not in the code alone: 9 findings (2 of severity S0 or S1) in the Gerber viewer: layers, display modes, measuring, page, print, reload. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: the Gerber canvas itself keeps KiCad's per-layer colours (porting rule), so it is graded on the chrome around it, which reaches A
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b4-30 | S1 | Gerber measure draws a line but reports no distance | `scene_table.rs:1743` `gerber-measure` | single |
| UI-b4-31 | S1 | Gerber reload empties the viewer and dumps three paths | `scene_table.rs:1723` `gerber-reload` | UIT-29 |
| UI-b4-34 | S3 | Gerber crosshair spans the entire window | `scene_table.rs:1698` `gerber-grid-cursor` | single |
| UI-b5-04 | S2 | Sketch-all draws every layer as thin red/blue outlines until nothing is legible | `scene_table.rs:1775` `gerber-sketch-all` | single |
| UI-b5-07 | S3 | Undoing a Gerber clear gives no visible confirmation | `scene_table.rs:1787` `gerber-cleared-undo` | single |
| UI-b5-07x | S3 | (extends UI-b5-07) Undoing clear-all also gives no confirmation | `scene_table.rs:1792` `gerber-cleared-all-undo` | single |
| UI-b5-11 | S3 | A4/A3 pages carry a blank, illegible KiCad title block | `scene_table.rs:1813` `gerber-page-a4` | single |
| UI-b5-17 | S2 | KiCad-colours mode blacks out the canvas, explains itself only in a fading toast, and spells "colours" | `scene_table.rs:1848` `gerber-kicad` | single |
| UI-b5-19 | S2 | Page-size palette lists opaque ANSI letters and a truncated disabled row, plus a stray test command | `scene_table.rs:1842` `gerber-page-palette` | UIT-09 |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b4-30 | S1 | label the measurement at its midpoint ("42.18 mm") and pin ΔX/ΔY in the status bar while the tool is active; Esc clears. | S |
| UI-b4-31 | S1 | reload atomically (keep old layers until new ones load), list missing files by basename with "Locate…" per file, and never clear the view on failure. | M |
| UI-b4-34 | S3 | clip crosshairs to the canvas rect (same behaviour as the schematic cursor). | S |
| UI-b5-04 | S2 | In sketch-all dim the non-active layers to 25 percent opacity, thicken the active layer, and honour each layer's eye state. | M |
| UI-b5-07 | S3 | The restored file reappears in the layer list with its row flashing; no toast (W4A: the picture answers). | S |
| UI-b5-07x | S3 | Toast "21 Gerber files restored" in the status bar/toast area for 3 s. | S |
| UI-b5-11 | S3 | Omit the title block in Gerber page view (KiCad gerbview shows page size, not a schematic title block), and label paper size in the status bar. | S |
| UI-b5-17 | S2 | US "colors" everywhere; persistent status-bar chip "Layer colors: KiCad" with a way back to Kelvin colors. | S |
| UI-b5-19 | S2 | Label sizes with mm ("A (ANSI) 11×17 in"), mark the current size with a check, remove the test command from the human palette, wrap the Page Settings reason. | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `gerber-sketch-all` | D | 42 | Inspect every Gerber layer at once | U2g, W1A |
| `gerber-measure` | D | - | Measure a Gerber distance | - |
| `gerber-reload` | D | - | Reload Gerber files | - |

## How the code works today

- The viewer reads layers into `list.rs`/`load.rs`, draws through `crates/render/src/gerber`, and shows modes in `panel.rs` (`display.rs` the options). Reload (`load.rs`) clears the viewer first and then reads, which is why a failed reload leaves an empty canvas (UI-b4-31).
- The scenes of this package are registered in `shell/scene_table.rs` between lines 1698 and 1849 (12 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 12 scenes of this package (list under Proof) into `docs/progress/u4g/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Reload (UI-b4-31).** Read the new layers into a second list; swap only when all are read; on failure keep the old layers and list the missing files by file name with a "Locate…" button per file (the error text from U3c's `explain`).
6. **Measure (UI-b4-30).** The measurement label at the midpoint ("42.18 mm") in the user's unit (U2f) and ΔX/ΔY in the status bar while the tool is active; Esc clears. Crosshair clipped to the canvas (UI-b4-34).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `gerber-measure`, `gerber-reload`, `gerber-grid-cursor`, `gerber-sketch-all`, `gerber-cleared-undo`, `gerber-cleared-all-undo`, `gerber-page-a4`, `gerber-page-a3`, `gerber-kicad`, `gerber-page-kicad`, `gerber-palette`, `gerber-page-palette`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `gerber-measure`, `gerber-reload`, `gerber-grid-cursor`, `gerber-sketch-all`, `gerber-cleared-undo`, `gerber-cleared-all-undo`, `gerber-page-a4`, `gerber-page-a3`, `gerber-kicad`, `gerber-page-kicad`, `gerber-palette`, `gerber-page-palette`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Gerber colours (KiCad parity: unchanged); mode chips and the display-state names (U2g); print dialog controls (U2c).

## Owner decisions

_None._

## Dropped

_None._
