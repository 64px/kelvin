# W3D The readout rail: the status bar becomes a 26 pt rail under the canvas
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Aa18e7428-7288-4b69-a754-184766951023   Model: Ember 1.1   Branch: t3/W3D   Commits: 4ced17349..cf4fe9b15 (incl. merge d69ff9211 of int/W 7d96c03c0)
Files changed: 10, rail.rs 350, hud.rs 82, history.rs 6, layout_tests.rs 6, background_jobs.rs 5
Steps done: 1, 2, 3, 4, 5   Steps not done: none
Anchors that had moved or were gone: hud::status stood at hud.rs:139 (package said :150); STATUS_H was already 26 from U0f; nothing gone. int/W moved mid-task (status pinned between the docks): merged, conflict resolved to the rail pinned in the centre column.
Ran:
- cargo test -p kelvin-app --bin kelvin-app -- the_rail_spans_the_centre_column the_rail_drops_its_least_important_parts_first the_rail_shows_the_fields_of_the_editor_in_front the_last_action_is_the_one_the_undo_key_would_take_back (seat-app2): `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1097 filtered out; finished in 0.96s`; after restoring the breaks: `finished in 1.29s`, TESTS_EXIT:0
- same 4 tests with all four breaks applied at once (seat-app2): `test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 1097 filtered out; finished in 0.38s`
- cargo xtask file-size (seat-app2): FILESIZE_EXIT:0
- cargo xtask theme-check: first run `theme-check: 1 problems`, THEME_EXIT:1 (stale grid budgets shell/net_inspector.rs and shell/search_pane.rs, both `2 off the grid, 4 in the budget`, drift from int/W not W3D); budgets lowered 4 to 2, rerun (seat-app1): `theme-check: 0 problems`, THEME_EXIT:0
- cargo xtask dead-pub (seat-app2): DEADPUB_EXIT:0
- cargo xtask dup-fn (seat-app2): DUPFN_EXIT:0
- cargo xtask test-bar (seat-app2): `test-bar: 0 problems`, TESTBAR_EXIT:0
Tests added: the_rail_spans_the_centre_column (guard: rect x = sidebar, width = free width, height 26 at 1440x900, 1280x720, 960x640; seen failing: yes, pin at window width); the_rail_drops_its_least_important_parts_first (logic, hand-computed widths at rooms 1200/900/700/500; seen failing: yes, Tool and ZoomLabel swapped in DROP_ORDER); the_rail_shows_the_fields_of_the_editor_in_front (logic: board layer+cursor, schematic page and no layer, 3D no grid/cursor; seen failing: yes, layer shown in every editor); the_last_action_is_the_one_the_undo_key_would_take_back (hand-computed: human "You", agent name, caps joined; seen failing: yes, label only)
Scenes rendered and judged: none by the lane (batch renders). For the lead: default, selection, draw-line, zone-fill-running, a schematic scene, gerber-front, 3d, workspace-split at 1440x900, 1280x720, 960x640, against window-checks.png; stage the last action "Fill all zones  You  Cmd+Z" by running zone.fill_all in the scene.
Deviations from the package: STATUS_H kept as an alias of the new RAIL_H (U0f already set 26, design-bar 8.2 names STATUS_H); the transient mode flash stays in the left group after the layer (step 2 does not list it, but dropping it would lose the Lines/Snap/Contrast flashes); gap 18 is written step::S4 + step::HALF for the 4 px grid rule; background_jobs::status_item gained a show_text flag so the ladder drops the jobs text and keeps the gauge; two grid_budget lines lowered for int/W drift (above).
Unsure about: fit() mixes previous-frame memoized rects with per-char estimates (6.2 px Inter, 7.2 px mono), so at a width boundary a slot can flap for a frame until measurements settle; the zoom value width is the fixed "00000%" estimate, so ZoomLabel yields slightly early at small zooms. Both want the lead's eye in W4A.
Lead's verdict:

## Lead's verdict

Accepted with one fix: the last-action test only checked a format string; it now checks that the rail names the step the Undo key would take back. The rail renders in the Mac layout as in the mockup. The cursor slot is empty in a headless picture because there is no pointer.
