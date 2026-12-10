Commit: 055a2f3f4, 4487b0691, 0e60b2173, 8755a8ce1, 85ad88e25, a01ebe8c9, 0124a8c69, f10328968 (branch t3/W3A, on 078932b5a)

Tests: NOT RUN TO GREEN. Two seat-app1 builds were observed and quoted below; after the fixes for them, no seat run completed. seat-app1 was then reserved by the orchestrator (lead ruling, this session), and seat-app2 stayed busy (lane int-U-1 since 04:16) across every retry. The batch must run the lane command in its free slot:

`PC_SEAT=seat-app2 ~/kelvin-build/pc-sh W3A 'export KELVIN_REF=D:/kelvin/ref; cargo test -p kelvin-app --bin kelvin-app -- the_dock_sizes_clamp_and_give_way_to_the_canvas docks_section_round_trips a_keyboard_toggle_does_not_animate_and_a_pointer_toggle_does the_fitted_board_is_centred_in_the_free_rectangle_after_each_toggle a_zoomed_camera_keeps_its_scale_when_a_dock_toggles the_docks_never_cut_a_panel the_right_dock_runs_to_the_bottom_of_the_window a_panel_never_exceeds_its_dock the_find_bar_and_the_autoplace_panel_do_not_intersect the_canvas_is_the_free_rectangle_at_every_window_size the_traffic_lights_share_the_centre_line_of_the_bar a_dialog_taller_than_the_window_scrolls_its_fields_and_keeps_the_report_above_the_footer the_editor_switch_never_overlaps_the_title_or_the_right_cluster'`

Also run `zoom_in_keeps_the_point_under_the_pointer_and_with_the_center_on_zoom_setting_moves_it_to_the_middle` (view_control_tests): the warp fallback now returns the free origin, and its first warp assertion may need the sidebar offset added. Not verified.

Observed build 1 (seat-app1, first compile of the package):
`error: could not compile kelvin-app (bin "kelvin-app" test) due to 31 previous errors; 57 warnings emitted`, `EXIT:101`. Causes, all fixed in 85ad88e25: chrome::panel imported beside local `panel` fns (gerbview draw/print/export, footprint editor, symbol tree), gerbview re-export of the deleted `collapsed`, one missed view_strip::buttons caller (drawing_sheet_editor), f32/f64 mixing in dock refit and stage panel_insets, and chrome::underlined shadowing the el() constructor.

Observed build 2 (seat-app1):
`error: could not compile kelvin-app (bin "kelvin-app" test) due to 3 previous errors; 52 warnings emitted`, `EXIT:101`. The three E0618 shadow errors: `panel(c)` resolving to locals in design_blocks::view and plugins::panel::view, and parameter `text` shadowing rune::text in dock::note. Fixed in a01ebe8c9 (qualified calls, note parameter renamed).

The break-before-commit check (EXECUTION section 4) was not done: no seat run completed after the fixes. Break the 480pt give-way in dock::resolve once, watch the_dock_sizes_clamp_and_give_way_to_the_canvas fail, restore, then run the command above.

Scenes: none rendered by the lane (the lead renders). Scene names this commit changes or adds: default (docks replace the floating columns), window-focus (new, focus mode: panels off, bar and strip stay), console-open (new, console::scene now opens the Console tab), checks-drc (checks_open mirror sync opens the Checks tab), selection (inspector in the right dock), route-autoroute-failed and route-autoroute-running (old card as the Autoroute tab body until R0c), nets and search scenes (net navigator in the sidebar stack, search in the bottom dock).

Notes:
- Palette and menu activation by keyboard slides (pointer Via) instead of stepping (Key Via). Only the chord path in shell::on_key sets action_by_key; palette Enter and menu keyboard picks reach run() without it. Package step 3 counts those as Key. Deviation recorded here for the lead to rule on; the fix is to set action_by_key at the palette/menu pick sites.
- header_of in dock.rs returns an empty spacer for every tab. Until W3B lands the Checks tab body is the old checks::view with its own header inside, and until R0c lands the Autoroute body is the old card (autoroute_card::body, its pin removed). The bottom header row itself (40pt, tabs, hide button) is in place.
- The old ui.layers_open, ui.hierarchy_open, ui.library_tree_open, ui.inspector_open and ui.checks_open flags stay as mirrors of the docks layout, synced in poll_shell with seen-tracking, so scenes and tests that set them directly keep working. dock::reflect writes them on every toggle; sync_mirrors adopts external writes for the current editor only.
- ToggleHierarchy and LibraryTreeToggle now toggle the editor's left dock (step 9). The hierarchy panel has no separate collapsed state any more: it is the first panel of the schematic sidebar stack and stays expanded while the sidebar is open.
- toasts::lane stays for the drawing sheet editor's tree pin, which is outside this package's Owns list. The lane use in shell::right is deleted (right() itself is gone).
- The notices column still pins with the old toasts::LIFT offset (now measured from the free rect's bottom-right). W4A replaces toast placement.
- inspector::WIDTH changed 296 to 272 (the dock default). checks/edit.rs anchors its menu rect with it, which now matches the dock width.
