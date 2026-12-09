# U4c2 Board: routing, tuning, measuring

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 500 changed lines |
| Depends on | U1a, U4a, U2g, U0f |
| Blocks | none |
| Owns | `crates/app/src/shell/tools/meander.rs`, `shell/tools/measure.rs`, `shell/tools/net_collision.rs`, `shell/tools/microwave_line.rs`, `shell/tools/via_net_card.rs`, `shell/tools/via_card.rs`, `shell/tools/autoroute_card.rs`, `shell/tools/route.rs` and `shell/tools/route_hud.rs` (the tune HUD and chips), tune and route hints |
| Shares | `shell/tools/construction.rs` with U4a; the route job card is R0b's. |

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

- Every finding in the table below is fixed in the picture, not in the code alone: 15 findings (0 of severity S0 or S1) in routing, tuning, microwave and measuring tools and their cards. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4c2/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b1-46 | S3 | Craft guides: magenta line spans the board, label is a tiny pill | `scene_table.rs:634` `craft-guides` | single |
| UI-b1-54 | S2 | Track sizes popover contradicts itself: header, field and tooltip give three widths | `scene_table.rs:682` `route-sizes` | single |
| UI-b1-55 | S3 | Layer-pair popover: two check lists side by side with different meanings | `scene_table.rs:688` `layer-pair` | single |
| UI-b1-63 | S3 | Highlighted nets are not visibly highlighted | `scene_table.rs:673` `route-highlight` | single |
| UI-b2-10 | S2 | Microwave line preview has no length or clearance readout | `scene_table.rs:754` `microwave-line-preview` | single |
| UI-b2-11 | S2 | Microwave gap inspector shows REF** at 0,0 with unexplained orange toggles | `scene_table.rs:759` `microwave-gap-carry` | single |
| UI-b2-33 | S2 | Microwave polygon dialog help text is truncated mid-sentence; At field format is code-like | `scene_table.rs:892` `microwave-polygon-file` | single |
| UI-b2-71 | S3 | Tune length readout chip is detached from the meander it measures | `scene_table.rs:958` `tune-preview` | single |
| UI-b2-72 | S3 | Tune commit toast length (135.246 mm) matches no preview the user saw here (101.684 mm) | `scene_table.rs:959` `tune-commit` | single |
| UI-b2-74 | S2 | "169 items changed" for tuning one track — bulk-change count with no breakdown | `scene_table.rs:960` `tune-drag` | single |
| UI-b2-76 | S2 | Inspector layer (bottom_layer) contradicts the status-bar layer chip (top_layer) | `scene_table.rs:961` `tune-click` | single |
| UI-b2-78 | S3 | Target length/delay defaults (50 mm / 750 ps) appear with no derivation or warning | `scene_table.rs:963` `tune-settings-target` | single |
| UI-b2-85 | S3 | Pair tuning chip does not say whether 35.996 mm is per-track or pair total | `scene_table.rs:971` `tune-pair-preview` | single |
| UI-b2-86 | S2 | Skew preview chip reads "0.000 mm tuned" while a skew bump is visibly being added | `scene_table.rs:972` `tune-skew-preview` | single |
| UI-b7-28 | S3 | Router settings controls are indented and the dialog reflows by mode | `scene_table.rs:2284` `route-settings` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b1-46 | S3 | Draw the guide only between the aligned items' bounding boxes, with end ticks on the items it relates, and a larger label at the midpoint in foreground text on the canvas background. | S |
| UI-b1-54 | S2 | One source of truth: header shows the effective width for the current net, custom fields prefill it, class rows are labelled ("Power 0.50 mm") and selectable, and range errors state the range ("0.05 to 10 mm"). | M |
| UI-b1-55 | S3 | One list "Route between [Top layer ▾] and [Bottom layer ▾]" dropdowns, presets labelled and below, in a popover anchored to the layer control it belongs to. | S |
| UI-b1-63 | S3 | Highlighted net at full saturation with others dimmed to 30%, plus a small label at the cursor naming the net; two-net highlight colours each net differently with a legend. | M |
| UI-b2-10 | S2 | show "Length 12.30 mm · Gap 0.25 mm" beside the preview following the pointer. | M |
| UI-b2-11 | S2 | show carried position live; use the neutral on/off switch colour for benign defaults and reserve orange/red for warnings. | S |
| UI-b2-33 | S2 | shorten the help to two complete sentences in a wrapping text block; replace "[0,0]" with separate X/Y fields (mm) as in the import dialog. | S |
| UI-b2-71 | S3 | chip attached to the meander's end point following the drag, showing "101.684 mm · target 100 mm (+1.684)"; hint beside pointer. | S |
| UI-b2-72 | S3 | commit exactly the previewed geometry; if staging differs, that is a staging bug — but the UI fix is a toast that repeats target vs achieved ("135.246 mm · target 135 mm"). | S |
| UI-b2-74 | S2 | toast detail "Track retuned to 135.246 mm (169 segments/arcs)"; status bar names the active tool. | S |
| UI-b2-76 | S2 | No behaviour change (KiCad does not switch the active layer on selection): the status chip reads "Active layer: top_layer"; the inspector row is labelled "Layer" and is the object's layer. | S |
| UI-b2-78 | S3 | Default the target from the length of the track under tuning with the caption "from this track", else the last used value; the delay field adds the translation at the chosen velocity. | S |
| UI-b2-85 | S3 | The executor reads what the engine value means (`crates/engine/src/core` tuning result) and writes the chip as "<value> mm per track · skew <value> mm" or the true semantics, with the target. | S |
| UI-b2-86 | S2 | chip shows both added length and resulting skew ("+1.240 mm added · skew 0.000 mm"). | S |
| UI-b7-28 | S3 | align controls to one column x = label width + 16, and animate/reserve the Shove section's height so toggles never move. | S |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- Each tool has a card file (`*_card.rs`) and an idle hint; the tuning chips (`tune-drag`, `tune-click`) read the engine's tuning result; the status bar shows the active layer (`hud.rs`) while the inspector shows the selected object's layer.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 634 and 2285 (26 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 26 scenes of this package (list under Proof) into `docs/progress/u4c2/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `craft-guides`, `craft-guides-short`, `craft-guides-long`, `craft-guides-rows`, `route-sizes`, `route-sizes-error`, `route-sizes-walk`, `layer-pair`, `layer-pair-inner`, `layer-pair-presets`, `route-highlight`, `highlight-two-nets`, `clarify-highlight`, `microwave-line-preview`, `microwave-gap-carry`, `microwave-polygon-file`, `tune-preview`, `tune-commit`, `tune-drag`, `tune-click`, `tune-settings-target`, `tune-settings-delay`, `tune-pair-preview`, `tune-skew-preview`, `route-settings`, `route-settings-shove`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `craft-guides`, `craft-guides-short`, `craft-guides-long`, `craft-guides-rows`, `route-sizes`, `route-sizes-error`, `route-sizes-walk`, `layer-pair`, `layer-pair-inner`, `layer-pair-presets`, `route-highlight`, `highlight-two-nets`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- The route job card, result and numbers: R0a to R0e. Preview style: U4a.

## Owner decisions

_None._

## Dropped

_None._
