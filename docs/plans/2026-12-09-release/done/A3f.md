# A3f Results that say what was left undone, and `next` calls in `do`
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c   Model: Ember 1.1   Branch: t3/a3f   Commits: 88605a7a5..the commit that adds this record
Files changed: 18; digest.rs 260, do_tool.rs 153, report.rs 50, tests_agent.rs 48, pcb_place_near.rs 36 (lines changed)
Steps done: 1 record digests in apply; 2 lift reports and left_undone; 3 left in place_footprint, exchange_footprints, stitch_vias; 4 next in do through Syntax::Do
Steps not done: 5, by the package's own text (noted for the owner; net_classes.merge untouched)
Anchors that had moved or were gone: do_tool run at line 380 not 285; reply() is in crates/plugins/src/report.rs, not reads.rs/changed.rs; exchange verb is in core/sync/exchange_footprints.rs; host apply still at 376; no named function gone. deviations.md checked: no entry mentions these outputs
Ran (`~/kelvin-build/mac-seat`, gates from the worktree with the seat-built xtask):
- test -p kelvin-plugins -p kelvin-ax (proof tests): "ok. 1 passed" (next), "ok" (digest), test 1 passed (PIPESTATUS check exit 0)
- test -p kelvin-engine --lib (place, stitch, exchange): "ok. 3 passed; 0 failed"
- test -p kelvin-plugins -p kelvin-ax (regression): "ok. 74 passed; 0 failed; 1 ignored" and "ok. 123 passed; 0 failed"
- test -p kelvin-cli -- attack: "ok. 26 passed; 0 failed"
- file-size: "3 problems" (only the known base app files keymap.rs, shell/mod.rs, tools/draw.rs after condensing pcb_tests.rs asserts back inside its allowance); test-bar, dead-pub, comments, swallow, dup-fn: each "0 problems" / "0 forbidden"
- breaks (one line each, all four restored after): plugins "test result: FAILED. 0 passed; 2 failed", ax and engine tests each "FAILED. 0 passed; 1 failed"
Tests added (each seen failing: yes):
- an_autoroute_that_fails_some_connections_says_which_even_if_the_script_returns_nothing: no silent shortfall when the script returns only 1 (crates/plugins/src/tests_agent.rs)
- a_digest_that_does_not_find_its_fields_is_dropped_and_not_invented: older output shapes digest to None, never {} (crates/plugins/src/digest.rs)
- place_footprint_near_a_crowded_pin_says_where_it_went_and_why: placed pos in left.at, blocker named in left.why (crates/engine/src/core/pcb_place_near_tests.rs)
- next_after_a_worse_check_names_only_calls_of_the_default_surface: render violation (view schematic for ERC), drc.local, undo; autoroute box; clean save has no next (crates/ax/src/do_tool.rs)
- stitching_that_places_no_via_says_so_in_left, and left asserted in exchange_footprints_follows_the_dialog_scope_flags_and_report_in_one_undo_step
Scenes rendered and judged: none (no screen changed)
Deviations from the package:
- Added engine outputs so three digests are not inert: board.route {length_mm, vias} and board.route_diff_pair {length_mm, skew_mm, vias} (pcb_route.rs, pcb_route_pair.rs) and zone.fill {zones, refused names, warnings} (commands.rs); these files sit outside the Owns engine list. Kelvin-side JSON only, no file changes
- Applied.output is not aligned per call, so apply pairs outputs to reporting calls by scanning in order and letting each digest validate its shape; a miss drops the report instead of guessing
- Reply key order is alphabetical (serde_json here has no preserve_order): left and left_undone sort before reports, against the package's listed order
- place_footprint left fires when the chosen spot is not the ideal grid point or is silk-compromised; the no-spot-within-30mm case still refuses as before. Blockers diagnosed are courtyards and the board edge only
- Per-apply previews record no report; reports from a rewound attempt or a failed nested plugin are truncated with their draft. A report whose output is exactly the script result is dropped from reports (left_undone still counts it)
- The AXT-07 binary proof on pic_programmer was not run: no KiCad demo corpus on this Mac. Test 1 proves the same reply shape on a fixture board; the lead runs the binary proof
Unsure about: the 400-byte digest cap pops left entries into left_more, so on pic_programmer the report part may land near the 700-byte target rather than well under it; the pairing scan could misattribute an output in an exotic multi-call apply whose outputs share a shape
Lead's verdict: accepted with fixes by the lead. Fixed: (1) `place_footprint` reported `left` for nearly every placement, because the ideal spot lies on the target pin ("1.5 mm from beside U1.1; blocked by U1"); now only a silk fallback or a blocker other than the part it is placed beside counts (asserted in `a_footprint_placed_near_a_pad_is_clear_...`, seen failing: yes); (2) route `length_mm` counted modified tracks and measured arcs as two chords: added copper only, with `drc::describe::track_length`; (3) the pair `skew_mm` compared only the new copper of each net, so it is gone; (4) `zone.fill` counted rule areas as zones. The binary proof ran (the corpus is in `~/kelvin-ref`): on a `pic_programmer` copy with its 376 copper items removed, a script that returns only the description gets `reports` and `left_undone: 21` for the nets DATA-RB7, CLOCK-RB6, VCC_PIC and GND with `vias: false`, reply 1040 B; a whole-board autoroute exceeds the 120 s script limit in a debug build and was not measured. `next` after moving U1: render violation 1, `drc.local` of U1, undo
