# U1d No dialog opens over a dialog: steps, side panes, popovers and sections

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. Ten flows change their state machine (which dialog field owns what) and three small mechanisms are decided here (step, side pane, popover); a wrong shape costs every flow. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the pictures) |
| Size | L, about 1,600 changed lines (steps 450, side pane 250, popovers 300, sections 350, removal of the nested frames -300 and tests 250) |
| Depends on | U1a, U1b, U1c (the frames), U2h (the popover placement engine; if U2h is not merged, anchor with `shell/palette/menu.rs` placement as it is and say so), U0f |
| Blocks | U4k1, U4k2, U4l, U4m (their content work on these dialogs), U5 |
| Owns | `crates/app/src/syntax_help/` (`view.rs`, `mod.rs`), `crates/app/src/setup/rule_editor/view.rs` and `setup/import.rs`, `crates/app/src/dialogs/pcb/table_properties.rs` and `dialogs/sch/table_properties.rs`, `crates/app/src/library_tables/options.rs` and `view.rs`, `crates/app/src/pcm_dialog/`, `crates/app/src/simulator/` (the analysis editor: `simulator/analysis*` files), `crates/app/src/sim_model_dialog/`, `crates/app/src/lib_properties/` and `shell/palette/form*.rs` only where a symbol-properties tab is wired (read `grep -rn "sim_model_dialog" crates/app/src`), `crates/app/src/preferences/` (the User Layer Names page), `crates/app/src/shell/chooser.rs` (columns), `crates/app/src/shell/import.rs` and `import_board/` (wizard steps), `crates/app/src/shell/mod.rs` (`modal_open` and the mount rows for the removed fields) |
| Shares | `shell/mod.rs` `modal_open` (3682) and the mount rows (3353-3377) with every package that adds or removes a dialog field (smallest edit, one line per field). `setup/rule_editor/view.rs` with U4k2 (this package first; U4k2 changes the content afterwards). `preferences/` with U4l (this package adds one page, U4l restructures the tree). `simulator/` with U4i (this package first). |

## Outcome

- No scene has two dialogs on screen (`cargo xtask scenes` rule `onedialog` passes with an empty `scene-two-dialogs.txt`).
- Syntax Help is a side pane inside the dialog that asks for it (Table Properties and the rule editor) with a Copy button per example, not a second modal.
- Choose Footprint (from Text Item Properties), the chooser's column picker and the Library Options are popovers or inline sections; the Analysis editor, Import Settings, the Import choice and the layer mapping are steps of the dialog that started them, with Back and one footer; Simulation Model Editor is a tab of Symbol Properties; User Layer Names is a page inside Preferences; PCM progress is a panel inside the Plugin and Content Manager with a Cancel that works.
- Each step, pane or popover has one Esc target and one OK/Cancel pair.
- The side pane is a docked panel (hairline, no shadow, the dock header part), the popover floats (shadow), both from `docs/design-bar.md` section 8 (U0f).

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-39 | S2 | Dialog inside a dialog: two Cancel/OK pairs in one sheet | `scene_table.rs:185` `chooser-columns` | UIT-25 |
| UI-b1-27 | S1 | A dialog opens over a dialog: Choose Footprint over Text Item Properties | `scene_table.rs:564` `text-item-properties-footprint` | UIT-25 |
| UI-b2-54 | S2 | Syntax Help is a dialog opened over another dialog | `scene_table.rs:934` `table-properties-syntax-help` | UIT-25 |
| UI-b5-29 | S2 | User Layer Names nests its own OK/Cancel inside the dialog's OK/Cancel, under an unexplained 0–9 chip row and a 45-chip wall | `scene_table.rs:1866` `preferences-footprint-layer-names` | UIT-25 |
| UI-b5-47 | S2 | Library Options opens a second modal dialog over the libraries dialog, with raw snake_case option keys | `scene_table.rs:1914` `footprint-library-options` | UIT-25 |
| UI-b5-59 | S2 | Plugin and Content Manager: nested modals, no cancel during apply, inconsistent Close, and a cavernous details pane | `scene_table.rs:1946` `pcm` | UIT-25 |
| UI-b6-33 | S2 | Analysis editor: nested Cancel/OK inside the simulator window (dialog-in-dialog), margins clipped in new-tab form | `scene_table.rs:2019` `simulator-analysis` | UIT-25 |
| UI-b6-52 | S1 | Import choose: a dialog opens over the import dialog, duplicating its title, with no visible selection | `scene_table.rs:2064` `import-non-kicad-choose` | UIT-25 |
| UI-b6-69 | S2 | Syntax Help is a dialog over the rule editor with Esc-only dismissal and an unscrollable examples box | `scene_table.rs:2099` `rule-editor-syntax-help` | UIT-25 |
| UI-b7-07 | S1 | Simulation Model Editor opens a dialog over Symbol Properties | `scene_table.rs:2247` `symbol-properties-sim-model` | UIT-25 |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `text-item-properties-footprint` | D | 7 | Pick a footprint for the symbol | - |
| `preferences-grid-list` | C | 17 | Edit the selected PCB grid | U4l |
| `import-non-kicad-choose` | D | - | Pick PCB+Schematic pair | - |
| `symbol-properties-sim-model` | D | - | Edit simulation model | - |

## How the code works today

- The rule (design bar section 2): "No dialog opens above another dialog." The code allows it: each dialog is an `Option<..>` field of `State` (`shell/mod.rs:3682` `modal_open` ORs about 40 of them; `shell/mod.rs:3353-3377` mounts them as siblings in one list), and a flow opens another by setting its field (for example `s.syntax_help = Some(..)` from the table dialog at `shell/mod.rs:3356` and the rule editor). The rune modal stack keeps focus and Esc on the top one (`vendor/rune/src/runtime/input/modal_focus.rs`), so the user sees two scrims, two Cancel/OK pairs and one Esc target.
- Syntax Help: `crates/app/src/syntax_help/view.rs:68` is a 760x640 frame; `State.syntax_help` is set by the table properties dialogs (`dialogs/pcb/table_properties.rs:19` `WIDTH_HELP`, `dialogs/sch/table_properties.rs:20`) and by the rule editor (`setup/rule_editor/view.rs`). The table dialogs already have a `WIDTH_HELP` constant: the help is wider than the dialog and was meant to sit beside it.
- Library Options: `library_tables/options.rs:222` is a frame (760x500) drawn as a child of `library_tables::view` (`library_tables/view.rs:238` ends with `.children(super::options::view(p, c, window))`): a nested modal in the same scrim.
- PCM: `pcm_dialog/view.rs:325` (manager) and `:482` (progress frame): two frames; the progress frame is modal over the manager with Close and no Cancel (`snaps/light/pcm-progress.png` per UI-b5-59).
- Simulator analysis editor: part of `simulator/` (scenes `simulator-analysis`, `simulator-analysis-new`; UI-b6-33): an `Edit analysis` button opens its own Cancel/OK sheet inside the simulator window.
- Sim model dialog: `sim_model_dialog/view.rs:395` (1080x700) opened from Symbol Properties (`symbol-properties-sim-model`; UI-b7-07).
- The chooser: `shell/chooser.rs:974` frame; `chooser-columns` (UI-b0-39) draws a second OK/Cancel inside the sheet.
- Import: `shell/import.rs` and `shell/import_board.rs` (`scene_table.rs:2062-2069`): `import-non-kicad-choose` opens a chooser dialog over the import dialog (UI-b6-52); `import-non-kicad-board-layers` is the layer mapping.
- Preferences User Layer Names: `preferences-footprint-layer-names` (UI-b5-29): a 45-chip wall with its own OK/Cancel inside the dialog's.
- Nothing in this list was run by this plan's writer: the flows are as the examiners saw them in the pictures (`footprint-library-options.png`, `pcm-progress.png` among them, not reopened).

## Work, in order

1. **Three mechanisms, decided here.**
   a. *Step.* A dialog flow with its own commit becomes a step of the host: the host's state gets `step: Step` (an enum of the host: `Main`, `Analysis`, ...); the shell body is the step's content; the footer's `extra` holds a `Back` button on the left; the primary is the step's (for example "Apply analysis"); Esc goes back one step, and from `Main` closes. Reason: one Esc target and one footer, which is what a wizard is.
   b. *Side pane.* Help or a reference that the user reads while editing is a pane at the right of the host body: the host's `Width` grows by the pane's width (up to the window), the pane scrolls on its own and has a close control that returns the width. Reason: the user must see the help and the field at once; a popover would cover one of them.
   c. *Popover.* A picker with no commit of its own (choose a footprint, choose columns) is a popover anchored to its trigger with `popover` placement (U2h), applying live and closing on Esc or on pick. Reason: nothing to confirm, so no footer.
2. **Table (each row: the nesting, the decision, the code).** Do the rows in this order: Syntax Help (it unlocks two others), Library Options, Simulation Model Editor, Analysis editor, Import flows, PCM progress, User Layer Names, chooser columns, Choose Footprint, Import Settings. After each, run its scenes and `cargo xtask scenes --only <prefix>`.
3. **Remove the old fields.** For each nested dialog that is gone, delete its `Option<..>` field from `State`, its line in `modal_open` and its mount row (`shell/mod.rs:3353-3377`), and its scene or retarget the scene to the new shape (the scene name is kept: `table-properties-syntax-help` now shows the pane).
4. **The gate.** The rule `onedialog` of U1a lists today's scenes with two dialogs in `xtask/checks/scene-two-dialogs.txt`. Delete each line as its row lands; the file is empty at the end.

| # | Over | Nested | Decision | Code to change | Scenes |
| --- | --- | --- | --- | --- | --- |
| 1 | Table Properties (board and schematic) | Syntax Help (UI-b2-54) | side pane (b) with a Copy button per example | `syntax_help/view.rs:68`, `dialogs/*/table_properties.rs` (`WIDTH_HELP`), `shell/mod.rs:3356` | `table-properties-syntax-help` |
| 2 | Rule editor | Syntax Help (UI-b6-69) | side pane (b) inside the editor, closing returns the width | `syntax_help/view.rs`, `setup/rule_editor/view.rs` | `rule-editor-syntax-help` |
| 3 | Library Tables | Library Options (UI-b5-47) | a detail section under the selected row of the table (the key as secondary text, human choice labels, Option/Value bound to the selected choice); no second frame | `library_tables/options.rs:222`, `library_tables/view.rs:238` | `footprint-library-options` (the symbol library's options scene does not exist: U0d adds it) |
| 4 | Symbol Properties | Simulation Model Editor (UI-b7-07) | a tab "Simulation model" of Symbol Properties; one OK | `sim_model_dialog/view.rs:395`, the Symbol Properties form (find with `grep -rn sim_model_dialog crates/app/src`) | `symbol-properties-sim-model`, `sim-model-editor*` |
| 5 | Simulator | Analysis editor (UI-b6-33) | step (a): `Analysis` step with Back and "Apply analysis"; the margins row always visible; the form scrolls | `simulator/` analysis view | `simulator-analysis`, `simulator-analysis-new` |
| 6 | Import non-KiCad | Choose pair (UI-b6-52), layer mapping | steps (a): Pick file, Choose pair (radio rows, name bold, id grey), Layer mapping, Report; one footer "Back / Next / Import" | `shell/import.rs` and `shell/import_board.rs` views | `import-non-kicad-choose`, `import-non-kicad-board-layers` |
| 7 | Plugin and Content Manager | Progress (UI-b5-59) | a progress panel inside the manager (bottom strip of the manager body, with the U2g progress row and a Cancel that stops the work; Close only when idle) | `pcm_dialog/view.rs:482`, `pcm_dialog/work.rs` (the cancel) | `pcm-progress*`, `pcm-progress-download` |
| 8 | Preferences | User Layer Names (UI-b5-29) | a page "User layer names" in Preferences: a list of the board's user layers with an inline rename field; the 0-9 row is removed | `preferences/` (a new page), the nested dialog's file | `preferences-footprint-layer-names` |
| 9 | Chooser | Columns (UI-b0-39) | popover (c): checkbox list, live, "Reset" at the bottom | `shell/chooser.rs` | `chooser-columns` |
| 10 | Text Item Properties | Choose Footprint (UI-b1-27) | popover (c): the chooser list and a fitted preview, applying on pick; the text field shows the footprint's name | `shell/chooser.rs` (`for_field` arm: S5b edits it first), the text item dialog | `text-item-properties-footprint` |
| 11 | Schematic Setup | Import Settings (not a finding; found in UIT-25's description) | step (a): `Import` step with Back | `setup/import.rs:189` | `schematic-setup-import` |

5. Each row's picture is judged by `docs/screen-grades.md`: no scene of the table is below B, and in particular none of the four D scenes (`text-item-properties-footprint`) stays D.

## Proof

- UIT-25 findings (UI-b0-39, UI-b1-27, UI-b2-54, UI-b5-29, UI-b5-47, UI-b5-59, UI-b6-33, UI-b6-52, UI-b6-69, UI-b7-07): before, render `chooser-columns`, `text-item-properties-footprint`, `table-properties-syntax-help`, `preferences-footprint-layer-names`, `footprint-library-options`, `pcm-progress`, `simulator-analysis`, `import-non-kicad-choose`, `rule-editor-syntax-help`, `symbol-properties-sim-model` and count two scrims and two footers. After: one scrim, one footer, one close each; `cargo xtask scenes` with the `onedialog` rule passes and `xtask/checks/scene-two-dialogs.txt` is empty.
- Keyboard: for each flow press Esc once (goes back one step or closes the popover or pane) and Enter (runs the step's primary only when it is `Ready`); write a short `--script` JSON for the three mechanisms and keep them in the PR notes, not in the repository.
- New tests: `step_escape_goes_back_then_closes` (kind 3: a keyboard contract of the dialog flow, on a hand-built `Step` sequence), `side_pane_width_grows_and_returns` (kind 2: hand-computed widths via `fit`). Mutation check: make Esc close the whole dialog from `Analysis`; the first test fails.

## Out of scope

- The shell itself: U1a. The frames: U1b and U1c. The content of Syntax Help (the examples, the rules grammar): U4k2 for the rule editor text. The popover placement engine: U2h. Table Properties' content (the header row, Ctrl+Enter wording, the inspector duplication): U1e and U3d.

## Owner decisions

1. Is the Plugin and Content Manager's progress a panel in the manager (recommended) or a toast-sized job card (the feedback system of W4A)? Default if no answer: the panel in the manager, because a download needs a Cancel next to what it downloads.

## Dropped

_None._
