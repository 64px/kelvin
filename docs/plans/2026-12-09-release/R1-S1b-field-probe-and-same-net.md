# R1-S1b The field probe measures the real item; a net does not cross itself

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it changes what the clearance field means (the probe in the PNS port and the obstacle set of the search). |
| Reviewer | the orchestrator. Before the ruling: Neon (probe semantics, the same-net rule), then the orchestrator |
| Size | M, about 600 changed lines (engine 330, tests 270) |
| Depends on | R0a, R0b, R1-S1a (same files: `pcb_route_field.rs`, `pcb_route_connect.rs`) |
| Blocks | R1-S1c (same files), R1-S3a (the cache key changes here), R1-X1 |
| Owns | `crates/engine/src/router/router_tool/field.rs` (`FieldProbe`, `visit_obstacles`), `crates/engine/src/core/pcb_route_field.rs` (`Request`, `Field::raster`), `pcb_route_connect.rs` (`route_on`: the `exempt` set and the self-crossing check), new test file `route_probe_tests.rs` |
| Shares | `pcb_route_field.rs`, `pcb_route_connect.rs` with R0a, R0b (they land first), R1-S1c (after this), R1-S3a (after this). `router/pns_node/query.rs` is read only (see the correction on D4). |

## Outcome

- The clearance field a search reads is the one a via or a track of the true size would see: a rule that only applies to a big via or a wide track no longer applies to the window-sized probe.
- A through via is checked against the pad shape of every layer it passes, not the first layer's shape.
- A net's new route no longer runs across copper of its own net that it is not meant to join. `StickHub` `D19-1`, `D20-1`, `D21-1` stripped and routed again have no crossing.
- Closes: R35 (part: no self-crossing), R29 (part: exact pad shapes per layer), R33 (part: search and DRC use the same rule reading).
- Rows that turn green: self-crossings on the `StickHub` partial run (`D19-1`, `D20-1`, `D21-1`): 0 (today 3 nets cross themselves).
- Risk experiment: none. R1-X1 starts after this package.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D4 | S2 | The probe is a window-sized dummy item; a rule that reads the head's size sees the window; the via probe reads one layer's shape | `router/router_tool/field.rs:40-75` `visit_obstacles` (`Via::new(centre, layers, 2 * radius, 2 * radius, ..)` at the `FieldProbe::Via` arm; `item.shape(item.layers().start())`; the `FieldProbe::Track` arm sets `segment.set_width(2 * radius)`) |
| D10 | S2 | Same-net copper is free space for the search and for the placer, so a multi-branch net crosses itself | `router/router_tool/field.rs:61` `CollisionSearchOptions { filter: Some(&foreign), ..default }` with `different_nets_only: true` (`router/pns_node/mod.rs:112`); `core/pcb_route_connect.rs:127` `route_on` builds the `Request` with no same-net obstacles |

**Correction to the audit on D4.** `router-evidence.md` says the probe "constructs a dummy via with diameter and drill = 2 x radius (~1.6 mm)". That is the query window, not the via being probed: the real `diameter` and `drill` do enter the stamp, through `visit(shape, obstacle.clearance + part / 2, ..)` where `part` is the real drill or diameter (`router/router_tool/field.rs:69-70`). What is wrong is `obstacle.clearance`: it is computed by the rule resolver for the pair (window-sized head, obstacle). For rules whose condition only reads item classes that is exact (and `clearances_read_only_item_classes()` at `field.rs:30` is the existing test for it, used to allow tile reuse). For a rule that reads the head's own size (`A.Via_Diameter`, `A.Hole_Size`, `A.Width`) the answer is for the wrong head. The same holds for the `Track` arm (head width `2 * radius`). The shape-of-start-layer part is exact as the audit says. Whether a corpus board is affected today is not known: step 1 measures it.

## How the code works today

`Field::raster` (`core/pcb_route_field.rs:206`) fills one 32 x 32 tile of slack values for one probe. It calls `RouterTool::visit_obstacles(net, partner, probe, centre, radius, visit)` (`router/router_tool/field.rs:40`) with `centre` the tile centre and `radius = half-diagonal + reach + CAP` (CAP is 60 um). `visit_obstacles`:

- builds a probe item at the tile centre: a `Segment` of width `2 * radius` for `FieldProbe::Track { layer, width }`, a through `Via` of diameter and drill `2 * radius` for `FieldProbe::Via { diameter, drill }`;
- asks the PNS world `query_colliding(World::ROOT, head, &mut found, &options)` with `options.filter = foreign` (an item of `partner` is skipped) and `different_nets_only: true` (the default), which skips every item of the probe's own net;
- for each obstacle calls `visit(shape, obstacle.clearance + width / 2, net)` (track) or `+ part / 2` (via, with `part` the drill for the hole part of the head and the diameter otherwise), and `stamp` writes `actual - reach` into every cell of the tile within reach of that shape.

The tile is kept in `TileStore` under `Key { world, net, partner, probe, corner }` (`pcb_route_field/store.rs:50`). `Field::board_tile` only reuses it when `tool.clearances_read_only_item_classes()` holds (`pcb_route_field.rs:527`, `reuse`; `board_tile :223`).

**Same net.** Nothing in the field knows copper of the net it is routing, except as the two ends. `Plan::read` lists open connections once; a net with three pads gives two connections; the second one is searched with the first one's new copper in the world, but `different_nets_only` hides it. The path can cross it. `follow` (`pcb_route_connect.rs:35`) then lays the path with the interactive router in walkaround mode, which also ignores same-net copper. Result: `D19-1`, `D20-1`, `D21-1` of StickHub cross their own copper (`perf-pf-router.md` "Tuner critic", router-state release row 18).

## Work, in order

1. **Measure whether D4 bites on the corpus, then write the failing tests.** `rg -n "condition" $KELVIN_REF/kicad/demos/*/*.kicad_dru` and list every condition that names `A.Width`, `A.Via_Diameter`, `A.Hole_Size`, `A.Drill`, `B.Width` or similar (on the Mac `KELVIN_REF=$HOME/kelvin-ref`). Record the list in the commit message. If the list is empty the defect is latent on the corpus and the package still lands, because a user rule file can contain such a condition; the tests below use a synthetic rule.

2. **D4, clearance from the true head.** In `visit_obstacles`, keep the window head for the candidate search (it is the cheapest way to get every item that could matter) but take the clearance from a second evaluation with the true head:
   - For `FieldProbe::Track { layer, width }`: build `Segment::new(Seg::new(centre, centre), net)` with `set_width(width)` on the same PNS layer; for `FieldProbe::Via { diameter, drill }`: build `Via::new(centre, layers, diameter, drill, net, ViaType::Through)`.
   - For each obstacle found, ask the rule resolver the clearance for (true head, obstacle item): the call that `Obstacle.clearance` itself comes from (see the next clause). call `World::get_clearance(item, head, use_epsilon)` (the call at `router/pns_item.rs:703` that `collide_simple` makes; `use_epsilon` is `options.use_clearance_epsilon`) once per obstacle with the true head, and use its value instead of `obstacle.clearance`.
   - Decision: do this only when `!self.clearances_read_only_item_classes()`; otherwise keep the one query (it is exact and it is the hot path: 33 M cells on a hard board). Reason: speed on the common case, exactness on the rare one.
   - **Open for Neon:** the resolver's answer depends on the head's position for area rules (`A.intersectsArea('underFPGA')` in `vme-wren`). The head sits at the tile centre, so a tile that straddles an area border gets the answer of its centre. Is that acceptable for a 1.6 mm tile (it is a 32 x 50 um tile), or must the tile be evaluated at its four corners and the larger clearance taken? Default until Neon answers: centre only, with a counter `tiles_on_a_rule_border` in `Work` so the question can be answered from a run.

3. **D4, every layer of a via.** In the `Via` arm, replace `item.shape(item.layers().start())` by a loop over the layers that the via spans and that the obstacle occupies: `for layer in via_layers.intersection(item.layers())` call `visit` once per layer with `item.shape(layer)`. Decision: visit each distinct shape; `stamp` takes the minimum, so two calls on one cell are safe. Trap: `PnsLayerRange` iteration is by PNS layer index; use `iface.get_board_layer_from_pns_layer` only for the clearance question, not for the shape.

4. **D10, same-net copper as an obstacle.** Add to `Request` (`pcb_route_field.rs:42`) the field `exempt: &'r [ItemRef]`: the items that this connection starts on and ends on (`connection.source`, `connection.target`), and the pads of the net in the world. In `visit_obstacles` add the parameter `same_net: Option<&[ItemRef]>`: when `Some(exempt)`, the options become `different_nets_only: false` and `filter` accepts an item when `partner != Some(item.net())` and, if `item.net() == net`, only when the item is a segment, arc or via (kind mask `SEGMENT_T | ARC_T | VIA_T`) and not in `exempt`. For such a same-net item use the clearance `board minimum clearance` (`design.min_clearance`) instead of the rule's answer, which for one net is 0. Reason: the path must not overlap own copper and must keep a minimum gap so that the result is not a hairline T. Pads of the same net stay free (an escape path may run over a pad of its own net to reach the next one), as today.
   - Cache key: add `exempt_hash: u64` (hash of the `exempt` ids) to `Key` (`store.rs:50`). Only nets that already have copper in the world get distinct hashes, so the tile reuse across connections of other nets is unchanged.
   - Where `exempt` comes from: `route_on` (`pcb_route_connect.rs:127`) has `connection.source` and `connection.target` (`ItemRef`, `core/pcb_route_auto.rs:151`). When a connection's end is an existing track or via of the same net (the ratsnest joins to a cluster), that item is in `exempt` and the search may end on it. Decision: a path may touch exempt items; it may not cross any other same-net track or via. Reason: it keeps T-joins at the chosen end and nowhere else, which is the spec's "valid connection targets at 90/135 degrees, not transparent free space" (section 4.7, item 2). Not decided here: choosing a better join point than the ratsnest's (R1-S6b, the Steiner topology).

5. **D10, the same rule after the lay.** `follow` lays with the interactive router, which does not see same-net copper. After a successful lay (`route_on`, the branch `Ok(()) =>` at `pcb_route_connect.rs:195`), compute `self_crossings(changes: &[BoardChange], board: &Board, world_kept: &[BoardChange], net: i32, exempt: &[ItemRef]) -> usize`: the number of new segments of `net` that properly intersect (not just touch at an end) a same-net track or via that is not in `exempt`. Put it in a new small file `core/pcb_route_cross.rs`. Geometry: `crate::geom::seg::Seg` has intersection helpers (`Seg::intersects`/`collide`); treat an arc as its chord polyline from `ShapeArc::convert_to_polyline` (the repo's tolerance) and check the segments. If `> 0`: treat as a failed lay: push the reason "the route would cross its own net", `worlds.discard()?` and continue in the existing loop (`reasons.push(...)`; the loop then closes the cells of the band as it does for any failed lay). Do not add a retry mechanism.

6. **Leave the interactive router unchanged.** The user's hand routing keeps the KiCad behaviour: same-net copper is free. Only the autorouter's field and its post-check change. Reason: AGENTS.md porting rules: the PNS port is exact; `docs/deviations.md` has no entry for this and none is needed because the change is in `core/` (Kelvin's own field), not in `router/pns_*`. `visit_obstacles` is Kelvin's addition (it has no KiCad counterpart), so it is not a port deviation either. Confirm both claims by `rg -n "visit_obstacles" docs/deviations.md crates/engine/src/router` and say so in the commit message.

7. **Run the tests, then `cargo check --workspace --all-targets`, then the gates in Proof.**

## Proof

- **D4, the head size**, kind "pins a bug": `a_rule_that_needs_a_big_via_does_not_close_the_field_to_a_small_one`. Board: two layers, one pad on each of two nets, an obstacle track of a third net at 0.4 mm from the path; custom rule `(rule "big_via_gap" (constraint clearance (min 1mm)) (condition "A.Via_Diameter > 1.2mm"))` written into the `.kicad_dru` next to the board (the helper of `route_field_tests.rs` writes rule files). The class via is 0.6 mm. Expected, from the rule text: `via_slack` at the cell beside the obstacle is positive (the rule does not apply to a 0.6 mm via) and a one-via connection routes. Before: the probe head is 1.6 mm or more, the rule applies, the cell is closed and the connection fails or takes another way. Mutation: use the window head again; fails.
- **D4, the track width**, kind "pins a bug": the same with `A.Width > 1mm` and a 0.2 mm track.
- **D4, shape per layer**, kind "pins a bug": a through-hole pad whose back-layer shape (custom padstack, `Pad.padstack`) is a 3 mm circle and whose front shape is 1 mm; a via 1.2 mm from its centre. Expected: the cell is closed for a via (the back shape reaches it). Before: only the first layer's shape is read; the cell is open. Mutation: take `layers().start()` again; fails.
- **D10**, kind "pins a bug" (StickHub `D19-1`, `D20-1`, `D21-1`): `a_net_with_three_pads_does_not_route_across_its_own_first_branch`. Synthetic board, one net with pads A, B, C where B lies so that the shortest straight line from C to the first branch (A to B) is a crossing of the A-B track: A at (0,0), B at (20,0), C at (10,-10), and a second pad D of a different net at (10, 0.5) that stops a via/short path at the A-B track, so the straight way from C to its nearest anchor goes through A-B. Expected, hand-computed: no new segment of the net properly intersects another segment of the net; use a plain segment-intersection function written in the test (no engine helper), applied to every pair of the net's tracks. Before: the pair intersects at one point. Mutation: use `different_nets_only: true` again; fails.
- **D10 on the corpus**, gate: strip the nets `D19-1`, `D20-1`, `D21-1` of `StickHub` (names in the audit; `rg '"D19-1"' StickHub.kicad_pcb`) and route them with `board.autoroute { nets: [..] }`; count self-crossings with the independent checker of the test above run over the saved board. Quote before and after. Run `route-bench --set partial --board StickHub --router auto --kicad-drc` before and after: `existing_changed 0`, `other_nets_cut 0`, no new KiCad DRC code, completion not lower.
- **No regression where no rule reads a size**: `result_hash` (the bench field) equal before and after on `ecc83`, `pic_programmer`, `multichannel_mixer`, `CM5_MINIMA_3` with the same-net change off (add a temporary env switch for the comparison, removed before the commit). With it on, completion may not fall: report both numbers.

Neon reviews: (1) the second clearance evaluation: is `World::get_clearance` with the true head the value `collide_simple` would have used for that head (same epsilon, same `use_clearance_epsilon`, same `override_clearance` handling at `pns_item.rs:699`); (2) whether a rule that reads `A.Width` also makes the tile cache wrong today (the `reuse` guard only checks item classes: it does), and whether it should key the cache by the probe size (it already does through `FieldProbe`); (3) the same-net minimum gap: the board minimum clearance is a guess; is the class clearance better.

## Out of scope

- Region-dependent track width and via size along the path: R1-S1c. This package only fixes the clearance of a probe whose size is already chosen.
- The cancel check inside the loop of `search_at`: R0b.
- Tile reuse by region instead of by whole world: R1-S3a (it must keep `exempt_hash` in the key).
- Choosing the join point of a multi-pin net: R1-S6b.
- The interactive router's own treatment of same-net copper.

## Owner decisions

None.

## Dropped

Nothing dropped. D4 is corrected in scope (above): the "1.6 mm dummy drill" is a query window; the real defect is the clearance evaluated for the wrong head and the single-layer shape.
