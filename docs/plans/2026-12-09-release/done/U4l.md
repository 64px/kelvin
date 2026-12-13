# U4l Preferences pages
Lane: [Kelvin U4l · Preferences pages](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A42938d94-56a3-46bb-adfd-87bec139ab4e)   Model: GPT-6.3 Astra   Branch: t3/u4l-preferences   Commits: 053a0a5cc..30d876b08
Files changed: 19 including records. Largest by changed lines are preferences/view.rs (511), shell/palette/hotkeys.rs (168), preferences/grid_list.rs (142), preferences/mod.rs (117), preferences/action_plugins.rs (91).
Steps done: 2 dependency review, 3 code for 20 findings, 4 KiCad source review, 5 page tree, 6 grid model.
Anchors that moved: shell/hud.rs to shell/rail.rs, shell/mod.rs and shell/settings_load.rs for grid state, shell/keymap/editor.rs and shell/palette/hotkeys.rs for hotkeys. U-3 approved these edits. KiCad uses panel_pcbnew_display_origin.cpp for both editors. UI-b3-25 refers to UI-b3-23.
Steps not done: step 1 has only a partial archive across the batch. The [group log](../../../progress/release-U-3.md) identifies the available before pictures.
Ran: cargo check --workspace --all-targets passed on 8193d7672. Two grid and two keymap mutations failed and passed on restoration. The pitch conversion mutation saved 4 instead of 150 mils.
Ran: cargo xtask scenes selected 248 and rendered 547 with 20 repeat probes and three initial failures. See the group log for retests and gate counts.
Tests added: the_grid_selected_on_the_rail_survives_edit_save_and_a_fresh_pcbnew_file_load pins window.grid.last_size in a real scratch pcbnew.json and 375000 nm after reload and Cancel. Seen failing and passing on restoration.
Tests extended: the_written_file_is_kicads checks Modified, alternate undo and export. Existing grid tests check compact units and remapping.
Scenes rendered and judged: 75 PNGs in D:/kelvin/u3-editor-proof/screens, revised frames in D:/kelvin/u3-editor-proof/recheck. Reviewed grid selection, conflict actions and preview panels. The wide light Preferences capture crashed on the first run.
hotkeys, hotkeys-conflict, hotkeys-capture, hotkeys-changed, context-grid
footprint-dialog-display-origin, footprint-editor-display-origin, inspect-via-display-origin, preferences, preferences-hotkey-options
preferences-dimming, preferences-footprint-field-defaults, preferences-field-names, preferences-data-sources, preferences-editing
preferences-display, preferences-simulator, preferences-packages, preferences-pcb-grids, preferences-footprint-grids
preferences-pcb-colors, preferences-schematic-colors, preferences-footprint-colors, preferences-gerber-colors, preferences-sheet-colors
preferences-action-plugins, preferences-footprint-origin, preferences-pcb-origin, preferences-grid-list, preferences-sheet-grids
preferences-footprint-display, preferences-drawing-sheet-display, preferences-plugins, preferences-3d-swatch, preferences-3d-opengl
preferences-3d-lights, preferences-mouse, preferences-hotkeys, preferences-symbol-colors, preferences-mouse-resets
Deviations from the package: the PCM check means installed. No separate enable flag exists. Disable applies on Save until reload for a matched registered plugin. Unregistered failures have details only. Symbol keeps its schematic link and independent KiCad theme choices.
Unsure about: Windows access violation on the first wide render. Keep the crash evidence even after a successful retry.
Lead's verdict: accepted in batch 3. The 41-scene recheck passed. See [evidence](../../../progress/release-U-3.md).
