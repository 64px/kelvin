# U0d Seeds: the sheet, symbol, footprint and drawing sheet scenes that stage nothing

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. About 80 scenes, each with its end state in the table; no design judgement. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens every picture of the table) |
| Size | L, about 1,100 changed lines (scene functions 700, fixture sheet file 120, contract lines 280) |
| Depends on | U0a |
| Blocks | U4d (schematic), U4e (symbol editor and fields table), U4f (footprint editor) |
| Owns | `crates/app/src/drawing_sheet_editor/mod.rs` (`scene`, line 404), `crates/app/src/shell/import_sheet.rs`, `crates/app/src/shell/groups.rs`, `crates/app/src/shell/sch_highlight.rs`, `crates/app/src/shell/design_blocks.rs` (scene functions only), `crates/app/src/shell/tools/` scene functions (`sheet_image_point_edit_scene`, `table_cell_point_editor_scene`, `image_staged_scene`, `sheet_import_staged_scene`, `sheet_tool`), `crates/app/src/fields_table/scenes.rs`, `crates/app/src/footprint_assignment/scenes.rs`, `crates/app/src/footprint_editor/` and `symbol_editor/` `scene` functions, `xtask/fixtures/drawing-sheet/` (new), their lines in `shell/scene_table.rs`, `xtask/checks/scene-contract.tsv`, `scene-identical.txt` |
| Shares | `shell/scene_table.rs` and the two check files with U0a, U0b, U0c, U0e (add and delete only your own lines). |

## Outcome

- The 17 `ds-*` scenes show the drawing sheet editor in the state each name promises (they are the plain board today).
- Each scene of the table renders a picture that differs from its neighbour in the region where its state lives: an image you can see, handles you can see, a selected group, a drawn wire with its mode, ERC markers, a highlighted net with its members, design blocks listed, imported graphics following the pointer and then placed.
- Every scene function that returned early on a missing precondition now prints `kelvin: scene set-up ...` (U0a's rule), so a seed that does not run fails the sweep.
- No scene writes into the folder it was given (`import_sheet::scene` writes `logo.svg` into the design folder today).

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-31 | S1 | Sheet image editor edits an invisible image | `scene_table.rs:128` `sheet-image-point-editor` | UIT-18 |
| UI-b1-29 | S1 | Import-graphics staged states are pixel-identical; nothing appears to happen | `scene_table.rs:568` `sheet-import-graphics` | UIT-02 |
| UI-b2-17 | S1 | Table cell point editor shows no points at all | `scene_table.rs:797` `table-cell-point-editor` | UIT-18 |
| UI-b2-95 | S1 | ds-* scenes (grid/crosshair/item/user-theme) stage nothing: byte-identical plain boards | `scene_table.rs:1003` `ds-grid` | UIT-02 |
| UI-b4-11 | S1 | Many distinct states render as identical pictures | `scene_table.rs:1452` `sheet-design-blocks-recent` | UIT-02 |
| UI-b6-23 | S1 | Pin-function search yields a blank preview and a blank result area with no explanation | `scene_table.rs:1997` `footprint-assignment-pins` | UIT-18 |
| UI-b6-40 | S2 | Fields table probe/variants/preset-name: probe invisible, variant good, preset error repeats in Export | `scene_table.rs:2034` `symbol-fields-table-probe` | UIT-18 |
| UI-b7-29 | S1 | Several staged scenes are byte-identical to a different scene | `scene_table.rs:2203` `footprint-import-graphics` | UIT-02 |

## How the code works today

- Verified cause of the 17 `ds-*` pictures: `crates/app/src/drawing_sheet_editor/mod.rs:404` `scene(s, name)` begins with `if s.ds.is_none() { return; }`. `s.ds` is set by `open_new` (line 53) or when a `.kicad_wks` file is opened; `shell::init` calls `open_new` only when the launch arguments contain `--new-drawing-sheet` (`project_manager/files.rs:170`, `shell/mod.rs:694-730`). The audit's runner passes the design path only, so each `ds-*` scene returns at once and the board is drawn. `ds-grid` and `ds-crosshair` set grid and cursor options first, which no picture shows.
- `item-colors-own` is `s.set_view(View::Schematic)` (`scene_table.rs:1147`): a stub, equal to `sheet-plain` (line 1448).
- `import_sheet::scene` (`shell/import_sheet.rs:105`) writes `logo.svg` into `engine.design().dir` (line 107-111), the design folder, and returns when the write fails. It runs the `ImportSheetGraphics` action and fills the form.
- Other scenes in the table go through `sheet_tool`, `groups::scene`, `sch_highlight::scene`, `design_blocks::scene`; their pictures are identical to a neighbour in the audit (md5 groups in `ui-themes.md`, staging list A, groups of 14, 3, 3, 2). The cause of each is not verified in this plan: the executor runs the scene, reads stderr, and reads the function. The expected causes are an early return, a state that is set and then reset by the next frame, or an option that the picture cannot show at the chosen zoom.
- Pictures judged by this plan's writer: none of these scenes (they are identical to the board or the sheet; that is the fault).

## Work, in order

1. For each row of the table, open the scene's function (the anchor column), run it with `kelvin-app --scene NAME --size 1440x900 --scale 1 --snap /tmp/n.png --tree /tmp/n.json <copy of pic_programmer>`, read stderr and the picture, and find the first reason it does not show the state. Fix the scene function (not the product) so that the state is set the way a user sets it: through the same `Action` or the same function that the UI calls.
2. For `ds-*`: add `design none` and `arg --new-drawing-sheet` to the contract lines; build the sheet fixture (`xtask/fixtures/drawing-sheet/items.kicad_wks`) from the product's own drawing sheet editor or from KiCad's default sheet plus one polygon and one bitmap; pass it as the argument of the scenes that need items. `ds-empty` keeps the blank sheet.
3. Replace each early return with a printed line (U0a's rule). Replace `import_sheet::scene`'s write into the design folder by a write into the scene's private copy (the runner gives it; the file name stays `logo.svg`).
4. Fill the contract lines of the table. Delete the names from `scene-identical.txt` as each scene differs.
5. Reference sizes: any image the scene places is 60 mm wide (the audit's 1.6933 mm images are invisible: UI-b2-12 for the board is in U0e, the sheet image here).
6. Open every picture. For each scene whose picture still does not match "Must show", write the name and what is missing in the report.
7. Faults that the pictures reveal in the product are written in the report with scene names; U4d, U4e and U4f own them.


| Scene | Anchor | Must show | Seed or change | Contract |
| --- | --- | --- | --- | --- |
| `ds-all`, `ds-line`, `ds-rect`, `ds-polygon`, `ds-bitmap`, `ds-item`, `ds-empty`, `ds-error`, `ds-choice`, `ds-options`, `ds-page`, `ds-light`, `ds-keywords`, `ds-append`, `ds-user-theme`, `ds-grid`, `ds-crosshair` | `scene_table.rs:1020`, `scene_table.rs:1016`, `scene_table.rs:1017` | The drawing sheet editor with a sheet that has a line, a rectangle, a polygon, a bitmap and a text item; `ds-all` all selected, `ds-line` the line selected, `ds-rect`, `-polygon`, `-bitmap`, `-item` one item selected with its properties, `ds-grid` the grid on, `ds-crosshair` the crosshair cursor, `ds-page` the page settings, `ds-options` the options tab, `ds-choice` a choice open, `ds-keywords` the keyword preview, `ds-light` the colours cycled, `ds-user-theme` the user colour theme, `ds-append` the append dialog, `ds-error` an invalid-sheet message, `ds-empty` a blank sheet | `design none`, `arg --new-drawing-sheet` (`project_manager/files.rs:170` `NEW_DRAWING_SHEET_FLAG`); a sheet file with the five item kinds (a `.kicad_wks` in `xtask/fixtures/`, passed as the argument for the scenes that need items) | `differs ds-empty` for each item scene; `ds-grid` and `ds-crosshair` `differs ds-line` in the canvas; `shows` "Drawing Sheet" where the editor names itself |
| `sheet-image-point-editor` | `scene_table.rs:128` | The image of a sheet with its corner handles, the image large enough to see (60 mm, not 1.7 mm) | Place a 60 mm image, `tools::sheet_image_point_edit_scene` (`scene_table.rs:128`) | `differs sheet-plain` |
| `table-cell-point-editor` | `scene_table.rs:797` | The active cell outlined with its corner handles | `tools::table_cell_point_editor_scene` (`scene_table.rs:797`): select a cell and start the point editor | `differs table-cell-selected` |
| `image-staged` | `scene_table.rs:1474` | An image item placed and left selected, with its inspector | `tools::image_staged_scene` (`scene_table.rs:1474`) | `differs sheet-plain` |
| `item-colors-own` | `scene_table.rs:1147` | The Item Colors dialog on the own-colours tab; today it is `s.set_view(View::Schematic)` (`scene_table.rs:1147`), the plain sheet | open the dialog as `item-colors-theme` (`scene_table.rs:1148`) does, then the other tab | `differs sheet-plain`, `differs item-colors-theme` |
| `sheet-alt-icons`, `sheet-alt-icons-off` | `scene_table.rs:1540`, `scene_table.rs:1541` | Symbols whose pins have alternate functions, icons shown and not shown | `sheets::alternate_pins` (`scene_table.rs:1540`); the second scene turns the option off | `differs` each other in the symbol region |
| `sheet-directive`, `sheet-directive-hidden` | `scene_table.rs:1535`, `scene_table.rs:1536` | A directive label on a net; in `-hidden` its fields hidden | `sheets::directive_label` (`scene_table.rs:1535`) | `differs` each other |
| `sheet-group-selected`, `sheet-group-entered`, `sheet-group-inner` | `scene_table.rs:1532`, `scene_table.rs:1533`, `scene_table.rs:1534` | Three symbols grouped; the group selected; the group entered (the banner); an inner symbol selected | `groups::scene(s, inner, entered)` (`scene_table.rs:1532-1534`): read `shell/groups.rs:179` | `differs sheet-plain`; each differs from the other two |
| `sheet-import-graphics`, `sheet-import-graphics-follow`, `sheet-import-graphics-placed` | `scene_table.rs:568`, `scene_table.rs:570`, `scene_table.rs:569` | The import form filled; the imported graphics following the pointer; the graphics placed and selected | `import_sheet::scene` (`shell/import_sheet.rs:105`) writes `logo.svg` into `engine.design().dir`: it must write into the scene copy; check that the three states differ | `differs sheet-plain`; the three differ from each other |
| `symbol-import-graphics`, `symbol-import-graphics-follow` | `scene_table.rs:571`, `scene_table.rs:572` | The same in the symbol editor | `import_sheet::symbol_scene` (`scene_table.rs:571`) | `differs symbol-open` |
| `footprint-import-graphics`, `footprint-import-graphics-placed` | `scene_table.rs:2203`, `scene_table.rs:2204` | The same in the footprint editor | `footprint_editor::scene(s, "import")` and `"import-placed"` (`scene_table.rs:2203`) | `differs footprint-open` |
| `sheet-tool-wire`, `sheet-tool-wire-45`, `sheet-tool-wire-free` | `scene_table.rs:1481`, `scene_table.rs:1483`, `scene_table.rs:1487` | A wire being drawn with one bend; 45 degree mode; free angle mode; each shows the angle or segment chip | `sheet_tool(s, Wire, &[(..)], ..)` (`scene_table.rs:1480-1489`): the three bodies must differ in the mode they set | `differs sheet-tool-wire-start` |
| `sheet-markers`, `sheet-markers-errors`, `sheet-errors-hidden`, `sheet-exclusions` | `scene_table.rs:1425`, `scene_table.rs:1429`, `scene_table.rs:1550` | ERC markers drawn on the sheet; only errors; markers hidden; an excluded marker listed | `s.run(Action::RunErc)` after the display option (`scene_table.rs:1425-1555`): the run must finish before the picture (read how `RunErc` completes; wait for the job if it is asynchronous) | `differs sheet-plain`; `-errors-hidden` shows no markers |
| `sheet-net-highlight`, `sheet-net-highlight-members` | `scene_table.rs:1525`, `scene_table.rs:1530` | A net highlighted; the members of the net listed | `sch_highlight::scene(s, twice)` (`scene_table.rs:1525,1530`; `shell/sch_highlight.rs:63`) | `differs sheet-plain`; the two differ |
| `sheet-design-blocks`, `sheet-design-blocks-recent`, `design-block-properties`, `board-design-block-ghost`, `board-design-blocks` | `scene_table.rs:1451`, `scene_table.rs:1452`, `scene_table.rs:1454` | A design-block library with two blocks: the panel listing them; the recent list; the properties dialog; on the board the place-block tool armed with a ghost following the pointer | a library under the scene copy (`design_blocks::scene` `shell/design_blocks.rs:399`, `recent_scene`, `properties_scene`) | `differs` pairwise |
| `footprint-assignment-pins` | `scene_table.rs:1997` | The pin-function search with a result: a footprint preview with its pins and the matching result list | `crate::footprint_assignment::scenes::pin_functions` (`scene_table.rs:1997`): fill the search with a word that matches | `differs footprint-assignment` |
| `symbol-fields-table-probe`, `symbol-fields-table-variants`, `symbol-fields-table-preset-name`, `symbol-fields-table-export-name` | `scene_table.rs:2034`, `scene_table.rs:2035`, `scene_table.rs:2036` | The Fields Table: a probe shown, variants shown, a preset-name error, an export-name error that is not also shown in the export scene | `crate::fields_table::scenes::probe`, `variants`, `preset_naming`, `export_naming` (`scene_table.rs:2034-2039`) | `differs symbol-fields-table-grouped` etc. |

## Proof

- Before: the audit's pictures (`ds-line.png` is the board; the md5 groups of `ui-themes.md` list 26, 14, 3, 3 and smaller groups of these scenes). After: `cargo xtask scenes --only ds-`, `--only sheet-`, `--only symbol-`, `--only footprint-` exit 0 with no `scene-identical.txt` line left for these groups.
- Mutation check: change `arg --new-drawing-sheet` out of one `ds-*` contract line; its `differs ds-empty` rule fails and `kelvin: scene set-up` appears. Restore it.
- Pictures to open: every scene of the table. The reviewer must see: the drawing sheet editor with its tree and a visible item in each `ds-*` scene; a visible image with handles in `sheet-image-point-editor`; the three group states; the wire's angle chip; red markers in `sheet-markers`; the member list in `sheet-net-highlight-members`; graphics that follow the pointer in `-follow`.

## Out of scope

- The board-side seeds (`draw-import`, `inspect-dimension`, `checks-not-run`, rule editor, plugins, Gerber): U0e.
- The faults that the new pictures show: U4d to U4f.

## Owner decisions

_None._

## Dropped

_None._
