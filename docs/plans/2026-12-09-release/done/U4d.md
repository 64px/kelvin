# U4d Schematic screens
Lane: U-3 Ember lane (this thread)   Model: Ember 1.1   Branch: t3/U4d   Commits: 26ca024b4..595790e0c
Files changed: 14, largest: sheet_sync.rs, select.rs, design_blocks.rs, bounding_boxes.rs, form.rs
Steps done: 2, 3, 4 (step 1 is the lead's before pictures; none were on disk for this lane)
Steps not done: 1 — lead renders the before pictures into ~/kelvin-build/u4d-before/u4d/ later today; every finding was worked from code, none seen
Anchors that had moved or were gone: none; all 11 scene anchors found by name (lines moved)
Ran: nothing, batch-built (per EXECUTION.md section 4; every new call checked against its signature in source)
Tests added: bus_migration_targets_the_other_bus_then_closes_without_a_third_edit failed with stale selection and passed after the fix. net_collision overlay count assertion updated 1 -> 2 for the new words pill
Scenes rendered and judged: none by this lane (no pictures available); lead to render the 22 Proof scenes before and after
Deviations from the package: smallest edits in U4c1/U4f-adjacent files (palette/form.rs paper list, form_footer.rs counted label, chooser.rs empty state, tools/select.rs cells, tools/sheet.rs hover text, tools/net_collision.rs, tools/mod.rs status, design_blocks.rs panel, dialogs/page_settings.rs preview size); UI-b2-128 inspector Unit stays numeric (engine Int property)
Unsure about: UI-b2-30 preview cause (red scribble) was not visible to this lane, enlargement only
Lead's verdict: accepted into int/U-3 with lead fixes: compile errors; "Break association" was cut off the right edge of the sheet-sync dialog and now ends the template row. The last bus now leaves an enabled Close. Batch record: docs/progress/release-U-3.md.
