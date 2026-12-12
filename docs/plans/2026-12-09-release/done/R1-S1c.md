# R1-S1c Track width and via size follow the rule area, in the search and in the lay
Lane: group R-2 lead (Sonnet)   Model: Sonnet 5.5   Branch: int/R-2   Commits: c90ea87f6 and the drill fix after it
Files changed: pcb_route_spec.rs, pcb_route_field.rs, pcb_route_connect.rs, pcb_route_auto.rs, router/router_tool.rs, route_field_tests.rs, route_report_tests.rs, route_soundness_tests.rs, xtask/checks/dead-pub.txt
Steps done: 2, 3, 4, 5, 6, 8, 9; 1 in part (tests and the before run of vme.byte0, recorded here).   Steps not done: 7 (width change along the path), as the package says: no measured need.
Ran: seat-router cargo test -p kelvin-engine --lib -- route_ pcb_route tune pns_ -> "181 passed; 1 failed; 23 ignored"; the failure is v02's no_layer test, fixed in S-2's batch.
Ran: mutation no area sizes -> a_rule_area_that_asks_for_a_smaller_via_... FAILED; lay keeps class via -> FAILED; always lift to the board minimum -> FAILED (drill 0.3 for 0.2); no bans -> a_rule_that_bans_tracks_in_an_area_... FAILED
Ran: xtask comments/swallow/dup-fn/file-size/test-bar/kicad-cli-check rc=0, dead-pub rc=0 after removing the two stale entries; cargo check --workspace --all-targets Finished
Ran: route-bench whole ecc83|pic|mixer|cm5, before and after -> result_hash equal: 3e8384747918e318, 0b9dc49840bf75e0, 0f6944afc22a220c, a8dcd7de9c854feb (before the drill fix, which changes only a via size that differs from the class size)
Ran: route-bench partial vme.byte0 -> before 1 of 9, 73.6 s, via "600 um" failures, 97.9 M cells stamped after; after 2 of 9, 102 s, no via failure
@PARTIAL@
Row not reached: at least 6 of 9. What remains: 3 nets find no 100 um way out under the chip (neighbour copper 57 um away, the rules need 149 um): escape patterns, R1-S7b. 4 nets miss length_DDR_Byte0: length tuning.
Found, not fixed (for R1-S5a): on vme.byte0 /DDR4-PS.DQ0 is reported routed and KiCad and Kelvin's check of the saved board say 33.9 mm against a 30.5 mm maximum (drc_new 1). The same net's copper checked inside the run (104 tracks, 32.16 mm of chords in both) gives no maximum breach, only a Byte0 minimum breach of 28.25 mm. The check measures the in-run board and the saved board differently.
Tests added: the two above, each seen failing: yes
Scenes rendered and judged: none
Deviations from the package: step 3: the rule's size replaces the router's own size only where the rule reader's answer differs from its answer at the start (track) or with no position (via), and only on a board with a size rule; so a board without one gets the same copper by construction.
Deviations from the package: step 6: no new setter; the existing custom size choice is used per via (the placer honours it), and the board-minimum lift is off for a via whose size the rule area set.
Deviations from the package: the tests are in route_field_tests.rs, not a new file (core/mod.rs is at the size limit). The same-copper proof is the hash line, not a unit test.
Neon questions: (1) border rule: largest of centre and four corners; Work counts such tiles (rule_border_tiles). (2) the via mechanism is the custom size choice. (3) step 7 was not needed for what is left. (4) Spec::sizes keys at tile corners are the spec's own; not examined.
Unsure about: no_via keeps its ban radius from the start size, so beside a smaller area via it bans more spots than needed.
Lead's verdict: written by the lead; for the orchestrator's review (Neon if wanted).
