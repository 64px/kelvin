Commit: ec5e86dd3, 671df9abd (merge int/W), a1fb5b4e5, f5989f153, e4becb859, 0947ceee8, f7f6e9390, 53c23130e, f041a45b4 + 2330f9847 (break-test probe and its revert), 0bdc33d18, 5c9d2af0d, 76d580215, on 078932b5a
Tests: green on seat-app1 (pc-sh W3A, KELVIN_REF=D:/kelvin/ref). The named set plus zoom_in_keeps_the_point_under_the_pointer_and_with_the_center_on_zoom_setting_moves_it_to_the_middle, shell::checks, shell::frame, native_menu and palette::menu:
`test result: ok. 47 passed; 0 failed; 2 ignored; 0 measured; 1016 filtered out; finished in 9.01s` `TESTS_EXIT:0`
Break-test (480pt give-way floor set to 0, one run, then reverted):
`thread 'shell::layout_tests::the_dock_sizes_clamp_and_give_way_to_the_canvas' panicked at crates\app\src\shell\layout_tests.rs:174:5:` `assertion left == right failed: 960 wide: 960-244-272=444 is under 480, so the sidebar gives way`

Gates on the same seat, same snapshot:

`FILESIZE_EXIT:0` `THEME_EXIT:0` `DEADPUB_EXIT:0`

File-size was met by moving code, not by raising entries: menubar::checked moved to palette/menu/bar.rs (menubar re-exports it), the Preset impl and preset persistence helpers moved to keymap/platform.rs, window-focus compacted to one line, and the palette and menu pick edits go through dock::run_by_key on one line each. Entries lowered where files shrank: shell/mod.rs 3602, shell/tools/mod.rs 1506, shell/keymap.rs 1571, shell/palette/menubar.rs 1135, shell/scene_table.rs 2304.

At 960x640 the tool strip cannot cover a dock or panel control: every strip row pins through Frame::pin_in_free with top 12 inside the free rectangle and left and right at the free edges, justified centre, so the strip rect is inside the free rect by construction. At 960 the sidebar has given way, the free width with the inspector open is 688, and the board strip at the default button size is 471 wide. the_canvas_is_the_free_rectangle_at_every_window_size asserts each strip row key lies inside the canvas (free) rect at 1440x900, 1280x720 and 960x640 in every editor; it passed in the run above.

Scenes: none rendered by the lane (the lead renders). Scene names this commit changes or adds: default (docks replace the floating columns), window-focus (new, focus mode: panels off, bar and strip stay), console-open (new, console::scene now opens the Console tab), checks-drc (checks_open mirror sync opens the Checks tab), selection (inspector in the right dock), route-autoroute-failed and route-autoroute-running (old card as the Autoroute tab body until R0c), nets and search scenes (net navigator in the sidebar stack, search in the bottom dock).

Notes:
- Via deviation closed per the lead ruling: palette activate and menu pick now set action_by_key from tx.by_keys() through dock::run_by_key, and run_soon carries the flag into its deferred next-frame path (engine_away.rs). Chords already set it in shell::on_key.
- header_of in dock.rs returns an empty spacer for every tab, accepted until W3B and R0c land: the Checks body is checks::view and the Autoroute body is autoroute_card::body, each with its old header inside.
- The old ui.layers_open, ui.hierarchy_open, ui.library_tree_open, ui.inspector_open and ui.checks_open flags stay as mirrors of the docks layout, synced in poll_shell with seen-tracking, so int/W's checks_follow_view and clear_checks_for_a_new_document (which write checks_open) open and close the Checks tab through the mirror.
- ToggleHierarchy and LibraryTreeToggle toggle the editor's left dock (step 9); the hierarchy panel stays expanded as the first panel of the schematic sidebar stack.
- inspector::overlay is gated on !checks::violation_owns_selection, restoring the old collapsed-inspector behaviour while a violation owns the selection. split::beside_focused offsets the proposal card in split view again.
- toasts::lane stays for the drawing sheet editor's tree pin, outside this package's Owns list; the lane use in the old shell::right is deleted with right() itself.
- inspector::WIDTH changed 296 to 272 (the dock default).

## Lead's verdict

Accepted with fixes. Renders of the lane head showed faults that the tests did not catch:

- The board was cut on the first open, because the fit was made for a stale canvas size (`Canvas::fit` now refits once when the size arrives; test added, seen failing when broken).
- The status line covered the foot of both docks (now pinned between them).
- The 3D view was offset by a second appearance inset.
- The search and net inspector tabs showed no rows, and had a second header.
- The Gerber viewer had a blank inspector column.
- The tab's count read as the Console's.
- The zoom warp without a window pointer now lands in the middle of the canvas beside the sidebar (T-C's finding; test added, seen failing with the old fallback).

The Checks and Autoroute tab bodies still show their old layout until W3B and R0c. No scene or proof of this package needs a Mac.
13 December. Restoring a tall bottom dock at 960 × 600 hid it. The height limit now reserves the 240-point canvas before expanding beyond the default. Genuinely short windows keep the original collapse rule. Resizing leaves the saved height intact.
Seat-app1 3eeacba44. Removing the cap failed the layout test with zero instead of 282. All 26 restored layout tests passed. Inspected route-autoroute-setup-nothing-selected in both themes at 960 × 600, 2560 × 1440 and 2×. Both small pictures regained the panel and Route button. The other four were byte-identical. See studio/pc-dock-short.log and studio/proofs-editor/dock-short-3eeacba44/setup.
