# U4l Preferences

A designer switches grids while routing and changes editor defaults occasionally. The rail should open the active editor's grid directly. The selected row, its edit form and Save should describe the same step. Other settings should be reachable by editor or by search.

The prepared checkout starts at 07a1ee8b4, the original v02 base. The U-3 batch owns builds, mutations and before/after pictures. No screen has been judged here.

KiCad 10.0.8 on win-pc
- common/eda_base_frame.cpp:1591–1767 registers the tree. common/dialogs/dialog_configure_paths.cpp:122 manages paths. eeschema/dialogs/panel_eeschema_display_options.cpp:40 embeds the grid controls.
- pcbnew/pcbnew.cpp:327,422 uses panel_pcbnew_display_origin.cpp:38,42–57,90–98 for both editors. Only the PCB editor shows an origin choice. The footprint editor writes axis inversions. The named panel_fp_editor_defaults is split into field and graphics defaults.

Integration
- O-L staged Connect agents, unstaged First run and ledger changes inspected separately. Preserve its extra pages, Connect agents branch in body(s,p,layer), button handlers, hint and ledger state.
- Incoming 0f7021a56 owns scroll wrappers, scroll bars and path treatment. f1ce6bbee owns numeric units. 5bf2becb1 owns modifier words. u3-batch2 includes symbol preview and U4o language work. Keep each on integration.
- U-3 approved the moved grid and hotkey anchors. The rail opens the current editor's grid. U2h owns the secondary-click menu. Keep T4a's leading WorkLike row and its Zoom speed lookup.
- Keep U2d's Save footer and scroll wrappers on the tree, page, plugin list, details and picker. Keep U2f's X and Y suffixes once each, with Y disabled when linked. Preserve the new footer actions and grid validation.
- Keep the u3-batch2 Symbol Editor renderer, preview placement and refresh handlers alongside the theme dropdown. O-L adds PointerHints, RemoveImport, SaveReport, First run and Connect agents. Preserve its page count and call to scan_outside_agents.
- v02 advanced through e60042545 to eb522931a during implementation. The merge base remained 07a1ee8b4. No incoming branch was merged.

## Findings awaiting visual review

Each line describes the implementation. U-3 must add what it sees after comparing the before and after pictures.

| Finding | Commit | Check in the picture |
| --- | --- | --- |
| UI-b2-118 | 15d8b189d | One footer, More menu, two-line descriptions and corrected zoom wording. |
| UI-b2-122 | 15d8b189d | The legend and Modified filter include alternate bindings. |
| UI-b3-23 | 053a0a5cc | Grid beside zoom, origin readout and a link from the grid to Preferences. |
| UI-b3-25 | 053a0a5cc | Cross-reference to UI-b3-23. Check the three display-origin scenes. |
| UI-b5-15 | 053a0a5cc | Indented pages, editor headings, edge fade and visible selection. |
| UI-b5-27 | 053a0a5cc | Reference example, named layer dropdowns and paired text item controls. |
| UI-b5-30 | 30d876b08 | Labelled 28 pt actions with unavailable moves disabled. |
| UI-b5-31 | 15d8b189d | Installed package names, versions, repositories and Install in the empty state. |
| UI-b5-32 | 053a0a5cc | Sheet colors, hex values, hover and Choose. |
| UI-b5-33 | 053a0a5cc | Font list and rendered sample, operating-point voltages and currents. |
| UI-b5-36 | 053a0a5cc | Mouse and Touchpad contains the simulator Pan and Zoom rows. Simulator holds plot background. |
| UI-b5-38 | 053a0a5cc | Separate app and package update hints and PCM_MyLib example. |
| UI-b5-39 | 053a0a5cc, 30d876b08 | One current 0.5 mm board grid, compact units and separate editor selections. |
| UI-b5-40 | 053a0a5cc, 30d876b08 | Compare preview placement, shared theme choices, linking and hex swatches. |
| UI-b5-41 | 15d8b189d | Missing numpy message, session disable for a matched plugin and expandable traceback. |
| UI-b5-42 | 053a0a5cc | Footprint axes explain the shared PCB origin convention. |
| UI-b5-43 | 053a0a5cc, 30d876b08 | Select, edit, link Y, validate, save or cancel with a single footer. |
| UI-b5-44 | 053a0a5cc | Editor names distinguish the two display pages. Each writes a separate settings file. |
| UI-b5-45 | 15d8b189d | API off disables the interpreter controls and links Action Plugins to API settings. |
| UI-b5-49 | 053a0a5cc, 30d876b08 | Selection color picker opens, swatches have hex fields and angle diagrams show direction. |

## Batch proof for U-3

Run the workspace check with all targets, theme-check and scenes. Run the Preferences, rail and keymap editor tests in kelvin-app. Record real counts, failures and screenshots here.

1. Run the_grid_selected_on_the_rail_survives_edit_save_and_a_fresh_pcbnew_file_load. It selects preset 16, edits row 14, saves a scratch pcbnew.json, reads window.grid.last_size and reloads a fresh state at 375000 nm. Cancel must leave it there.
2. In preferences/grid_list.rs change CURRENT to window.grid.last_size_idx. Expect failure. Restore it, then replace the assignment of current to self.ui.grid[slot] with zero. Expect failure again. Restore and rerun green.
3. Run the_written_file_is_kicads. Remove the alternate comparison in Editor::modified and expect the imported alternate assertion to fail. Restore, then make write mutate the original store and expect Undo after export to fail. Restore and rerun green.
4. Verify independent Board, Footprint, Schematic, Symbol and Gerber grid choices, including fast switching. Check reload, failed validation, cancellation, movement and deletion. Check a real installed data source, plugin reload after disable and the 3D picker at 960 × 640.
5. Keep before pictures in docs/progress/u4l/before and compare all scenes in the package record. Grade the grid list and mouse first. Record each miss in below-a.md.

The PCM model exposes installation status only. Disable removes matched plugin entries until reload. A failed import with no registered entry has details only. Check simulator plot rendering separately because the existing simulator code does not read simulator_white_background. The Gerber and drawing sheet previews use the shared board sample.
