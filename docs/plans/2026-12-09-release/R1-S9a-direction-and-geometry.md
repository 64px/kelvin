# R1-S9a Tracks run straight where they can: layer direction, no diagonal slashes, no acid traps, no redundant vias

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: geometry edits that must keep the board legal. |
| Reviewer | the orchestrator. Before the ruling: Neon (the direction experiment, the straightening rule, the acute-corner rule), then the orchestrator |
| Size | L, about 1,500 changed lines (engine 800, tests 700) |
| Depends on | R1-S2b (the metrics are the oracle), R1-S3c (every edit is checked), R1-S5a (plane cost sits in the same step cost), R1-S1a (`canonical` ids), R0b (`Job`, cancel) |
| Blocks | R1-S9b (same file, same pass runner), the stage B sign-off |
| Owns | new `crates/engine/src/core/pcb_route_dfm.rs` (the pass runner), new `crates/engine/src/core/pcb_route_dfm/` (`straighten.rs`, `acute.rs`, `vias.rs`), `core/pcb_route_field.rs` (one function: `direction_cost`) |
| Shares | `pcb_route_field.rs` step cost with R1-S1c and R1-S5a (one function each); `pcb_route_auto.rs` (one call after the verify loop) with R1-S9b |

## Outcome

- The field search prefers the layer's direction (one layer mostly horizontal, the next mostly vertical) at a small cost, so that fewer gratuitous diagonals and staircase detours are laid in the first place (R12).
- After the route is verified, a pass straightens it: a long 45 degree slash across a part becomes horizontal and vertical runs with short miters, an acute corner becomes a right-angle or a 135 degree joint, and a pair of vias with a short run between them on one net is removed when the run can go to the other layer. Every edit is a local one that is checked and undone if it breaks anything.
- Nets with a length or skew requirement and pair members are not touched by the shape passes (they would change the lengths that were closed).
- Closes: R12, R16, R11 (the via part), R33 for these passes.
- Rows that turn green (R1-S2b names, spec S9 row): `acute_junctions == 0` on `pic_programmer`, `sonde`, `ecc83`; `bend_count <= 1.25 x designer` and `courtyard_diagonal_crossing_mm <= 1.25 x designer` (spec 10.1) on the same; `via_in_pad == 0`; `via_ratio <= 1.25`; `drc_new == 0`; no net with a changed length that had a length rule; `hv_share` reported as a diagnostic (spec 10.1 demotes it).
- Risk experiment: the direction experiment of step 2.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R12, R16, R11 | S2 | Diagonal slashes across footprints, acute corners, redundant via pairs; today's `pic_programmer` 61.7 % H/V against the designer's 73.5 % | `core/pcb_route_field.rs` step cost has no direction term; no post pass exists after `lay` |

## How the code works today

The field search moves on a 50 um grid in eight directions with a cost per step: `next_cost = cost + (STEP or DIAGONAL) + turn + tight(next.slack) + biased(layer, nx, ny)` at `pcb_route_field.rs:584`, and for a layer change `cost + via_cost + tight(via_slack) + tight(next.slack) + biased(other, x, y) + biased_via(x, y)` at `:609` (`Bias` there is the pair-coupling bias, `:68`, not a direction preference); the path is turned into a route by `route_on` / `follow`, and KiCad's `LinePlacer` shoves, walks and optimises it with the default effort `Medium` (`RoutingSettings::optimizer_effort`, `pns_routing_settings.rs:29`; the `Optimizer` flags are `SMART_PADS 0x02` and `MERGE_OBTUSE 0x04`, `pns_optimizer.rs:23`, set where the placer and the shover build their optimizer). After `lay`, `breaches` verifies, `close_lengths` and `match_lengths` tune. No pass looks at the result as a whole. R1-S2b measures it.

## Work, in order

1. **The oracle first.** The metrics of R1-S2b exist (`hv_share`, `bend_count`, `courtyard_diagonal_crossing_mm`, `acute_junctions`, `via_in_pad`, `via_ratio`) and the ledger rows are seeded. Run them on the output of the unchanged router for `pic_programmer`, `sonde`, `ecc83` and the designer boards and write the table into the commit. Each test below fails on this baseline.
2. **Direction experiment** (a risk experiment, runs before any code is kept). Add `direction_cost(layer, step) -> u32` to the step cost at `:584`, next to `turn` (read how `turn` is computed first: it already penalises changes of direction, so the sweep includes `turn` values too): horizontal steps on layer index `i` even and vertical on odd are free; the other axis costs `factor - 1` times the base step; diagonal steps cost the base. Preferred direction by layer: the first signal layer horizontal, alternating by stack position (KiCad convention), or taken from the board's aspect ratio when it is more than 1.5 (the long axis horizontal on the top layer): **Open for Neon** which. Sweep `factor` over 1.0, 1.15, 1.3, 1.5 (a harness flag `--direction-factor`), on `pic_programmer`, `sonde`, `ecc83`, `StickHub` partial: record `hv_share`, `bend_count`, `via_ratio`, `completion`, `seconds`. Pick the smallest factor with no completion loss and the best `bend_count`; if no factor improves `bend_count` by 10 % without a completion loss, set `factor = 1.0` (no change) and the shape passes carry the load. **The decision and the table go to Neon.** The ledger rows use the chosen factor.
3. **Pass runner** (`pcb_route_dfm.rs`): `run(plan, base, inputs, log, fills, job) -> Vec<Entry>` runs after the verify loop and before `close_lengths`, per net in canonical order (net code, then the order of the net's tracks in file order), per pass in the order straighten, acute, via. Each edit:
   a. builds the replacement `BoardChange`s (remove old, add new, new ids from `canonical`),
   b. checks it with R1-S3c's `check_window` over the box of the edit plus the halo; a violation of any code that the edit did not have before (compare by `(code, items)`) undoes it,
   c. checks the zones: an edit that crosses a zone of another net on any layer where a zone has fill, or lies in a zone's keepout, is refused without a refill (the zone's fill does not change by moving copper that was already clear, within the zone's clearance; an edit that moves copper toward a zone of another net is checked by the window check's clearance);
   d. polls `job.cancelled()` between edits and after each net.
   The runner keeps a log of undone edits with the reason (`dfm.undone: [{ net, pass, why }]` in the report) and counts per pass: tried, applied, undone. Nets with a length or skew requirement (R1-S4a's `Spec` rule, pair members, `tuned` entries) are skipped: `dfm.skipped_length: n`.
4. **Straighten** (`straighten.rs`). For each chain of connected tracks of one net on one layer between two fixed ends (a pad, a via, or a branch point), compute the chain's polyline and try candidates in this order: (1) H then V with a miter of 1.5 mm at the corner, (2) V then H, (3) H, V, H with the middle at the middle of the span (for slashes longer than 5 mm), (4) the original. Accept the first candidate that the window check passes and that has `length <= 1.05 x original` and `bends <= original bends + 1`, and strictly reduces `diagonal_crossing_mm` (the courtyard measure of R1-S2b) or `bend_count`. A candidate may not cross a pad of another net (the window check finds it), and may not move an end. Miter size is `min(1.5 mm, half the shorter run)`. The pass only changes a chain when it improves one of the two measures: it never touches a chain that is already clean.
5. **Acute corners** (`acute.rs`). A junction of two segments of one net on one layer with the smaller angle under 89 degrees (R1-S2b's definition): replace the corner by two segments with a 135 degree joint (insert a point at `min(0.5 mm, half of each leg)` along each leg, join them). A track-to-pad entry at an angle under 89 degrees to the pad's long axis: re-enter along the axis, centred, if the window check passes. A T junction (three segments) gets the same rule per pair. **Open for Neon**: the pad-entry rule for circular and custom pads (R1-S2b's open question on the definition of an acute entry): recommendation: only rectangular and oval pads in this release; others are measured, not edited.
6. **Redundant vias** (`vias.rs`). For two vias of one net with a run of at most 10 mm of track on one layer between them (found by walking the net's copper), try moving the run to the layer the vias both reach (the other end of the vias' span) by re-laying it with `route_on` on that layer in a window around the run (the field, in a region of the box of the run inflated by 3 mm, with the plane cost and direction cost of the normal run); accept if it completes with the window check passing and the plane gap crossing count (R1-S5a `PlaneMap`) not increased, and both vias are removed (the original track on the other side is joined). Vias that carry a pair, a drop (R1-S5a) or a multi-via array (R1-S5b) are never removed.
7. **Seeds**: seed the ledger rows (Ember: mechanical, from the Outcome list).
8. **Run** the T1 rows and `StickHub` partial and the harness's determinism check (two runs, equal bytes). Judge `--snap` images of `pic_programmer` and `sonde` yourself; put them in the report with the judgement against the review taxonomy of spec 10.1 (`diagonal_slashes`, `acid_trap_or_pad_entry`, `weird_detour`): the blind pack of R1-S2d is the later check.

## Proof

- **Straighten**, kind "checks logic no gate reaches" (hand-built board, expectation by construction): `a_diagonal_across_a_courtyard_becomes_hv_with_miters_and_stays_clear`: a net from (0,0) to (10,6) mm laid as one 45 degree run plus an H run across a part's courtyard; expected: the new polyline of the candidate (1), computed by hand, same ends, length within 5 %. Mutation: skip the window check; with a keepout placed under the new path, the test (which has one) fails by reporting a violation.
- **Undo**, kind "guards a contract": `an_edit_that_breaks_a_clearance_is_undone_and_the_report_says_why`: a candidate that would pass within clearance of another net's via: the board is byte-identical to before and `dfm.undone` has the entry. Mutation: accept without check; the board changes and the DRC finds the violation; fails.
- **Acute**, kind "pins a bug" (R16, today's acid traps): `an_acute_corner_between_two_tracks_of_one_net_gets_a_135_degree_joint`. Mutation: change the threshold to 80 degrees; a 85 degree corner stays and the test fails.
- **Via pair**, kind "checks logic no gate reaches": `a_via_pair_with_a_short_run_between_them_is_removed_when_the_other_layer_is_free_and_kept_when_a_pair_uses_it`.
- **No length change**, kind "guards a contract": `a_net_with_a_length_rule_is_not_touched_by_the_shape_passes`: the net's track bytes are equal before and after. Mutation: drop the skip; fails.
- **Gate**: the Outcome rows on the T1 boards and the corpus no-regression rows, `drc_new == 0`, determinism, `dfm` counters in the report (tried, applied, undone) quoted per board. The undone share is reported; if it is above 30 % of tried on a board, say which pass.

Neon reviews: the direction table, the candidates of step 4, the pad-entry rule, whether `1.05 x` length and `+1` bend are the right gates.

## Out of scope

- The DFM margin push, anti-tombstoning, silkscreen and hole avoidance: R1-S9b.
- Any-angle or arc routing: not in the release.
- Straightening of pair members and of nets with length rules: stage C (the coupled pair engine).
- A global direction assignment per net (layer assignment): stage C (the global router).

## Owner decisions

None.

## Dropped

Spec pass O1's use of "KiCad's `Optimizer` with `MERGE_OBTUSE` and `SMART_PADS`" as a separate pass: the optimizer already runs inside the interactive placer (`pns_line_placer/route.rs:448` sets `SMART_PADS`, with `MERGE_SEGMENTS` and `FANOUT_CLEANUP`) and inside the shover (`pns_shove/mod.rs:379-391`, `MERGE_OBTUSE` by effort level), so a second run over lines that already ran it would repeat work. If the experiment of step 2 and the baseline of step 1 show a missing effect, raise the `optimizer_effort` of `RoutingSettings::command_settings` (`router_tool.rs:314`) and measure the time. I did not run it, so whether the effect is already there is not verified.
