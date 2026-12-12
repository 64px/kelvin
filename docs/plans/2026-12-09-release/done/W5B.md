# W5B Split view in the frame
Lane: [Kelvin W · split view, keys and project memory](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A15c8c770-0454-411e-ab5b-eb5e627fe950)   Model: Astra 6.3 High continuing Ember 1.1   Branch: t3/W5B   Commits: f468bcad2..4ebc6180b, follow-ups in f5d6e2d05, bac55984f and 796337814
Files changed: 23 in the initial frame commits, 33 app files across W5B and W5C. Largest in the batch: layout_tests.rs, workspace/split.rs, workspace/split_memory.rs, cross_probing_tests.rs, dock.rs.
Steps done: 1 to 8. Steps not done: none.
Anchors that had moved or were gone: hud.rs still owns the switch. view_strip.rs owns 3D tools. shell/mod.rs assembles notices.
Ran: cargo test -p kelvin-app --bin kelvin-app with the batch 7 filters. 53 passed, 0 failed, 0 ignored, 1159 filtered out.
Ran: same binary with the 12 new tests against deliberate regressions. 0 passed, 12 failed, 1200 filtered out.
Tests added: the_strip_centres_on_the_focused_half_and_never_crosses_the_divider (strip stays inside the focused pane), seen failing: yes
Tests added: the_docks_keep_their_size_when_the_focus_moves (focus leaves all three rectangles fixed), seen failing: yes
Tests added: the_bottom_dock_keeps_the_stored_tab_while_the_focus_is_elsewhere (fallback keeps Autoroute), seen failing: yes
Tests added: a_narrow_window_pauses_the_split_after_the_docks_give_way (1100, 960, 900, 700 and 640 pt), seen failing: yes
Tests added: the_editor_switch_marks_both_halves (focus fill, other dot and spoken labels), seen failing: yes
Tests added: the_split_control_toggles_and_its_menu_lists_the_available_partners (real presses and available partners), seen failing: yes
Deviations from the package: The shared menu uses explicit labels for Kelvin actions without KiCad labels. At narrow widths, the switch uses icons and overflowing tools move into More.
Below 1100 pt the inspector uses at most a quarter of the width, with a 240 pt floor. A single-view simulator keeps its width request.
Extended the_editor_switch_never_overlaps_the_title_or_the_right_cluster with live ERC counts at 640 pt, seen failing: yes.
Scenes rendered and judged against §8 and window-{checks,focus,autoroute}.png. PC prefix C:/kelvin-build/tmp-v02-seat-eng/. Each named series in w7final/screens has light 1440x900, 1280x720, 960x640 and dark 1440x900 PNGs.
workspace-split-* shows U3, Net navigator and ERC 0 errors, 44 warnings. The schematic strip stays left of the divider.
workspace-split-board-* keeps both dock widths. Layers, the footprint inspector, the mark and the tools follow board focus.
workspace-split-checks-* shows one 248 pt DRC dock spanning both halves, 0 errors, 41 warnings. The list and detail remain usable at 960 pt.
split-menu-* shows the current pair checked, 3D available, the swap chord and Close Split.
workspace-split-model-selected-* and workspace-split-schematic-3d-* show the same U3 with a green 3D highlight. Scene setup zooms the model to 50% before selection. Normal opening retains KiCad’s home camera.
narrow.png and threshold.png show the single canvas at 960 and 1099 pt with 240 and 272 pt inspectors.
w7model/gate/*.png includes the same seven scenes, workspace-split-{full,model,model-wide,swapped}, workspace-sync-split and split-{board-3d,schematic-board}. Full and swapped panes, sync placement, model framing and both aliases checked.
Ran: cargo xtask scenes --only split --jobs 1. 14 rendered, 0 skipped, 13 probed, 1 failure, 2 alias groups. DRC time changed from 0.94 to 1.07 s. Freeze only the fixture timer, as ERC does.
Ran: cargo xtask theme-check reported a spacing literal and test-only file access. Use the strip gap and a test module.
Ran: cargo xtask file-size, dead-pub, dup-fn, test-bar, swallow, comments, empty-hint, agent-text and feedback all exited 0. Logs in w7final.
Ran: w7fix/isolated.log shows the wrong fallback and narrow control separately. The first restored run still failed at 640 pt during a dock slide. Resize now cancels it.
Ran: w7model/build.log and test.log. The app built. 53 passed, 0 failed, 0 ignored. The theme-check and file-size reruns each reported 0 problems.
w7model/screens/pause.png has one canvas, the narrow warning, the tooltip in the tree and 8 pt before the split control. pause-700.png has both editors and no side docks.
w7model/screens/workspace-split-3d-focused-*.png supersedes the first 3D set. The lower controls clear the navigator at 960 and 1280 and stay beside it at 1440, light and dark.
w7fix/gate/workspace-split-checks.png and w7fix/screens/workspace-split-checks-dark.png show the fixed timestamp. The isolated repeat matched.
Unsure about: Mac titlebar spacing needs the L2 window. At 640 and 700 pt, below the app window minimum, Checks keeps its icon, counts and accessibility label.
Ran: w7model/scenes.log, cargo xtask scenes --only split --jobs 1. 14 rendered, 0 skipped, 13 probed, 0 failures, 2 alias groups, 185 s. The 14 PNG hashes match 13 judged originals and the corrected Checks render.
Lead's verdict: accepted in W batch 7 after lead fixes for the narrow controls, frame sizing and fixture clock. The final split controls meet §8 at the tested sizes. Long inspector values truncate in the existing property rows.
