# W5C Split keys, project memory and probing
Lane: [Kelvin W · split view, keys and project memory](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A15c8c770-0454-411e-ab5b-eb5e627fe950)   Model: Astra 6.3 High   Branch: t3/W5B   Commits: f5d6e2d05, 796337814
Files changed: 23 app files. Largest by lines changed: workspace/split_memory.rs, cross_probing_tests.rs, workspace/split.rs, hud.rs, cross_flash.rs
Steps done: 1 to 6. Steps not done: none.
Anchors that had moved or were gone: kelvin_json::update owns settings writes. The sheet ghost test and layout tests also read the old split.
Ran: cargo test -p kelvin-app --bin kelvin-app with the batch 7 filters. 53 passed, 0 failed, 0 ignored, 1159 filtered out.
Ran: same binary with the 12 new tests against deliberate regressions. 0 passed, 12 failed, 1200 filtered out.
Tests added: a_selection_in_one_half_selects_and_centres_the_other_without_moving_focus (U3 maps and centres within 1 pt, receiving highlight flashes), seen failing: yes
Tests added: a_pick_in_the_3d_half_probes_the_other_half (real U3 ray, no pending probe in single view), seen failing: yes
Tests added: moving_focus_does_not_repeat_the_probe_or_lose_the_selection (arrow chords preserve centre, zoom and selection), seen failing: yes
Tests added: each_open_project_keeps_its_own_split (tabs keep the split and share BOM), seen failing: yes
Tests added: the_remembered_split_round_trips_and_is_ignored_when_a_view_is_missing (0.3 share, dock width, unknown keys, missing editor and eviction at 50), seen failing: yes
Tests added: a_chord_for_a_half_that_does_not_exist_does_nothing_quietly (single view stays put without a toast), seen failing: yes
Deviations from the package: split_order tracks write order because JSON keys sort by name. The window owns the split dock, each project owns its pair and divider.
The default chords passed the conflict and Mac reserved-key tests. The 3D camera stays put on receipt.
Scenes rendered and judged: C:/kelvin-build/tmp-v02-seat-eng/w7final/screens/workspace-split{,-board,-model-selected,-schematic-3d}-*.png. Each at 1440x900, 1280x720, 960x640 and 1440x900 dark.
U3 stays selected across focus changes. The footprint sits in the visible centre. Both 3D pairs show the same highlighted regulator. See W5B for frame grades.
Ran: cargo build --bin kelvin-app succeeded. The batch filters and source gates are in docs/progress/release-W.md.
Ran: w7fix/isolated.log caught the removed availability check. w7model/test.log passed all 53 including keymap conflicts, Mac reserved keys and the U3 pick.
Unsure about: Mac shortcut delivery and a live quit and reopen remain for L2. No Mac window in this batch.
Ran: w7model/scenes.log, cargo xtask scenes --only split --jobs 1. 14 rendered, 0 skipped, 13 probed, 0 failures, 2 alias groups.
Lead's verdict: accepted in W batch 7 for PC headless proof. L2 retains the live Mac checks.
