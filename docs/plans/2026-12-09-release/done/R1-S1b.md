# R1-S1b The field probe measures the real item; a net does not cross itself
Lane: group R-2 lead (Sonnet)   Model: Sonnet 5.5   Branch: int/R-2   Commits: 4cf45449e, c16f9548f
Files changed: router/router_tool/field.rs, router_tool.rs, pns_kicad_iface/mod.rs, core/pcb_route_field.rs, pcb_route_field/store.rs, pcb_route_connect.rs, pcb_route_auto.rs, route_field_tests.rs, route_report_tests.rs
Steps done: 1, 3 (via sizes per layer), 4, 6, 7.   Steps not done: 2, 5.
Step 1: no condition in KELVIN_REF/kicad/demos/*/*.kicad_dru names A.Width, A.Via_Diameter, A.Hole_Size, A.Drill or B.Width.
Ran:
Ran: seat-router cargo test -p kelvin-engine --lib -- route_ pcb_route tune pns_ -> "176 passed; 0 failed; 23 ignored"
Ran: mutation search without own copper -> a_net_does_not_route_across_its_own_existing_branch FAILED
Ran: mutation one shape per via -> a_via_probe_sees_the_wide_back_side_... FAILED
Ran: StickHub D19-1, D20-1, D21-1 stripped and autorouted -> 6 of 6, 0 self-crossings (before the change: 6 of 6, 0)
Ran: route-bench whole cm5|pic|mixer|ecc83, change on and off -> completion 0.8125/0.8029, 0.9651/0.9651, 0.9480/0.9480, 1.0/1.0; self-crossings 0/1, 0/0, 0/0, 0/0; drc_new equal; existing_changed 0
Ran: xtask comments/swallow/dead-pub/dup-fn/file-size/test-bar rc=0; kicad-cli-check rc=1 on xtask/src/scenes/env.rs (from v02, not touched)
Tests added: the two above, each seen failing: yes
Deviations from the package: step 2 dropped, and with it the two D4 size tests. A size rule never applies to a probe: temporary items pass dummy track and via defaults to the rule conditions and the temporary clearance cache does not key on size, so the window-sized head cannot change the answer (measured: reach 499,500 nm against a 1 mm rule).
Deviations from the package: step 3. Pads with a shape per layer already reach the world as one solid per layer; only vias with one diameter per layer read one shape.
Deviations from the package: step 4. Own copper is left free by region around the two ends (not by an exempt item list): an item exemption would let a route cross the very branch it ends on. The cache key holds a hash of the ends.
Deviations from the package: step 5 dropped (built, measured, removed). A check on the raw lay rejects paths that the router later cleans up: with it StickHub D19-1, D20-1, D21-1 routed 3 of 6 (5 of 6 after leaving replaced copper out), without it 6 of 6, and no routed board had a self-crossing without it. On CM5 the search block alone also removes the one self-crossing (completion 0.8029 off, 0.8125 with the block). The interactive router can still draw a self-crossing that the search avoided; none was seen.
Neon questions: (1) not asked: step 2 is gone. (2) the same-net gap is the board minimum clearance; is the class clearance better.
Unsure about: the package's 'today 3 nets cross themselves' did not reproduce on this tree: StickHub D19-1, D20-1, D21-1 routed 6 of 6 with 0 crossings before the change.
Lead's verdict: written by the lead; for the orchestrator's review (probe semantics and the same-net rule: Neon if wanted).
After merging v02 (lead): the two tests moved into route_field_tests.rs and OwnEnds into pcb_route_field.rs (core/mod.rs was 1002 lines). route_ pcb_route tune pns_ -> "179 passed; 1 failed; 23 ignored"; the failure also happens on v02 alone.
