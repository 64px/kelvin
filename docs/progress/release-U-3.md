# Group U-3: Screens, every editor

[U-3 implementation](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A6ff1c134-bc30-4cb4-95eb-f2924606bcd9) resumed on Astra 6.3 Low, standard tier. Use the existing `u3-batch2` and `int/U-3` trees, only `seat-app2` via `pc-sh`, and no helper lanes. The release log and `EXECUTION.md` govern the batch checks.

## Packages

| Package | State | Lane (task id suffix) | Branch | Batch |
| --- | --- | --- | --- | --- |
| U4a | done, batch 1 | `...delegate-task:u3-u4a-1` | `t3/U4a` | 1 |
| U4b | done, batch 1 (lead took over the faults) | `...delegate-task:u3-u4b-1` | `t3/U4b` | 1 |
| U4j | done, batch 2 | `...delegate-task:u3-u4j-1` | `t3/U4j` | 2 |
| U4c1 | done, batch 2 | `...delegate-task:u3-u4c1-1` | `t3/U4c1` | 2 |
| U4d | done, batch 2 | `...delegate-task:u3-u4d-1` | `t3/U4d` | 2 |
| U4e | done, batch 2 | [U-3 U4e symbol editor and tables](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A50da70b0-b09b-4c07-995c-84c233fd628d%3Adelegate-task%3Au3-u4e-1) | `t3/U4e` | 2 |
| U4f | done, batch 2 | `...delegate-task:u3-u4f-1` | `t3/U4f` | 2 |
| U4o | done, batch 2 | | `t3/U4o` | 2 |
| U4c2 | 461c73ed4 ready, needs U2g | U4c2 | `t3/u4c2-board-routing-tuning` | |
| U4c3 | d262c4e87 ready, needs U2d, U2f | U4c3 | `t3/u4c3-board-inspector-selection` | |
| U4h | 2a981695e ready, needs U2c | U4h | `t3/kelvin-u4h-viewer-3d` | |
| U4i | 38ce68a1e ready, needs U2d | U4i | `t3/kelvin-u4i-simulator` | |
| U4k1 | 59d94f661 ready, needs U2d, U2f | U4k1 | `t3/kelvin-0-2-u4k1-setup-dialogs` | |
| U4l | 50f999c39 ready, needs U2a, U2d, U2f, U3d | U4l | `t3/u4l-preferences` | |
| U4k2 | d9b2f06b6 ready, needs U1d, U2f, U4k1 | U4k2 | `t3/u4k2-rule-editor` | |
| U4g | a7070a46b ready, needs U2c, U2g, U3c | U4g | `t3/u4g-gerber-viewer` | |
| U4m | 5539cb7fa ready, needs U2a, U3c | U4m | `t3/u4m-import-export-outputs` | |
| U4n | 89382a8b4 ready, needs U3c, U2g | U4n | `t3/implement-u4n-plugins-console-remote` | |

## Decisions

- The package step "before pictures" is the lead's, once per batch, on the PC (EXECUTION.md section 4: a lane does not build the app). Pictures of U4a and U4b from `v02` at 2f01bdb11: `~/kelvin-build/u3-before/{u4a,u4b}/` on the MacBook, not committed (the repository keeps no scene pictures).
- U4a and U4b run side by side. File split: U4a has `shell/tools/`, `ghost_diff.rs`, the point-editor painter; U4b has `crates/render`, the fit functions, `footprint_viewer/`, `chooser.rs`.
- Both lanes may take `seat-app2` for a compile check (EXECUTION.md section 4 case 2).

## Open

- Asked the orchestrator for a ruling on UI-b7-08 (hidden fields default). Proceeding with KiCad's default `true` unless told otherwise.
- UI-b2-31 (rail label, Fit board) waits for W3D.
- `v02` (before pictures, 2f01bdb11): `net-colors-many: two renders differ (determinism probe)`. Check it again at the first batch; report it to the orchestrator if it still fails.
- All 102 before pictures are rendered.
- Gates that `v02` fails and that are not this group's: `kicad-cli-check`, `theme-check`. This group adds nothing to either.

## Batch 1 (2026-12-10, `int/U-3` before the U1a merge)

- Ran: 102 scenes at 1440x900 and 48 dark/960 extras; `cargo test -p kelvin-render --lib` 85 passed, 33 ignored; app tests 49 passed, 2 ignored; comments, test-bar, dup-fn, swallow, network-check: 0.
- Failed: determinism probe (sheet-line-point-editor, 3d-bottom, 3d-ortho), dead-pub 1, file-size 4, theme-check 2, board label halo erased pad numbers, grey outline on selected schematic text, footprint viewer labels many times too large, no arc stroke in point-editor-arc-keep-radius.
- Lead fixes in 23aa67ac0; the arc is being probed.
- 3d-bottom (143 px, 2 levels) and 3d-ortho (35 px): shading noise, to confirm.
- Kept as the package decided (b2-79): chooser previews fit the F.Fab value text, so small footprints look small.

## Batch 1 verification (lead fixes)

- Seat: build clean; app tests (the_keep_radius point_edit board_pick smart_guides vertex_pane footprint_viewer ghost_diff sheet_draw) 49 passed, 2 ignored; comments, test-bar, dead-pub, file-size, dup-fn, swallow 0; network-check 0 attempts (Mac seat; the PC run lacked a `cargo te` self-test line); theme-check 0 (Mac seat); `cargo test -p kelvin-render --lib` 85 passed, 33 ignored.
- Determinism probe: only `net-colors-many` differs, as on `v02`.
- Judged at 1440x900 light (126): 3d-bottom, 3d-front, 3d-ortho, agent-ghost-added, board-page-fit, checks-inspect-symbol, chooser-header, context-symbol-units, draw-circle, draw-dim-aligned, draw-dim-aligned-commit, draw-dim-center, draw-dim-orthogonal, draw-dim-radial, draw-rectangle, draw-rectangle-commit, draw-table, draw-table-commit, draw-textbox, draw-textbox-form, draw-textbox-form-small, draw-textbox-idle, duplicate-carry, edit-vertices, footprint-assignment-3d, footprint-dimension-point-editor, footprint-dimensions, footprint-edit-library, footprint-edited, footprint-open, footprint-pad-point-editor, footprint-point-editor, footprint-rule-area, footprint-text-box-point-editor, footprint-viewer, footprint-viewer-3d, footprint-viewer-filtered, gerber-cleared, gerber-cleared-all, gerber-cleared-all-undo, gerber-cleared-undo, gerber-dcode-text, gerber-flip, gerber-flip-dcode-text, gerber-page-a3, gerber-page-zoom, gerber-sketch-all, gerber-sketch-flashed, gerber-sketch-lines, group-point-editor, inspect-symbol, inspect-symbol-edit, inspect-symbol-field, label-staged, layer-viewport-switcher, layer-viewports, microwave-gap-carry, net-colors, net-colors-all, net-colors-highlight, net-colors-many, net-colors-shape, new-symbol-derived, paste-carry, paste-image-carry, place-footprint-chooser, place-footprint-chooser-3d, place-footprint-chooser-browse, place-footprint-chooser-recent, place-footprint-chooser-unselected, plugin-proposal, plugin-proposal-dark, plugin-proposal-sheet, point-editor, point-editor-anchors-debug, point-editor-angles, point-editor-arc-keep-center, point-editor-arc-keep-endpoints, point-editor-arc-keep-radius, point-editor-arc-keep-radius-x2, point-editor-extension-snaps, point-editor-fixed-length, point-editor-snap-lines, proposal, reference-image-carry, reference-image-point-editor, route-pair, route-pair-dimensions, sheet-from-file-corner, sheet-hidden, sheet-image-point-editor, sheet-import-staged, sheet-line-point-editor, sheet-point-editor, sheet-tool-arc, sheet-tool-bezier, sheet-tool-bus, sheet-tool-bus-entry, sheet-tool-circle, sheet-tool-junction, sheet-tool-label, sheet-tool-no-connect, sheet-tool-rectangle, sheet-tool-rule-area, sheet-tool-sheet, sheet-tool-symbol, sheet-tool-table, sheet-tool-text-box, sheet-tool-wire, sheet-tool-wire-45, sheet-tool-wire-bent, sheet-tool-wire-free, sheet-tool-wire-start, symbol-de-morgan, symbol-derived, symbol-edited, symbol-export-view, symbol-hidden-shown, symbol-many-pins, symbol-open, symbol-point-editor, symbol-selected-field, symbol-text-follows, symbol-tool-pin, symbol-units, table-cell-point-editor.
- Judged dark and 960x640 (48): agent-ghost-added-dark, agent-ghost-added-small, chooser-header-dark, chooser-header-small, footprint-dimensions-dark, footprint-dimensions-small, footprint-point-editor-dark, footprint-point-editor-small, footprint-text-box-point-editor-dark, footprint-text-box-point-editor-small, layer-viewport-switcher-dark, layer-viewport-switcher-small, layer-viewports-dark, layer-viewports-small, net-colors-all-dark, net-colors-all-small, net-colors-dark, net-colors-highlight-dark, net-colors-highlight-small, net-colors-many-dark, net-colors-many-small, net-colors-shape-dark, net-colors-shape-small, net-colors-small, point-editor-anchors-debug-dark, point-editor-anchors-debug-small, point-editor-angles-dark, point-editor-angles-small, point-editor-arc-keep-center-dark, point-editor-arc-keep-center-small, point-editor-arc-keep-endpoints-dark, point-editor-arc-keep-endpoints-small, point-editor-arc-keep-radius-dark, point-editor-arc-keep-radius-small, point-editor-dark, point-editor-extension-snaps-dark, point-editor-extension-snaps-small, point-editor-fixed-length-dark, point-editor-fixed-length-small, point-editor-small, point-editor-snap-lines-dark, point-editor-snap-lines-small, sheet-line-point-editor-dark, sheet-line-point-editor-small, sheet-point-editor-dark, sheet-point-editor-small, symbol-point-editor-dark, symbol-point-editor-small.

## Batch 1, merged with v02 4fe61fb5f

- v02 brought W3A's docked layout. Edit Corners and the group section now sit inside the docked inspector; the corner buttons read Insert / Delete / Done to fit 272 px.
- Orchestrator rulings: previews leave F.Fab text out of the fit (done in `render/library.rs`, so the F.Fab value now runs off the preview edge on small parts); staged polygons stay solid (KiCad parity); the 960x640 chooser goes to U-1.
- Seat: app tests 73 passed, 2 ignored; comments, test-bar, dead-pub, file-size, dup-fn, swallow 0. Mac seat: render --lib 85 passed, theme-check 1 problem (37 muted values, the same as `v02`).
- Judged at 1440x900 light after the merge: edit-vertices, group-point-editor, point-editor, footprint-point-editor, footprint-text-box-point-editor, footprint-viewer, footprint-viewer-filtered, place-footprint-chooser, net-colors-shape, reference-image-point-editor.

## After batch 1

- Orchestrator reversed the preview-fit ruling: the fit covers every drawn text again (fa40a70db), and the footprint viewer's dimension lines sit outside the footprint.
- The full suite on `v02` found `a_fit_made_for_a_stale_size_is_made_again_for_the_laid_out_one_unless_the_user_moved` failing: the test now expects the 6 percent margin (ec454cc6c). Every batch from now runs the whole `cargo test -p kelvin-app`, not a filter.
- The U4j merge is started on branch `u3-wip-u4j` (checks.rs and library.rs resolved there, not compiled). Redo it on the new head.

## Batch 1 follow-up (2026-12-12)

- One fit margin (`fit_margin_px`) on open, rebuild, dock and first-run; `FIT_MARGIN` is gone (1d6599517). `dock.rs` is W's, `first_run/boards.rs` O-L's.
- Seat (on `v02` 7374df6b6): app tests 1072 passed, 1 failed (`stack_tests`, State 29008 B), 92 ignored; file-size, dead-pub, dup-fn, comments, test-bar, swallow 0; theme-check 1 (the muted budget, fixed by `v02` since).
- Boxing `staged_bounds` changes nothing: State measures 28720 B on the Mac with and without it.
- Judged: footprint-viewer, footprint-viewer-filtered, place-footprint-chooser, board, first-run-3.

## Batch 2 (U4j, U4d, U4f, U4c1, U4o, U4e)

Built on branch `u3-batch2`, v02 `b471445f1` merged. Lane branches of U4o and U4e are `t3/U4o` and `t3/U4e`; the gate fixes came from lane `t3/u3-b2-gates`.

Lead fixes that change what the user sees:

- A comparison (symbol or footprint with library) takes the whole Checks dock and raises it to 340 px. In the dock's right column it sat below the fold, on plain v02 too.
- Sheet sync: "Break association" was cut off the right edge.
- Symbol checker: long messages were cut off.
- Calculator: no warning for an unset regulator data file (KiCad reads it silently at start).
- "Remind me later" on the update card hides it for this run and stores nothing.
- Palette: no rank boost for engine commands, none for a menu label that only starts with the query.
- Empty form fields keep the white fill.

Run on the PC (seat-app1): build ok; `cargo test -p kelvin-app` 1109 passed, 0 failed, 92 ignored; `-p kelvin-render --lib` 85 passed, 33 ignored; `-p kelvin-engine --lib update_check` 3 passed; file-size, dead-pub, dup-fn, comments, test-bar, swallow, theme-check 0 problems. Six new tests seen failing against broken code. 136 scene pictures rendered and judged on contact sheets; the changed ones again after each fix.

At the earlier review, before the final render:

- `compare-footprint` shows no verdict line when the report lists neither a difference line nor "No relevant differences detected.".
- `compare-footprint` and `compare-footprint-blend` are the same picture, as are `draw-zone-cutout` and `draw-zone-similar` (both pairs identical on v02 before this batch).
- `compare-board-menu` fails its contract line (0.8% against 0.8%) on plain v02 as well; the line came with `113cee86b` (U0b).

## Batch 2 recovery, 2026-12-12

- The interrupted repeat never got a seat. The preserved run in `C:/kelvin-build/u3-b2/final` logged a second-render access violation (-1073741819) for `draw-via-nets` and a pixel mismatch for `symbol-properties-derived`. Later overlapping filters wrote matching main and probe PNGs for both. The failing pairs are gone.
- Reopened all 136 main PNGs on contact sheets. The two footprint pictures show 50% and 25%. The zone pair also has distinct hashes. Neither pair needs an alias. The earlier `compare-board-menu` issue belongs to the git comparison seed, outside U4j.
- `seat-app2`, plain `v02` at `58487a06a`, `cargo build --bin kelvin-app` and eight `cargo xtask scenes --only` runs for each affected scene. All 16 pairs passed, zero skipped. All 16 PNGs per scene match byte for byte. Opened both scenes. Baseline logs and pictures are under `$TMP/u3-58487a06a`.
- Merged `58487a06a` in `b39797721`. U1c owns the wide frames and W4B routes feedback. Create Array uses the same position argument as U2h. `e4e8b481a` displays library lookup failures instead of a blank verdict and labels the single selected bus the migration actually changes.

- `afcbe6f4b` removes the premature confirmation of a file write. The merged build passed all 16 repeat pairs, zero skipped. Each scene produced 16 byte-identical PNGs. `draw-via-nets` offers VCC, GND and Net-(D1-K) on top_layer/bottom_layer. `symbol-properties-derived` shows why LM358 inherits the parent units. Neither original failure reproduced on either build. No retries or exemptions were added.
- Opened 54 further snapshots in `$TMP/u3-afcbe6f4b/merged` on the PC. The filters were compare-footprint, compare-symbol, create-array, footprint-assignment, symbol-fields-table, symbol-pin-table, symbol-properties-fields, rescue-symbols, sheet-chooser-blocks, sheet-sync, migrate-buses, update-notice, palette-menus and draw-zone. Compare Footprint shows “The library is not included in the current configuration.” at both 25% and 50%. Compare Symbol says the two are identical. The sync controls fit.
- One probe failed on `create-array`. The main and probe JSON trees match byte for byte. Of 139 logs from this run, only `merged/create-array.err` reports “Intel(R) UHD Graphics 770 (Dx12) made no device (no GPU device: Not enough memory left.)” and a switch to the RTX 4070 Ti. Its probe stayed on Intel. The largest pixel channel difference was 3/255. The follow-up uses `WGPU_ADAPTER_NAME=NVIDIA` only for this run.
- The parent found a disabled Close on Footprint Associations and a stale Migrate action after the last bus. Also check the assignment save target from the board and the fields table index. In `symbol-properties-fields`, Bottom touched the Italic checkbox. Retest these changes with the four regression guards and updated pictures. The first merged app suite passed 1,113 binary tests, 9 library tests and 3 integration tests with 95 ignored overall and no failures. The first merged build passed file-size, dead-pub, dup-fn, comments, test-bar, swallow, theme-check and feedback with zero problems.

## Review fixes and proof

- b81ecd764 builds the grouped display index once per refresh. Ungrouped rows use direct indexing. Group checkboxes and headers no longer intercept scroll targets. The Symbol Properties fields now separate Bottom and Italic.
- 2d522f00f routes both Ctrl-S and the assignment footer to the schematic even from the board. Cancelling the alias warning left the old sheet bytes intact and the assignment dirty in memory. No saved timestamp appeared. Accepting the retry made the sheet clean and the reopened file contained the assigned footprint.
- 47719da45 lets Footprint Associations close by click and Enter without editing. Migrating two buses visits both label pairs and Close adds no third edit. The four new guards failed on the four mutations and passed after restoration. See red.log and green.log in C:/kelvin-build/tmp-v02-seat-app2/u3-review.
- Inspected all 25 PNGs in that directory under fixed. All 24 probes passed, none skipped, all 49 GPU logs report the RTX 4070 Ti. The two bus states show Migrate 1 bus then Close. Footprint Associations has an enabled Close. All seven assignment states fit. The three comparison panels show the library issue or identical result. The four array states show the grid, circular preview, invalid input and small frame. The five table states show edit, edited, filter, grouped and empty results. Both Symbol Properties panels and the via net chooser are legible.
- The recovered app.log reports 1,128 passed, 95 ignored and one failure. Windows refused to remove the assignment test directory while local history was still writing. Seven static checks passed. The theme scanner counted file access and an engine query in dialog_tests/frame.rs as live frame work. c5657c152 joins the history writer and names the test module frame_tests.rs. No budget changes. Production sources match the reviewed renders.

## Batch 2 retest, 2026-12-13

On seat-app2, snapshot parent c72a0e849c231259fbc81aa0d17f1940eae8e5d6 passed theme-check with 0 problems. The combined project_less_save_tests and dialog_tests::frame_tests filters passed 10 of 10 in 3.25 s, 0 ignored, 1,199 filtered. The previous directory cleanup failure did not recur. The run covered a cancelled schematic save from Board and its successful retry, no-effect Close by click and Enter, and migration of two buses without a third edit. Logs are C:/kelvin-build/tmp-v02-seat-app2/u3-review/theme-retest.log and save-retest.log.

U4c1, U4d, U4e, U4f, U4j and U4o are ready for integration. This reran the failed checks only. The original two failing screenshots were overwritten, and matching before and dark captures are incomplete. The remaining editor work continues separately on int/U-3.

## Integration through 89230c498

Batch 2 was verified in isolation and submitted as 5fb6232af. The app and pictures have no production changes since the reviewed run.

The group checkout includes v02 f54a433ae, U-2 d16c820ee and U1d with 46db645f8. Through 2091240f7 it combines U4c2, U4c3, U4g, U4h and U4i. Through fba6b70bb it adds U4k1, U4k2, U4l, U4m and U4n. Retained the shared controls, toolbar widths, net names, migration completion, zone renames, setup search and help, numeric units, grid persistence and layer edits. Compared setup with the inbox reference. All changed Rust files parsed and git diff --check passed. No integrated build yet.

## Shared controls and routing

At 5c2b51eb5 the changed files match both frame and spacing budgets in local source scans. The palette again excludes board.inject_marker. Shared database loading and scene setup remove duplicate calls. Placement copies validate the final path, create exclusively and clean up failed writes. File and folder choices check the project identity. Both zone preview and apply include renames. Rust parsing and git diff --check passed. PC gates remain pending.

Through 0b077c68b the group includes U1d cf7128187, v02 4771f8b3d with R0c and R0d, and U-2 3a3b685f1. Kept the fitted table alongside Syntax Help, the inert grid navigation with one footer, expanded analysis actions, all scene helpers, U2h placement and U2g progress with Discard. Retained the board chip width reserve, decoded router endpoints and U-2 library path fix. The 411 added or modified Rust files parsed at ebc1d8aab and the five changed Rust files parsed again after U-2. No bare truncations, spacing or file-size overruns in local scans. git diff --check passed. Updated inbox/U4l-with-OL-U1d.patch for the Preferences merge against d2e3ca14e. The root owns the extra import replay.

## Integrated editor checks, 2026-12-13

On December 13 U-2 released seat-app2 at 01:01 UTC. Merged 25eef41c2 including 78933dfc9 at e71992777. Kept the snapped via target in crosshair and hint, Gerber flip and clipping, narrow property labels, table fitting, simulator analysis and chooser footer. 89c1a9ae2 reserves space for block and unfold buttons. Root owns the two 3D repeat failures in u2-u5-16705 and u2-u5-23705. Keep the same GPU and probes.

- b7a75ee82 passed cargo check --workspace --all-targets after six app errors and three outdated grid arrays. Fixed board minimum clearance and field formatting, paper size lookup, the inspector header, text and Gerber imports and the five-editor window state.
- Reproduced the obsolete BOM newline in bom-before.log. Applied U4m-bom-with-U3c.patch at 471385be5. All four BOM tests passed, including the failed generator and clearing the failure on removal.
- Under C:/kelvin-build/tmp-v02-seat-app2/u3-editors, first.log has all ten expected mutation failures and four passing BOM tests. Broke partial field selection, preset order, zone renaming, effective net class, atomic Gerber reload, hidden marker filtering, aspect warning, stored grid key, alternate binding comparison and stale folder rejection. second.log has two more expected failures for runtime grid reload and Undo after export. green.log passed 14/14 on restoration. The folder callback accepted the old directory on the mutation and preserved the new project on restoration. c954ff153 retains that regression guard.
- focused.log ran 135 passed, one failed and nine ignored. Horizontal pitch was displayed in mm and stored in mils. The fixture typed 150 mm and expected 150 mils. Check 3.81 mm against the independent 150 mil expectation and break the conversion before the next run.

## Integration through 8d165b7ee

- Merged v02 2f49e8b69 at 0ec6e914d. The landed O2a has a separate Connect Agents modal. The old Preferences patch is obsolete. Removed the retired wizard views and kept first-run demo selection, agent history groups, placement helpers and the table draft test. Root is tracking the intermittent Windows heap crash. The five editor limits now match actual file lengths, including scene_table.rs 2156 and shell/mod.rs 3473.
- Engine search mutations failed 2/2 in engine-red.log and passed 2/2 on restoration in engine-green.log. The two cases cover a dotted ngspice directory ahead of PATH and KiCad Frameworks on a mirrored Mac layout.
- plugin.log and plugin-extra.log each passed 5/5. The second run added an absolute path and the second source board. Existing project and rules siblings retained their bytes and no board was created on refusal. A nested output succeeded after both files were absent. A second placement marks copy could not overwrite the first.
- At 01:30 UTC the PC guard refused starts twice, exit 75 with 9396 and 9257 MB free on C. Root asked for no new starts and no lock changes. No job remains active. The pitch fixture edit is intentionally uncommitted until tested.

## Restored integration on seat-app2

Root lifted the disk hold at 01:31 UTC. The next check reported 27096 MB free on C. Commit 028b1fc3a uses the common fixed formatter for Gerber, print and microwave measurements. Commit 7eef53538 repaired both Connect Agents references to the retired primary color. The integrated tree includes 25eef41c2 and cf7128187. Connect Agents has its own modal, so the old Preferences patch no longer applies.

At deeb18502 the workspace check passed for all targets (workspace.log). The initial focused run passed 135 and failed the pitch fixture. It typed 150 into a millimetre field. The test now enters 3.81 mm and reads 150 mils from eeschema.json. Disabling conversion produced 4 mils (pitch-red.log). Restoration passed 139 with nine ignored (focused-after.log), including five grids and the schematic table draft after Syntax Help. Guide snapping passed 1/1 (guides.log). Five ignored release checks passed separately (release.log), covering rule settings, VRML, board print options, DXF and the print objects tab. ODBC, interactive web view, embedded Python environment and system printer checks remain outside this headless run.

## Integrated editor review

The first gate run on deeb18502 passed test-bar, dup-fn, comments, swallow and feedback. Theme-check reported five scroll regions and 38 muted values against a budget of 34. Words reported eight issues. File-size found 1044 lines in scene.rs against 1040. Dead-pub found two stale entries. At e97e72c84 I fitted the scroll regions, promoted counts and results to full ink, separated syntax from rule captions and kept file diagnostics in the log. The renderer now decodes emphasis beside its encoder and scene.rs has 1038 lines. I removed both stale entries and lowered the size budget. Commit 90fa1febe includes root’s 289fd5339 for first run and comparison errors.

The PC selected 248 scenes from 1238 with the normal checks, matrices and repeat probes. A disposable selector reads 237 package names, four Preferences cases and seven shared states. It adds 960×640 light and 1440×900 dark to the first twelve per package and the three sheet chooser states. Variant names include -u3- to keep assembly-dark and plugin-fab-written-dark distinct from dark variants. The Mac has 21 matching archived frames in before0.jpg and before12.jpg under the U-3 proof directory. They cover microwave gap, layer viewports, selected items, Gerber, 3D and schematic import. Full matched baselines remain unavailable.

- U4c2. The guide dimensions and highlighted routes stay visible on the board in both themes. The 960×640 drill error extended 8 px past its card. Commit 0d917d2a2 constrains the text to the column.
- U4c3. Find, zone priorities, group controls and net class matching stayed separate from the toolbar. The 960×640 control chart cropped row labels and the Focused column. Commit 321890f0e fits the full chart into the window.
- U4k1. Reviewed 65 frames. Board and schematic setup leave Apply visible at narrow widths. Layer removal lists affected items before deletion. The import page replaces the previous nested card and keeps Back visible.
- U4n. Assembly truncated the Both sides label in the dock. Commit 2ca3e3517 uses Both. The plugin outcome panels show file counts, the preflight path and warnings. The console identifies the missing Python runtime.

## Batch 3 verification

The first run used deeb18502. All 547 available frames were inspected at contact-sheet scale, with individual PNGs for suspect cases. Counts include 51 U4c2, 68 U4c3, 36 U4g, 36 U4h, 44 U4i, 65 U4k1, 36 U4k2, 75 U4l, 66 U4m, 55 U4n and 15 shared frames. No scenes skipped. Twenty determinism probes passed. The board-setup and board-setup-layers alias is registered. Three failures remain in the original scenes.log.

1. Preferences at 2560×1440 light exited -1073741819 after opening pic_programmer on NVIDIA GeForce RTX 4070 Ti, DX12. The original stderr remains at D:/kelvin/u3-editor-proof/screens/preferences-u3-wide-light.err and in the Mac proof directory. Root is tracking the Windows crash.
2. The legacy color pair showed the same numbered pads because neither view contained a via. Commit 65ac854d7 frames a through via and the closest plated pad together. UI-b1-38 intentionally scopes the display color to through vias, approved by root at 01:57 UTC. KiCad 10.0.8 pcbnew/pcb_painter.cpp:266–291 applies it to normal plated padstacks. The stored flag, plotting and printing remain unchanged. The Preferences label now names through vias.
3. The layer deletion prompt drew over Board Setup. Commit 07d0c9ddc hides setup while the confirmation is open. A second Apply after Cancel prompted again, with four original drawings retained until confirmation.

The other inspected fixes include the Gerber reload title hidden underneath the strip (e02f5a9aa), palette results pushing the footer below short windows (3be3d9aba), context-grid showing Select (58ee49e6b), and Preferences cutting off descriptions (f1629bd1c). Simulation showed pin mapping, embedded models, AC, transient and operating-point output. Custom rules showed three copyable examples, validation and matching diagrams. The sheet chooser and bus lists have space for the filter, selected item and Cancel. The table draft remains beside Syntax Help. 3d-capture-progress shows the turntable at 37/120. This single render does not resolve the two separate U-2 repeat failures.

A delayed archive picker used to write old.zip/ into a different folder destination. The test in stale.log reproduced it with the guard removed. Commit 8193d7672 discards an answer after closure or replacement. The normal answer still gives release.zip. viewer.log passed 46 with nine ignored, including the restored picker, setup pages, menu and shortcut parity, 3D export format and units, failed writes, Gerber commands and layer presets. The four disposable additional checks kept an existing BOM netlist on Cancel, rejected an empty list of jobs, refused a blank render path and checked layer cancellation. The nine excluded export tests cover release plot comparisons, archive generation and Jetson timing. They are separate from the five release checks above.

At 8193d767223ee1ca38586792b08e99a640f525ac cargo check --workspace --all-targets passed. All nine xtask gates passed with zero problems. The logs in C:/kelvin-build/tmp-v02-seat-app2/u3-editors use the names theme-check, words, file-size, test-bar, dead-pub, dup-fn, comments, swallow and feedback with a .log extension. Words has 93 allowed entries. The size and dead-pub lists only shrank.

## Batch 3 recheck

At 8193d7672, recheck.log reports 41 selected, 141 rendered, 0 skipped, 20 probed, 0 failures and 0 identical groups in 160 seconds. Inspected all 141 frames under D:/kelvin/u3-editor-proof/recheck on twelve sheets and both old-skool-via-color frames at native size. U1 pad numbers 5 through 8 stay black on red as the adjacent via rings change color. The via net names remain faint on the pale rings.

The narrow Grid menu shows grid values. The Gerber title clears the strip, the palettes keep their footers, the track error wraps and the control chart fits. Assembly shows Both, Front and Back. Preferences hotkey descriptions fit their column. Only the layer deletion confirmation appears, with Cancel and Delete Items. Wide light Preferences rendered on retry. The original Windows crash remains unexplained. Root retains the separate U-2 3D repeat investigation. No adapter or probe changes.

Accepted U4c2, U4c3, U4g, U4h, U4i, U4k1, U4k2, U4l, U4m and U4n with the limits in their done records. Released seat-app2 to root.
