# R1-S5b Power is routed as power: decoupling first, wide where it can be, several vias where it must carry current

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: an ordering rule, a width ladder and a geometry edit that must not break the checks. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (order, ladder, neck-down rule), then the orchestrator |
| Size | M, about 1,000 changed lines (engine 520, tests 480) |
| Depends on | R1-S4a (tier 0, `DecouplingPair`), R1-S4b (`pref_width`, `min_vias_per_jump`), R1-S5a (drops, `PlaneMap`), R0a (ROUTE-08/16: the narrower width at a pad exit), R1-S3c (check of a neck-down edit) |
| Blocks | R1-S9b (O5 reuses the neck-down helper) |
| Owns | new `crates/engine/src/core/pcb_route_power.rs` (width ladder, via array), new `crates/engine/src/core/pcb_route_neck.rs` (`neck_down`), `core/pcb_route_auto.rs` (`try_connection`: the ladder loop) |
| Shares | `pcb_route_auto.rs` with R0a, R0b, R1-S1a, R1-S1c, R1-S3b, R1-S4a, R1-S5a (all first) |

## Outcome

- Each decoupling capacitor is joined to its IC pin first, by a short stub of the width the pad allows, and its other pad drops straight into the ground or power pour next to it: a small loop, measured.
- Power and ground connections that are not drops are routed at the width the rail needs (R1-S4b), tried from the wide size down to the class size, and a wide track that meets a narrow pad necks down within two pad pitches of the pad and not elsewhere.
- A power connection that carries more than one via's worth of current gets the number of vias in parallel that the intent computed, not one.
- Closes: R4 (power-as-power: order, widths), R8 (multi-via array on high-current jumps; thermal reliefs are kept by R1-S9b's check), part of R18's input.
- Rows that turn green: `decap_loop_mm_median <= 1.5 x designer` on `pic_programmer` and `sonde` (defined below; the designer's value is the calibration), `power_width_ok == 1.0` (every power net's median width at least the class width, and at least the intent's preferred width on at least 80 % of its length where no pad forced less), `power_vias_ok == 1.0` (every jump of a rail with `min_vias_per_jump >= 2` has that many vias), no completion or DRC regression on any stage A or B row. Spec S5 row: `pic_programmer` at least 98 %.
- Risk experiment: none. The width ladder's cost in time is measured and reported.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R4, R8 | S2 | Power routed at the class width after the signals, capacitors found by nobody, one via per jump | `core/pcb_route_auto.rs:531` `lay` orders by length only; the width is read once from the router's sizes (`pcb_route_connect.rs:134`) |

## How the code works today

`lay` (`pcb_route_auto.rs:531`) visits the connections in the order of `connections` (length, net, positions) and gives each one a width, a via size and a clearance from `tool.route_sizes()` after `tool.start(...)`: the net class values and rules at the start point. R1-S4a adds a tier in front of the length; R1-S4b gives `Spec::sizes` the intent's preferred widths. Nothing tries a smaller width after a failure; the "pinch" retry (`pcb_route_connect.rs:220`) tries a via or another layer. R0a step 5 (ROUTE-16) reads the sizes at both ends and uses the smaller. A via is placed by the route as one item at a layer change; no code places several in parallel. Decoupling pairs are data after R1-S4a.

## Work, in order

1. **Tests first.**
   - `a_capacitor_is_joined_to_its_pin_before_the_signals_and_its_loop_is_short`: a hand-built board with an IC, a capacitor 2 mm away, a GND pour, and a signal that would take the straight corridor between the capacitor pad and the IC pin if routed first. Expected: the capacitor connection is routed first (`routed` order in the report), length at most 1.5 x the pad-to-pad distance, ground pad dropped within 1 mm of the pad. Kind "pins a bug" (today the signal takes the corridor and the capacitor connection detours or fails). Mutation: set the tier to 4; fails.
   - `a_power_track_necks_down_at_a_narrow_pad_and_only_there`: a 0.5 mm power connection to a 0.3 mm wide pad of a 0.5 mm pitch part: track at 0.5 mm in the open and not wider than the pad's smaller side within `2 x pitch` of the pad; expected geometry by hand (two segments, the split at 1.0 mm from the pad centre). Kind "checks logic no gate reaches". Mutation: neck the whole track; the open part is narrow; fails.
   - `a_two_ampere_rail_gets_two_vias_where_it_changes_layer`: net with `min_vias_per_jump = 2` forced to change layer once; expected two vias of the class size at the minimum via-to-via spacing of the rules and both connected to both tracks. Kind "pins a bug". Mutation: one via; fails.
2. **Order.** Tier 0 is the decoupling connections of `DesignIntent.decoupling` (R1-S4a): the connection between the IC power pad and the capacitor pad of the rail, and the one between the IC ground pad and the capacitor's ground pad. Then tier 1 (ground, power, switch node, high voltage), as R1-S4a. Within tier 0 the order is by `distance_nm` ascending then net: the nearest capacitor first, so that it takes the best place. The capacitor's other pad is not a tier-0 connection: it is a plane drop (R1-S5a), which is handled in the drop pass that runs before `lay` visits tier 0.
3. **Width ladder** (`pcb_route_power.rs`): for a connection whose net has `pref_width` greater than the class width, `try_connection` (`:369`) tries the widths `[pref, class + (pref - class) / 2, class]` in that order, each as one full attempt (`route_on`), keeping the first that completes with no breach. A failure at width `w` that is a `neck` (a blocked channel: `Blocked.neck.slack < 0`, `pcb_route_field.rs:624`) goes to the next width; a failure that is not a neck (no layer, stopped, no path at all) does not retry. The ladder is skipped when `pref == class`. Time: each rung costs one search; measure the extra on `sonde` and `pic_programmer` (power nets only) and report it. The relaxed width is recorded as `relaxed` in R1-S4a's list ("width 0.8 to 0.5 mm: channel too narrow").
4. **Neck-down at pads** (`pcb_route_neck.rs`, `neck_down(track_path, pad, pitch, limit_width) -> Vec<BoardChange>`): after a route is laid at width `w`, for each end that is a pad whose smaller side (the pad's `size` or, for custom pads, the width of the bounding box across the track direction) is less than `w` (R0a step 5 already finds the width the pad allows at start), cut the first segment at `2 x pad pitch` from the pad centre (the pitch is the nearest same-footprint pad distance; if there is none, 1.2 mm) and set the width of the part nearest the pad to the class width (or the smaller side, whichever is larger and not below the net's minimum). This replaces one `Track` by two with the same net and layer, new ids from `canonical` of R1-S1a. The edit passes R1-S3c's window check before it is kept; if it adds a violation it is undone and the route keeps the narrow width along its whole last segment (the original, as today). **Open for Neon**: whether the cut should be at `2 x pitch` or at the first point where the clearance to the neighbouring pad allows the wide width (the spec says "only within 2 x pad_pitch of narrow IC pins": the rule here is the spec's).
5. **Via array** (`pcb_route_power.rs`, `via_array(via, count) -> Vec<BoardChange>`): after a route for a net with `min_vias_per_jump = k >= 2` is laid with a via at layer change, add `k - 1` further vias beside the first: sites on the line perpendicular to the track direction on the layer of arrival, at the centre-to-centre spacing `via diameter + clearance` (the net's), alternating sides, each tested with `via_free` and connected by being inside the track's width or by a short stub of the same width; if a site is not free the array is smaller and the report says `vias_short: { net, wanted: k, got: n }` (warning, not failure). The array must keep the tracks' connection (each added via is covered by both tracks' copper or by a stub; checked by the connectivity of the reopened board in the test, not by the code under test).
6. **Scorer rows.** `decap_loop_mm`: for each `DecouplingPair` the length of copper between the IC pad and the capacitor pad plus the distance from each capacitor pad to the nearest via into a plane of its net (a proxy for the loop's inductance; its definition is written in the TSV header like the others of R1-S2b). `power_width_ok` and `power_vias_ok` as in Outcome. Add them to `router_bench/score.rs` (a small shared edit with R1-S2b, which lands first) and seed the ledger.
7. **Run** `route-bench` on the T1 rows, `StickHub` partial, `One-Air-Max` partial nets: no row red; print the three new rows and the time of the ladder.

### When a plane is absent

The two reference boards cannot supply the full loop comparison. On 2026-12-13 each KiCad demo had a single zone, GND on B.Cu. The source board SHA-256 prefixes were `d0dee876715f` for Sonde and `1ca70b620506` for PIC. Neither board has a supply plane.

Count eligible pairs, connected rail paths, missing plane vias and complete loops separately on the original and routed boards. If either side lacks a complete loop, leave that pair out of both loop samples. Report an unavailable ratio when no matched loops remain. Never score a missing via as zero distance or mark the 1.5× gate passed without a comparison.

For those boards also compare IC-to-capacitor rail copper on the same connected pin pairs and report the missing paths. This measures the part of the route the boards support. Keep the loop gate open and check the complete formula independently on a board with both planes and known path lengths.

## Proof

- The three tests of step 1, each with the mutation named.
- A property check, kind "checks logic no gate reaches": `necking_down_never_changes_connectivity`: for 20 seeded tracks (random pad positions, widths) on a small board, the connectivity of the board before and after `neck_down` is equal (nets of the connected components of the copper, by `ConnectivityData`) and the DRC result is unchanged. Mutation: leave a 1-nm gap between the two segments; the connectivity changes; fails.
- Numbers: the Outcome rows on `pic_programmer`, `sonde`; the designer's values; the extra time of the ladder.

Neon reviews: the order, the ladder, the `2 x pitch` rule, the loop definition.

## Out of scope

- Thermal-relief spoke counting and tombstoning symmetric entry of two-pad passives (R18): R1-S9b, which also owns where the O5 pass calls `neck_down` for passives.
- Current estimation beyond R1-S4b.
- A copper-pour power distribution for rails (zone creation): not a router job.
- Via arrays under BGAs and high-current planes of 4-layer boards: stage C.

## Owner decisions

None.

## Dropped

Spec Stage 2A "drop immediately to the power/GND planes via adjacent via pair" as one rule: it is R1-S5a's drop plus the tier of step 2; the second via of the pair is the capacitor's other pad drop, not a pair added by this package.
