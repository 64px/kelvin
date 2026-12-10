# S4c — Rules from the open design (thread:1eba2ca9-6fb1-4994-9de3-4c2bdc1577da)
Serial: S4c (group S-2)
Branch: t3/S4c
Base: 737c7623b
Head: 841c2b7bd (includes merge of int/S-2, 75e94f054)

## Steps run
Ran: before, proof tests on the tests-only tree (336c603af + placed-borrow fix), seat-mac-eng overflow (seat-eng busy far beyond 10 min at that point): `cargo test -p kelvin-engine -- unsaved` ->
`test core::pcb_courtyard_conflicts_tests::courtyard_conflicts_follow_an_unsaved_clearance_rule ... FAILED` (left: [], right: [MOVING, NEIGHBOUR])
`test core::pcb_tests::an_unsaved_rule_is_used_by_the_router_and_the_via_check ... FAILED` (unwrap_err on Ok: the via was placed)
`test core::pcb_place_near_tests::place_near_honours_an_unsaved_courtyard_clearance_rule ... FAILED` (courtyards 250000 nm apart)
Ran: before, remaining three on seat-eng foreground (`cargo test -p kelvin-engine -- <name>` each, TREE-MARKER 1) ->
`test a_length_rule_set_without_saving_is_the_tuning_target ... FAILED` (test result: FAILED. 0 passed; 1 failed)
`test near_takes_nanometres_only ... FAILED` (0 passed; 1 failed)
`test place_near_on_an_open_outline_says_the_edge_was_not_checked ... FAILED` (0 passed; 1 failed)
Ran: after, compile check on seat-eng: `cargo test -p kelvin-engine --no-run` -> exit 0 (compile-ok)
Ran: after, seat-eng one command per question ->
`test core::pcb_tests::an_unsaved_rule_is_used_by_the_router_and_the_via_check ... ok` (1 passed; 0 failed)
`cargo test -p kelvin-engine -- pcb_route_tune` -> `a_length_rule_set_without_saving_is_the_tuning_target ... ok`, `a_short_net_is_meandered_into_its_window ... ok`, `a_net_over_its_window_is_long_and_an_unreachable_window_is_short ... ok`, `a_window_that_holds_keeps_the_laid_copper ... ok`, `each_from_to_window_of_a_net_is_met_on_its_own_segment ... ok` (6 passed; 0 failed; 2 ignored)
Ran: after, seat-eng `cargo test -p kelvin-engine -- pcb_courtyard_conflicts_tests` (first formulation) -> `courtyard_conflicts_follow_an_unsaved_clearance_rule ... FAILED` (left: []), the other 4 module tests ok; test rewritten to assert the rebuilt cache value (see Deviations)
Ran: after, int/S-2 merged (75e94f054; place-near conflicts combine edge_checked/warning with the why/left output, kept test included), then seat-router one command per question ->
`cargo test -p kelvin-engine -- pcb_courtyard_conflicts_tests` -> `courtyard_conflicts_follow_an_unsaved_clearance_rule ... ok` (5 passed; 0 failed; 2 ignored)
`cargo test -p kelvin-engine -- pcb_place_near` -> `place_near_honours_an_unsaved_courtyard_clearance_rule ... ok`, `near_takes_nanometres_only ... ok`, `place_near_on_an_open_outline_says_the_edge_was_not_checked ... ok`, `place_footprint_near_a_crowded_pin_says_where_it_went_and_why ... ok` (9 passed; 0 failed)
`cargo test -p kelvin-engine -- add_via_takes_nets_and_splits_tracks` -> ok (1 passed)
`cargo test -p kelvin-engine -- place_footprint_from_library` -> ok (1 passed)
Note: the router/via and tune-module after-runs above ran pre-merge on seat-eng; the merged tree's compile is proven by the seat-router runs (same test binary), its place-near behaviour by the module run.

## Steps not counted
- None outstanding. Not run by this lane (EXECUTION section 4): workspace check, xtask compile of the `from_file` call site, oracle/roundtrip gates; the orchestrator's merge gate covers them.

## Deviations
- Forced ripples past the Owns list (signature changes): `pns_tool_base.rs`, `pcb_tuning_pattern/{mod,create,tests}.rs`, `engine_lookups.rs` (courtyard Request), `pcb_route_close.rs` (Spec::read caller), `pcb_route_spec/tests.rs`, `pcb/zone_fill/mod.rs` + `pcb/teardrop/{mod,edit}.rs` (step 5), `checks.rs` refill (1 line), `zone_fill_job.rs`, `xtask/src/generators.rs` (BoardRules::from_file).
- `BoardRules::from_file` added: xtask is a file-only caller (generators.rs), as the package's conditional foresaw.
- tune() board file comes from `RouterInputs.board_file` (captured from Design in `RouterInputs::of`) instead of a new tune() parameter; tune()'s signature is unchanged.
- ENGE-13 gap is 0.1 mm, not 1 nm: board outline chaining epsilon is 0.01 mm (`DEFAULT_CHAINING_EPSILON_MM`), so a 1 nm gap still chains closed.
- Step 5 converted only `fill_board_zones_with_progress` and its without-teardrops sibling (callers: DRC refill in checks.rs, ZoneFillInput job). Residual, still reading the saved `.kicad_dru`: the `zone_fill` command in `commands.rs` (fill_board_zones / without_teardrops) and `fill_board_zones_subset` reached from `pcb_route_verify::missing_connections`. Conversion of those was outside step 5's named function and its ~60-line bound.
- Router proof drives `RouterInputs` + `pcb_route_why::Request` (the command's own path) and asserts `segment_free`, detour geometry and stamp movement, instead of the audit's literal `board.route` wording.
- Courtyard proof asserts the rebuilt cache's `largest` (5 mm) instead of a query conflict at a 2 mm gap: KiCad's interactive check collides shapes at clearance 0 (`clearance = 0` in drc_interactive_courtyard_clearance.cpp, ported faithfully), so a non-overlapping gap can never conflict through that query at any rule value; the stamp rebuild step 4 specifies is the observable difference.
- The three pre-existing millimetre `near` tests now use nanometres or unit strings, as the new rule requires.
- A detached chained after-run of mine held seat-eng from 03:21 with a non-compiling build; stopped by its own pids (146488 tree) on the lead's instruction. No Mac seat run is active; one Mac before-run stopped at the disk floor (`lane-cargo: only 11327 MB free on the disk (floor 12000 MB)`) and is reported here.

## Unsure about
Unsure about: whether the two residual zone-fill paths in Deviations should also be converted to the open design's rules text; the rewritten courtyard assertion was not separately run on the before tree (its before-failure is the first formulation's empty result).
Lead's verdict: accepted. Lead fixes: three IPC API paths still read the saved rules file (zone smoothing, the two item clearance queries) and one did not compile; the router test moved to pcb_rules_tests.rs for the file-size bar; the near examples no longer name a benchmark reference. The zone_fill command and route verification still read the saved file: sent back to the lane as a follow-up.
