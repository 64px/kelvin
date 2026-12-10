# A3d Measure and annotated pictures
Lane: A-2 lead thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c   Model: Ember 1.1   Branch: t3/a3d   Commits: 030d3db4b..this record
Files changed: 12, 1579 insertions(+), 83 deletions(-); largest: crates/engine/src/ax/measure.rs (new), crates/ax/src/ax/picture.rs, crates/ax/src/ax/tests.rs, crates/plugins/src/facade.rs, crates/ax/src/ax/picture/save.rs (new)
Steps done: 1 measure (edge gap via DRC effective shapes + collide actual, rule via DrcEngine eval_rules, net-net R-tree closest pair, outline EdgeClearance, negative overlap); 2 neck (narrowest track, via pad-drill annulus, zones not measured); 3 coverage (clipper intersection of fills, stale via dirty_zones); 4 kelvin.measure/neck/coverage (facade+host dispatch, prelude, d.ts); 5 render marks/save/show/save_size (24-mark limit, outside listed, marks frame, confined .png save, show:false no image)
Steps not done: none; deviations below
Anchors that had moved or were gone: none gone; `collide` with clearance 0 sets actual only on overlap, so positive gaps read actual under a bounding clearance (the get_clearance pattern), 0 stays the overlap test
Ran (`~/kelvin-build/mac-seat`, each waited in-turn):
- test -p kelvin-ax -p kelvin-cli -p kelvin-plugins: ax "ok. 77 passed"; cli "FAILED. 46 passed; 1 failed" only `the_agent_tool_list_is_ten_tools_within_6000_bytes` (5785 B + 1276 B instructions, 161 B over the combined 6900; known on v02, left to the lead); plugins aborted behind cli, run separately: "ok. 122 passed"
- test -p kelvin-cli -- tools --nocapture: "surface tools/list 4529 B" (default ≤4600 ok), agent "tools/list 5785 B + instructions 1276 B" FAILED combined cap; attached ≤6500 passes inside the full cli run
- test -p kelvin-engine --lib -- ax::: "ok. 76 passed; 0 failed; 42 ignored"
- check -p kelvin-app --all-targets: "Finished" exit 0
- oracle (KICAD_CLI=/opt/homebrew/bin/kicad-cli 10.0.7, --ignored): "measure_matches_the_actual_kicad_drc_prints_for_two_close_tracks ... ok" (1 passed)
- xtask gates via built binary from the worktree: file-size "3 problems" (only known app files keymap.rs, shell/mod.rs, tools/draw.rs); test-bar "0 problems" after expect fix; dead-pub "0 problems"; comments "0 forbidden"; swallow "0 problems"; dup-fn "0 problems"
Tests added (seen failing: yes, each by a one-line break, restored after):
- two_parallel_tracks_measure_their_edge_gap_and_the_clearance_rule: hand 0.068 mm, rule 0.200, margin -0.132, overlap -0.200, same-net null rule
- measure_matches_the_actual_kicad_drc_prints_for_two_close_tracks: oracle vs kicad-cli actual within 1 nm (#[ignore] without KICAD_CLI via expect)
- a_net_against_a_net_finds_the_closest_pair: 120x120 random rows vs brute-force segment distance
- neck_is_the_narrowest_track_and_says_zones_were_not_measured
- coverage_of_a_full_pour_is_one_and_of_an_empty_box_is_zero; coverage_of_a_stale_fill_says_stale
- measure_through_the_facade_returns_the_gap_in_millimetres (plugins kata)
- a_saved_picture_is_a_png_inside_the_project_and_has_the_marks (pixel round trip ±24 px); a_save_outside_the_project_is_refused (break `!plain`->`plain` seen failing); a_mark_outside_the_frame_is_listed_not_dropped; marks_on_a_schematic_sheet_are_saved_with_the_picture
Scenes rendered and judged: ~/kelvin-build/tmp-seat-mac/kelvin-ax-render-save-21579-16/review/f1.png (1200px board, red ring + cyan span legible, meets bar); ~/kelvin-build/tmp-seat-mac/kelvin-ax-render-schematic-marks-21579-22/review/sch.png (green box + red ring legible, meets bar)
Deviations from the package:
- render description carries no new clause (lead's direction for the byte budgets); schema is the lead's compact form and the parser errors teach marks/save; fuller measure wording lives in the kelvin.d.ts blocks search returns
- no Annotated::Marks variant: marks draw directly in BoardDraw::run/render_sheet; host dispatch sits in host.rs beside the facade calls (package named reads.rs)
- gap/rule/margin rounded to 3 decimals; from/to and at_hole use the ax mm() helper
- via neck candidate is pad diameter minus drill per layer; j3 binary proof replies not pasted (same calls covered by kata and save test)
Unsure about: overlap depth for non-primitive pairs (rect/circle pads) is a polygon vertex-depth approximation, exact only for segment/circle primitives; 2000x2000-track timing not measured (120x120 brute-force property only); courtyard-vs-courtyard and point-vs-item rule lookups use eval_rules with a None second item, untested against a .kicad_dru board
Lead's verdict: accepted into int/A-2 with lead fixes. (1) The closest-pair search stopped at the first candidate whose box was near, so a nearer item outside the radius was missed: fixed, `a_box_that_is_near_does_not_hide_a_nearer_item_outside_the_search`. (2) A part was measured by its footprint shape, not its copper: a part is now its pads, `a_part_is_measured_by_its_pads`. (3) `save` had its own path check that allowed `.git/`: it now uses the export confinement (`kelvin_plugins::inside`). (4) The prelude guessed that numbers of 2000 and more were nanometres: removed, `a` and `b` follow the facade rule and a nanometre value is refused with the hint. (5) The two copies of the render delivery code are one. (6) Text trimmed to the test caps and the agent-text ceilings. All five assertions seen failing. Proof run by the lead on a pic_programmer copy (parts, outline, neck, coverage, render marks + save at 1200 px, violation save, `.git` refused); both pictures judged, they meet the bar. Open: two courtyards on opposite sides are measured as if on one plane; overlap depth of non-primitive pairs is approximate.
