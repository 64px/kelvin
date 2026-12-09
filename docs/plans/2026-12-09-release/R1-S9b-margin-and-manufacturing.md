# R1-S9b Tracks stop hugging the fab minimum, vias stay off silkscreen and holes, small parts get even entries

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: edits that must stay legal; the silk and hole rules read board geometry. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (the preferred clearance, the tombstone rule), then the orchestrator |
| Size | M, about 1,100 changed lines (engine 600, tests 500) |
| Depends on | R1-S9a (pass runner, undo rule), R1-S5b (`neck_down`), R1-S3c (window check), R1-S2b (the metrics) |
| Blocks | the stage B sign-off |
| Owns | `crates/engine/src/core/pcb_route_dfm/` (`margin.rs`, `small_parts.rs`, `keepouts.rs`, new files), `core/pcb_route_field.rs` (one term at `:609`: `keepout_via`) |
| Shares | `pcb_route_dfm.rs` with R1-S9a (first); `pcb_route_field.rs` step cost with R1-S1c, R1-S5a, R1-S9a |

## Outcome

- Where there is room, a track or via that lies closer to another net's copper than a preferred clearance is moved away from it, up to that clearance; the board's median margin rises from the fab minimum toward 1.35 times it.
- A wide power track that enters a small two-pad part is narrowed next to the pad so that both pads see about the same copper; the router adds no new tombstoning finding.
- Vias are not placed on the reference text of the silkscreen or within half a millimetre of a mounting hole or a connector body, and an existing via that is on a reference text is moved off it if a free place is within half a millimetre.
- Closes: R19, R18 (as far as the router's copper decides it), R15, R17 (confirmed, not changed: the router already refuses vias in pads, checked by a test), R33 for these passes.
- Rows that turn green (R1-S2b names; spec S9 row): `dfm_margin_median >= 1.35` and `dfm_margin_p10` not below the designer's on `pic_programmer`, `sonde`; `tombstone_new == 0`, `starved_thermal_new == 0`, `via_in_pad == 0`, `via_on_silk == 0` (new metric, step 5), `via_near_hole == 0`; `drc_new == 0`; determinism.
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R19, R18, R15 | S2 | Routes hug the minimum clearance, wide entries into small passives, vias under reference text and beside mounting holes | no pass exists after `lay`; vias are placed by `free_sites` (`pcb_route_auto.rs:290`) which tests the router's world only |

## How the code works today

`ViaBan` (`pcb_route_limits.rs:~90-110`) keeps vias off pads of other nets and out of connector courtyards; it knows nothing of silkscreen. `Rails` and `Parts` classify footprints (`ax/review/parts.rs`): the capacitor, resistor and similar two-pad parts. The review finding for tombstoning is in `ax/review/layout.rs:102`: "the {net} pour joins one pad of {n} two-pad SMD part solidly and not the other": it is about a zone's connection to the two pads, not about track widths. R1-S2b counts its findings before and after (`tombstone_new`). The scene's silkscreen text boxes come from `pcb/item_bbox.rs:58` `text_bbox(board, footprint, text)`. A via and a hole: `Pad` with `attribute == NPTH` (mounting holes) and `pad.drill`. The preferred-clearance quantity is spec 4.9 O4: `min(1.5 x min_clr, min_clr + 0.15 mm)`, which is the same as the margin capped in R1-S2b's `dfm_margin` (1.5 times the minimum).

## Work, in order

1. **Baseline and tests first.**
   - `a_via_on_a_reference_text_is_moved_off_it`: a hand-built board with a reference text box, a net's via inside it, free room 0.4 mm away. Expected: the via is at the nearest free place off the box (computed by hand), the net still connected, `via_on_silk == 0`. Kind "pins a bug" (R15). Mutation: skip the pass; fails.
   - `a_track_next_to_a_neighbour_at_the_minimum_is_pushed_to_the_preferred_gap_and_no_further`: two nets 0.20 mm apart in open space (min clearance 0.20 mm): after, 0.30 mm apart (`min(0.30, 0.35)`), the ends unchanged. Kind "checks logic no gate reaches" (hand-computed expectation from the spec's formula). Mutation: push by twice the amount; the pass undoes it or the gap is 0.40; fails.
   - `a_wide_entry_to_a_two_pad_part_is_narrowed_within_half_a_millimetre_of_the_pad`: a 0.8 mm track into a 0402 pad whose other pad has a 0.25 mm track: after, the entry is at most 1.2 x 0.25 mm = 0.30 mm within 0.5 mm of the pad (hand-computed). Kind "checks logic". Mutation: narrow the whole run; the wide part is gone; fails.
   - `the_router_never_places_a_via_inside_a_pad`: confirms R17 on the T1 boards: `via_in_pad == 0` after a run unless the board allows it. Kind "guards a contract". Mutation: remove the `ViaBan::on_pads` test; fails (this one is already true; the test documents it).
2. **Margin pass** (`margin.rs`). For each segment of a net that is not skipped (R1-S9a's rule for length-ruled nets and pair members), compute the gap to the nearest copper of another net (R1-S2b's `dfm_margin` geometry, a function of `geometry.rs`, shared; it is `xtask` code and the engine needs its own: write the engine's version in `core/pcb_route_dfm/margin.rs` from `geom::rtree` and `Seg` distance, and test the two against each other on the corpus with a property check). If the gap is under the preferred clearance and the margin on the opposite side of the segment is larger: shift the segment's chain perpendicular by `min(preferred - gap, (opposite gap - gap) / 2, 0.15 mm)`, keeping its ends (the end segments pivot at the ends: the neighbouring segments get new endpoints). Order: tightest segments first, ties by net code and position. Each shift goes through R1-S9a's runner (window check, undo, cancel). A shift may not push a segment toward a pad of the same net's other connection or off the board edge (the window check sees both); it may not enter a different zone's clearance. Report `dfm.margin: { tried, applied, undone, median_before, median_after }`.
3. **Small parts** (`small_parts.rs`). For each footprint of class `Capacitor`, `Resistor`, `Inductor` or other two-pad SMD part whose size code is 0201 to 0805 (by pad centre distance and pad size: the footprint name carries it for KiCad libraries: `C_0402_1005Metric` and others; use the geometry, not the name: pad centre distance at most 2.8 mm and each pad at most 1.4 mm): if both pads have a track of a different width on the same layer, and the wider one exceeds 1.2 times the narrower one within 0.5 mm of its pad, call `neck_down` (R1-S5b) on the wider with the narrower's width (not below the net's class minimum) and the cut at 0.5 mm. If the part's pads join a pour differently (the tombstone finding's condition), report it as `dfm.pour_asymmetry: [{ part, net }]` and do nothing (it is a zone setting, not copper the router laid). The thermal-relief rule of spec 4.4 2C (never block more than one spoke of a four-spoke relief) is a check: after the pass, `starved_thermal_new` (R1-S2b) must be 0; a track that causes it is moved by the margin pass or undone.
4. **Keepouts** (`keepouts.rs`).
   a. Build once per run `Keepouts { silk: Vec<Box2I> (reference and value text boxes of footprints on silkscreen layers, `text_bbox`, inflated by 0.1 mm), holes: Vec<(V2, i32)> (NPTH pad drills and mounting-hole pads, radius + 0.5 mm), bodies: Vec<Polygon> (connector courtyards, as `ViaBan` has them) }`. `Keepouts::via_extra(p) -> u32` is a field cost: 6 steps when `p` is in a silk box, 8 when inside a hole's keepout radius; it does not forbid (R15: soft). Add it to the layer-change cost at `pcb_route_field.rs:609` as `+ keepout_via(x, y)` beside `biased_via`. The via-site finder `free_sites` (`pcb_route_auto.rs:290`) also adds the cost to its ranking.
   b. The post pass: for each via of the run (new vias only; an existing via the user placed is never moved) inside a silk box or a hole keepout, try the grid of 0.1 mm sites within 0.5 mm in order of distance; take the first where the via's connected tracks can follow (the tracks of the via's net that end at it are re-ended; the window check passes). Else leave it and list it in `dfm.via_on_silk`.
5. **Metrics** (a small shared edit with R1-S2b, which lands first): `via_on_silk` (vias whose centre lies in a silk box of the board's footprints on the layer that is visible: F.SilkS box for a top via; both for a through via), `via_near_hole` (vias within 0.5 mm of an NPTH hole edge). Seed the ledger.
6. **Run** the T1 rows, `StickHub` partial, and `One-Air-Max` partial nets with the harness; print the new rows with the designer's values; check determinism; judge `--snap` images of `sonde` yourself for hugging and slashes.

## Proof

- The four tests of step 1 and their mutations.
- `the_margin_pass_in_the_engine_equals_the_scorers_margin_on_the_corpus`: the engine's gap function against R1-S2b's on 200 seeded segments of `sonde`: equal to 1 um. Kind "checks logic no gate reaches" (two independent implementations). Mutation: use centre distance instead of edge distance; fails.
- `a_margin_shift_that_would_touch_a_zone_of_another_net_is_undone`. Kind "guards a contract".
- Gate: Outcome rows, `drc_new == 0`, undone shares quoted per pass.

Neon reviews: the preferred clearance (adopts the spec's), the 1.2 ratio and 0.5 mm of the small-part rule, the keepout costs.

## Out of scope

- Teardrops and net ties are never changed or removed by these passes.
- Pour-join settings (the cause of the tombstone finding) and zone settings.
- Silkscreen editing (moving text): another track (C5, tidy silkscreen).
- Impedance-aware widths and via fences (stage C).

## Owner decisions

None.

## Dropped

Spec O5's "nudge vias off silkscreen refdes bounding boxes": kept, for new vias only; moving a via that the user placed is not the router's job.
