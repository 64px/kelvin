# U4e Symbol editor, pin table, fields table
Lane: [U-3 U4e symbol editor and tables](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A50da70b0-b09b-4c07-995c-84c233fd628d%3Adelegate-task%3Au3-u4e-1)   Model: Ember 1.1   Branch: t3/U4e   Commits: 167c84099..5222035f7
Files changed: 23. Largest by lines changed were symbol_checker/view.rs, done/U4e.md, fields_table/view.rs, lib_properties/view.rs and preferences/mod.rs.
Steps done: 2, 3 and 4. The lane checked 14 findings. [Evidence and wording decisions](../../../progress/u4e.md).
Steps not done: 1. The worker had no seat. The lead recovered the after pictures, without a complete matching before set.
Anchors that had moved or were gone: the shape dialog edits style. Geometry is on the canvas.
Ran: nothing, batch-built. [Lead checks and totals](../../../progress/release-U-3.md).
Tests added: grouped_headers_never_take_the_scroll_key_of_a_symbol_row_or_group_checkbox guards keyboard navigation through grouped results. Seen failing: yes.
Scenes rendered and judged: recovered all 33 Proof snapshots under C:/kelvin-build/u3-b2/final/.
- edit-symbol-copy, collect-3d-models, lib-shape-properties, symbol-editor-colors, preferences-symbol-colors, item-colors-own, item-colors-theme
- new-symbol, new-symbol-derived, rescue-symbols, remap-symbols, inspect-symbol, inspect-symbol-edit, inspect-symbol-field, kiway-lib-edit
- symbol-fields-table and its grouped, inherited, export, export-tsv, export-name, filter, edit, edited and none states
- symbol-checker-warnings, symbol-checker-clean, symbol-properties, symbol-properties-fields, symbol-properties-units, symbol-properties-derived, symbol-pin-table-grouped and symbol-pin-table-selected
Deviations from the package: retained KiCad precision and preset ordering. Footprint takes spare width. The delimiter uses the kit input colour. Checked counts use distinct library IDs.
Unsure about: custom themes, inferred warning severity, pin column movement on grouping and the small and dark variants. [Below-A risks](../../../progress/u4e/below-a.md).
Lead's verdict: fixed compilation, theme check and wrapping of long checker messages. Grouped rows now use a shared index. Verified the grouped, edited, filtered and empty states. Bottom now clears Italic in Symbol Properties.
