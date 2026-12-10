# T3a Command repairs: zoom, the 3D viewer, Gerber viewer, table selection, Rescue
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A0ccfb9ed-2821-41ca-b222-cfb3d4d264c4   Model: Ember 1.1   Branch: t3/tc-T3   Commits: 85d3d9cd1..85d3d9cd1
Files changed: 5, command_repairs_tests.rs (+182), shell/mod.rs (11), keymap.rs (7), enable.rs (+5), viewer3d/mod.rs (5)
Steps done: 1, 2, 3, 4, 5   Steps not done: none
Anchors that had moved or were gone: none gone; zoom rows at keymap.rs:1230-1231 (package said 1231-1232), FootprintExportView toast at shell/mod.rs:2370
Ran: git commit -> "[t3/tc-T3 85d3d9cd1] T3a: ... 5 files changed, 202 insertions(+), 8 deletions(-)". Nothing else: EXECUTION section 4, lane builds nothing, batch-built. Correction: rustfmt was run in the lane before the lead ruling against it; the mass reformat of enable.rs was reverted pre-commit and command_repairs_tests.rs restored to house style, diff vs base audited to carry only this lane's edits.
Tests added: zoom_in_of_the_view_menu_zooms_in_every_editor (pins CMD-0370/0371, seen failing: not run in lane, batch), zoom_in_of_the_menu_keeps_the_view_centre, refresh_in_the_3d_viewer_rebuilds_the_model (pins CMD-0372), a_command_with_no_effect_in_a_view_says_why (pins CMD-0073, CMD-0636), the_table_selection_commands_have_a_target (pins CMD-0695-0697), rescue_says_what_kelvin_does (pins CMD-0693)
Scenes rendered and judged: none in lane (EXECUTION section 4: the batch renders the View menus and the 3D toolbar Refresh button and the lead judges them)
Deviations from the package: viewer3d `stale` field made pub(crate) (one word) so the Proof test can observe the flag board_changed sets; the package said "use the same flag" without noting it is private to the viewer3d module
Unsure about: the zoom test compares points_per_nm against zoom_step_factor computed before the run; if the fly_to destination lags a frame in a headless state the batch will see it first. The table context-menu assertion goes through menu::rows on the table_cells_scene fixture, same shape as kicad_action_tests.
Lead's verdict:
