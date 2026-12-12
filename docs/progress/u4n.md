# U4n plugins, console and library settings

Board designers export panels and fabrication files per revision and mark parts repeatedly during assembly. Keep the current options when a write fails and let them choose another project folder. Scripting users need the console or a concrete setup step. Library maintainers occasionally test a connection or change a provider. Keep drafts through a failed test and keep each status beside its provider.

Base 07a1ee8b4 matched v02. U0e, U1a and U0f are present. The batch supplies U2g progress and Cancel (0f7021a56) and U3c error explanations (5bf2becb1). Neither is in the lane base. U-3 owns before and after renders, grading, tests and mutations.

## Implementation

- UI-b0-08, 2bb622b31, seen: pending U-3. Panelizer and Fab Bundle wrap write failures, show the destination name and put paths in Details. Choose folder updates the draft without running it. Assembly can save a separate copy of placement marks. Its warning stays until the board's own sidecar saves.
- UI-b1-40, 2bb622b31, seen: pending U-3. A build missing pcbnew opens the console dock with KELVIN_PCBNEW_PATH guidance. The scene selects this state without starting Python or the API server. Installed builds retain history, completion and interpreter failure details.
- UI-b5-57, 2bb622b31, seen: pending U-3. DSN and connection string drafts survive mode changes. Test uses a fresh connection and leaves the library file unchanged. The unreachable scene feeds a missing-DSN diagnostic directly to the error handler. Offline tests refuse DSNs and external drivers.
- UI-b6-10, 2bb622b31, seen: pending U-3. The active provider owns the controls. Status sits beneath each name. Removing the last row leaves the empty state. Busy jobs keep their provider.

## Batch integration

- U3c 5bf2becb1 supplies shell::explain. This branch alone lacks it. In shell/plugins/panel.rs keep U4n's write_failure before U3c's generic plugin failure and retain U3c's trust refusal. Keep U2a's filename shortening. In database_settings/{mod,view}.rs keep U4n's editable forms and fresh test path with one details field and one set of presenter imports.
- U2g 0f7021a56 supplies progress and Cancel. In remote_symbols/view.rs retain its busy row and chrome::scrolled around U4n's max_h provider list. Keep Rune el for hover. Preserve busy_since and cancellation in mod.rs, console output edge fade and remote_panel changes.
- Root and U-3 approved only the two additional builtin/panelizer files. Static checks parsed 10 Rust files and the JS function body. Removing the new output parameter reproduces the original TOML including all permissions. The JS adds only output forwarding. All 13 scene names resolve. No builds, tests, mutations, renders, remote calls or pushes.

## Pending proof

U-3 compares before and after for all 13 scenes listed in the record. Judge the first 12 at 1440×900 light, 960×640 and dark. Record misses in u4n/below-a.md. Check that titles, details and actions remain reachable with long paths, narrow docks and small windows.

- Run the workspace all-targets check, theme-check and scenes in the batch. Exercise kelvin-app shell::plugins, shell::console, database_settings, remote_symbols and remote_panel offline. Include a_tab_cannot_be_left_while_its_console_is_open. The ignored a_line_typed_in_the_console_runs_in_python_and_the_answer_and_the_history_show needs KELVIN_KIPY_VENV. The ignored interactive_the_qa_database_connects_and_lists_its_libraries needs the local QA database.
- Run kelvin-plugins the_panelizer_writes_a_panel_beside_the_board_and_keeps_other_files, a_panel_creates_a_board_and_replaces_only_a_panel_kelvin_wrote, a_link_in_the_project_leads_no_write_outside_it and a_run_that_fails_after_writing_a_panel_leaves_no_panel_behind.
- On scratch copies check blank output gives <stem>-panel.kicad_pcb, a nested project path succeeds, and absolute paths, parent paths, protected folders, escaping symlinks, both source boards and unrelated existing files stay protected. Force read-only output for both exporters and assembly. Check picker cancellation, preservation of draft fields, explicit retry, copy collision and restoration of marks.
- Check password masking, hidden string, draft retention, failed reload, test after edits and unchanged library bytes. Exercise absent, broken and working Python. With offline fixtures check provider reselect, removal, stale ID, empty list, reset and in-progress selection lock. No U4n test mutations are specified.
