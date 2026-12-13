# U1d One dialog per flow
Lane [Kelvin U-1 · dialog workflow and focus](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ae0ba1051-47af-4942-80f4-ab0a994fa6ef) · Ember 1.1, then Astra 6.3 High and Low · t3/U1d into int/U-1 · c6d650c69 through 3ef39dc2d
Files changed before the record, 55. Largest by line count changed were library_tables/options.rs, shell/chooser_columns.rs, shell/chooser.rs, pcm_dialog/view.rs and preferences/layer_names.rs.
Steps 1–5 complete for the eleven flows.
Moved anchors include the shared dialog shell and the separate instance model editor. The library model now lives in Symbol Properties.
PC seat-app2, C:/kelvin-build/tmp-v02-seat-app2. The baseline in u1d-before used 66f3b8afe. Ten filters gave 14 renders, 0 skipped, 13 probes and 0 failures.
Two named dialogs appeared in text-item-properties-footprint, table-properties-syntax-help, footprint-library-options, pcm-progress, import-non-kicad-choose, rule-editor-syntax-help and symbol-properties-sim-model.
Chooser columns, user layers and analysis each had duplicate controls inside one named dialog. Inspected all 14 baseline PNGs including the extra chooser size, progress variants and new analysis.
Ran cargo test -p kelvin-app --bin kelvin-app with the package filters in u1d-tests.log. “14 passed, 0 failed, 0 ignored” including simulator shortcuts, chooser selection, import, symbol editing and PCM.
Ran cargo test -p xtask -- a_dialog_made_inert. “1 passed, 0 failed, 0 ignored.”
Tests added, all seen failing on mutations and passing after restoration on 46db645f8
- step_escape_goes_back_then_closes caught closing the simulator instead of returning to its draft.
- side_pane_width_grows_and_returns caught a width of 601 instead of 1040.
- cancelling_after_the_last_download_byte_leaves_the_old_footprint_intact caught installing despite cancellation.
- a_dialog_made_inert_by_a_modal_over_it_still_counts_on_screen caught counting one instead of two.
U2h remains in int/U-2. Used the existing menu placement fallback. Keep origin plus size conversion when moving to the U2h edge convention.
Judged the PNGs under C:/kelvin-build/tmp-v02-seat-app2/u1d-after, each basename with .png, -small.png and -dark.png, against the mockups and design bar.
- B+ chooser-columns and text-item-properties-footprint. The checkbox list has one Reset. The fitted R_0603 preview and parent text field remain visible together.
- B+ preferences-footprint-layer-names. Ten active user layers show editable names in one page with one OK.
- B+ board-setup-import and schematic-setup-import. Back stays visible. Only the populated board example enables Import Settings.
- B+ import-non-kicad and suffixes -board, -board-ready, -board-layers, -choose, -report, -refused and -done. One footer, nine named choices with secondary IDs, clear replacement warning and confirmation.
- B pcm-repositories, hotkeys-capture, hotkeys-conflict, rule-editor-delete, rule-editor-unsaved, schematic-setup-fieldnames-space, preferences-grid-list, database-settings-unreachable. Single host or replacement prompt in each.
- symbol-pin-table-import-errors shows one inline warning with both responses. Existing small toolbar clipping belongs to UI-b7-26 in U2e.
- B+ simulator-analysis and simulator-analysis-new. All four margins stay above Back, Dock and Apply analysis, even at 960×640.
- B+ pcm-progress, pcm-progress-download and pcm-progress-failed. The inert manager stays visible above the status strip. Cancel during work becomes Done at rest.
- B footprint-library-options and symbol-library-options. The selected library appears by name above editable options. Toolbar buttons wrap.
- B+ symbol-properties-sim-model. All six tabs and the single OK fit. B sim-model-editor and suffixes -bjt, -button, -embedded, -ibis and -library. Device lists scroll above the footer.
- B+ rule-editor-syntax-help and syntax-help-bus. Copy stays beside each example. On small screens the help pane temporarily replaces the rule tree.
- B+ table-properties, table-properties-empty, sch-table-properties and both -syntax-help variants. Help shares the frame and the fields stay editable.
The original 22 filtered xtask scenes runs on 46db645f8 gave 120 renders, 0 skips, 40 probes, 1 failure. Added three table checks and reran affected groups after fixes. The scene contract was extended only on the disposable PC checkout for small and dark variants, then restored.
Extra import-non-kicad-done differed again at 82812344b inside the schematic only. The confirmation, layout and dialog checks passed. IMPORT owns the separate replay fix 54b9a86bd.
Keyboard proof in u1d-keys, 37 final trees across 19 scenes. Scripts are in the U-1 inbox notes. Escape returns to the draft or closes a top-level host. A second Escape closes Simulator. Enter applies Analysis, fills Resistor_SMD:R_0603_1608Metric, returns Board Setup to its draft and accepts the model from its parameter field.
Blocked Schematic Setup and rule save stayed open. Running PCM ignored Enter and showed Cancelling… on Escape. The finished progress panel returned to the manager.
Ran cargo test on 3685be781, 14 app and 1 xtask passed again, 0 failed. Built kelvin-app and xtask. The last seven scene probes there gave 21 renders, 0 skips and 0 failures.
Final code 0aeaa8485, cargo build --bin kelvin-app --bin xtask finished in 30.66s. xtask file-size and theme-check each reported 0 problems. xtask scenes --only table-properties gave 15 rendered, 0 skipped, 5 probed, 0 failures. Both small grids now span x48–472.
Across all 129 final images, 123 trees had one labelled dialog and six had none. No doubles. The same check passed for all 37 scripted trees. scene-two-dialogs.txt is empty.
Deviations from the package include fixing inline alerts, replacement confirmations, the grid edit footer and the missing Board Setup scene file found during proof.
Unsure about: preserve the U2h anchor conversion and U2g progress changes during integration. The extra import completion replay needs independent proof on IMPORT.
Lead's verdict: fixed by the lead and accepted in batch 8 for the eleven requested flows. The extra import replay remains open.
