# R0a Router inputs and silent failures

Lane: R-1 lead. Model: claude-sonnet-5-5. Branch: int/R-1. Commits: 21b34839d and the `route: R0a` fixes up to b062bbc25.

Files changed: new `core/pcb_route_plan.rs`, `core/pcb_route_check.rs`, `core/route_inputs_tests.rs`; `core/pcb_route_auto.rs`,
`pcb_route_connect.rs`, `pcb_route_field.rs`, `pcb_route_verify.rs`, `router/router_tool.rs`, `router/pns_kicad_iface/sizes.rs`,
`ax/mod.rs`, `app/.../route/autoroute.rs`, `app/.../palette/enable.rs`.

Steps done: all. Step 6a's `stage` field not added (no reader). Step 6b is `settle(plan, base, inputs, log, failed)`, not `read_back`.

Beyond the package, found by the tests and the probe:
- Narrowing never goes under a custom rule's minimum track width (it made 0.95 mm against a 1 mm rule).
- A PNS start that fails at class width no longer stops the narrow probe.
- A narrowed lay does not inherit the width of a track already on the start pad.
- The window widens only when the search was cut by its edge, the widest way goes through an obstacle, and the first search budget was not spent.

Anchors moved: `signal_layers` is `search_layers`.

Ran: seat-mac `cargo test -p kelvin-engine -- core::route_ core::pcb_autoroute router::` at HEAD: "212 passed; 0 failed; 17 ignored".
seat-app1 `cargo test -p kelvin-app autoroute`: "11 passed; 0 failed; 5 ignored" (the 5 are release tests, not run).
Probe on seat-router (debug), pic_programmer from nothing: before (R-2 baseline, dea16586d) 80/86, 0 vias, 6 failed;
after 83/86, 2 vias, 3 failed, bottom 81 / top 175 segments, JP1.2 narrowed to 0.35 mm, read_back 0 unjoined 0 dangling, 68.5 s.
KiCad DRC of the routed board: 3 unconnected (the 3 failed), 41 lib_footprint_issues (library table, not copper), no copper violation.
route-bench, seat-router: see the numbers in `docs/progress/release-R-1.md`.
Tests added (8; seen failing: yes, each with its behaviour broken).
Scenes: none.
Deviations: none from KiCad's behaviour.
Unsure about: DDR4 search cost from widening: 7.8 M cells before, 121 M with the first rule, 121 M with the edge rule; the spent rule is measured in release-R-1.md.
Lead's verdict: accepted.
