# R1-S1d keep the world on rule boards: done

`KicadIface::committed` (`crates/engine/src/router/pns_kicad_iface/commit.rs`) no longer returns false for explicit rules. A commit now patches the overlay and `BoardRules` (`rules.rs`): board copy always synced (connectivity only when built, as in a rebuilt world), group membership stamped, own-clearance cache and rule memo invalidated on modify/remove (`DrcEngine::invalidate_item`, `pcb/drc/engine.rs`), and the `ExprState` `items_by_uuid`, from-to and function-memo caches reset (`pcb/expr/mod.rs`). The resolver answers committed-track board queries from the rules board (`appended_track` indices, `rule_resolver.rs`); its caches clear on modify/remove. `PnsNode` max clearance takes the explicit clearance bound beside the board value (`sync.rs`). A `fromTo` rule on a board without connectivity still rebuilds through `needs_rebuild`, naming the rule once into `warnings`. `Laid` carries `rebuilt` into the timing output (`pcb_route_auto.rs`); `Worlds::rebuild` is `pub(super)` as the test hook.

Evidence (seat-router, tests run in the foreground under the seat lock):
- Unchanged tree: equivalence green, `an_accepted_connection_on_a_rule_board_does_not_rebuild_the_world` red (`rebuilt=true`).
- Guard removed alone (mutation): equivalence red at step 1 probe 6, existing fat safety test red. With the fix all three green.
- Bound removed alone: still green. `max_clearance_value` already takes the worst explicit clearance minimum; the bound is kept by name (also covers constraint maxes).
- `invalidate_item` skipped alone: still green. The router never reads the own-clearance cache; the widened-track answers ride on the resolver fallback and cache clears.
- Resolver fallback removed alone: equivalence and fat safety red. That removal is the mechanism.
- Bench `route-bench partial --no-kicad-drc`, patched against forced rebuild (temporary `KELVIN_ROUTER_REBUILD` read, since removed): vme.byte0 `repeat.result_hash` `a92462ba98b695ef` both, `lay_ms_per_conn` 14.41 against 490.04, `existing_changed` 30518 both. thor.bga32 `result_hash` `4d533d9d08baa8da` both (both `timeout:true` at 900s, `completion_kelvin` 0.125 both), lay 285.02 against 705.57, `existing_changed` 19614 both. Times indicative under parallel load.
- Final: `cargo check -p kelvin-engine --all-targets` passes; `route_safety_tests` + `route_world_tests` 11 passed, 0 failed, 5 ignored.

Not met: the 5ms stage A lay rows are not green on the partial rows. The rebuild per accepted connection is gone (vme lay 490.04 to 14.41); what remains is search time on failing nets in these rows, and thor times out in both paths.

Open: length-rule answers through `LengthDelayCalculation` rest on the bench hash equality above (vme length rules with `fromTo` included), not on a unit equivalence for tuning patterns. Files past the package list: `sync.rs` (bound), `rule_resolver.rs` (board split), `pcb/expr/mod.rs` (cache reset), `pcb_route_auto.rs` (rebuilt, warnings), `router_tool.rs` (warning accessor, test probe).

Lead's verdict: accepted in batch 1; fixed by the lead: removed the explicit-rule clearance bound (max_clearance_value already takes it) and the fromTo rebuild fallback (a patched and a rebuilt world answer fromTo alike). The 5 ms lay rows are not met, and the audit's 15-net walk was not measured.
