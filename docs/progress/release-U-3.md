# Group U-3: Screens, every editor

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-3`, symlink `~/Honey/kelvin-wt/int-U-3`. Seat `seat-app2` (shared with U-1, U-2; `seat-app1` after ten minutes busy). Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages. All lanes are Ember (`muse-ember-1.1`).

## Packages

| Package | State | Lane (task id suffix) | Branch | Batch |
| --- | --- | --- | --- | --- |
| U4a | done, batch 1 | `...delegate-task:u3-u4a-1` | `t3/U4a` | 1 |
| U4b | done, batch 1 (lead took over the faults) | `...delegate-task:u3-u4b-1` | `t3/U4b` | 1 |
| U4j | code accepted, not merged; batch 2 | `...delegate-task:u3-u4j-1` | `t3/U4j` | |
| U4c1 | accepted after one send-back (77a7164fc), not merged; batch 2. Carry the `status` indent into `draw/status.rs` at merge; new test `push_out_picks_the_smallest_exit` to see fail once | `...delegate-task:u3-u4c1-1` | `t3/U4c1` | |
| U4d | accepted after one send-back (85dd2459b), not merged; batch 2 | `...delegate-task:u3-u4d-1` | `t3/U4d` | |
| U4e | waits on U1a, U2e, U4b | | | |
| U4f | accepted after one send-back (d853aef6e), not merged; batch 2 | `...delegate-task:u3-u4f-1` | `t3/U4f` | |
| U4o | waits on U1a, U2e | | | |
| U4c2 | waits on U1a, U4a, U2g | | | |
| U4c3 | waits on U2f, U2b, U4b | | | |
| U4h | waits on U1a, U2c | | | |
| U4i | waits on U1a, U2d | | | |
| U4k1 | waits on U1a, U2b, U2d, U2f | | | |
| U4l | waits on U1a, U2b, U2f, U2d | | | |
| U4k2 | waits on U1d, U2f, U4k1 | | | |
| U4g | waits on U2c, U2g, U3c | | | |
| U4m | waits on U1b, U1c, U2a, U3c | | | |
| U4n | waits on U1a, U3c, U2g | | | |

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

## Batch 2 (in progress, branch `u3-batch2`)

- U4j, U4d, U4f, U4c1, U4o, U4e merged and compiling. Lane branches of U4o and U4e are `t3/U4o` and `t3/U4e`.
- Still to do: merge `int/U-3`, PC build, new tests seen failing once, app tests, gates, render and judge the scenes, verdicts in `done/`.

## Next

1. Finish batch 2.
2. U4c2, U4c3, U4h, U4i, U4k1, U4l, U4k2, U4g, U4m, U4n as their dependencies land.
