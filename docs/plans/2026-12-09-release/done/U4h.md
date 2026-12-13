# U4h 3D viewer and its dialogs
Lane: thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab6fb3422-0e41-4e57-bb10-1a57ca0c737e   Model: Astra 6.3 High   Branch: t3/kelvin-u4h-viewer-3d   Commits: de6bcd25e..de6bcd25e (+ this record)
Files changed: 8 Rust files plus 2 records. Largest by changed lines: viewer3d/export_dialog.rs (204), viewer3d/appearance.rs (82), viewer3d/export.rs (59), viewer3d/switcher.rs (31), shell/palette.rs (30).
Steps done: 1 (10 archived pictures opened), 2 (U0c, U0f and U1a present, U2c inspected on int/U-2 e49dc4b53), 3 (UI-b4-26, UI-b4-29, UI-b4-35 implemented), 4 (no KiCad read specified).
Steps not done: 1 current captures and 3 after pictures and grades belong to U-3 per EXECUTION §4. No archived dark-lab or warm-desk image found.
Anchors that had moved or were gone: shell/scene_table.rs:1471–1605, export at 1518 and palette at 1582. The viewport rows were at shell/keymap.rs:1254–1255. Gerber menu and palette already use chrome::ellipsis.
Ran: git diff --check, git diff --cached --check → clean.
Ran: git diff --name-only -- '*.rs' | xargs rustfmt --edition 2024 --config skip_children=true --emit stdout >/dev/null → "8 files parsed".
Ran: inline Python source comparison with 3f05ae342 → "2 viewport rows, 2 chords, 0 / 5 source checks" then "1 viewport rows, 2 chords, 5 / 5 source checks". Checked the grid mark, pinned footer, path and format label too.
Ran: source inventory → "12/12 scene registrations", "2/2 menu display paths use chrome::ellipsis", "8 files match spacing budgets". No build, tests or gates run here.
Tests added: none named. Extended the_lock_keeps_the_aspect_ratio_and_a_change_of_units_keeps_the_size for the scale warning and integer DPI round trip. Seen failing with the warning suppressed and passing on restoration.
Existing batch tests: the_pixel_size_follows_the_units_as_in_kicad, a_saved_picture_is_a_png_or_a_jpeg_by_its_extension_gets_png_when_it_has_none_and_a_failed_write_says_so, model_layers_refresh_fast_and_keep_a_follow_preset.
Existing batch tests: no_two_rows_of_one_view_share_a_key, every_command_and_handled_action_is_reachable, each_entry_of_the_gerber_viewer_runs_a_command_and_the_inert_entries_are_common_actions_of_other_streams.
Scenes rendered and judged: none by this lane. Archived inputs in ~/kelvin-build/u3-before/u4h/ listed in docs/progress/u4h.md. c-3d-export.png shows loading. pic-3d-palette.png predates the duplicate.
U-3 scenes at 1440 × 900 light, 960 × 640 and dark, grade A pending:
3d-appearance-presets, 3d-viewports, 3d-switcher, 3d-dark-lab, 3d-warm-desk, 3d-cad, 3d-diffuse,
3d-export, 3d-export-dialog, 3d-palette, 3d-menu, gerber-menu.
Deviations from the package: minimal shared hooks in shell/keymap.rs and shell/palette.rs for the two shortcuts and the grid check. viewer3d/mod.rs exposes the grid mapping to the shell. No change to the separate STEP export.
Unsure about: verify the expanded dock at 960 × 640, long paths, the folder picker, overwrite cancellation and both keycaps. Integrate U-2 before building for chrome::cut and chrome::scrolled. Overlap notes in docs/progress/u4h.md.
Lead's verdict: pending renders and final gates. Removing the aspect warning failed the export guard. Restoration passed. Root retains both 3D repeat failures. [Proof](../../../progress/release-U-3.md).
