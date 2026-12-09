# U4c3 Board: inspector and multi-selection

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 500 changed lines |
| Depends on | U2f, U2b, U4b, U0f |
| Blocks | none |
| Owns | `crates/app/src/shell/inspector.rs:381 view`, `:67 switch`, `shell/inspector/` |
| Shares | `shell/inspector.rs` with U2f (net display and numbers); this package goes after it. |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 15 findings (0 of severity S0 or S1) in the board and schematic inspector with several items selected, and the mixed-value display. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4c3/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-17 | S2 | Board bounding boxes run off the top and under panels | `scene_table.rs:225` `board-bounding-boxes` | single |
| UI-b0-24 | S3 | Layers panel explains none of its numbers | `scene_table.rs:4` `default` | single |
| UI-b0-26 | S2 | Colour picker is a foreign (wx-style) dialog with unlabelled preview | `scene_table.rs:68` `net-row-colors` | single |
| UI-b0-48 | S2 | Layer presets blank the board without saying so, and order differs per surface | `scene_table.rs:263` `layer-presets` | single |
| UI-b0-50 | S3 | Inspector repeats "Mixed"/"—" and switches sides between surfaces | `scene_table.rs:261` `move-free-pad` | UIT-33 |
| UI-b1-03 | S2 | Zone Manager preview is a useless tiny diagram | `scene_table.rs:332` `zone-manager` | single |
| UI-b1-10 | S2 | Find bar is cramped, cryptic, and hides scope in a "More" expander | `scene_table.rs:345` `find` | single |
| UI-b1-12 | S3 | Get and Move Footprint chips overflow the reference prefix logic | `scene_table.rs:412` `get-footprint` | single |
| UI-b1-18 | S2 | Entering a board group leaves a banner over the board and an empty inspector | `scene_table.rs:459` `board-group-entered` | single |
| UI-b1-25 | S3 | Assign Netclass defaults a data net to Power and dead-ends at Setup | `scene_table.rs:559` `assign-netclass` | single |
| UI-b1-36 | S2 | KiCad colour schemes make text unreadable (classic green especially) | `scene_table.rs:603` `kicad-colors` | single |
| UI-b1-38 | S2 | Old-skool via colour on makes pads blank white holes | `scene_table.rs:613` `old-skool-via-color` | single |
| UI-b2-16 | S2 | Multi-object inspector mixes table geometry with text properties and empty Text | `scene_table.rs:796` `table-cells-selected` | UIT-33 |
| UI-b2-52 | S2 | Multi-object inspector is a wall of "Mixed" that hides the objects it claims to describe | `scene_table.rs:929` `autoplace-selected` | UIT-33 |
| UI-b2-126 | S3 | Zone inspector: unnamed zone shows "—" (the mixed-values sentinel) and labels truncate under submenus | `scene_table.rs:1074` `context-zone` | UIT-33 |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-17 | S2 | Same canvas clip as UI-b0-02; outline-only boxes with labels (see UI-b0-16). S | S |
| UI-b0-24 | S3 | Label mask opacity ("30% opacity" on hover at minimum), give counts a tooltip ("13 technical layers"), enlarge eye hit targets to 24 pt. S | S |
| UI-b0-26 | S2 | Rebuild on Kelvin tokens: swatch grid + hex field + sliders, labelled "Current / New" previews with a divider, Cancel left / "Use colour" right. M | S |
| UI-b0-48 | S2 | One canonical ordering everywhere; a transient "Assembly review preset — 3 layers shown" banner with "Show all layers" action; switcher highlight always equals the applied preset. S | S |
| UI-b0-50 | S3 | Collapse empty inapplicable rows (show behind a "Show empty fields" toggle); one mixed-value summary line; toggles always trailing their label. S | S |
| UI-b1-03 | S2 | Draw the actual zones to scale in the preview, coloured by layer, with the selected zone highlighted and the fill order labelled. Rename "(unnamed)" rows to "Unnamed zone · GND · bottom_layer" with an inline rename. | M |
| UI-b1-10 | S2 | Icon buttons with tooltips for case/word/regex, labelled pressed states, scope as a labelled popover with checkboxes, and keep the canvas undimmed with the match ringed. | M |
| UI-b1-12 | S3 | Sort exact match first and label the group "Matches for R1", keep the footer order Cancel-left/primary-right consistent with siblings, and add one hint line "Then click to place it back." | S |
| UI-b1-18 | S2 | Replace the floating banner with a breadcrumb bar pinned above the canvas ("Board / Group_1 · 2 items · Done") with a Done button, and show group properties (name, members) in the inspector. | M |
| UI-b1-25 | S3 | Default to the net's current class, show each class with its track width ("Power · 0.50 mm"), and make the footnote a button opening the right Setup page. | S |
| UI-b1-36 | S2 | Audit each legacy scheme's text colours against its background for contrast, dimming fields (Reference/Value) that fall below threshold. | M |
| UI-b1-38 | S2 | Keep pad numbers at full contrast in both modes (numbers in foreground over the thermal relief), and scope the setting to vias only. | S |
| UI-b2-16 | S2 | group as Table (columns/rows, cell text field) / Text style; show the actual cell text in an editable field, and "-- mixed values --" per glossary where cells differ. | M |
| UI-b2-52 | S2 | lead with a member list (refs + values, click to select one), then shared properties; use one mixed convention. | M |
| UI-b2-126 | S3 | Empty names show "(none)" in muted ink (the one spelling of U4c3 step 1). | S |

### Screens this package must lift

_No D-graded screen and no screen of the fifty worst depends on this package alone._

## How the code works today

- UIT-33. `shell/inspector.rs:381 view` shows one row per property for the selection; when the selection holds several kinds the rows show the "Mixed" sentinel; `switch` (line 67) changes which side the inspector sits on, which the audit saw as a jump between surfaces.
- KiCad's sentinel `-- mixed values --` stays where tables compare against it (glossary, "Left as KiCad has it"); this package changes only how the inspector draws it.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 4 and 1074 (31 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 31 scenes of this package (list under Proof) into `docs/progress/u4c3/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **UIT-33.** For a multi-selection: the member list first (kind and reference, 10 rows then "and N more"), then only the properties that every member has; a mixed property shows "— mixed —" (one spelling) in muted ink; an empty value shows "(none)". The inspector keeps one side per editor and does not switch between surfaces.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `board-bounding-boxes`, `default`, `layer-menu`, `layer-presets`, `net-row-colors`, `layer-preset-switcher`, `layer-viewports`, `layer-viewport-switcher`, `move-free-pad`, `symbol-point-editor`, `sheet-resize-editor`, `control-states`, `zone-manager`, `find`, `find-options`, `find-schematic`, `find-net-names`, `find-regex`, `get-footprint`, `board-group-entered`, `assign-netclass`, `assign-netclass-wide`, `assign-netclass-board`, `kicad-colors`, `kicad-classic`, `old-skool-via-color`, `old-skool-via-color-off`, `table-cells-selected`, `table-cell-point-editor`, `autoplace-selected`, `context-zone`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `board-bounding-boxes`, `default`, `layer-menu`, `layer-presets`, `net-row-colors`, `layer-preset-switcher`, `layer-viewports`, `layer-viewport-switcher`, `move-free-pad`, `symbol-point-editor`, `sheet-resize-editor`, `control-states`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- The unit and net text (U2f); the multi-selection filter (T4b).

## Owner decisions

_None._

## Dropped

_None._
