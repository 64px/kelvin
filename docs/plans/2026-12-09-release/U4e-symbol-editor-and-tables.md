# U4e Symbol editor, pin table, fields table

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 600 changed lines |
| Depends on | U0d, U1a, U2e, U4b, U0f |
| Blocks | none |
| Owns | `crates/app/src/symbol_editor/` (`mod.rs`, `edit.rs`, `side.rs`, `strip.rs`, `tree.rs`, `parts.rs`), `pin_table/` (`view.rs`, `rows.rs`), `fields_table/`, `lib_fields/`, `lib_properties/`, `lib_links/`, `symbol_checker/` |
| Shares | `pin_table/view.rs` with U2e (the Delete button rule); `symbol_editor/mod.rs` with U1e (the properties dialog). |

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

- Every finding in the table below is fixed in the picture, not in the code alone: 14 findings (1 of severity S0 or S1) in the symbol editor, its pin and fields tables and the library link panels. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4e/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b3-03 | S2 | Editors open mostly empty, with the work clipped at the edges | `scene_table.rs:1082` `edit-symbol-copy` | single |
| UI-b3-10 | S2 | Library shape inspector fields have no names a user can parse | `scene_table.rs:1091` `lib-shape-properties` | single |
| UI-b3-11 | S1 | Color settings screens show no colors and no preview | `scene_table.rs:1103` `symbol-editor-colors` | single |
| UI-b3-13 | S2 | New-symbol dialogs hide their one required choice | `scene_table.rs:1112` `new-symbol` | single |
| UI-b3-15 | S2 | Rescue and remap report success as a toast over the wrong editor | `scene_table.rs:1127` `rescue-symbols` | single |
| UI-b3-34 | S2 | Symbol inspector pin rows show dashes instead of pin names | `scene_table.rs:1286` `inspect-symbol` | single |
| UI-b6-34 | S2 | kiway-lib-edit: symbol editor opens on a huge empty canvas with a 300px tree and no toolbar | `scene_table.rs:2024` `kiway-lib-edit` | single |
| UI-b6-36 | S2 | Symbol Fields Table: left configuration column is cramped, right-aligned grey headers, Esc-only dismissal in title | `scene_table.rs:2031` `symbol-fields-table` | single |
| UI-b6-37 | S3 | Fields table filter placeholder doubles as instruction, and the focused field's caret clips its first letter | `scene_table.rs:2031` `symbol-fields-table` | single |
| UI-b6-38 | S2 | Grouped vs Default presets render identically; Group symbols checkbox contradicts the Preset list | `scene_table.rs:2031` `symbol-fields-table` | single |
| UI-b6-41 | S2 | Fields export: TSV keeps a .csv filename; field-delimiter glyph renders as "J"; preview columns mislead | `scene_table.rs:2037` `symbol-fields-table-export` | single |
| UI-b6-42 | S3 | Fields filter/edit/edited/none: filter good, edit loses place, empty state lacks the button it describes | `scene_table.rs:2040` `symbol-fields-table-filter` | single |
| UI-b7-25 | S2 | Symbol Checker lists warnings with no severity, link or fix | `scene_table.rs:2234` `symbol-checker-warnings` | single |
| UI-b7-27 | S2 | Symbol Properties uses cryptic letter controls and shifting columns | `scene_table.rs:2243` `symbol-properties` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b3-03 | S2 | Fit-to-selection on open of the copied or edited item. The floating History pill is W4A's (it moves to the status bar), so this package does nothing for it. | S |
| UI-b3-10 | S2 | Label rows "Start X / Start Y / End X / End Y", use one decimal policy (3 places in mm) everywhere, and drop repeated Reference/Value rows. | S |
| UI-b3-11 | S1 | Stage a representative symbol/board fragment in every color scene/dialog preview, and render each list row with a filled swatch plus the affected item kind ("Wires", "Pins"). | M |
| UI-b3-13 | S2 | Inline hint under the button ("Enter a name to enable Create") and make Derived-from a searchable picker listing library symbols. | S |
| UI-b3-15 | S2 | Show a short report panel in the Schematic view: "42 symbols checked, 0 missing", with a Details list when non-zero. | M |
| UI-b3-34 | S2 | Show the real pin name and number; show the electrical type word without the trailing muted tag crowding. | S |
| UI-b6-34 | S2 | Centre message with "Open a symbol…" button focusing the tree; first tree row selected on open. | S |
| UI-b6-36 | S2 | Widen table columns (Footprint last, absorbs slack); Group-by radios under a "Group by" header aligned to Show rows could stay but add row hover; disabled reasons in status/tooltip. | M |
| UI-b6-37 | S3 | Placeholder "Filter by reference…" + separate 11px hint under field "↓ to edit first row"; count shows "56 rows · 4 shown" when filtered. | S |
| UI-b6-38 | S2 | Grouped rows get group header rows ("470 — 9 symbols") and collapsed counts; selecting a preset checks the matching boxes visibly. | M |
| UI-b6-41 | S2 | The extension follows the format preset (the suffix stays editable and updates); the delimiter field shows its name ("comma") with the glyph trailing in 12 pt muted, not a raw glyph and not a pill. | S |
| UI-b6-42 | S3 | Keep focus in edited cell/next row after commit; "Clear filter" button in empty state; count "11 of 56 rows". | S |
| UI-b7-25 | S2 | one title ("Symbol Checker"), severity icons and counts, each row a button that selects the pin and closes; warnings amber, errors red. | M |
| UI-b7-27 | S2 | spell out L/C/R and T/C/B as segmented text buttons with tooltips, label unit-name fields with their current default, and render grouped rows with a "2 pins" summary row instead of Mixed columns. | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `symbol-library-fields-grouped` | D | 37 | Group symbols by field | U1a |
| `symbol-editor-colors` | D | - | Set symbol editor colors | - |

## How the code works today

- The symbol editor is `symbol_editor/` (mod 25 KB of state, `side.rs` the side panel, `strip.rs` the tool strip, `tree.rs` the library tree); the pin table is a separate window view in `pin_table/view.rs` with `rows.rs` the row model; the fields table in `fields_table/`. Their scenes are `scenes.rs` in each folder and entries in `scene_table.rs`.
- The scenes of this package are registered in `shell/scene_table.rs` between lines 1082 and 2246 (33 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 33 scenes of this package (list under Proof) into `docs/progress/u4e/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `edit-symbol-copy`, `collect-3d-models`, `lib-shape-properties`, `symbol-editor-colors`, `preferences-symbol-colors`, `item-colors-own`, `item-colors-theme`, `new-symbol`, `new-symbol-derived`, `rescue-symbols`, `remap-symbols`, `inspect-symbol`, `inspect-symbol-edit`, `inspect-symbol-field`, `kiway-lib-edit`, `symbol-fields-table`, `symbol-fields-table-grouped`, `symbol-fields-table-inherited`, `symbol-fields-table-export`, `symbol-fields-table-export-tsv`, `symbol-fields-table-export-name`, `symbol-fields-table-filter`, `symbol-fields-table-edit`, `symbol-fields-table-edited`, `symbol-fields-table-none`, `symbol-checker-warnings`, `symbol-checker-clean`, `symbol-properties`, `symbol-properties-fields`, `symbol-properties-units`, `symbol-properties-derived`, `symbol-pin-table-grouped`, `symbol-pin-table-selected`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `edit-symbol-copy`, `collect-3d-models`, `lib-shape-properties`, `symbol-editor-colors`, `preferences-symbol-colors`, `item-colors-own`, `item-colors-theme`, `new-symbol`, `new-symbol-derived`, `rescue-symbols`, `remap-symbols`, `inspect-symbol`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- The Delete button rule and confirms (U2e); the dialog frame (U1a); text halo and fit (U4b).

## Owner decisions

_None._

## Dropped

_None._
