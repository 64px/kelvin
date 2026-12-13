# R1-S1c Track width and via size follow the rule area, in the search and in the lay
Lane: group R-2 lead (Sonnet)   Model: Sonnet 5.5   Branch: int/R-2   Commits: c90ea87f6, 9bd45d88e, 349752e57
Files changed: pcb_route_spec.rs, pcb_route_field.rs, pcb_route_connect.rs, pcb_route_auto.rs, router/router_tool.rs, route_field_tests.rs, route_report_tests.rs, route_soundness_tests.rs, xtask/checks/dead-pub.txt
Steps 2 to 9 implemented. Step 1 has tests and the Byte0 baseline. Subsequent private checks clear the new DRC regressions. Completion and speed remain open.
Step 7 (width change along the path) was first skipped as not needed. thor.bga32 then showed the need: the search planned a width per layer and area, the lay kept the start pad's width, 157 paths were found and 78 laid, and completion fell from 6 to 4 of 32. KiCad's placer changes the width mid-route only when the width is explicit, so the lay now sets the planned width before each leg and adds a waypoint where it changes.
Ran (tree 39f0a8939 plus the soundness-test fix): cargo test -p kelvin-engine --lib -- route_ pcb_route tune pns_ -> 193 passed, 0 failed, 23 ignored; cargo test -p xtask router_ -> 17 passed
Ran: xtask comments/swallow/dead-pub/dup-fn/file-size/test-bar/kicad-cli-check rc=0; cargo check --workspace --all-targets Finished
Ran: mutation no area sizes -> a_rule_area_that_asks_for_a_smaller_via_... FAILED; lay keeps class via -> FAILED; always lift to the board minimum -> FAILED (drill 0.3 for 0.2); no bans -> a_rule_that_bans_tracks_in_an_area_... FAILED
Ran: unfixed lay -> a_track_takes_each_layers_rule_width_after_a_via FAILED (B.Cu 250 um for 150); no width breaks -> a_track_narrows_inside_a_rule_area_and_nowhere_else FAILED (one 150 um run over the whole board)
Ran: route-bench whole ecc83|pic|mixer|cm5 -> result_hash equal to v02: 3e8384747918e318, 0b9dc49840bf75e0, 0f6944afc22a220c, a8dcd7de9c854feb
Ran: route-bench partial, before = v02 7374df6b6, after = tree 39f0a8939, seat-router, shared machine so times are indicative:
| Row | Routed before | Routed after | New DRC before -> after | Seconds before -> after |
| --- | --- | --- | --- | --- |
| vme.byte0 (9) | 1 | 2 | 0 -> 1 (length, see below) | 80 -> 100 |
| vme.ddr4_24 (22) | 0 | 1 | 0 -> 1 | 118 -> 238 |
| thor.bga32 (32) | 6 | 14 | 0 -> 1 (via_dangling) | 939 (timeout) -> 940 (timeout) |

Row not reached: vme.byte0 at least 6 of 9. What remains: 3 nets find no 100 um way out under the chip (escape patterns, R1-S7b) and 4 miss length_DDR_Byte0 (length tuning).
- vme.byte0 /DDR4-PS.DQ0 is reported routed, and the check of the saved board says 33.9 mm against a 30.5 mm maximum. The check inside the run gives no maximum breach for the same copper.
- "the route would cut a zone off" does not see a board via that loses its connection on one layer when the pour pulls back from a new track. thor has one such via after the run (net +3V3 at 122.8, 92.8 mm); the untouched-tree baseline had one too.
Deviations from the package: step 3: the rule's size replaces the router's own size only where the rule reader's answer differs from its answer at the start (track) or with no position (via), and only on a board with a size rule, so a board without one gets the same copper by construction.
Deviations from the package: step 6: no new via setter; the custom size choice is used per via, and the board-minimum lift is off for a via whose size the rule area set.
Deviations from the package: the tests are in route_field_tests.rs, not a new file (core/mod.rs is at the size limit). The same-copper proof is the hash line, not a unit test.
Neon questions: (1) border rule: largest of centre and four corners; Work counts such tiles (rule_border_tiles). (2) the via mechanism is the custom size choice. (3) step 7 was needed. (4) Spec::sizes keys at tile corners are the spec's own; not examined.
Unsure about: no_via keeps its ban radius from the start size, so beside a smaller area via it bans more spots than needed. Pairs get their width from the router's own layer switch, not from the planned width per leg.
Lead verdict pending.
Batch 5 recovery on 2026-12-12. The eight run.jsonl files under rows-39f0a8939 survived. Byte0 stamped 97,144,794 cells. Mixer still has two starved_thermal errors with unchanged copper. No jetson row ran in this batch.
The final repeat at 164cd8ec6 never acquired its seat (exit 76). The engine and router harness match 3fb2e0d17 byte for byte. The test totals above come from the earlier run.
54a14faf7 includes implicit keepouts, applies the check to paired routes and reports rule_border_tiles. The board-only test failed before the change. All 16 focused tests passed on seat-router.
Step 6 control on 2026-12-12 used private KiCad and the VME project minimum of 0.3 mm. With two 0.2 mm drills, only the one outside the rule area failed drill_out_of_range. Removing the rule made both fail. Both user-files checks passed. Reports in r2-area-control-VbTrIn/{enabled,disabled}.json. The larger VME control timed out at 240 s.
a19574c2b checks writer order and rejects new thermal and dangling-via faults after refill. Mixer zero new DRC and Byte0 1/9 with zero new DRC. DDR4_24 still added DQ13.
65e8dfb52 and 1b41fde3a. The same copper measured 31.500013 mm with stripped fills and 35.672490 mm with final fills. The checkpoint replay failed before the fix. With verification after refill, r2-b6-filled.log refused DQ13 at 35.672490 mm against 32 mm. KiCad reports 35.6725 mm. 14 passed, one ignored. The partial gate stays open.
f402e19b8 private KiCad on VME DDR4_24. The router refused DQ13 at 35,672,490 nm against 32,000,000 nm. Zero new violations, added errors, changed existing items or overclaims. Still 22 of 22 open, 253,195 ms. No completion or speed pass. Raw record SHA-256 eb5bd38af0a572f9949c16ebf4060ed3cce12e8ea9f28b778a3bea757ee0a5e0.
Thor BGA32 f402e19b8 timed out at 960.011 s including grace. 32 open before. No routed board or after-oracle, no claim about the old dangling via. Raw record SHA-256 10ab6d9b3a16557a453ff65104e529c03536d5a13db666af1653709cdd24e4ca.
Jetson 8 f402e19b8 private legacy run. 6 of 8, 235.269 s, hash 9ddf031638174ec6. KiCad added only two unconnected items versus designer. No other nets cut. existing_changed = 466 fails the zero-change requirement. Record SHA-256 f03ba1cee40366e75196a25ac6c0645d7509f2251e979b162dee691152c46e6f.
0be61604d replay in r2-dfm-green.log reproduced the private oracle refusal at 35.6725 mm with the full measured-rule provider. 1be3e4c3e guards branch and open-net min/max behavior. Max mutation missed a 12 mm open overrun against 10 mm. Restored branch passed.
Jetson control stripped the same eight nets then ran only zone.fill. It changed 466 via layer overrides. Of these, 464 were internal and two would change saved forced flashes. No other copper edits in the control. The legacy harness discarded the routed board. Equal totals cannot establish identical UUIDs or excuse the two possible saved edits. Keep Jetson open pending a retained board comparison.
ba8e8312c Byte0 3 private repeats, each rule_border_tiles 3397, 1/9 retained, no new DRC, changed existing items or overclaims. All 9 initial paths accepted first try. Copper hashes agree but stripped and routed files differ in 32 hidden-field UUIDs. See docs/progress/router-risk-experiments.md.
4aa182d6f Thor BGA32 private KiCad. Timed out at 936.644 s wall, retained 10/32. Opens 32 to 22. via_dangling 0 to 0. Zero new DRC, added errors, existing changes or overclaims. Copper c41df6d4f13bef73. JSONL SHA-256 73ac85592ab5f036d2cbc8a27ddfc9b273bf0918828f8dc3e2a3f165a55ca0f3.
174e625d9. Stale foreign fills bypassed both vias during fromTo measurement. Windows replay before the fix selected 0/21 DQ3 and 0/6 DQ4 inner segments. After the fix only a 5,099 nm stub inside a via was omitted. See the 04:29 entry in release-exec.md. Both nets still require tuning.
