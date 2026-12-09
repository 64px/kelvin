# A9b Intent verbs, only where traces show the chain: `decouple` and `place group`

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: choosing which verbs to build from traces, and proving them on boards that are not the benchmark's, is judgement; a verb built to a benchmark is a leak. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 900 changed lines (about 450 code, 450 tests and fixtures) |
| Depends on | A1a (the `design` runs and their traces), A9a (the decoupling finding that the verb fixes), A3d (`measure`), A7b (`changes`), A3f (`left_undone`) |
| Blocks | none |
| Owns | `crates/engine/src/core/pcb_decouple.rs` (new), `crates/engine/src/core/pcb_place_group.rs` (new), `crates/engine/src/core/commands.rs` (two registrations), `crates/engine/src/ax/recipes.tsv` (two rows) |
| Shares | `commands.rs` with every package that adds a command; `pcb_autoplace.rs` (read only: the placement pass that `place group` calls) |

## Efficiency ruling of 2026-12-09: decide from the transcripts that exist

`EXECUTION.md` section 5: whether the chain this package serves shows in real traces is decided from the 163 transcripts of 2026-12-08 in `~/kelvin-build/audit/bench-runs/` (and `AG0-agent-coverage.md` section 4b, which tallies them). No new agent run is made for that question. If those transcripts do not show the chain, this package waits for the one benchmark campaign at the end.

## Outcome

- **Step 0 decides.** The executor reads the traces of the A1a `design` runs (at least 6) and counts, for each of the candidate verbs, how many calls the chain takes today. A verb is built only if the chain appears in at least 4 of 6 traces and takes at least 5 calls. If not, this package ships nothing and says so in the progress file; that outcome is allowed and is not a failure.
- `board.decouple {ic: "U3", caps?: [...]}`: for each power pin of the part, moves the capacitor that belongs to it (the one on the same rail within reach, found by the same rule as the review's decoupling check) to the pin's side within the review's reach (`DECOUPLING_REACH_MM`, 6.35 mm) with its ground pad toward the ground via or plane, without overlapping, and says what moved and what it could not place.
- `board.place_group {around: "U3", parts: [...], ring: "near"}`: places a list of parts around a part by the net connections, using the existing placement pass (`board.autoplace_selected`) on the group, with the anchor fixed. It does not touch other parts.
- Both are one undo step, preview before apply, and say `left_undone` for a part that did not fit.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-18 | S2 | the review finds a decoupling capacitor that sits too far from its pin; no verb moves it, and no verb places a group around a part | `crates/engine/src/ax/review/mod.rs:24` `DECOUPLING_REACH_MM`; `crates/engine/src/core/pcb_autoplace.rs`; `board.place_footprint {near}` (`pcb_create.rs:137`, `pcb_place_near`) |

## How the code works today

- `board.autoplace_selected` and the autoplacer exist (`core/pcb_autoplace.rs`, `ar_autoplacer`), `board.place_footprint {near}` places one new part near a target (`pcb_place_near::target`), `item.move` moves, and the review's decoupling check finds a capacitor "from that rail to ground within 6.35 mm in a straight line" (`review/mod.rs:34`, `layout.rs` and `power.rs` hold the code). So the pieces exist: the rule that finds the pair, a mover, a placer.
- The friction list names the chain (`FRIC-32` decouple an IC, `FRIC-15` and `51` place by the schematic); C0 names what the convenience cut does with them. `ax-research.md` F5 says a verb comes from real traces, not from the benchmark's own tasks. Benchmark task 1 is a decoupling capacitor, so a decoupling verb that is proven only on that board proves nothing (AG0 section 4b).
- Length-matching is the router's (`R1-S4a`), not this package.

## Work, in order

1. **Step 0, the decision.** From the traces of A1a `design` runs (`runs/.../*.jsonl`, the same files as AG0 4b), list the call chains for "put the decoupling capacitors next to the IC" and "place the parts of one block". Write the counts in the progress file. If the threshold is not met, stop: write nothing else, mark the package done with "no verb: chain is not in the traces".
2. **`board.decouple`.** Reuse the review's pairing function (extract it from `review/layout.rs` into a shared function in `core`, no copy; the `dup-fn` gate checks). For each pair, compute a position within reach on the pin's side and off the courtyard of other parts, using the placement helper that `pcb_place_near` uses; set the rotation so that the ground pad faces the nearest ground connection (via or pour). Apply as one commit. Reply: `{moved: [{ref, from, to, distance_mm}], not_placed: [{ref, why}], left_undone}`.
3. **`board.place_group`.** Select the listed parts, fix the anchor, run the autoplace pass on the group only (its existing arguments `allow_rejustify`, `align_to_grid`), return positions. If `board.autoplace_selected` cannot fix an anchor, say so and place with `place_footprint {near}` in the order of connection count; the executor reads the file first.
4. **Proof boards.** Two boards that are not task 1's: one from `D:/kelvin/ref/kicad/demos` with a microcontroller and 4 or more decoupling capacitors, and a synthetic one made by the A1a `design` generator with a seed. The rule-2 grep (AG0 section 7) must find no benchmark part in the verbs' text, the recipe rows or the tests.
5. **Recipes.** Two rows in `recipes.tsv`. The search signature carries the arguments. No text in `INSTRUCTIONS`.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-18 | a review finding "C5 is 9.1 mm from U3.14" and 6 to 10 calls to fix a board's worth | `board.decouple` fixes the board in one call; the review's decoupling findings go to zero on the proof boards |

- `decouple_brings_every_capacitor_within_reach_and_overlaps_nothing` (property over 10 seeded boards: after the call, each pair is within `DECOUPLING_REACH_MM` or listed in `not_placed`, and DRC courtyard errors do not increase; checks logic against the review's own independent measure). Break: use 9 mm as the reach.
- `place_group_moves_only_the_named_parts` (guards the contract of scope). Break: autoplace every part.
- `the_verbs_are_one_undo_step_and_preview_changes_nothing`. Break: apply the preview.
- A picture before and after for the synthetic board, judged by eye and listed.

## Out of scope

Length-match (router track). Teardrops, ground fences, test points (exist as commands or are C0's). Decoupling by value or by the datasheet's advice (a datasheet read is A6d).

## Owner decisions

None. Step 0 can end the package: that is a decision rule, not a question.

## Dropped

A `layout from the schematic` verb: C0 rows FRIC-15 and 51 stay with C0. Not verified: that the review's pairing code can be lifted out without changing its output (the review tests pin it).
