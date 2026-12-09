# U0e Seeds: the board, Gerber, rule editor, plugin and dialog scenes that stage nothing, and the zoom of the rest

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. About 90 scenes, each with its end state in the table; the decisions (what to keep, what to delete) are made in the table. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens every picture of the table) |
| Size | L, about 1,400 changed lines (scene functions 900, contract lines 350, fixtures 150) |
| Depends on | U0a |
| Blocks | U4a, U4b, U4c1 to U4c3, U4g, U4k2, U4l, U4m, U4n |
| Owns | the scene functions named in the table (`crates/app/src/shell/plugins/scenes.rs`, `shell/chooser_online.rs` `scene`, `shell/tools/` scene functions, `shell/inspector/scenes.rs`, `shell/board_display.rs` `force_show_fields_scene`, `shell/palette/about.rs` and `shell/palette/hotkeys.rs` (`scene`, `scene_version`, `scene_conflict`), `crates/app/src/preferences/scenes.rs`, `crates/app/src/shell/import.rs` and `shell/import_board.rs` `scenes`, `crates/app/src/shell/export.rs` and `shell/export_3d.rs` scenes, `crates/app/src/setup/rule_editor/` scenes), their entries in `shell/scene_table.rs`, `xtask/fixtures/board-dxf/` (new, if `draw-import-dxf` has none), its lines in `xtask/checks/scene-contract.tsv` and `scene-identical.txt` |
| Shares | `shell/scene_table.rs` and the check files with U0a to U0d (add, change and delete only your own lines). `shell/tools/*` scene functions with U4a (U4a changes drawing, not staging, and goes after this package). |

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

- Every scene of the table shows the state its name promises, in a picture that differs from its neighbour in the region where the state lives; the plugin card has three honest states, the Gerber page modes differ, the invalid preference is invalid, the import wizard shows its own steps, the rule editor shows each of its states.
- The reference image is 60 mm wide. The board scenes that were staged at 500 to 3,300 percent zoom are staged between 50 and 400 percent.
- The ten `rule-editor-new-*` scenes that duplicate an `overlay-*` scene are deleted, with their names in the report.
- Scene functions print `kelvin: scene set-up ...` when a precondition is missing (U0a's rule).

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-05 | S1 | Three plugin scenes are the same empty card | `scene_table.rs:21` `plugin-form` | UIT-02 |
| UI-b0-06 | S1 | "aligned" and "failed" plugin scenes are identical | `scene_table.rs:24` `plugin-aligned` | UIT-02 |
| UI-b0-07 | S1 | Imported-part dialogs are identical, buttonless white voids | `scene_table.rs:165` `parts-imported-footprint` | UIT-02 |
| UI-b0-33 | S2 | Plugin menu/run scenes do not show a menu or a result | `scene_table.rs:132` `plugins-menu` | UIT-18 |
| UI-b0-43 | S1 | "No slots" dogbone scene still shows slots On | `scene_table.rs:206` `dogbone-corners-no-slots` | UIT-18 |
| UI-b1-39 | S2 | Force-show-fields on/off scenes are indistinguishable | `scene_table.rs:615` `force-show-fields` | UIT-18 |
| UI-b1-47 | S2 | Craft rubber scene shows no rubber band | `scene_table.rs:638` `craft-rubber` | UIT-18 |
| UI-b1-49 | S2 | Clarify menu at extreme zoom: highlighted item cannot be identified | `scene_table.rs:665` `clarify-highlight` | UIT-47 |
| UI-b1-52 | S1 | route-selected is a mis-staged draw-lines scene | `scene_table.rs:668` `route-selected` | UIT-18 |
| UI-b1-60 | S2 | Promised canvas states are invisible: locked break track and clearance pick | `scene_table.rs:686` `break-track-locked` | UIT-18 |
| UI-b2-12 | S1 | Reference/paste image is 1.6933 mm square and effectively invisible on the board | `scene_table.rs:770` `reference-image-carry` | UIT-18 |
| UI-b2-40 | S1 | Imported graphics are nowhere visible — draw-import and draw-import-commit are identical plain boards | `scene_table.rs:905` `draw-import` | UIT-02 |
| UI-b2-82 | S2 | Place-footprint staged at 722% zoom: value text collides across the whole view | `scene_table.rs:967` `place-footprint` | UIT-47 |
| UI-b2-129 | S2 | Table-cell context menu staged at 2646% zoom over giant sheet text; third "mixed" convention in inspector | `scene_table.rs:1079` `context-table-cell` | UIT-47 |
| UI-b3-22 | S2 | Board tool menus stage at zooms where the board is unreadable | `scene_table.rs:1200` `draw-menu` | UIT-47 |
| UI-b3-28 | S1 | Staged edit states that are byte-identical to their read-only states | `scene_table.rs:1282` `inspect-dimension` | UIT-02 |
| UI-b3-29 | S2 | Backdrill UI never appears | `scene_table.rs:1252` `pad-backdrill` | UIT-02 |
| UI-b3-33 | S2 | Inspect-error shows a normal inspector; the error is nowhere | `scene_table.rs:1307` `inspect-error` | UIT-18 |
| UI-b4-22 | S2 | Extreme zooms lose context; font list floods the inspector | `scene_table.rs:1506` `sheet-pin-selected` | UIT-47 |
| UI-b5-08 | S1 | Page-limits view is identical to the normal view — the feature shows nothing | `scene_table.rs:1803` `gerber-page-limits` | UIT-02 |
| UI-b5-09 | S1 | Page-sheet and page-both are pixel-identical; sheet border is clipped off-screen in both | `scene_table.rs:1804` `gerber-page-sheet` | UIT-02 |
| UI-b5-35 | S1 | The invalid-value scene shows no invalid state at all | `scene_table.rs:1876` `preferences-invalid` | UIT-02 |
| UI-b6-53 | S1 | Import report/done: "report" shows a write error; "done" shows no confirmation at all | `scene_table.rs:2065` `import-non-kicad-report` | UIT-02 |
| UI-b6-59 | S1 | Export empty/failed scenes are indistinguishable from the working dialogs | `scene_table.rs:2085` `export-empty` | UIT-18 |
| UI-b6-71 | S1 | Rule editor first-rule/hole-size/delete/unsaved scenes stage nothing (identical to empty base) | `scene_table.rs:2102` `rule-editor-first-rule` | UIT-02 |

## How the code works today

- The scene table and the runner are described in U0a. The staging list of the audit is `docs/audit/2026-12-09/ui-themes.md`, section "Staging list" (groups A, B and D); the md5 groups are in section A.
- Cause of `plugin-form`, `-suggestions`, `-proposal`, `plugin-aligned`, `plugin-failed` being one empty card (UI-b0-05, UI-b0-06) is not verified in this plan: the plugin scenes are `plugins::scenes::*` in `crates/app/src/shell/plugins/scenes.rs`. Read each; the likely cause is a card that needs a plugin manifest that the sweep machine does not have, or a state set on a view that is not open.
- `reference-image-carry` and its three neighbours place an image that the audit measured as 1.6933 mm square (UI-b2-12; that is 25.4 mm divided by 15, so possibly one pixel at 15 PPI: not verified). The executor reads `scene_table.rs:770-789` and `tools::image_properties_scene` and sets the size after the placement so that the image is 60 mm wide, as a user's reference photo would be.
- The zoom scenes call a `zoom_to` or `fit` with a value; the executor reads each function named in the table.
- The two scene fixtures that need a file: a DXF for `draw-import-dxf` (the scene exists: `scene_table.rs:901`; check what it reads) and an Eagle board for `import-non-kicad-board-ready` (U0a repairs the missing reference file; check that the file is created in the scene's private copy).
- Pictures judged by this plan's writer: `rule-editor-overlay-hole-to-hole.png` (D: conditions clipped under the footer, a bare floating "0", Save enabled), `gerber-print.png`, `draw-polygon-commit.png`.

## Work, in order

1. For each row of the table, open the scene function (anchor column), run it, read stderr and the picture, and find the first reason it does not show its state. Fix the scene function so that the state is set the way a user sets it. Do not change product code in this package except where the scene needs a hook that does not exist; in that case write the hook as the smallest possible `pub(crate)` function and say so in the report.
2. Each scene gets a contract line (`differs BASE region MIN`, plus `shows` where the text is known). The region is the part of the window where the state lives (for a dialog, its box; for the board, the canvas).
3. For the rule-editor pairs: delete the ten `rule-editor-new-*` entries that have an `overlay-*` twin, remove their names from `scene-identical.txt`, and list them in the report. Reason: a scene equal to another one is not a state; an `alias` line would hide that.
4. UIT-47: for each scene of the last row, replace the zoom by a fit or by a value between 100% and 400% that keeps the target and its inspector or menu on screen; the contract rule `shows Zoom` plus a manual look proves it. `sheet-tool-drag-collision` must show the colliding pair (it shows an empty zoomed pin today).
5. Reference image: write the image size into the scene function as 60 mm and do not touch the default of the product's import (that is U4a/U4c1 if the default is a product fault: check `UI-b2-12` there).
6. Open every picture. For each scene that still does not match, write the name and what is missing in the report.
7. Faults that the pictures reveal in the product are written in the report with scene names; the U4 packages own them.


| Scene | Anchor | Must show | Seed or change | Contract |
| --- | --- | --- | --- | --- |
| `plugin-form`, `plugin-suggestions`, `plugin-proposal`, `plugin-form-dark`, `plugin-proposal-dark` | `scene_table.rs:21`, `scene_table.rs:22`, `scene_table.rs:23` | A plugin card in each of its three states: the input form with its fields, ranked suggestion rows, a proposal with a diff and Accept and Reject; the dark pair with `extra dark` | `plugins::scenes::form`, `suggestions`, `proposal` (`scene_table.rs:19-21`): read each and the card code in `shell/plugins/`; the three are one empty card today | differs pairwise |
| `plugin-aligned`, `plugin-failed` | `scene_table.rs:24`, `scene_table.rs:25` | `aligned` shows a success card; `failed` shows an error card with the failing check named | `plugins::scenes::aligned`, `failed` (`scene_table.rs:22-23`) | `differs` each other; `plugin-failed` shows its error text |
| `parts-imported`, `parts-imported-footprint`, `parts-imported-3d`, `parts-imported-dark` | `scene_table.rs:164`, `scene_table.rs:165`, `scene_table.rs:166` | The part-import result for a footprint and for a 3D model, each with its name and preview; dark with `extra dark` | `chooser_online::scene(s, "C165948", true, true)` (`scene_table.rs:164-181`) | differs pairwise |
| `plugins-menu`, `plugins-toolbar`, `plugins-run` | `scene_table.rs:132`, `scene_table.rs:137`, `scene_table.rs:147` | The plugins menu open; the plugins toolbar visible; the result of a run | `scene_table.rs:132-147`: open the menu in the scene (a menu is a popup: use the headless menu hooks `menu-pick` of `--script` only if the scene cannot open it directly) | differs `default` |
| `draw-import`, `draw-import-commit` | `scene_table.rs:905`, `scene_table.rs:906` | After an import the graphics follow the pointer (`draw-import`) and are placed and selected (`draw-import-commit`) | `tools::import_scene(s, "started")` and `"commit"` (`scene_table.rs:905-906`); a DXF in the scene copy (`draw-import-dxf` already stages one) | differs `board` |
| `inspect-dimension`, `inspect-dimension-edit` | `scene_table.rs:1282`, `scene_table.rs:1283` | An aligned dimension placed, selected at fit zoom, the inspector open with both endpoints and the value; `-edit` has a field focused | `inspector::scene(s, "dimension", false/true)` (`scene_table.rs:1282-1283`): place the dimension first | differs `board` |
| `inspect-footprint`, `inspect-footprint-edit`, `inspect-zone`, `inspect-zone-edit`, `inspect-error` | `scene_table.rs:1237`, `scene_table.rs:1238`, `scene_table.rs:1280` | The inspector of a footprint and of a zone; `-edit` has a field focused with its edit state; `inspect-error` shows the error on the field it names | `inspector::scene` (`scene_table.rs:1237-1307`) | differs each plain scene |
| `pad-backdrill`, `pad-properties` | `scene_table.rs:1252`, `scene_table.rs:1240` | A through-hole pad with backdrill enabled and the padstack tab open | `scene_table.rs:1252` | differs `pad-properties` |
| `gerber-page-limits`, `gerber-page-sheet`, `gerber-page-both` | `scene_table.rs:1803`, `scene_table.rs:1804`, `scene_table.rs:1805` | Page limits drawn as a dashed rectangle; the sheet border only; sheet and limits | `s.run(Action::GerbPageLimits)`, `GerbBorderTitleBlock` (`scene_table.rs:1803-1805`) | differs `gerber-front`; the three differ |
| `gerber-cleared-undo`, `gerber-cleared-all-undo`, `gerber-moved` | `scene_table.rs:1787`, `scene_table.rs:1792`, `scene_table.rs:1741` | One layer cleared then undone (layer back); all cleared then undone; a layer moved up and visibly shifted | `scene_table.rs:1741,1787,1792` | differs `gerber-cleared`; `gerber-moved` differs `gerber-front` |
| `preferences-invalid`, `preferences-3d-swatch` | `scene_table.rs:1876`, `scene_table.rs:1907` | Letters typed into a number field so that the invalid state and its message are visible; the colour picker open over a swatch | `crate::preferences::scenes::invalid`, `viewer3d_swatch` (`scene_table.rs:1876,1907`) | differs `preferences`, `preferences-3d-opengl` |
| `import-non-kicad`, `import-non-kicad-choose`, `import-non-kicad-report`, `import-non-kicad-done`, `import-non-kicad-board`, `import-non-kicad-board-ready`, `import-non-kicad-board-layers` | `scene_table.rs:2062`, `scene_table.rs:2064`, `scene_table.rs:2065` | The import wizard at each step: open, choose a pair, the report with counts and issues (not a write error), done with a confirmation; the board import ready (an Eagle file in the scene copy) and its layer mapping | `import::scenes::*`, `import_board::scenes::eagle` (`scene_table.rs:2062-2069`); `...-board-ready` panics on a missing reference file (U0a repairs the staging first) | differs pairwise |
| `rule-editor`, `rule-editor-first-rule`, `rule-editor-hole-size`, `rule-editor-delete`, `rule-editor-unsaved`, `rule-editor-menu` | `scene_table.rs:2098`, `scene_table.rs:2102`, `scene_table.rs:2103` | The rule editor: the empty state; one rule created and selected; the hole-size constraint form; the delete confirmation; the dirty marker after an edit; the add-rule menu open | the `rule-editor-*` entries (49 in `scene_table.rs`) | differs `rule-editor` pairwise |
| `rule-editor-new-width`, `rule-editor-overlay-routing-width and nine more pairs (vias-under-smd`, `via-style`, `text-height`, `spoke-count`, `permitted-layers`, `orientation`, `matched-length`, `length or absolute-length`, `diff-pair)` | `scene_table.rs:2135`, (no entry in `scene_table.rs`), (no entry in `scene_table.rs`) | Each `new-X` and `overlay-X` pair renders one picture. Decision: keep `overlay-X` (the constraint form with its illustration) and delete the `new-X` entry of each of the ten pairs: they carry no state of their own; record the deleted names in the report | `scene_table.rs` entries named `rule-editor-new-*` | none for deleted scenes |
| `checks-not-run` | `scene_table.rs:1039` | The Checks panel before any run: "Not checked" and a Run button | `checks::scene(s, "not-run")` (`scene_table.rs:1039`) | differs `board` |
| `dogbone-corners`, `dogbone-corners-no-slots` | `scene_table.rs:205`, `scene_table.rs:206` | The dogbone dialog; `-no-slots` shows the "slots" option Off | `dialog_scene(s, Action::Command("pcbnew.InteractiveEdit.dogboneCorners..."), ..)` (`scene_table.rs:205-206`): the second sets no field today | differs each other; `shows` the option state |
| `force-show-fields`, `force-show-fields-off` | `scene_table.rs:615`, `scene_table.rs:616` | Fields forced visible on, and off; the board shows the difference | `board_display::force_show_fields_scene(s, true/false)` (`scene_table.rs:615-616`) | differs each other in the board region |
| `craft-rubber` | `scene_table.rs:638` | A rubber band between the pointer and the last point | `tools::sheet_scene_at(s, [129.54, 129.54], 12.0)` (`scene_table.rs:638`) | differs `sheet-plain` |
| `route-selected` | `scene_table.rs:668` | A routed track selected, not the route tool | `tools::route_scene(s, "selected")` (`scene_table.rs:668`) | differs `route-tool` |
| `break-track-locked`, `inspect-pick-clearance` | `scene_table.rs:686`, `scene_table.rs:687` | A locked track about to be broken: the lock stated; a clearance pick: the clearance value drawn | `tools::break_scene`, `inspect_pick_scene` (`scene_table.rs:686-687`) | differs `board` |
| `reference-image-carry`, `paste-image-carry`, `reference-image-point-editor`, `image-properties` | `scene_table.rs:770`, `scene_table.rs:789`, `scene_table.rs:780` | A reference image 60 mm wide, carried with its bounding box and live position; pasted; point-edited; its properties. Today it is 1.6933 mm square | `scene_table.rs:770-789`, `tools::image_properties_scene` (`scene_table.rs:911`): set the image size to 60 mm | differs `board` |
| `export-empty`, `export-failed` | `scene_table.rs:2085`, `scene_table.rs:2086` | The export dialog with nothing to export (a sentence and the way out); the export dialog after a failure (the cause and a retry) | `export::scenes::empty`, `failed` (`scene_table.rs:2085-2086`) | differs the working export dialog; `shows` the sentence |
| `clarify-highlight`, `place-footprint`, `context-table-cell`, `draw-menu`, `tune-menu`, `via-menu`, `draw-zone-cutout`, `draw-zone-cutout-commit`, `draw-zone-similar`, `route-menu`, `sheet-pin-selected`, `sheet-pin-font-list`, `table-cell-selected`, `sheet-tool-drag-collision` | `scene_table.rs:665`, `scene_table.rs:967`, `scene_table.rs:1079` | UIT-47: these scenes are staged at 500 to 3,300 percent zoom. Stage them at fit or between 100 and 400 percent, with the target item and its inspector or menu visible together | the zoom call of each (`tools::clarify_highlight_scene` `scene_table.rs:665`, `footprint_place_scene` 967, `palette::scenes::context_table_cell` 1079, `draw_menu`, `tune_menu`, `via_menu` 1200-1202, `sheets::scene_inside` 1506-1511, `tools::drag_collision_scene` 1501); `sheet-tool-drag-collision` must show the colliding pair | the zoom shown in the status bar is between 50% and 400% (`shows` "Zoom"); `differs` the neighbour |
7. **Split view scenes.** When the split view lands (W3A and the W track), add `split-schematic-board` (schematic left, board right, a net highlighted in both) and `split-board-3d` (board left, 3D right) to the table and the contract with `needs split`; render them at 1440 by 900 and 1920 by 1080. Scenes that open a second editor window are not added (separate windows are not the default).

## Proof

- Before: the md5 groups of the staging list (`plugin-aligned.png` equals `plugin-failed.png`: `md5 110104218280ea917d7fc8aa45dcc5f0`, UI-b0-06). After: `cargo xtask scenes --only plugin-` and the other prefixes of the table exit 0 with no `scene-identical.txt` line left for these groups.
- Mutation check: restore one old staging (put `s.run(Action::GerbPageLimits)` back into `gerber-page-sheet`); the sweep must fail `gerber-page-sheet` against `gerber-page-both`.
- Pictures to open: every scene of the table. The reviewer must see: three different plugin cards; a visible reference image with its box; `gerber-page-limits` showing a dashed limit rectangle; an invalid field in `preferences-invalid`; a rule editor whose `-first-rule` has one rule in the tree; the zoom in the status bar of the last-row scenes between 50% and 400%.

## Out of scope

- The product faults that the new pictures show (a netless zone committed, a polygon drawn opaque black, handles too small, conditions clipped): U4a, U4c1 to U4c3, U4k2, U1a.
- The VCS, compare, manager, welcome, simulator and 3D scenes: U0b and U0c. The sheet, symbol, footprint and drawing sheet scenes: U0d.

## Owner decisions

1. Delete the ten duplicate `rule-editor-new-*` scenes? Recommendation: yes. If the owner wants one scene per constraint with the rule just created, the default is: they are deleted and the `overlay-*` scene is the one per constraint.

## Dropped

_None._
