# R1-S3c A check of one window of the board, fast and equal to the full check inside that window

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B enabler (steps 9 and 10 use it); written to the depth of stage A because it is first in the dependency order |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-2 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: the equality against the full check is the whole point, and a wrong window silently hides a violation. |
| Reviewer | the orchestrator. Before the ruling: Neon (the window rule and the cases where a window cannot decide), then the orchestrator |
| Size | M, about 800 changed lines (engine 350, tests 450) |
| Depends on | R1-S3b (`violations` with ids, the checkpoint), R1-S2a (the window rows) |
| Blocks | R1-S9a, R1-S9b (each optimizer move is checked here), R1-S10b (repair after a nudge), R1-S5a (refill of one zone and its check) |
| Owns | new `crates/engine/src/core/pcb_route_window.rs`; `crates/engine/src/core/pcb_route_verify.rs` (`violations` takes an optional `Window`) |
| Shares | `pcb_route_verify.rs` with R1-S3b (first) and R1-S1a (first) |

## Outcome

- `check_window(board, window) -> Vec<Violation>` returns the DRC violations that lie inside a rectangle of the board and are the same ones the full check would report inside it. A move of one track or one footprint is judged by that call in tens of milliseconds, not by a whole-board DRC (1.4 s on `vme-wren`, 53 to 146 ms for the app's local check on the smaller boards, spec 10.6).
- The window says when it cannot decide (a rule that reads the whole board: a net-length rule, a connectivity rule, a copper-fraction check) and then the caller uses the full check. It never answers "clean" when the full check would not.
- Closes: the enabler for R19, R22, R33 (every optimizer and repair edit is checked), part of spec 4.9 "every move locally DRC-checked".
- Rows that turn green: `window.equal_full` (a property row: for 50 random windows on each of `pic_programmer`, `sonde`, `StickHub`, `One-Air-Max`: windowed set equals full set inside, 100 %); `window.ms_p95 <= 100` on `One-Air-Max` for a 10 mm window. No router row changes.
- Risk experiment: none.

## Findings covered

None of the audit findings; this is step "local DRC" of spec 4.9 item 2 and 10.6. D9 (R1-S3b) already localises by item ids; this package answers a different question (what is wrong in this area) for moves that have no id yet.

## How the code works today

`ax().check(&CheckArgs { area | near | parts, .. })` (`ax/check.rs:44`, `facade::drc_local` `plugins/src/facade.rs:97`) builds a `Region` (`ax/region.rs`) and runs the whole scene, then keeps the findings that the region keeps (`ax/check.rs:392-394`, `scene.global.iter().chain(&scene.local).filter(|f| region.keeps(f.position, &f.uuids))`). So the app's "local" check costs a full check plus a filter; the numbers of spec 10.6 (36 to 1,386 ms) are that cost, which is why `vme-wren` is 1.4 s. The router's own check is `pcb_route_verify::violations(file, project, board, codes, filled)` (`:67`), also whole-board, over a code list (`PLACEMENT`, `PAIRED`, `SIZES`, `MEASURED`). PNS (`RouterTool::segment_free`, `via_free`) answers "is this one new item free of collisions" against the world; it knows nothing of zone fills, courtyards, silkscreen, holes' mutual spacing or rules by area.

## Work, in order

1. **Measure what is slow (30 minutes, no code).** Run `ax().check` with a 10 mm `area` on `One-Air-Max` and `vme-wren` under the harness with a counter around the scene build and around the DRC engine run, and write the split into the commit message (scene build, DRC pass over all pairs, filter). Expected: the DRC pass is most of it. If the scene build dominates, the plan is a cached scene and the rest of this package shrinks; **Open for Neon** if so.
2. **The window type.** `Window { rect: Box2I, halo: i32, layers: LayerSet }`. `halo = max_clearance_of_board + max(track width, via diameter) + 2 * pad_error` (the same bound as R1-S3a's `bloat`, take it from there). The window's items are every item whose bounding box, inflated by `halo`, meets `rect`. The cropped board is the original with `tracks`, `zones`, `footprints`, `drawings` reduced to those items, plus the whole `Edge.Cuts`, the stackup, nets and rules unchanged. Cropping must not change net numbers, or the rules that read a net by name will not match.
3. **The check.** `check_window(file, project, board, window, codes) -> WindowResult { violations, undecided: Vec<DrcCode> }`:
   a. Build the cropped board, run `violations(.., codes, filled)` on it, keep violations whose `position` is inside `rect`.
   b. A code is `undecided` for a window (listed in `undecided`, not in `violations`) when the full check's answer for it depends on items outside the crop: `MEASURED` length and skew rules, `unconnected_items`, `starved_thermal`, `isolated_copper`, `copper_fraction`-type rules, creepage when the path leaves the halo. A closed list in `window.rs` (`const WHOLE_BOARD: &[DrcCode]`), each entry with the reason. The caller runs the full check for those codes at the checkpoint (R1-S3b already does).
   c. The zone fill: a window that touches a zone needs the zone's fill. The crop keeps the whole zone (zones are not cropped), so a filled zone is checked whole; if the zone is stale, `window.stale_zones` lists it and the caller runs `zone.fill_dirty` first (R1-S5a owns that call).
4. **Property test first, then the code.** `a_window_check_equals_the_full_check_inside_the_window`: for each of `pic_programmer`, `sonde xilinx`, `StickHub`, `One-Air-Max` (from the corpus via `test_ref`), after one run of the unchanged router leaves the board with a few real violations (insert a dozen by hand, so that there is something to find: move a track onto another net, shrink a clearance), 50 windows from a seeded generator (size 3 to 20 mm, any position): `check_window(..)` restricted to the decidable codes must equal `full_check(..)` filtered to `rect`, as a set of `(code, position, sorted items)`. Kind: "checks logic no gate reaches", against the independent expectation of the full check. Fail first: before the code exists the function does not exist; the first version with `halo = 0` must fail (a clearance violation between an item inside and one just outside), which is the mutation. Write both in the commit.
5. **The cost row.** `window.ms_p95`: 50 windows of 10 mm on `One-Air-Max`, with the counters of step 1. The check passes when p95 is at most 100 ms on the Mac release build on a quiet machine. If it is not, the fix is a cached scene or an RTree restriction inside the DRC engine; **Open for Neon**, do not invent it here.
6. **The ledger rows.** Seeded in R1-S2a's file by Ember from the two names above.

## Proof

- The property test of step 4, with its mutation (halo 0).
- `a_window_never_answers_clean_for_a_whole_board_code`: a board with one net-length violation entirely outside the window; the window result lists the code in `undecided` and no violation. Kind: "guards a contract" (a window must say when it cannot decide). Mutation: drop the code from `WHOLE_BOARD`; the test, which asserts `undecided` contains it, fails.
- Numbers: p95 time and the equality count (50 of 50 on four boards), quoted with the machine.

Neon reviews: the `WHOLE_BOARD` list with a reason per code, and the halo bound.

## Out of scope

- A DRC engine that runs only over new items (a rewrite of `pcb/drc/engine.rs`): not needed if step 5 passes.
- Zone refill of one zone: exists (`zone.fill_dirty`); the call order is R1-S5a and R1-S10b.

## Owner decisions

None.

## Dropped

Nothing.
