# T3d palette and menu agree, traced 2026-12-10

Measure (step 1), counted over the sets `listed()` (palette runnables) and `menubar::groups("")` per view, by a throwaway replication of `target_of` (456 CommandDef blocks parsed; the enumeration test run on the seat afterwards, with the single stub below, confirms the stub count):

- Board: runnables 649, menu entries 168, targets in both 189 runnable rows, stubs 2, resolved-but-not-in-runnables 0.
- Schematic: runnables 515, entries 133, both 130, stubs 0, out 0.
- Symbol: runnables 487, entries 75, both 81, stubs 0, out 0.
- Footprint: runnables 649, entries 87, both 111, stubs 0, out 0.
- Gerber: runnables 341, entries 45, both 45, stubs 0, out 0.
- Board3d: runnables 347, entries 42, both 42, stubs 0, out 0.

The 2 Board stubs: `pcbnew.EditorControl.rescueAutosave` (real; T3a visible reason) and `pcbnew.MicrowaveTool.createFunctionShape`, which the replication missed because two consts share the name ADD_POLYGON; the engine command `board.add_microwave_polygon` does serve it, so the only stub is rescueAutosave. No menu entry resolves to a target outside its view's runnables. The collision surface is the `both` column: every such target could appear twice (engine title or friendly name plus KiCad menu label) before the merge.

Classification (step 5) of engine commands with empty `kicad_actions` and no literal name in `crates/app/src` (throwaway script, 37 commands):

has-ui-elsewhere (13), called through a builder or a const, so the literal grep misses them:
- drc.exclude, drc.include, drc.set_severity, erc.exclude, erc.include, erc.set_severity: `command(checker, name)` format in shell/checks/edit.rs:243,257,261,328.
- board.add_footprint_embedded_file, board.remove_footprint_embedded_file, footprint.remove_embedded_file, lib_symbol.add_embedded_file, lib_symbol.remove_embedded_file, sch.remove_embedded_file: `Target::call(verb)` formats in embedded_files/mod.rs:70-90, driven by op_call Add/Remove.
- project.create: CREATE_PROJECT_CALL const in shell/project_less_save.rs:45.

agent-only (24), reachable through the palette form (`>` search opens the argument form); no UI calls them:
board.add_footprint_field, board.add_track_arc, board.repeat_sheet, board.set_embedded_files, board.set_enabled_layers, board.set_properties, board.set_title_block, board.set_variants, board.stitch_vias, board_stackup.apply_preset, board_stackup.impedance_targets, footprint.close, footprint_item.replace, net.rename, symbol.convert_legacy_footprints, symbol.pin_display, vcs.add, vcs.history_tag_save, vcs.rebase, vcs.remove_from_index, vcs.reset_to_upstream, vcs.revert, wire.connect, zone.auto_assign_priorities.

unreachable (0): empty `kicad_actions` gives scope Everywhere in `command_scope`, and none of the 37 is in the dialog table, so the palette form reaches every one. Owner decision 1 (leave the unreachable ones) therefore has no list to act on in this package.

Step 7 table corrections read from `get_menu_label()`: bom expects GenerateBom with label "Bill of Materials" (menu label "Generate Bill of Materials..."), not the package's `BOM`; find and replace expects FindAndReplace with label "Find and Replace", not the package's `Find`. All other expected labels match the engine table (`Drill Files (.drl)...`, `Component Placement (.pos, .gbr)...`, `Appearance` for showLayersManager, `List Hotkeys...` for the shortcuts rows).

Seat runs (seat-app1 and seat-app2, alternating until one was free): the full named list reached "12 passed; 1 failed" with the only failure `state_stays_small_because_a_debug_build_copies_it_many_times_on_the_main_thread_stack` at "State is 29008 bytes". The same test on the untouched base commit 8a7e7c3f2 measures the same 29008 bytes on the seat, so the failure pre-dates this package; no field was added to State or to a struct inline in it by this package (five app files changed, none of them a State field definition). Mutation run (menus cleared, alias scoring removed from runnables and from the menu walk): `a_title_of_the_engine_still_finds_the_menu_entry`, `the_menu_label_wins_when_two_names_exist`, `every_action_is_found_by_its_kicad_names`, `every_menu_entry_resolves_and_is_listed_once_in_its_palette` and `the_words_of_a_kicad_user_find_their_command` all failed; the separate legacy-name test passed under the mutation because for FindMove the legacy name equals the friendly name, so that row now lives in the word table and the separate test is deleted.

After the merge of v02 into t3/tc-T3d (b03531f08, clean, v02 touched none of the palette files), the same named list plus `state_stays_small` ran on the merged tree: "11 passed; 1 failed", the one failure again `state_stays_small` at "State is 29008 bytes", the size the untouched base also measures on the seat.
