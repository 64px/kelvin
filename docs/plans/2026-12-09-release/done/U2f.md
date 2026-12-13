# U2f Numbers, units and net names
Lane: [Kelvin U2f · numbers, units and net names](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A8fb4f2ab-8457-41f2-a929-d26e3118cd77)   Model: Astra 6.3 High   Branch: t3/u2f-numbers-units-names   Commits: 4abc0c840..f9f54bbad
Files changed: 87 before this record. Largest by churn are docs/progress/u2f.md, crates/app/src/shell/palette/form.rs, crates/app/src/shell/model.rs, crates/app/src/dialogs/pcb/pad_primitives.rs and xtask/src/theme_scan.rs. The last ties crates/app/src/shell/inspector.rs.
Steps done: 1–6 implemented. Steps not done: U-2 owns batch verification under EXECUTION §4.
Anchors that had moved or were gone: 69 decimal lines and 32 conversion lines on 7fe20cc00 overlap at five sites. All 96 decisions are in docs/progress/u2f.md. exact_length already forwarded to field_length. The HUD sizing helper was at line 122.
Lane run deferred to the group results below.
Tests added: field_and_message_lengths_use_kicad_digits pins mm, mil and inch field and message precision. Seen failing in the U-2 mutation run.
Tests added: angle_text_uses_three_digits_and_the_degree_sign pins degree messages and editable values. Seen failing in the U-2 mutation run.
Tests added: display_net_shows_the_name_the_user_wrote pins the five specified names. Seen failing in the U-2 mutation run.
Batch tests: break length precision, angle precision and unescaping in turn. Watch each corresponding test fail, restore and run all three.
Also run inspector_value_cases, a_coordinate_shows_and_takes_values_relative_to_the_display_origin_with_inverted_axes, dimension_strings_and_ticks, a_schematic_format_length_that_is_not_a_length_is_an_error_not_zero and a_prefilled_length_field_run_unchanged_sends_the_same_value_in_every_unit.
Batch gate: introduce a hand-set {:.3} and text(sel.reference.clone()) in turn. Verify theme-check rejects each, restore and rerun. Expected ad_hoc_decimals 47 and raw_net_display 0 before other lanes.
Scenes rendered and judged: none. U-2 must inspect the following 15 PNGs for consistent digits, trailing units, sufficient room and no visible {slash}.
- search-pane, search-pane-zones, net-inspector, workspace-bom, palette-commands
- generators, generators-selected, old-skool-via-color, move-track-ratsnest, tune-drag
- inspect-track, edit-vertices, page-settings-board, preferences-mouse, preferences-symbol-editing
Additional checks: move-exact and position-relative seed nonzero inputs in scene_table.rs. Reopen both after saving nonzero values to verify zero defaults. Check render-job, board-setup-sizes and board-setup-constraints for suffix width.
Deviations from the package: kept the HTML and table-cell decoders because they handle different escapes. The renderer calls the engine decoder directly to respect crate dependencies. Added mil to board.statistics so the report follows the selected unit.
Unsure about: reconcile the two KEEP lines in shell/workspace/mod.rs and shell/zone_fill.rs that use say on int/U-2 and toast here. Keep U2a field styling and the U2f suffixes when resolving shared view edits.
Check round trips for the two stored nets /VPP/MCLR and /VPP{slash}MCLR with identical labels, mil and inch zone areas, plot widths and preference values.

PC snapshot d1b2a377f. Swapping the length and angle formatters and bypassing net decoding failed all three corresponding tests. Restoring the source passed the 54 focused app checks. Five temporary probes passed. They distinguished the two raw names behind /VPP/MCLR, applied nonzero offsets and reopened both move dialogs at zero, read and halved a square inch in mils and inches, and round-tripped the preference and plot widths in mm, mils and inches. The two workspace and zone fill exceptions now follow say.

Inspected the 15 named scenes, move-exact, position-relative, render-job-invalid, board-setup-sizes and board-setup-constraints. The reference and offset fields separate the unit from the value, including negative entries. Invalid zoom has a message below the value. No stored slash escapes in 92 direct trees. The gate probe caught a raw reference and a literal precision. The unmodified scan found no raw names but 51 decimal sites against 47 allowed. Four new footprint preview measurements now use length and length_text in 6f8609029.

The merged run b439e6e4a shows the full mm suffix at 960×600 and the active-unit dimensions on both footprint viewer scenes. The router merge introduced five fixed-precision formats. R0c specifies two decimal places for class widths, one below 100 mm for track length and whole mm above. 4f5238de2 uses the engine fixed formatter for the specified precision. The exceptions list did not grow.

Final theme-check on 73dea5eb1 passed with 47 decimal exceptions, 0 raw net displays and 4 path exceptions. The reviewed route row reads /VPP/MCLR, 18.4 mm. The summary reads 29.3 mm of track and 4.2 s.

U-2 accepts this package in batch 3.
