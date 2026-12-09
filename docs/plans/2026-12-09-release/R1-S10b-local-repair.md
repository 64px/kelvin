# R1-S10b Move a part, repair around it: only the copper near it is touched, in seconds

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Sonnet 5.5**: a Sonnet builder lane of group R-1 (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: scope rules and an edit of the user's copper. |
| Reviewer | the orchestrator. Before the ruling: Neon (the scope and halo), then the orchestrator |
| Size | M, about 1,000 changed lines (engine 500, tests 500) |
| Depends on | R1-S10a (protect and unlock regions), R1-S3c (windowed check), R1-S3b (checkpoint, so that the app can draw before the fill), R1-S5a (`zone.fill_dirty` order), R1-X1 (nudge baseline), R0b (report, cancel) |
| Blocks | R1-S11a (`moved` argument in the contract), R1-S11b (the repair prompt after a move) |
| Owns | new `crates/engine/src/core/pcb_route_repair.rs` (scope, rip-up, call), `core/pcb_route_auto.rs` (`Plan::read`: `moved`, one branch) |
| Shares | `pcb_route_auto.rs` with R0a, R0b, R1-S1a, R1-S1c, R1-S3b, R1-S4a, R1-S5a, R1-S5b, R1-S10a (all first). Not `core/pcb_repair.rs`: that file is KiCad's Repair Board (duplicate ids), not this feature. |

## Outcome

- After a footprint has been moved or rotated, `board.autoroute {moved: ["U1"]}` removes only the copper that the move broke or that now collides with the part, inside a halo around it, and routes those connections again. Everything else on the board is byte-identical.
- Time to repair on the small two-layer boards of stage B: 2 s or less (spec S10), with 95 % or more of the copper items untouched. The spec's tiers for larger boards (10.6) are reported, not gated, until stage C.
- Closes: R21 (incremental local repair), part of R22, part of R25.
- Rows that turn green: `repair.pic.ms <= 2000`, `repair.sonde.ms <= 2000`, `repair.pic.untouched >= 0.95`, `repair.sonde.untouched >= 0.95`, `repair.drc_new == 0`, `repair.unconnected_after == 0` for the nets of the moved part (or each failure listed with a reason), and the measured rows `repair.stickhub.ms`, `repair.onair.ms` (reported, stage C targets 1.0 s and 2.0 s of spec 10.6).
- Risk experiment: the repair latency of spec 10.6 (the spec's estimate for `One-Air-Max` assumes the stage C fast path, spec 10.5: the measurement here says what the stage B router gives).

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R21 | S2 | Moving one part means ripping up and re-routing whole nets or the whole board; no command routes "around this part" | no code path: `Plan::read` (`pcb_route_auto.rs:446`) takes nets and items only |

## How the code works today

Moving a footprint (`item.move`, `item.rotate`, `footprint_item.move`) moves the footprint and nothing else: tracks that ended at its pads stay where they were (dangling), and copper may now collide with it. `ConnectivityData::unconnected_edges()` then lists the pads that lost their connection (`Plan::read`, `:459`), and the router accepts `items` to route only the connections that touch the given items (`selected_items`, `:458`). Existing copper is protected unless `shove` (`:548`); R1-S10a adds `unlock_nets` and `unlock_regions_mm`. `zone.fill_dirty` refills the zones that need it (`pcb_zone_tools.rs:104`); `ax().check` area runs a full check and filters (`ax/check.rs:392`; R1-S3c replaces that for the router's use). `core/pcb_repair.rs` is KiCad's Repair Board port; the spec's file list names it for this feature, which is a mistake.

## Work, in order

1. **Baseline (before code; the executor reads R1-X1's report first).** If `docs/progress/router-risk-experiments.md` has no nudge row for `pic_programmer`, `sonde`, `StickHub`, run the harness's nudge row (R1-S2a: move `U1`-class part by 0.5 mm in x, then rotate 90 degrees, run today's `board.autoroute {items: <pads of the part>}` and time it). Write the numbers in the commit.
2. **Tests first.**
   - `moving_a_part_and_repairing_touches_only_copper_near_it`: `pic_programmer` (corpus via `test_ref`), move the largest footprint 0.5 mm in x, run `board.autoroute {moved: [ref]}`; expected: the number of copper items (tracks, arcs, vias) whose serialisation changed or was removed or added is at most 5 % of the board's items, every changed item lies within the halo box (inflated bbox), the board has no unconnected item for the part's nets, no new DRC code. Kind "guards a contract" (the user's work: unrelated copper must not change). Fails first: the argument does not exist; second, mutation: make the halo the whole board; the 5 % fails.
   - `a_repair_leaves_a_locked_and_a_kept_track_in_the_halo_alone`: a track inside the halo that is `locked` in the file and one that is in `keep_nets`: unchanged. Kind "guards a contract". Mutation: ignore `locked`; fails.
   - `a_footprint_that_was_not_moved_gives_an_empty_scope`: `moved: [ref]` for a part whose pads are all connected and clear: the run changes nothing and says "nothing to repair". Kind "pins a bug" (a repair that rips up a fine layout). Mutation: scope is always the halo; fails.
3. **The argument.** `moved: Texts` of `AUTOROUTE` (footprint references; unknown reference is an error naming it); cannot be combined with `nets`, `items` or `unlock_*` (an error says so). `Plan::read` with `moved` builds the scope (step 4) and sets: `items` = the pads of the moved footprints, `unlock_nets` and `unlock_regions` from the scope, `shove` unchanged, the region for the windowed check.
4. **Scope** (`pcb_route_repair.rs`, `repair_scope(board, refs, halo) -> Scope`): `bbox` = union of the footprints' bounding boxes with courtyards; `halo = max(3.0 mm, 0.5 x diagonal(bbox))` (spec 4.3); `region = bbox inflated by halo`. `rip` = existing unlocked, not kept tracks and vias that (a) belong to a net of a pad of a moved footprint and lie in `region`, or (b) of any net, lie in `region` and violate a rule against the moved footprint's pads or courtyard (found by `check_window` on `bbox` inflated by the clearance; R1-S3c), or (c) are tracks of those nets inside `region` that end at a point that is the endpoint of an unconnected edge of the board (a track that lost its pad: its free end lies where the ratsnest now starts). The rip list is returned for the report (`repair: { region, ripped: n, kept_in_region: n }`).
   **Open for Neon**: whether (a) is too wide: all copper of the part's nets inside the halo is removed and re-laid, which on a dense net may shift routes that were fine. Alternative: only copper from the pads of the part to the first junction. The first is simpler and gives the router the whole local picture; the second leaves more of the user's work. Recommendation: the second if the first fails the 95 % row on any T1 board; start with the first.
5. **Run.** In `route`, before `lay`: `base_board` minus `rip` (a copy; the final changes start with `BoardChange::Remove` for each ripped id, so one commit undoes all), `Plan.connections` from the unconnected edges of that board filtered to the pads of the moved parts and the nets of the rip list, `unlock` = `region`, everything else protected (S10a rule). After `lay`: the verify loop with `Window = region` (R1-S3c: `violations(.., Some(window))`; codes that cannot be decided by a window are checked once at the end by the full check only when the board is under 2,000 pads, else reported as "not checked: whole-board codes" in the report: **Open for Neon**), then `zone.fill_dirty` on the zones that meet `region`. The checkpoint (R1-S3b) is published after `lay`, before the fill, with `unfilled: true`, so that the app can draw at once (spec 10.6: 300 ms) and the fill follows.
6. **Ledger rows**; the nudge harness step (R1-S2a) with three moves per board: 0.5 mm, 2 mm, rotate 90 degrees; the row value is the worst of three.

## Proof

- The three tests of step 2.
- Gate: Outcome rows on `pic_programmer`, `sonde` (stage B), the measured rows on `StickHub`, `One-Air-Max`; `drc_new == 0`; determinism (two repairs equal); the untouched share and the ripped counts quoted per move; the machine and a quiet-machine note.
- If the 2 s row fails on a T1 board: quote the split (scope, route, window check, fill) from the counters; do not tune the halo.

Neon reviews: the scope rule (a), (b), (c), the halo, the whole-board code policy.

## Out of scope

- Detecting that a footprint moved by watching edits (the app's prompt after a move is R1-S11b; the engine takes the references).
- The 5 s tier for giant BGAs and the 300 ms draw target on large boards: stage C.
- Repairing after an outline change, a stackup change, or a net list change: a full run.
- Moving the part for the user (placement advice): stage C.

## Owner decisions

None.

## Dropped

The spec's "any other net directly colliding with the part" as a separate scope term: it is (b), found by the window check. The spec's file `pcb_repair.rs`: that file is something else (see header).
