# R1-X1 Three experiments before the corridor router is built

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured); its decisions serve stage B (steps 4b, 4c) and the later stage C (step 2, 3) |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it writes small counters, runs the harness, and reports a decision with numbers. |
| Reviewer | the orchestrator. Before the ruling: Neon (reads the numbers and makes the go or no-go), then the orchestrator |
| Size | S, about 350 changed lines (instrumentation 200, the report 150 lines of prose and tables) |
| Depends on | R1-S1b, R1-S1c, R1-S1d, R1-S3a, R1-S3b, R1-S2a (all of stage A before it) |
| Blocks | R1-S5a and R1-S10b (they start from its refill and nudge numbers); later version: R1-S6a, R1-S7a, R1-S7b, R1-S8a |
| Owns | counters in `core/pcb_route_connect.rs` (`FieldStats`), `core/pcb_route_field.rs` (`Work`), `docs/progress/router-risk-experiments.md` (new) |
| Shares | `FieldStats`/`Work` with R1-S3a (after it). |

## Outcome

- A written decision on each of three questions, with the numbers behind it, in `docs/progress/router-risk-experiments.md`:
  1. **Risk 1 (spec section 8): does the interactive placer accept what the field search finds?** The acceptance rate of field paths handed to `LinePlacer` and `DiffPairPlacer` on `StickHub` (eight USB pairs), `vme-wren` Byte0, `CM5_MINIMA_3`, `One-Air-Max`. If it is 90 % or more, R1-S7a keeps the PNS lay as the legaliser. If not, R1-S7a takes the alternative of the spec (emit exact waypoints and use `Shove` and `Optimizer`).
  2. **Legalisation cost at scale (the orchestrator's challenge 5): what share of a run is `follow`?** Lay time per connection (median, p95, max), its share of wall time, and the projected cost on a board of 3,000 connections.
  3. **Interactive baseline (challenge 6): time to first copper, and the cost of a refill on a pour-heavy board.** Time from the call to the first kept connection; zone refill time for one zone and for the zones near one footprint on `One-Air-Max` (37 pours) and `RoyalBlue54L-Feather` (269 pours).
- Closes: nothing alone. Retires risk 1; produces the numbers that R1-S5a (risk 3) and R1-S10b use as their "before".
- Rows that turn green: none. It adds the rows `lay_share`, `lay_accept` to the ledger as measured-only.
- Risk experiment carried: Risk 1, in full; the baselines of Risks 3 and the challenges 5 and 6.

## Findings covered

None. Experiments. The spec places risk 1 "at the end of S1/S3, before S7" (section 8, risk 1); this is it.

## How the code works today

`FieldStats` (`pcb_route_connect.rs:80`) already counts `searched`, `found`, `laid`, `vias`, `tight`, `lay_ns`; `Work` (`pcb_route_field.rs`) counts expanded cells, tiles, obstacles, stamped cells, `stamp_ns`, `search_ns`. `found` is incremented once a search returns a path (`stats.found += 1`, `route_on`), `laid` once the placer laid it (`stats.laid += 1` after `worlds.keep`). Each connection tries up to three placements per found path (`for points in [&found.points[first..kept], &found.points[first..], &found.points[..]]`, `route_on`), and up to four pinch rounds and one strict round of re-searching (`PINCH_ROUNDS`). So `laid / found` is a poor acceptance rate: it counts a connection that needed the third trim as success, and a connection whose search never ended in a path as nothing.

## Work, in order

1. **Counters (the only code).** In `FieldStats` add, per connection: `lay_tries` (placements attempted), `lay_first_try` (accepted by the first trim), `lay_rounds` (pinch and strict rounds before a lay was accepted), and `lay_ns` per connection into a small vector `lay_per_connection: Vec<u64>` (nanoseconds; reuse the `times` collection of `lay`, `pcb_route_auto.rs:562`). Add them to `FieldStats::json` under `lay`: `{ "found": n, "accepted_first_try": n, "accepted": n, "rejected_after_all_trims": n, "rounds": n, "per_connection_ms": { "median", "p95", "max" } }`. Four counters and one vector; no behaviour change (`result_hash` unchanged: check it).

2. **Experiment 1: acceptance.** Run the S2a rows `StickHub` whole `pairs: true`, `vme-wren` Byte0 (after R1-S1c), `CM5_MINIMA_3` whole, `One-Air-Max` whole (stop at 120 s with `Finish` if it does not end: R0b), each three times, release, quiet machine. Define: `acceptance = accepted_first_try / found` (the placer took the field's path as it was) and `acceptance_any = accepted / found`. Report both per board, and for `StickHub` per pair (`DiffPairPlacer`: `field_leg`, `pcb_route_connect.rs:297`, count its acceptance separately: `pair_found`, `pair_accepted`). **Decision rule from the spec:** `acceptance >= 0.90` on `StickHub` pairs and `vme-wren` Byte0 means the PNS lay stays. Below it, write the failure reasons that dominate (`reasons` strings in `route_on`: "the router moved a via to a place that takes none", the head failure text) so that R1-S7a's alternative knows what to fix. Also test a cheaper variant of the alternative by hand on `StickHub`: lay with `snap_to_pads` and `snap_to_tracks` on and `Walkaround` replaced by `Shove` for the first trim; report the acceptance of that variant (it is one `set_mode` call).

3. **Experiment 2: legalisation cost.** (Spec review round 1, 10.5: the 168 to 201 ms per connection on `jetson` and `vme-wren` is D13, the world rebuild per commit on a board with a `.kicad_dru` rule, fixed in R1-S1d. This experiment runs after it: report `lay_ms` per connection on `vme-wren` and `jetson` with and without the fix (`KELVIN_ROUTER_REBUILD=1` of R1-S1d forces the rebuild), so that the remaining cost of `LinePlacer` itself, which the spec puts at 5 to 15 ms per connection, is what the 25 % rule below judges.) From the same runs: `lay_ns` total and per connection, as a share of `elapsed` and of `search_ns + stamp_ns`. Project: `lay_median_ms x connections_of_the_row` for each board and for a 3,000-connection board (the order of a full `jetson-agx-thor` run: 19,835 segments, so about 3,000 nets of two pads; the figure is an estimate, say so). **Decision rule (proposed; Neon sets it):** if `lay_ns` is above 25 % of wall time after R1-S3a, R1-S7a must not send every straight corridor path through the placer. The options for it: commit a path whose segments are already on the clearance field's free cells after the local check of R1-S3c (no placer), batch the legalisation of independent connections, or (stage D, after the cut) legalise regions in parallel. Report which of the three the numbers support.

4. **Experiment 3: baselines for interactive feel.**
   a. `first_copper_s`: wall time from the `board.autoroute` call to the first kept connection (the first checkpoint of R1-S3b when it is in, otherwise the first `log.push`): the 11 rows of S2a's T1 to T4.
   b. Refill latency: on `One-Air-Max` and `RoyalBlue54L-Feather`, call `fill_board_zones_subset(&mut board, file, &[one zone])` (`pcb/zone_fill`, used by `pours_of`) for 20 zones chosen by a seed, and for the set of zones within 5 mm of one footprint (the footprint with the most pads, and a mid-size one). Report median, p95, max in ms. Risk 3's retiring test (spec, during S5) is "incremental refill of only the touched zones takes under 50 ms per checkpoint"; this gives the number it starts from. Put the tool (a 60-line `xtask` subcommand `route-refill-probe`, kept) in `xtask/src/router_bench/` as a function and call it from the harness with `--probe refill`.
   c. Nudge baseline: strip the tracks and vias of the nets of one footprint (the 3 footprints above) on `pic_programmer` and `StickHub` and route them with `board.autoroute { nets: [...] }`; report time and completion. This is what a "repair after a nudge" costs today (the spec's target is 3 s).

5. **Write `docs/progress/router-risk-experiments.md`**: for each experiment the command lines, the machine, the table, the decision and who made it (Neon). A page, not a report. Plain prose.

## Proof

- Instrumentation only. Test, kind "checks logic no gate reaches": `the_lay_counters_add_up`: on the synthetic pair of `route_command_tests.rs:311` run `board.autoroute { pairs: true }` and assert `accepted_first_try <= accepted <= found` and `accepted + rejected_after_all_trims == found`. Mutation: count a first-try acceptance twice; fails.
- Gate: `result_hash` equal on the small and medium bench sets before and after the counters (counters change nothing).
- Evidence: the tables of the report. The decision lines are quoted in R1-gate's stage-C entry condition.

Neon reviews: the decision rules (90 %, 25 %), the variant of experiment 2, and whether the numbers justify the spec's alternative. This review is the reason the package exists; its output is Neon's written go or no-go in the report.

## Out of scope

- Building any alternative legaliser: R1-S7a, only if the report says so.
- Making the lay faster: R1-S7a, only if the report says so.
- Capacity estimation (Risk 2): R1-S6a.
- Incremental zone refill (Risk 3): R1-S5a.

## Owner decisions

None.

## Dropped

None.
