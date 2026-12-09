# R1-S1c Track width and via size follow the rule area, in the search and in the lay

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it threads the rule reader into the search and the lay and changes how vias are sized in the placer's world. |
| Reviewer | the orchestrator. Before the ruling: Neon (the border rule, the width change in the placer), then the orchestrator |
| Size | L, about 1,000 changed lines (engine 620, tests 380) |
| Depends on | R0a (its `route_on` end-width fallback, ROUTE-16), R0b, R1-S1b (same files), R1-S1d (so that the `vme` rows it measures are not dominated by the rebuild per connection) |
| Blocks | R1-X1, R1-S4b (sizes by role), R1-S7b (escape via sizes) |
| Owns | `crates/engine/src/core/pcb_route_field.rs` (`Request`, `Field::tile`, `via_slack`), `pcb_route_connect.rs` (`route_on`, `follow`), `pcb_route_close.rs` (`read_spec` return), `pcb_route_spec.rs` (read-only helpers: a `Sizes` per tile), `crates/engine/src/router/router_tool.rs` (one setter for the via size), new test file `route_sizes_tests.rs` |
| Shares | `pcb_route_field.rs`, `pcb_route_connect.rs` with R0a, R0b, R1-S1b (all before this), R1-S3a (after this). |

## Outcome

- Where a rule area asks for a smaller via or a different track width (`vme-wren` rule `clearance_under_fpga`: `via_diameter (min 0.4mm)` inside `underFPGA` and `underDDR`; the `zdiff` and `zse` width rules by layer), the search stamps its field with that size and the lay places that size. The `vme-wren` DDR4 Byte0 run no longer fails with "67 um too narrow for a via of 600 um".
- `Spec::sizes`, `Spec::allows_track`, `Spec::allows_via` have callers in the router, not only in tests.
- A run on a board with no area or layer rule gives the same copper as before (`result_hash` equal).
- Closes: R6 (part: region-aware rule resolution), R29 (part), R33 (part).
- Rows that turn green: `vme-wren` DDR4 Byte0 (9 nets): from 1 of 9 to at least 6 of 9 connected, 0 new DRC (spec step S1 target). The 9 of 9 row belongs to R1-S7b.
- Risk experiment: none. This package ends with the number that decides whether R1-X1 is needed on the DDR rows.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D2 | S1 | `Spec::sizes`, `allows_track`, `allows_via` have no caller outside tests; one width and one via size is read once at the start pad | `core/pcb_route_spec.rs:484,513,535` (re-checked: `grep -rn "\.sizes(\|allows_track\|allows_via" crates/engine/src --include=*.rs` outside `pcb_route_spec` returns tests only); `core/pcb_route_connect.rs:134` (`let (width, diameter, drill) = tool.route_sizes();`); `Request.width/diameter/drill` at `core/pcb_route_field.rs:42-60` |
| ROUTE-08 (along the path) | S1 | The same, as the state report names it. R0a fixes the two ends only (ROUTE-16 and the end width) | same |

## How the code works today

**The reader exists.** `Spec` (`core/pcb_route_spec.rs`) is built once per run by `read_spec(plan, base_board, inputs)` (`pcb_route_close.rs:15`) from the board, the project's net classes and the `.kicad_dru`. `Spec::sizes(net, layer, at) -> Sizes { width, clearance, via_diameter, via_drill, pair_gap }` (`:484`) evaluates the rule engine on dummy items placed at `at`: `self.rules.set_track(TRACK_A, net, layer, at, DUMMY_WIDTH)`, `self.rules.set_via(net, at, None)`, then `TrackWidth`, `ViaDiameter`, `HoleSize`, `DiffPairGap` constraints with the net class as fallback. Results are cached by `Key { net, layer, reach, inside, exactly_at }` so a point inside an area and a point outside get different entries and a point far from every area border shares one. `allows_track` and `allows_via` (`:513`, `:535`) evaluate `Disallow` constraints and keepout rule areas the same way. 370 lines of tests exercise them (`pcb_route_spec/tests.rs`). `route()` keeps the `spec` for ordering and for the output (`pcb_route_auto.rs:654`); it is never passed to `lay`.

**The search uses one size.** `route_on` (`pcb_route_connect.rs:127`) starts the interactive router at the source pad to learn sizes (`tool.start(...); let (width, diameter, drill) = tool.route_sizes(); tool.abort();`, `:134-136`), then builds one `Request` with those three numbers. `Field::tile` (`pcb_route_field.rs:247`) stamps a tile with `FieldProbe::Track { layer, width: request.width }`; `via_slack` (`:265`) with `FieldProbe::Via { diameter, drill }` from the request. Every tile, every layer, every area gets the same size.

**The lay uses the class size.** `follow` (`pcb_route_connect.rs:35`) moves the interactive router through the waypoints and, at a via waypoint, sends `LayerEvent::Via { via_type: ViaType::Through, select_layer: Some(to) }`. In the port, `update_sizes_after_router_event` (`router/router_tool/events.rs:155`) sizes the via with `rules.eval_tool(DrcConstraintType::ViaDiameter, ToolItem::Via { via_type, top, bottom, net }, ..)` (`events.rs:346-352`). **`ToolItem::Via` has no position** (`router/pns_kicad_iface/rules.rs:47`). That is KiCad's behaviour: `ROUTER_TOOL::handleLayerSwitch` builds `PCB_VIA dummyVia` with a layer pair and a net and no position (`~/kelvin-ref/kicad/pcbnew/router/router_tool.cpp:1331-1346`). A rule such as `A.intersectsArea('underFPGA')` is therefore false for the via the placer sizes, and the placer lays the class via. So fixing the search alone moves the failure from the search to the lay. The track case differs: `ToolItem::Track { layer, net, pos }` carries a position (`events.rs:176`), but it is evaluated at the start of the route and at layer events, not along a straight run.

**The evidence.** `vme-wren` Byte0 (9 nets): 1 of 9 connected, 46 s, 6 of 8 failed with "67 um too narrow for a via of 600 um with a 300 um hole" (`via_sites: 0`), 2 failed `length_DDR_Byte0`. The rule file has `clearance_under_fpga`: clearance min 0.1 mm, hole_size min 0.2 mm, via_diameter min 0.4 mm for items that intersect `underFPGA` or `underDDR`, and `zdiff_100R_outer/inner` (width 0.115 / 0.1 mm by layer class for pair nets), `zse_50R_*` for the net class `zse_50r`.

## Work, in order

1. **Write the failing tests and the baseline.** The tests below first. Then record the baseline with the harness (or `route-bench --set ddr4 --router auto`): connected count, time, the failure texts, `cells_stamped`. Put the numbers in the commit message.

2. **Hand the rule reader to the search.** Change `lay` and `route` in `pcb_route_auto.rs` so that a `&RefCell<Spec>` (the `spec` from `read_spec`) is passed down to `try_connection`, `field_route`, `route_on` and `Request`. Decision: a `RefCell<Spec>` borrowed per call, not a `&mut Spec` threaded by hand. Reason: `Spec::sizes` takes `&mut self` (cache), the call sites are nested inside `Worlds`-holding code, and a run is single-threaded. Keep it out of `Plan` (which is `Clone` and shared with the app thread).
   Trap: `read_spec` builds a rule engine on a board with dummy tracks; do not build a second one per connection.

3. **Per-tile sizes in the field.** Add to `Request`: `sizes: &'r dyn Fn(PcbLayerId, V2) -> Sizes` (a closure over the `RefCell<Spec>` for this net). In `Field::tile` (the track probe) replace `request.width` by `(self.request.sizes)(layer, tile_centre).width` and in `via_slack` by `.via_diameter` and `.via_drill` evaluated at the tile centre. Add the per-tile size to nothing else: `FieldProbe` already carries the width and via numbers, so `TileStore` keys differ by size and no cache is mixed.
   Border rule (decision): evaluate the size at the tile centre and at the four tile corners. If the five answers are equal use it; if not, use the largest width and the largest via diameter and drill of the five (conservative: the stamp can only close more cells) and count the tile in `Work.rule_border_tiles`. Reason: a tile is 1.6 mm; areas are cm wide; a border tile is rare and the conservative size never produces an illegal copper. **Open for Neon:** whether the largest-of-five rule closes too much around the `underFPGA` border and costs completion; the counter answers it.
   The cost per tile is five `Spec::sizes` calls, cached by the spec's own key. Measure `evaluations` (field `Spec.evaluations`) on the Byte0 run and report it; if it is over 200 per connection, evaluate corners only for tiles whose centre key reports `inside == true` or near a border (the key already stores `inside` and `exactly_at`).

4. **The start and end sizes.** `route_on` keeps `tool.route_sizes()` for the width at the pad (R0a changes this to a fallback for narrow neighbours; keep R0a's code and only replace the three numbers it passes into the `Request` by `sizes`). Where a connection starts inside an area the first segment gets the area width; it was `route_sizes` before.

5. **`allows_track` and `allows_via` as closed cells.** In `Field::tile` after the stamp: for a tile whose centre (or any corner) is `!spec.allows_track(net, layer, point)`, set every cell to `-CAP` (closed), as `Field::close` does for pinch cells (`pcb_route_field.rs:241`). In `via_allowed` (`pcb_route_field.rs:282`) add `&& spec.allows_via(net, here)` where it evaluates `no_via`. Decision: tile-level closing, not cell-level. Reason: the rule areas that `Disallow` is used for are keepouts of centimetres; a cell-exact test needs the area outline and `evaluate_track` already does that per call, so a call per tile is the cheap, safe version. Do it only if the board has a `disallow` rule or an anti-track rule area: add `Spec::has_disallows()` (true when any rule's constraint is `Disallow` or the board has a rule area with `no_tracks`/`no_vias`) and skip the calls otherwise, so that the common board pays nothing.

6. **The lay: via size.** In `follow`, before each `LayerEvent::Via`, set the via size that the search planned. The search knows it: add `via_size: Option<(i32, i32)>` (diameter, drill) to `Waypoint` (`pcb_route_field.rs:116`), filled in `waypoints` from the same `sizes` call at the via cell. In `RouterTool` (`router/router_tool.rs:297` region) add `pub fn set_via_size(&mut self, diameter: i32, drill: i32)` that makes the next via event use these numbers: set `size_choice` to a custom entry (`SizeChoice.via_dimensions` plus `via_size_index`, `router/pns_kicad_iface/sizes.rs:296`) so that `use_net_class_via()` is false and `current_via_size` returns them (`events.rs:341-356`), or, if that proves wrong, call `router.update_sizes` with `via_diameter/via_drill` after `layer_event` starts the via placement. **Open for Neon:** which of the two the placer honours without being reset by the next `update_sizes_after_router_event` (`events.rs:155`). Prove it with the test in Proof. After the route, `reset_sizes()` (`router_tool.rs:297`) already runs at the start of every `follow`; add a call that restores `size_choice` at the end of `follow` so that the next connection starts clean.
   Keep `keep_vias_at_board_minimum` (`events.rs:361`): a via below the board minimum is lifted to it, which is correct.
   Fidelity: this does not change the port of `update_sizes_after_router_event`; it sets the user's size choice, which is KiCad's own mechanism for "the user chose another via size from the toolbar". `docs/deviations.md` needs no entry; say so in the commit.

7. **The lay: track width along the path.** Only if step 3 and 6 do not reach the row (see Proof): split `Found.points` into legs where `sizes(layer, point).width` changes, and before the `move_to` that enters a new leg call a `RouterTool::set_track_width(width)` that does what the toolbar's width choice does. **Open for Neon:** `LinePlacer::update_sizes` (`router/pns_line_placer/mod.rs:759`): does a width change mid-route fix the head with the old width and continue with the new one, as KiCad's `LINE_PLACER::UpdateSizes` does? If it re-places the whole head, the route must be laid as one `follow` per leg joined at the leg boundary instead. Do not write this step without Neon's answer and the measured need.

8. **Pairs.** `field_leg` (`pcb_route_connect.rs:297`) uses `tool.pair_sizes()` once. Give it the same closure: width `2 * w + gap` per tile from `Sizes.width` and `Sizes.pair_gap`. The pair's via is `2 * via + via_gap` (`field_leg`: `pair_via`); use the area via size in it. Keep this to the arithmetic that exists; first-class pair routing is R1-S8a.

9. **Run the row, then the neighbours.** The Byte0 row, then `route-bench --set small --router auto` and `--set medium` for `result_hash` equality with the pre-change run (no area or layer rule on these boards: sizes equal the class sizes everywhere).

## Proof

- **Size by area in the search**, kind "pins a bug" (the audit finding D2 and the `vme-wren` failure): `a_rule_area_that_asks_for_a_smaller_via_is_used_by_the_search`. A two-layer board, class via 0.6 / 0.3, a rule `(rule "small_via_here" (constraint via_diameter (min 0.4mm) (opt 0.4mm)) (constraint hole_size (min 0.2mm) (opt 0.2mm)) (condition "A.intersectsArea('zone1')"))` and a rule area `zone1` over a 5 mm square that holds two pads 3 mm apart with two obstacle tracks making a channel 0.55 mm wide that only a 0.4 mm via passes (hand-computed: 0.4 + 2 x 0.075 clearance = 0.55). Expected: the connection routes with one via of 0.4 mm. Before: "N um too narrow for a via of 600 um". Mutation: make `sizes` return the class size; fails. Do not spell a corpus path.
- **Size by area in the lay**, kind "pins a bug": `the_via_that_the_lay_places_has_the_size_that_the_search_planned`: the same board, assert the laid via's diameter and drill equal the area's. Mutation: skip `set_via_size`; the placer lays 0.6 and the test fails.
- **No change without areas**, kind "guards a contract" (the default run must stay what it was): `a_board_without_area_rules_gets_the_same_copper_as_before`: the bench check `result_hash` of `ecc83`, `pic_programmer`, `multichannel_mixer`, `CM5_MINIMA_3` equal to the pre-change run (quote the four hashes). Not a unit test; a gate line.
- **Disallow**, kind "pins a bug": `a_rule_that_bans_tracks_on_a_layer_in_an_area_closes_those_cells`: a `disallow track` rule over an area on F.Cu; the path goes round it or changes layer. Mutation: skip `allows_track`; the path crosses the area.
- **The row**: `vme-wren` DDR4 Byte0, nets `DDR4_NETS` in `xtask/src/route_bench.rs` (9 nets), `--router auto --kicad-drc`: connected count, time, `cells_stamped` before and after. Spec step S1 expects at least 6 of 9. Also `jetson` `--set jetson` (8 nets) and `--set partial` boards: no completion below the baseline, no new DRC code. If the row stays below 6 of 9, report which of the two causes remains (the failure texts) and do not lower the target.

Neon reviews: (1) the border rule (largest of five) against a per-cell evaluation: the number of `rule_border_tiles` on Byte0; (2) the via-size mechanism in the placer (two options in step 6) and that no `update_sizes` call in `follow` resets it; (3) whether the width change in step 7 is needed at all for the row; (4) that `Spec::sizes` cache keys (`key(.., reach, ..)`, `pcb_route_spec.rs:420`) are right when the question is asked at a tile corner on an area edge (`exactly_at`).

## Out of scope

- Same-net and the probe's head size: R1-S1b.
- The tile cache by region: R1-S3a (it only needs the new `Key` content to stay in the key).
- BGA escape patterns and dogbones: R1-S7b. This package only makes the vias that the search already plans the right size.
- Roles that choose widths (power rails by current, controlled impedance): R1-S4a, R1-S4b (they feed `Sizes` through the same closure).
- The unsaved-rules problem (ROUTE-14: the router reads `.kicad_dru` from disk): owner of ROUTE-14 is outside the router track (writer S-b).

## Owner decisions

None.

## Dropped

None.
