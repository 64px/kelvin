# R1-S5a Pours stay filled and the router drops pads into them

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: new geometry over zone fills, a new kind of connection, and a refill rule. |
| Reviewer | the orchestrator. Before the ruling: Neon (the eligibility rule, the split-plane cost, the refill schedule), then the orchestrator |
| Size | L, about 1,500 changed lines (engine 850, tests 650) |
| Depends on | R0a (skipped list, `planes`), R0b (report), R1-S3c (the window check after a drop), R1-S4a (`forbid_plane_split`, roles), R1-X1 (refill latency numbers: the risk 3 starting point) |
| Blocks | R1-S5b, R1-S9a (the direction cost sits next to the plane cost), R1-S10b |
| Owns | new `crates/engine/src/core/pcb_route_planes.rs` (`PlaneMap`, `drops`), new `crates/engine/src/core/pcb_route_planes/` (`reference.rs`, `refill.rs`), `core/pcb_route_auto.rs` (`connections`: the zone branch; one new call in `lay`) |
| Shares | `pcb_route_auto.rs` with R0a, R0b, R1-S1a, R1-S1c, R1-S3b, R1-S4a (all first); `pcb_route_field.rs` step cost with R1-S1c and R1-S9a (one function each: `PlaneMap::step_cost`) |

## Outcome

- A pad whose net has a filled zone under or beside it on any layer is connected by a short stub and one via into that zone, and the connection that ended in the zone is no longer dropped or merely listed: it is done, or it is reported as failed with a reason. `sonde` and `StickHub` come out with no GND or power pad left unconnected to its pour.
- Signal tracks keep off the cut-outs and slots of the plane that lies next to them: crossing the boundary where the neighbouring plane's net changes or the plane ends costs a lot for a net that must not split a plane (`forbid_plane_split`, R1-S4a) and a moderate amount for the rest.
- Zones are refilled only at the checkpoints of the verify loop, and a drop or a track that would cut a zone in two is refused before the refill finds it.
- Closes: R23 (zones stay filled), R3 (return-path continuity, in the form of a cost and a ban), D7, ROUTE-02 feature half (R0a lists, this routes), part of R4.
- Rows that turn green: `sonde.zone_pads_unconnected == 0`, `stickhub.zone_pads_unconnected == 0` (today 2 to 26 DRC errors, spec S5), `sonde.completion == 1.0` and `sonde.drc_new == 0` (48 of 48 in spec S5), `pic_programmer.completion >= 0.98`, `onair.gnd_pads_to_planes` (partial row: GND pads drop to the planes with no new DRC), `plane_gap_crossings` (R1-S2b) not above the designer's on `sonde` and `pic_programmer`.
- Risk experiment: Risk 3 (spec section 8), second half: the island-cut prevention rate (step 6).

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| D7 / ROUTE-02 (feature) | S1 | Open connections that end in a zone are filtered out of the plan; the pad-to-pour connection is never made | `core/pcb_route_auto.rs:242-246` `connections` (`!matches!(edge.source, ItemRef::Zone(_) \| ItemRef::Shape(_))`) |
| R3 | S2 | Tracks run over the gap of the plane that the signal layer is next to | the field cost has no notion of a reference plane (`core/pcb_route_field.rs`); `plane_layers` (`pcb_route_auto.rs:276`) only says which layers to avoid |

## How the code works today

`Plan::read` builds the connection list from `ConnectivityData::unconnected_edges()` of the board with the zones as they are in the file (`pcb_route_auto.rs:459`). An edge may end in `ItemRef::Zone`: the pad is on a net whose zone does not reach it. `connections` filters those out (`:245`). R0a (step 3) puts them in `skipped` with a reason. `plane_layers` (`:276`) names a layer a plane when a zone covers half the board bounding box and at least two signal layers remain; the field avoids those layers unless an end sits only there (R0a fixes the cases of `field_route`). `layers_of(board, item)` gives the layers a pad or zone item is on. The zone's fill is `Zone.fills: BTreeMap<PcbLayerId, ZoneFill>` (`pcb/zone.rs:111`), polygons per layer, valid when `Zone.is_filled`. `fill_board_zones_subset(board, file, &[zone indices])` (`pcb/zone_fill/mod.rs:112`) fills named zones. The verify loop refills the zones that new copper touches (`pours_of`, `pcb_route_verify.rs:282`, zone bounding box inflated by `FILL_REACH`) and bisects on a new island.

Free vias are found by `free_sites(tool, ban, near, toward, net, diameter, drill, ends)` (`pcb_route_auto.rs:290`: a grid of `SITE_GRID` = 0.25 mm steps, `SITE_STEPS` = 8 each way) and `RouterTool::via_free`. Sizes: `Spec::sizes` (R1-S1c).

## Work, in order

1. **Tests first (they fail on the unchanged tree).**
   - `a_pad_on_a_net_with_a_pour_beside_it_is_connected_by_a_via`: a hand-built two-layer board (F.Cu signals, B.Cu a filled GND zone over the whole board), one GND SMD pad on F.Cu at 5 mm from the board centre, no tracks. Today `board.autoroute` returns `routed 0, connections 0` and the DRC (`unconnected_items`) reports the pad. Expected after: one via within 2.5 mm, a stub of at most 1.5 mm, `unconnected_items == 0` after `zone.fill`, `drc_new == 0`. Kind "pins a bug" (D7). Mutation: restore the filter; fails.
   - `a_track_never_cuts_a_pour_in_two`: the same board, with a signal that must pass between two pads of a GND pad row that lie over a narrow zone neck; expected: the connection takes the other layer or fails with `PlaneSplit`; the pour has no island after the refill. Kind "pins a bug". (Fail first: today the verify loop finds it by bisection, with a refill per probe; assert the number of refills is at most 2: `FillReport` count via the report's `timing`.)
2. **`PlaneMap`** (`pcb_route_planes.rs`), built once per run after `Plan::read`, from the board:
   - `layers`: for every copper layer, `kind: Plane | Mixed | Signal` (a layer is a plane when one or more zones that are not rule areas, and whose nets are ground or power by `Rails` (R1-S4a) or whose net is not 0, cover at least 55 % of the board outline area (spec 4.4); the cover is the area of `ZoneFill` polygons, not of the outline: an unfilled zone has no cover: if any pour is unfilled at the start, fill the zones that are not filled once (`fill_board_zones_subset`) and say so in `warnings`: the base board is not changed on disk (the fill goes into the run's board copy only, and into the result only through the usual commit of fills)). **Open for Neon**: whether the plane threshold (55 %) must also be tried on a board whose pour is a hatched or very sparse fill; recommendation: measure on the corpus first (the count of layers classified per board is printed by the test of step 4).
   - `covers(layer, point) -> Option<i32 net>` by point-in-polygon on the fill, with a coarse grid of 0.25 mm cells filled once: `Vec<i32>` per layer, `0` no copper, `-1` copper of no net, `n` net. Memory: a 100 x 100 mm board at 0.25 mm is 160,000 cells per layer, `i16` or `i32` each: under 1 MB per layer; compute with `geom::rtree` over the fill polygons, not a scan per cell. Cells are computed lazily per 16 x 16 block and kept.
   - `ref_net(signal_layer, point) -> i32`: the net of the plane on the adjacent copper layer(s) (above and below in the stack; `0` if both neighbours are signal layers), by `covers` on those layers; `-1` where the neighbour has no copper at that cell (a gap).
3. **Direct drops** (`drops.rs`): for every open connection that has a `Zone` end (not filtered any more):
   a. Choose the pad end (the other end is the zone). Eligible when a zone of the same net has fill on some layer `L` covering the pad centre, or a free point at most 2.5 mm from the pad centre (found by `free_sites`-like scan over the same grid of 0.25 mm, using `PlaneMap::covers(L, p) == net`). If the pad is on `L` itself and under the fill: the connection is a thermal or solid connection made by the fill: nothing to route (after the refill the connectivity decides; if it still reports unconnected, the failure is the zone's `pad_connection` or its clearance: report `ZoneKeepsPadOut`, with the zone name, not a route).
   b. Else a via at the nearest site where `tool.via_free(site, net, diameter, drill)` and the straight stub from the pad's exit to the site is free (`segment_free`), at most 1.5 mm of stub, with the size from `Spec::sizes` at the pad (R1-S1c: it can be the 0.4 mm via region size) and via type through; the site is also required to lie under the fill of `L` (`covers(L, site) == net`), not inside a thermal gap: a via on the wrong side of an anti-pad gives an unconnected via after the refill.
   c. Both pieces enter `lay`'s log as one entry (a pad stub and a via), in the order `connections` sort (length, net, positions: the stub length as the length), so the canonical remap of R1-S1a applies and the report counts them under `routed`.
   d. A via in pad is forbidden unless the board allows it (R17): sites are outside the pad's own copper (`Pad::hit_test`, R1-S2b's `via_in_pad` is the check).
   e. When no site exists: the connection fails with reason `NoPlaneSite` and the same `neck`-style data as other failures (the tightest blocker: the nearest item that blocked each of the eight directions: reuse `pcb_route_explain::explain`'s `escape_layers` and `via_sites` fields).
4. **Return-path cost** (`reference.rs`): `PlaneMap::step_cost(layer, from, to, net) -> f64` returns 0 when `ref_net(layer, to) == ref_net(layer, from)` or the layer has no adjacent plane, `P_SPLIT` (12.0 field units, the spec's soft penalty for a clock below the confidence line, 4.0 for plain signals as a first guess: **Open for Neon**, calibrate on the plane-gap count of the designer boards) when the net changes, and infinity (not a tile with copper: a blocked step) when the connection's net has `forbid_plane_split` at its hard threshold (R1-S4a table). It is applied in the field's step cost: add one term to `next_cost` at `pcb_route_field.rs:584` (and to the layer-change cost at `:609`, using the plane under the via's landing layer), beside `turn`, `tight` and `biased`. The tile cache (R1-S3a) is unaffected: the cost is not part of the tile, it is added at the step.
5. **Refill schedule** (`refill.rs`): inside `lay` no refill; at a checkpoint of the verify loop (R1-S3b), `zone.fill_dirty` on the zones whose bounding box (inflated by `FILL_REACH`) meets new copper, once per checkpoint. A drop's via is stamped in the field as a via of the net, so it does not make the later connections cut it. The `pours_of` bisection stays as the safety net; with the cost of step 4 and the check of R1-S3c before a commit, the bisection should rarely run: count it (`bisections`) in the report.
6. **Risk 3 experiment** (uses R1-X1's baseline numbers): over the corpus boards with pours (`sonde`, `StickHub`, `One-Air-Max`, `RoyalBlue54L`, `CM5`) route with the plane cost on and off (flag `plane_cost: false` of the harness) and count: isolated copper new, `starved_thermal` new, island cuts found by the verify loop, number of refills, total refill ms. Expected from the spec: at least 95 % of the island cuts that occur with the cost off do not occur with it on. Report the numbers. If under 95 %, report which board and why; do not tune the cost on the corpus without Neon.
7. **Ledger rows**: the six of Outcome and `refills`, `bisections` as diagnostic rows (no gate).

## Proof

- The two tests of step 1.
- `the_reference_net_of_a_cell_over_a_split_plane_changes_across_the_split`: hand-built plane layer with two zones of different nets side by side; `ref_net` for the signal layer above them is the first net on one side, the second on the other, `-1` in the gap between. Kind "checks logic no gate reaches", expected by construction. Mutation: look up the layer below instead of the one above; fails.
- `a_clock_that_must_not_split_a_plane_does_not_cross_the_gap_and_a_plain_signal_pays_the_cost_when_it_does`: two routes over a slot: the clock refuses or goes round; the plain signal crosses only if the way round is longer than the cost. Kind "checks logic". Mutation: set the cost of the clock to the signal's; the clock crosses; fails.
- Gate: `route-bench` rows of Outcome, with `drc_new == 0` in all, determinism on `sonde` (two runs equal), no row red on stage A rows. The corpus count of `unconnected_items` for GND and power pads after the run on `sonde`, `StickHub`, `pic_programmer`, `One-Air-Max` GND pads. Snapshots: `--snap` of `sonde` and `pic_programmer` before and after (the design-bar judgement is for R1-S9a; here only the pads).

Neon reviews: the eligibility rule (2.5 mm, 1.5 mm stub, under the fill), the step cost, the refill schedule, the numbers of step 6.

## Out of scope

- Power order, decoupling, widths and multi-via: R1-S5b.
- Stitching vias to join two parts of one pour, and zone creation or editing: not a router job.
- Inner-layer plane routing for 4-layer and larger whole boards beyond the drop: stage C.
- Return-path vias next to a layer-changing high-speed signal: stage C (coupled pairs).

## Owner decisions

None.

## Dropped

The spec's INF ban for `HighSpeedBus` crossing a split: the bus tiers are order-only in stage B (R1-S4a table); the ban applies to `DiffPair` and `Clock` at their hard threshold and to the buses when stage C raises them.
