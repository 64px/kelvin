# R1-S2b The quality scorer: what a designer would see, counted

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: every metric is a definition, and the designer's own board is the calibration. |
| Reviewer | the orchestrator. Before the ruling: Neon (the definitions, the calibration step), then the orchestrator |
| Size | M, about 800 changed lines (xtask 560, engine visibility 20, tests 220) |
| Depends on | R1-S2a (the record `router_bench/record.rs`; this package appends `quality` to it) |
| Blocks | R1-S9a, R1-S9b (their rows), R1-gate, R1-S2d |
| Owns | new `xtask/src/router_bench/score.rs`, `xtask/src/router_bench/geometry.rs`; `xtask/checks/router-targets.tsv` (quality rows, appended) |
| Shares | `xtask/src/router_bench.rs` and `router_bench/record.rs` (R1-S2a: one call to `score::score(&board_before, &board_after)` and one appended field); `crates/engine/src/core/pcb_route_couple.rs` (make `share_of` and `pitch_at` readable by xtask: one `pub use` in `core/mod.rs`, see step 6) |

## Outcome

- Every row of the suite also reports: horizontal-or-vertical share of copper length, 45-degree share, layer split, acute junctions, vias inside pads, self-crossings, plane gap crossings, DFM margin, tombstoning findings, pair skew and coupled share, total length and via count against the designer's, worst and 95th-percentile detour.
- The same scorer runs on the designer's original board. A proxy that the designer's own copper fails is marked `not a gate` in the ledger. This is the answer to "keepability is measured by proxies only": the proxies are checked against what a human made, and the human check is R1-S2d.
- Closes: the measurement half of R11, R12, R15, R16, R17, R18, R19, R3, R7, R35.
- Rows that turn green: none. The rows are created with their "today" values (`pic_programmer` 61.7 % H/V, `sonde xilinx` 55.9 %, `StickHub` 40.3 %, evidence 3.3).
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| (evidence 3.3) | S2 | "Complete but not kept": a board with 0 DRC errors that a designer rejects had no measure | `docs/audit/2026-12-09/router-evidence.md` 3.3 (measured by a one-off script); no scorer in `xtask/` |

No router defect id. These are measurement definitions.

## How the code works today

The one-off numbers of evidence 3.3 came from parsing segment orientations of saved boards. Nothing in the repository computes them. `xtask/src/route_bench.rs` computes length (`track_length :196`), via count, `result_hash`, and for pairs `pair_skew :577`. The engine has the pieces for the rest: `Board.tracks` (`BoardTrack::Track`/`Via`, `pcb/track.rs`), `geom::seg::Seg`, `geom::rtree`, pad shapes (`Pad::hit_test`, `Pad::transform_shape_to_polygon`), the layout review (`ax/review/layout.rs`: solid-pour thermal relief and two-pad SMD tombstoning checks), and the router's own pair metrics (`pcb_route_couple.rs` `share_of`, `pitch_at`, used by `match_lengths`, `:314`).

## Work, in order

1. **Write the definitions in a header comment of the ledger** (`# ` lines of `router-targets.tsv`; the repository forbids comments in Rust but a TSV header is data) and implement exactly them. All lengths are in millimetres of copper on the reopened board; arcs count as their arc length in the total and in `other`, never in `hv`.
   - `hv_share`: length of straight segments with `dx == 0 || dy == 0` divided by total length. `diag45_share`: `|dx| == |dy|`. `other_share`: the rest, arcs included.
   - `bend_count`: per net and layer, the number of points where the direction of the net's copper changes, summed over the board; `segment_count`. Spec 10.1 (review round 1) demotes `hv_share >= 0.70` to a T1-only diagnostic and pairs it with `bend_count <= 1.25 x designer`, which a staircase router cannot satisfy by turning 45 degree moves into Manhattan steps.
   - `courtyard_diagonal_crossing_mm`: length of segments that are neither horizontal, vertical nor 45 degrees to the `x` axis of the footprint, or that cross a footprint courtyard (`Footprint::courtyard` polygon, any side) while the net has no pad on that footprint, divided by nothing: millimetres; target `<= 1.25 x designer` (spec 10.1). The definition is the weakest part of the spec's text ("diagonal slashes across DIP/QFN"): **Open for Neon**: whether a segment that crosses a courtyard of an unrelated part but at 45 degrees counts. Decision here: counts, because the review tag is `diagonal_slashes`; write the count with the rule that fired.
   - `layer_mm`: length per copper layer.
   - `acute_junctions`: a point where two or more segments of one net on one layer end, counted once per point, when the smaller angle between the directions leaving the point is below 89 degrees. Track to pad entry is not counted (the definition of an acute entry into a pad is open: **Open for Neon**, KiCad's "acid trap" DRU example `forum.kicad.info/t/35705` uses track-to-track).
   - `via_in_pad`: vias whose centre lies inside any SMD pad of any net (`Pad::hit_test(via.pos, 0, ..)`), unless the board's setting allows it (read it from the board's design settings; report the count and the setting).
   - `self_crossings`: pairs of segments of one net on one layer that properly intersect (not only touch at an end). Written independently of R1-S1b's helper (a plain segment-intersection function in `geometry.rs`); R1-S1b's test and this scorer then check each other.
   - `non_through_vias`: vias whose type is not `Through`.
   - `plane_gap_crossings`: for each signal segment on a layer with an adjacent copper layer in the stack that holds filled zone copper, sample the segment every 0.25 mm; a sample counts when the point is over no filled copper of any zone on the adjacent layer, or over a zone of another net than the previous sample. Count crossing events, not samples. Report the total and, once R1-S4a gives roles, per role (`--roles`). Reason: this is the proxy for "a clock crosses a split"; it needs no intent.
   - `dfm_margin_median`, `dfm_margin_p10`: for each segment the gap to the nearest copper of another net (tracks, vias, pads; zone outlines excluded), divided by the board minimum clearance, capped at 3.0. Report the median and the 10th percentile over all segments. Decision: capped, over all segments. **Open for Neon:** the spec says "median over non-congested segments"; "non-congested" is not defined; the cap keeps open space from dominating and the p10 shows the hugging. Neon sets the pass metric.
   - `tombstone`: the count of tombstoning findings of `ax::review::layout` on the reopened engine, and the same on the designer board; the verdict uses the difference. Find the finding's code name in `ax/review/layout.rs`.
   - `length_ratio`, `via_ratio`: total length and via count against the designer's; `detour_worst`, `detour_p95`: per net on completed nets, `length / designer length`.
   - `pairs[]`: for each pair of nets by `match_dp_suffix` (`pcb/drc/dp_suffix.rs`): `skew_mm = |len(P) - len(N)|` plus the pad-to-die difference (`pad_to_die_length`), `coupled_share` by the router's own definition (step 6) so that the number is comparable to the audit's 0.59 and 0.46.
   - `drc_new`: the sum of `after - before` per code over the KiCad DRC counts (from R1-S2a), `starved_thermal_new`, `isolated_copper_new` separately.

2. **Calibrate on the designer.** `score(&board)` runs on the designer's original and on the routed result in the same call; the output line holds `designer: {..}` and `result: {..}`. For every metric that has a ledger target, the ledger column `designer` holds the designer's value on each board. Rule: a proxy whose target the designer's own board fails on a corpus board in the target's scope is `calibrated: false` and is reported but does not fail the check on that board. Example: `StickHub` designer `hv_share` is 50.1 %, so `hv_share >= 0.70` is not a gate there (the spec does not set it there either). The calibration table is written into the commit message.

3. **Geometry helper.** `geometry.rs`: segment-segment angle and properly-intersects; nearest distance from a segment to a set of items with `geom::rtree` (`RTree` over item bounding boxes with the board's clearance as the query radius, the pattern of `pcb_route_verify.rs`' `track_bbox` use). Trap: a `StickHub` has 1,100 segments and `One-Air-Max` 1,600 tracks; an all-pairs distance is fine for 2L but use the tree for 4L and up (`vme-wren` 25,000 segments). Measure the scorer's time on `vme-wren` and keep it under 5 s.

4. **Wire into the output.** `router_bench.rs` calls `score` once on the designer board (opened before the strip) and once on the reopened result, and adds `quality: { designer, result }` to the line. `summary.tsv` gets one row per ledger metric.

5. **Ledger rows.** Append the quality rows with the spec's targets (R12: `hv_share >= 0.70` on `pic_programmer` and `sonde xilinx`; R16: `acute_junctions == 0`; R17: `via_in_pad == 0`; R11: `via_ratio <= 1.25` on 4L and up and on 2L boards `<= 1.25`, spec section 3.2 gives `<= 4`, `<= 10`, `<= 35`, `<= 105` vias for the 2L rows; R19: `dfm_margin_median >= 1.35`; R18: `tombstone_new == 0`; R35: `self_crossings == 0`; R7 and the `StickHub` row: `skew_mm <= 0.15`, `coupled_share >= 0.80` for all eight USB pairs), each with its stage columns: stage A `n/a` except `self_crossings == 0` (R1-S1b) and `non_through_vias == 0`; stage B the T1 rows (`ecc83`, `sonde xilinx`, `pic_programmer`: `hv_share` as a diagnostic with `bend_count <= 1.25 x designer` and `courtyard_diagonal_crossing_mm <= 1.25 x designer`, spec 10.1) and the 2L synthetic rows; dense 2L, 4L and larger rows (`StickHub` pair rows, `onair`, `cm5`, `royalblue`, `vme`) go to the ledger column `stage_c` (the later version, spec 10.3). The seeding is mechanical (Ember can do it from the spec table once the metric names exist).

6. **Pair metrics from the engine's own definition.** In `core/mod.rs` add `pub use pcb_route_couple::{share_of, pitch_at};` (make the two `pub` in `pcb_route_couple.rs`; they are `pub(super)` or private today: check). `dead-pub` requires a user: xtask is the user, and it must be named in the `dead-pub` run (`cargo xtask dead-pub`); run it. If `share_of` needs a `PnsNode` or the router tool, copy only the geometric core (distance of P's segments to N's segments within `3 / 2 * pitch`) into `geometry.rs` and say so; do not open a router tool in the scorer.

## Proof

- **Counts by hand**, kind "checks logic no gate reaches" (hand-computed expectations): `a_hand_drawn_board_scores_to_the_numbers_worked_out_on_paper`: a board of five segments: two horizontal (10 mm and 5 mm), one vertical (5 mm), one 45-degree (`7.0711 mm`), one with `dx=3, dy=1` (`3.1623 mm`); two of them meet at a point at 45 degrees; a via inside an SMD pad; two same-net segments that cross in an X. Expected: `hv_share = 20 / 30.2334`, `diag45_share = 7.0711 / 30.2334`, `other_share = 3.1623 / 30.2334`, `acute_junctions = 1`, `via_in_pad = 1`, `self_crossings = 1`. The expectations are written as numbers in the test, not computed from the function. Mutation: count `dx == 0 && dy == 0` for `hv`; fails.
- **Designer calibration**, kind "guards a contract" (the harness must not set a gate its own reference fails): `a_target_that_the_designer_fails_is_not_a_gate`: a ledger with `hv_share >= 0.70` and a designer value of 0.50 for the board; the check reports `calibrated: false` and does not fail. Mutation: ignore `calibrated`; fails.
- **Gate**: run the scorer on the designer originals and on today's whole-board results of `pic_programmer`, `sonde xilinx`, `StickHub`. Expected from evidence 3.3: designer `hv_share` 73.5 %, 75.4 %, 50.1 %; today's results 61.7 %, 55.9 %, 40.3 % (tolerance one point; the audit counted segments, so arcs in `StickHub` (180) sit in `other` here: say if the 50.1 % moves). `via_ratio` 0 / 3 and 1 / 3 and 28 / 87 style numbers. If a figure differs by more than the tolerance, find out why before moving on and put the reason in the commit.
- **Time**: the scorer on `vme-wren` under 5 s; quote it.

Neon reviews: every definition in step 1 against what a senior engineer would count; the cap in `dfm_margin`; the plane crossing proxy; whether `acute_junctions` must include track-to-pad entries.

## Out of scope

- The router's own `pairs` output and its numbers: unchanged; this scorer recomputes from the file.
- Role-aware metrics: R1-S4a adds `--roles` using the intent.
- The human review of keepability: R1-S2d.
- Fixing any figure: R1-S9a, R1-S9b, R1-S8a.

## Owner decisions

None.

## Dropped

None.
