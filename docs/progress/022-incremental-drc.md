# 022-incremental-drc

Lane brief: `~/kelvin-build/briefs/022-incremental-drc.md` (replaces row 10 `022-speculative-checks`). Branch `022-incremental-drc` from `main` at e2f7c9b3b4. PC seat `seat-app5`. Evidence: `~/kelvin-build/022/incremental-drc/`.

## Findings before code

- The Checks panel runs `DrcInput::run` (core/checks.rs) after `DrcInput::refill_zones` when "Refill zones" is on (the default). That pair is the reference the incremental path must equal.
- The agent tool surface already has an incremental DRC: `ax/scene.rs` (`Scene`, `ScopedDrc`, `Narrowing`, `examine_items`, `examine_near`) with a random-edit walk test (`ax/tests/narrow.rs`). It is not the Checks result: it skips 18 codes (`REGION_SKIPS`: unconnected, isolated copper, creepage, parity, length, skew, slivers ...), reports every error (no error limits), forces `report_all_track_errors = true` and mm units, and returns `Found`, not `Violation`.
- KiCad 10 refills zones on edit only with `m_AutoRefillZones` (default false; board_commit.cpp:231). Kelvin has no such setting. Decision: the check after an edit refills on a scratch copy only; the document's fills never change without the user's refill (the explicit Run of Checks keeps its merge, as before).
- The full run's board marker uses a random board uuid per run (`BoardState.board_uuid`); the incremental state keeps one uuid across updates so marker keys stay stable.

## Design (engine first)

`crates/engine/src/pcb/drc/incremental/`: a `Checked` base (live board, checked board, provider-tagged violations without error limits, settings key) and `update`:

1. Board-wide change (settings, nets, layers, outline, rule areas, rules that read places, cross-referenced text, duplicate uuids, a key change) → full run.
2. Zones: refill only the zones whose area meets the edit, spread to zones a changed fill reaches (fixpoint); unchanged zones keep the checked fills.
3. DRC on the whole new board with the engine narrowed to the dirty boxes (changed items before and after, refilled zones, inflated by the largest clearance any rule asks); providers that honour narrowing are merged (old violations outside the dirty region kept, fresh ones inside taken); every other provider runs whole and replaces its old results.
4. Error limits: see "Limits" under Done (the first idea, an unlimited update, was dropped: jetson's full run caps library parity).

## Probe (debug build, seat-app5, 2026-12-20)

`probe_full_check_timing` (removed after): pic_programmer refill 0.65 s + DRC 0.21 s; jetson refill 17.44 s + DRC 7.49 s (providers 6.0 s in parallel, connectivity 0.5 to 0.9 s). Jetson's full run already caps `lib_footprint_mismatch` (199): limits need per-code handling.

## Done

- Engine: `crates/engine/src/pcb/drc/incremental/` (`mod.rs` orchestration, `diff.rs` board diff and `same_frame` moved from `ax/scene.rs`, `fills.rs` carry and partial refill, `merge.rs` provider scopes, plan, merge, limits). Hook: `DrcInput::check_after_edit` (core/checks.rs).
- Provider scopes: Nets (connection_width, zone_connections: nets of changed items, old and new; both read the engine's net hook), Near (copper_clearance, edge_clearance, disallow: affected = item changed, or item of an old violation of these providers, or position in the dirty boxes; every old Near finding is re-examined, around its position inflated by the reach (its items' boxes made a zone or the board outline widen the check to the whole board on jetson), so Near findings always come fresh), Whole (every other provider, rerun with real limits). The item and track providers (annular_width, hole_size, via_diameter, track_width, track_segment_length, text_dims, text_mirroring, connectivity) run whole: on jetson they take 0.28 s together in sequence (debug), and narrowing them put re-examined findings out of KiCad's order (32 of 140 sampled updates).
- Order: the merged list equals the full run's order. Whole and Near findings are all fresh, and a narrowed run keeps the full run's order with gaps; a provider that would mix kept and fresh findings (only Nets can) falls back to a full run. The differential test compares the order (break-checked: reversing the provider sort gives MISORDERED on every update).
- Limits: the update runs with KiCad's limits. A code that only Whole providers emit is exact even when capped (jetson's library parity). A code that a narrowed provider emits must stay under its limit after the merge, and must not have been capped in the base, else the update falls back to a full run.
- Refill: the full refill propagates nets over the live board's own (stale) fills before it fills (`update_teardrops` → `ConnectivityData::build`), and sets conditional flashing from those nets. The update does the same on the live copy, then carries the checked fills of unchanged zones, recomputes flashing, and diffs against the checked board: only zones on a copper layer of a copper difference (copper drawings, tracks, vias, zones, footprints whose copper parts differ, including nets and flashing that propagation changed) whose box meets the difference inflated by the reach are refilled, with a connectivity that keeps the propagated nets (`fill_board_zones_subset_keeping_nets`); spreads to zones a changed fill reaches (joint refill of the union, to a fixpoint). Falls back to a full run where teardrops can form (teardrop zones, a pad or via with teardrops on, track or T-junction teardrops on in the design settings).
- Refill limit: a refill that needs more than four zones falls back to a full run. The fill memo ages every entry by pass, so partial refills of many planes missed it and took 11 to 27 s on jetson where a full run took 8 to 18 s.
- Fast path: an edit that changed no track, footprint, zone or copper drawing cannot change propagation, flashing or fills; the update takes those from the checked board and skips the preparation (1.7 s on jetson).
- Bug found by the differential test (run 5, 21 mismatches on 3 boards): a new via inside a ground plane took GND in the update (propagated over the previous check's fills) and stayed netless in the full run (propagated over the live board's stale fills). Fixed by the propagation above; the same seed then gave 0 mismatches.
- App: `crates/app/src/shell/checks/after_edit.rs` (`poll_after_edit` in `poll_shell`): starts after a finished edit when Checks is open, a design check ran before, no edit in progress (`engine.drafting()` or `tools::gesture_active`: a drag, a route, a drawing), no explicit run or fill, parity off; runs on the low-priority background pool with a cancel handle; a drag or draft that starts while it runs cancels it (the base is kept, the check runs again after the drag); the explicit Run cancels it too. The explicit Run without parity goes through `check_after_edit(None, ..)` and seeds the base; the fills it merges rebase the base (`checked_fills_merged`).
- Deviation entry: `docs/deviations.md`, "The design checks update after each finished edit while Checks is open" (named for the orchestrator).

## Gate numbers (head 7c13165d3e, seat-app5, debug build)

- Merge gates on 7c13165d3e: `cargo check --workspace --all-targets` exit 0; `cargo xtask comments` 0, `dead-pub` 0, `dup-fn` 0, `swallow` 0, `test-bar` 0; `theme-check` 0 (on 1a583a3800, the last app change). `021-size-check.py`: 0 over.
- Targeted tests: `cargo te -- pcb::drc:: ax:: core::checks zone_fill threads` 288 passed, 0 failed, 44 ignored (23cf730879; later commits change only the refill limit and test logging); `cargo test -p kelvin-app --bin kelvin-app checks::` 30 passed (1a583a3800).
- Differential test, full scale, default settings (refill on, first error per track), seed 0x2545f4914f6cdd1d; every edit compared marker for marker and in order with the Checks panel's full run (refill of every zone, then DRC):

| Board | Edits | Mismatches | Updated | Fell back to a full run |
| --- | --- | --- | --- | --- |
| pic_programmer | 300 | 0 | 258 | keepout 11, edge line 11, constraint 8, severity 8, undo 4 |
| StickHub | 200 | 0 | 142 | keepout 9, add via 6, edge line 6, track layer 6, delete via 2, move footprint 4, move via 5, constraint 5, severity 7, turn footprint 2, undo 6 |
| video | 150 | 0 | 128 | keepout 4, edge line 6, constraint 4, severity 4, undo 4 |
| zone_filler | 150 | 0 | 114 | keepout 8, edge line 5, move a field 7, move footprint 10, turn footprint 3, undo 3 |
| intersectingzones | 150 | 0 | 118 | constraint 13, severity 13, undo 6 |
| notched_zones | 150 | 0 | 101 | keepout 5, add via 8, edge line 4, track layer 7, track net 1, delete via 3, move footprint 9, move via 3, turn footprint 4, undo 5 |
| solder_mask_bridge_test | 150 | 0 | 126 | keepout 6, edge line 4, constraint 5, severity 6, undo 3 |
| multinetclasses_drc | 150 | 0 | 131 | keepout 5, edge line 3, constraint 4, severity 5, undo 2 |
| jetson-agx-thor-baseboard | 20 | 0 | 14 | add via 1, edge line 1, move footprint 1, severity 1, turn footprint 1, undo 1 |
| Total | 1,420 | 0 | 1,132 | 288 |

- Other settings (on 1a583a3800, 30 % scale, 8 boards): every track error reported, 420 edits, 0 mismatches (StickHub fell back on 22 of 60); refill off, 420 edits, 0 mismatches (video fell back on 26 of 45). The fallback reasons in those two settings were not broken down.
- Why the fallbacks: (`diff::changes` refuses these by design) a keepout is a rule area and an edge line changes the outline; a constraint or severity change is a settings change; an undo falls back when it reverses one of those or changes the order of kept items; on zone_filler, footprint, field and turn edits touch footprints that hold a rule area or a drawing on an outline layer; vias, layer changes and footprint moves on StickHub, notched_zones and jetson reach more than four zones (the refill limit).
- Break-checks: the set comparison failed with 21 mismatches on 3 boards before the net propagation fix (commit 31ef851705, the run-5 log); the order comparison fails on every update with the provider sort reversed in `Plan::merge`; the app test fails at its drag assert without the cancel, at its drag assert without the gesture guard, at its draft assert without the draft guard, and at "the finished edit starts a check" when the stamp test is always false.
- Memory of the base (`held_bytes`: checked fills that differ from the live board plus the noted findings): jetson 4.65 MB at most over 20 edits; video 1.09 MB; others under 0.4 MB.
## Timing (debug build, seat-app5, a loaded shared PC: indicative, not a benchmark)

jetson-agx-thor-baseboard, same seed, same 20 edits, each edit checked once: time from the finished edit to the Checks result, incremental check (`KELVIN_EDIT_TIMING=incremental`) against the panel's full run (`=full`: refill of every zone with the fill memo warm, then DRC):

| Edit | Incremental | Path | Full run |
| --- | --- | --- | --- |
| add a copper line | 7.39 s | updated, 0 zones | 8.25 s |
| add a track | 8.22 s | updated, 1 zone | 8.54 s |
| move a track | 7.66 s | updated, 1 zone | 8.88 s |
| add a user line | 6.43 s | updated, no copper | 8.36 s |
| add a silk line | 6.06 s | updated, no copper | 8.42 s |
| add a user line | 6.02 s | updated, no copper | 8.18 s |
| widen a track | 8.84 s | updated, 1 zone | 9.36 s |
| move a zone corner | 8.08 s | updated, 2 zones | 8.27 s |
| move a footprint | 9.90 s | full (7 zones) | 8.35 s |
| turn a footprint | 10.35 s | full (9 zones) | 8.66 s |
| add a via | 18.42 s | full (15 zones) | 18.17 s |

- A typical single-item edit on jetson: 6.0 to 6.4 s for an edit without copper (25 % under the full run), 7.4 to 8.8 s for a track edit (3 to 14 % under). Edits that would refill more than four zones fall back and cost up to 1.7 s more than a full run (the update's preparation runs before the fallback).
- pic_programmer (300 edits each): median 0.254 s incremental against 0.251 s full. Edits away from the ground plane take 0.18 to 0.21 s against about 0.25 s; edits that refill the plane take 0.7 to 0.8 s, as the full run does (the plane fill itself is 0.55 s in both paths).
- Where the update's time goes on jetson (phase trace): preparation 1.5 to 2.6 s for a copper edit (net propagation, flashing, diff; 0.02 s on the no-copper fast path), load 0.5 to 1.2 s (DRC board and connectivity), DRC 4.2 to 5 s wall. The DRC floor is set by providers that run whole or have whole phases, in parallel: copper_clearance's copper tree (1.1 s) and zones-to-zones phase (1.8 s), sliver_checker (3 to 4 s), diff_pair_coupling (about 3 s in parallel), solder_mask, misc, silk_clearance.
- Drag (jetson, debug, 240 `moved` calls per sample, the generator in `~/kelvin-build/022/incremental-drc/drag_frames_generator.rs`): with a check started just before the drag, which the drag cancels: p50 17.9 and 17.4 ms against 17.5 and 17.1 ms in a later drag with no check; p95 20.0 and 19.5 against 19.2 and 18.8 ms; one 45 ms frame in each first drag, not attributed (first-drag setup or the cancelled check's tail). Before the cancel existed, a check running through the drag gave p50 23.9 against 22.2 ms and max 56 against 27 ms.

## Remaining (written down with the reason)

1. The DRC floor on jetson (4 to 5 s): narrowing sliver_checker per changed layer (its findings carry only layer and position; a layer-sorted merge keeps the order), diff_pair_coupling per touched net, copper_clearance's zones-to-zones phase per refilled zone, and reusing the copper item tree. Each needs a provider change and a merge rule; not started because several must land together before the wall time moves (they run in parallel).
2. The fill memo ages entries per pass, so partial refills age the entries of zones they did not touch. Aging per zone would let a partial refill of many planes beat the full refill and lift the four-zone limit; the memo is outside this lane's area (`geom/memo.rs`, `zone_fill/memo.rs`).
3. The 45 ms first-drag frame is not attributed.
4. The deviation entry waits for the orchestrator's decision.
5. Release-build timings and a clean machine: not measured (debug only, per the brief).
