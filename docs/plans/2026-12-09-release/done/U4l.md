# U4l Preferences pages
Lane: [Kelvin U4l · Preferences pages](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A42938d94-56a3-46bb-adfd-87bec139ab4e)   Model: GPT-6.3 Astra   Branch: t3/u4l-preferences   Commits: 053a0a5cc..30d876b08
Files changed: 19 including records. Largest by changed lines are preferences/view.rs (511), shell/palette/hotkeys.rs (168), preferences/grid_list.rs (142), preferences/mod.rs (117), preferences/action_plugins.rs (91).
Steps done: 2 dependency review, 3 code for 20 findings, 4 KiCad source review, 5 page tree, 6 grid model.
Steps not done: 1 before images and 3 visual verdicts belong to U-3. Pending batch integration and proof.
Anchors that moved: shell/hud.rs to shell/rail.rs, shell/mod.rs and shell/settings_load.rs for grid state, shell/keymap/editor.rs and shell/palette/hotkeys.rs for hotkeys. U-3 approved these edits. KiCad uses panel_pcbnew_display_origin.cpp for both editors. UI-b3-25 refers to UI-b3-23.
Ran: nothing, batch-built. Static checks only.
Static evidence: git diff --check 07a1ee8b4 clean. rustfmt --edition 2024 --config skip_children=true --emit stdout parsed all 16 changed Rust files. All 36 Proof names occur in scene_table.rs.
Ancestry: v02 was an ancestor at start. After it advanced through e60042545 to eb522931a the merge base was still 07a1ee8b4. No dependency merges.
Tests added: the_grid_selected_on_the_rail_survives_edit_save_and_a_fresh_pcbnew_file_load pins window.grid.last_size in a real scratch pcbnew.json and 375000 nm after reload and Cancel. Seen failing and passing on restoration.
Tests extended: the_written_file_is_kicads checks Modified, alternate undo and export. Existing grid tests check compact units and remapping.
Pending U-3: run kelvin-app Preferences, rail and keymap editor tests. Mutate CURRENT and runtime grid reload separately, then the alternate comparison and export store separately. Restore and rerun after each as detailed in docs/progress/u4l/progress.md.
Pending gates: check --workspace --all-targets, xtask theme-check and xtask scenes. Record counts in the progress file.
Scenes rendered and judged: none here. U-3 compares before and after for the following 36. Judge the first 12 at 1440 × 900 light, 960 × 640 and dark against section 8. Grade preferences-grid-list and preferences-mouse first.
- hotkeys, hotkeys-conflict, hotkeys-capture, hotkeys-changed
- context-grid, footprint-dialog-display-origin, footprint-editor-display-origin, inspect-via-display-origin
- preferences, preferences-hotkey-options, preferences-dimming, preferences-footprint-field-defaults
- preferences-field-names, preferences-data-sources, preferences-editing, preferences-display
- preferences-simulator, preferences-packages, preferences-pcb-grids, preferences-footprint-grids
- preferences-pcb-colors, preferences-schematic-colors, preferences-footprint-colors, preferences-gerber-colors
- preferences-sheet-colors, preferences-action-plugins, preferences-footprint-origin, preferences-pcb-origin
- preferences-grid-list, preferences-sheet-grids, preferences-footprint-display, preferences-drawing-sheet-display
- preferences-plugins, preferences-3d-swatch, preferences-3d-opengl, preferences-3d-lights
Also check preferences-mouse, preferences-hotkeys, preferences-symbol-colors and preferences-mouse-resets. Keep before images in docs/progress/u4l/before and record misses in docs/progress/u4l/below-a.md.
Integration: retain 0f7021a56 U2d scrolling and Save footer, U2a paths, f1ce6bbee U2f unit suffixes once, 5bf2becb1 U3d words and fast-grid labels, u3-batch2 symbol preview and U4o language. Preserve T4a WorkLike and label lookup. U2h owns the context menu.
O-L: reviewed staged and unstaged mod, pages, view and maintenance diffs. Keep Connect agents in body(s,p,layer), its scan, First run, hints, ledger and maintenance actions. Keep all page indices stable.
Deviations from the package: the PCM check means installed. No separate enable flag exists. Disable applies on Save until reload for a matched registered plugin. Unregistered failures have details only. Symbol keeps its schematic link and independent KiCad theme choices.
Unsure about: verify overlay placement and keyboard focus at 960 × 640, shared board preview for drawing sheet and Gerber, and live simulator plot background support. The preference persists but the simulator has no apparent reader.
Lead's verdict: pending renders and final gates. Both grid and both hotkey mutations failed as expected. Restored checks passed. The horizontal pitch fixture still needs a rerun in displayed units. [Proof](../../../progress/release-U-3.md).
