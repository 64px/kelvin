# U1c Move the 21 table and sidebar dialog frames onto the shell

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. 19 files and 21 frames of similar edits against a finished component; the wide variant and `Body::Fill` carry the difference. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | L, about 1,400 changed lines |
| Depends on | U1a (and U1b for the example conversion that sets the style), U0f |
| Blocks | U1d, U4e, U4f, U4i, U4k1, U4k2, U4l, U4m |
| Owns | the `view` function and header and footer code of the files in the table, their `scenes.rs`, `xtask/src/theme_scan.rs` (the budget number only) |
| Shares | Each file also appears in a U4 package (the table names it): this package changes the frame only and goes first. `xtask/src/theme_scan.rs` with U1a and U1b (budget constant only). |

## Outcome

- The 19 table and sidebar dialogs (21 frames) are drawn by `dialog_shell::dialog` with `Width::Wide { ideal, max }` where the content is a table, so that a 2200 pt window shows more columns and a 960 pt window shows the dialog inside the window with its footer; the body or each pane scrolls; the close button replaces the Esc chip.
- Preferences and Setup keep their sidebar; the sidebar and the page scroll independently and the footer is pinned (UI-b5-14, UI-b5-22, UI-b3-36 footer part).
- The dialog frame budget of `theme-check` falls by 21 (the two files with two frames count twice).
- Every migrated dialog is built from the shared parts of `docs/design-bar.md` section 8 (U0f) through U1a (header bar, field rows, list rows with the gliding hover, one primary). The target is grade A for each; a dialog that cannot reach A is listed with the cause.

## Findings covered

_No finding is assigned to this package alone (see the note below)._

## How the code works today

- The shell is U1a's. `Body::Fill` is for a content that has its own panes: `preferences/view.rs:557`, `setup/mod.rs:685` (sidebar plus page), the tables (`library_tables/view.rs:238`, `fields_table/view.rs:271`, `pin_table/view.rs:351`, `pad_table/view.rs:235`, `lib_fields/view.rs:378`, `fp_fields/view.rs:225`). The panes keep their own scroll regions; the shell only gives them `h(min(height_hint, body_max))`.
- The widths today are constants: Library Tables 1240x760, Footprint Assignment 1240x760, Symbol/Footprint Viewer 1240x760, Fields Table 1120x700, Pin Table 1320x720, Library fields 1320x700, Footprint fields 1360x620, Preferences 980x680, Setup 1040x620, Rule Editor 980x680, Simulator 1180x720, PCM 1180x760, BOM 920x560. At 960x640 each is wider than the window; `w(WIDTH.min(window[0] - 2 * space::EDGE))` keeps it inside but never shortens the height constant, so the footer falls off (`snaps/extra-b0/small/board-footprint-properties.png` and the rule-editor pictures).
- `setup/rule_editor/view.rs:707` and `:759` are two frames in one file (the editor and its overlay); `pcm_dialog/view.rs:325` and `:482` the same; `library_tables/options.rs:222` is the options dialog that opens over Library Tables (U1d removes the nesting; here it only gets the shell).
- Rule-editor pictures opened by this plan's writer: `rule-editor-overlay-hole-to-hole` (D): the Conditions block runs under the footer, "Add condition" is cut, a bare "0" value floats at the top of the illustration, Save is enabled over a 0 mm constraint. The content fix is U4k2; the frame fix is here.

## Work, in order

1. Do `preferences/view.rs` first (the one with a sidebar), show it at 1440x900, `extra small` and `extra wide`, and write what you changed; then the others in table order.
2. For each file: replace frame, title row, close affordance, scrim by `dialog_shell::dialog` with `Width::Wide { ideal: <old WIDTH>, max: <1.4 * old WIDTH> }` for table-type dialogs and `Width::Fixed(old WIDTH)` for sidebar dialogs (Preferences and Setup stay one design width: their pages have a fixed reading width), `Body::Fill`, `height_hint: Some(old HEIGHT)`.
3. Make each pane's overflow visible: the pane keeps its scroll; add `scroll_edge_fade(24.0)` where it is missing (U2d turns the fade into the default; do not wait for it).
4. Footer: map the old buttons to `Primary`; give `Blocked` reasons where the old primary was live over a visible error: Plot-type dialogs `Risky`; the rule editor Save `Blocked` while a constraint value is 0 or the name is empty (the content decision is U4k2: here only the mechanism and the `reason` text "Enter a value above 0 mm.").
5. Lower the budget; run `cargo xtask theme-check`, `comments`, the tests of each file.
6. Re-render the scenes, `extra small`, `extra wide`, `extra dark`.

| File and frame line | Dialog | Old size | Scenes | Notes | Later package |
| --- | --- | --- | --- | --- | --- |
| `preferences/view.rs:557` | Preferences | 980x680 | `preferences*` (55 scenes) | sidebar + page; Fixed | U4l |
| `setup/mod.rs:685` | Board and Schematic Setup | 1040x620 | `board-setup*`, `schematic-setup*` | sidebar + page; Fixed | U4k1 |
| `setup/rule_editor/view.rs:707, 759` | Design Rule Editor, overlay | 980x680 | `rule-editor*` | tree + form; Fixed; Save `Blocked` at 0 | U4k2 |
| `library_tables/view.rs:238` | Symbol / Footprint / Design Block Libraries | 1240x760 | `symbol-libraries*`, `footprint-libraries*` | table; Wide | U4m |
| `library_tables/options.rs:222` | Library Options | 760x500 | `footprint-library-options*` | over Library Tables: U1d | U1d |
| `lib_fields/view.rs:378` | Symbol Library Fields | 1320x700 | `symbol-library-fields*` | table; Wide | U4e |
| `lib_links/view.rs:116` | Library Links | 960x560 | `lib-links*` | table; Wide | U4e |
| `lib_properties/view.rs:289` | Library Properties | 1240x720 | `lib-properties*` | | U4e |
| `fp_fields/view.rs:225` | Footprint Fields | 1360x620 | `footprint-fields*` | table; Wide | U4f |
| `pad_table/view.rs:235` | Pad Table | 1200x620 | `footprint-pad-table*` | table; Wide | U4f |
| `pin_table/view.rs:351` | Pin Table | 1320x720 | `symbol-pin-table*` | table; Wide | U4e |
| `fields_table/view.rs:271` | Symbol Fields Table | 1120x700 | `symbol-fields-table*` | table; Wide; keeps its panel | U4e |
| `footprint_assignment/view.rs:524` | Assign Footprints | 1240x760 | `footprint-assignment*` | three panes | U4f |
| `footprint_viewer/view.rs:303` | Footprint Viewer | 1240x760 | `footprint-viewer*` | | U4f |
| `symbol_viewer/view.rs:301` | Symbol Viewer | 1240x760 | `symbol-viewer*` | | U4e |
| `pcm_dialog/view.rs:325, 482` | Plugin and Content Manager, progress | 1180x760 | `pcm-*` | progress frame is modal over modal: U1d | U1d |
| `bom_dialog/view.rs:201` | Bill of Materials | 920x560 | `bom-dialog*` | | U4m |
| `sim_model_dialog/view.rs:395` | Simulation Model Editor | 1080x700 | `sim-model-editor*` | opens over Symbol Properties: U1d | U1d |
| `simulator/view.rs:832` | Simulator | 1180x720 | `simulator*` | docked and expanded layouts share the content: do not merge them here | U4i |

## Proof

- Before: the 960x640 pictures of `preferences`, `board-setup`, `symbol-libraries`, `pcm`, `rule-editor-overlay-hole-to-hole` (clipped footers, a sliced "Move Down" button, a filter field half outside the window). After: footer visible and unclipped in each, the sidebar scrolls separately, nothing is edge to edge above 544 pt wide.
- Wide: `symbol-libraries` and `symbol-fields-table` at 2200x1200 use more width (UI-b6-75).
- `cargo xtask theme-check` shows the budget lower by 21; mutation check as in U1b.
- No new test.
- The orchestrator judges the pictures of the migration table against `docs/design-bar.md` section 8 (U0f); target A.

## Out of scope

- Content changes of each dialog: its U4 package. The nested dialogs (`library_tables/options.rs`, `pcm_dialog` progress, `sim_model_dialog`): U1d changes their structure; here the frame only. The simulator's two layouts: U4i.

## Owner decisions

_None._

## Dropped

_None._
