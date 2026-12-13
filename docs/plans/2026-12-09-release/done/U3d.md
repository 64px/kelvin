# U3d Platform key names
Lane: [Kelvin U3 · platform keys, errors and glossary](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A46d6f9cb-dcf5-4c0c-bd60-5a16542223f6)   Model: Astra 6.3 High   Branch: t3/kelvin-0-2-u3c-u3d-u3b   Commits: 987101a2c
Files changed: 8. Largest by lines changed are xtask/src/theme_scan.rs (28), crates/app/src/preferences/pages.rs (27), preferences/view.rs (19), shell/keymap/platform.rs (8), preferences/mod.rs (4).
Steps done: 1–4.   Steps not done: none in code.
Anchors that had moved or were gone: The title bar replaced the HUD. The undo hint was already gone. Table syntax, mouse highlighting and reserved bindings already use W1B or T2b platform helpers. Jobset has no remaining modifier hint.
Lane run deferred to the group results below.
Source evidence: Five occurrences remain in library_tables/options.rs, all referring to a library option. U3b carries the four distinct strings into words.txt. Rustfmt parsed the changed files and git diff --check passed.
Tests added: none. Updated the grid preference expectation.
Batch kelvin-app filters: the_drawing_sheet_editor_grids_page_lists_adds_and_saves_grids_of_its_own_file_and_has_the_rows_of_kicad, the_hotkey_editor_shows_mac_glyphs, a_key_in_use_asks_before_it_moves. Run xtask theme-check and xtask words.
Scenes rendered and judged: none. U-2 to judge section 8, keycaps and native modifier names.
Batch scenes: hotkeys, hotkeys-changed, hotkeys-conflict, kicad-keys, preferences-mouse, table-properties, symbol-context-menu, inspect-track, manager-jobset. Identify the machine for hotkeys and preferences-mouse on Mac and Windows where available.
Deviations from the package: The grid preferences had no separate keys column. They now draw the current keycaps alongside the plain labels. Static preferences call const platform helpers. U3b moves the modifier budget from theme-check to words as specified.
Unsure about: Check grid label widths on both platforms and the binding shown after reassignment.

PC snapshot d1b2a377f passed the drawing sheet grid, macOS glyph and conflicting binding tests in the 54 focused checks. The available host runs Windows. No Mac screenshots.

Inspected hotkeys, hotkeys-changed, hotkeys-conflict, kicad-keys, preferences-mouse, table-properties, symbol-context-menu and manager-jobset. Redo Last Zoom shows Shift+F9 with the edit marker. The conflict offers both resolution choices, and the mouse preference uses Alt, Ctrl and Shift without clipping. The context menu separates modifiers from their key. No duplicate key column.

The merged Windows check passed the grid preferences, reassignment and Mac glyph cases again. Grid list controls and key labels fit in preferences-grid-list.

U-2 accepts this package in batch 3.
