# 022-speculative-checks

Lane of Kelvin 0.2.2. Branch `022-speculative-checks`, PC seat `seat-app5`, evidence in `~/kelvin-build/022/speculative-checks/`.

## What the lane does

After a board edit and 0.35 s without activity, the Board view starts the same job that a click on Checks starts (a zone refill, then the design rules check) on a low-priority thread and a separate thread pool. The result is kept for 120 s, keyed by the engine stamp (engine identity plus revision) and by the check options (refill, units, report all track errors, parity). A click on Checks takes a matching warm result at once. A press of Refill (`B`) takes the fills of a matching warm result. Anything else runs as before.

The job runs only after the user has run Checks or Refill in this document (or has the Checks panel open), so a user who never checks pays nothing.

The job is cancelled and its quiet time starts again on: an edit (the engine goes away to run a command), a press, move or release of the pointer on the canvas, a key event of the tools, a wheel zoom, the start or end of a pan, a click on Checks or Refill that finds no matching result, leaving the project. It does not start in another view than the board, during a tour, while the engine is away or drafting, while the autoroute holds the board, with the parity option on, or while a check or a fill of the user runs.

## Decisions

- The warm job is `DrcJob::run`, the same function a click on Checks runs (`run_drc` builds a `DrcJob` and runs it on its thread). A warm result equals a fresh run by construction, and a test compares the markers of both.
- The key is the engine stamp. Every applied command, the project file edits (exclusions, severities) included, makes a new revision (`Engine::record`), so a stamp match means the board, the project file and the rules are the ones the job read. A result with another stamp or other options is never taken. Both `take_done` and `take_fill` compare the stamp.
- `B` takes the fills of the warm DRC job when its refill option was on and `keep_nets_on_commit` is off: then `DrcInput::refill_zones` and `ZoneFillInput::run` call the same fill function with the same rules text and name. With keep nets on, `B` computes as before.
- A click while the warm job still runs cancels it and computes at normal priority. First version took the running job over; on the shared PC (other lanes building) a click at 1 s idle waited 20.6 s for a job at the lowest priority, against 1.4 s without the lane (2026-12-20 run, `pic-measure-2.log`). The worst case of the lane is now the old wait.
- Priority: `threads::lower_priority()` sets `THREAD_PRIORITY_LOWEST` on Windows, for the job thread and for each thread of `threads::background_pool()`, a pool of its own so that the speculative work never queues in the global rayon pool. It does nothing on macOS and Linux: a thread of the process-wide lazy pools (`inner_pool` of the zone fill, the ratsnest pool) that the warm job creates would keep the inherited low priority for the whole session, and the macOS and Linux calls cannot be tried on this machine (the macOS call was only compile-checked for `aarch64-apple-darwin`). The zone fill spawns scoped threads and uses its inner pool at normal priority on Windows too, so the fill is cancelled at the first sign of activity and the cancel latency is a number below.
- The incremental scene of `crates/engine/src/ax/scene.rs` is not used by the Checks panel (the panel lists `DrcMarkers` of a full run; the scene keeps `Found` rows for the agent tools), so the lane does not change it. The agent tools already prepare the scene after each edit (`Ax::prepare_check`).
- Memory: one finished warm result holds one filled board copy, as a finished check does. It is dropped after 120 s, after the next edit, and when the project is left. A finished job is not started again for the same stamp.
- No deviation from KiCad 10.0.8: no file, number or order of an output changes, and a warm result is the result of the same function.

## Done

- Engine: `threads::lower_priority`, `threads::background_pool` (`crates/engine/src/threads.rs`).
- App: `shell/checks/warm.rs` (state, poll, adoption), `DrcJob` in `shell/checks/run.rs`, hooks: `shell/mod.rs` (one call in the poll), `shell/engine_away.rs` (cancel when the engine goes away), `shell/tools/mod.rs` (one call in `dispatch`; two `use` lines merged to stay at the 1404-line limit), `shell/tools/hover.rs` (zoom and pan), `shell/zone_fill.rs` (`B` takes the fills; leaving the project cancels).
- Six tests in `shell/checks/warm_tests.rs`, each broken once (below). The two measuring generators (`what_checks_and_refill_wait_after_an_edit`, `what_a_drag_frame_costs_beside_the_warm_up`) print, so `test-bar` would refuse them: they are kept out of the tree in `~/kelvin-build/022/speculative-checks/warm_tests_with_generators.rs`; the scripts that ran them are `run-*.sh` beside it.

## Tests and their break checks (2026-12-20, PC seat-app5, debug)

Six tests, `cargo test -p kelvin-app --bin kelvin-app checks::warm::tests::`: 6 passed in 4.9 s. With the neighbours (`shell::checks::` and `shell::zone_fill_tests::`) on the tree rebased onto `main` `60324f492c`: 41 passed, 1 ignored release test, 0 failed. Each mutation below is one changed line, applied on the PC, rebuilt, run, restored (`mutations-1.log`, `batch2.log`):

| mutation | test that failed |
| --- | --- |
| `take_done` never matches | a_check_after_the_quiet_time_takes_the_warm_result_at_once_and_it_equals_a_fresh_run |
| `take_done` ignores the stamp | an_edit_between_the_warm_up_and_the_click_makes_the_click_compute_and_the_warm_fill_unusable |
| `take_fill` ignores the stamp | the same test |
| a click leaves the running warm-up alone | a_click_while_the_warm_up_still_runs_cancels_it_and_computes_on_its_own |
| a press does not cancel | a_press_stops_the_warm_up_and_nothing_starts_until_the_pointer_has_been_up_for_the_quiet_time |
| a held pointer does not hold the start back | the same |
| the gate on first use removed | the same |
| quiet time 0 instead of 0.35 s | the same |
| tool events other than a drag do not cancel | hovering_the_canvas_zooming_and_panning_hold_the_warm_up_back |
| a zoom does not cancel | the same |
| a pan does not hold the start back | the same |
| `B` never takes the warm fills | a_refill_after_the_quiet_time_takes_the_warm_fills_and_they_equal_the_fills_of_the_blocking_command |

The stale-result proof of the bar is the second and third rows: the edit between the warm-up and the click makes the click compute, and the fills of the old stamp are not offered to `B`.

## Gates (2026-12-20, rebased onto `main` `60324f492c`, seat-app5; log `gates-2.log`)

`cargo check --workspace --all-targets` exit 0; `cargo xtask comments` 0 forbidden; `dead-pub` 0; `dup-fn` 0; `swallow` 0; `test-bar` 0; `python3 ~/kelvin-build/021-size-check.py` 0 over (`shell/tools/mod.rs` stays at its limit of 1404 lines). `agent-text` and `theme-check` not run: the lane touches no agent text and no theme. The same gates passed on the tree before the rebase (`gates-1.log`).

## Numbers (debug build, never release; the PC was shared with the builds of other lanes, so each number varies by about 1.5x between runs)

Perceived wait = the time from the click (`run_drc` or `fill_all_zones`) until the result shows (check finished; fills merged). The edit is the move of the first footprint by 1.27 mm. "Before" is the same test with no idle polling (the code path of the old build). Logs: `pic-measure-2.log`, `batch2.log` (pic), `jetson-1.log`, `jetson-2.log` (jetson).

| board | action | before | 1 s idle | settled idle (job finished) |
| --- | --- | --- | --- | --- |
| pic_programmer | Checks | 1075 ms (1423 in the first run) | 573 ms (1.9x) | 140 ms (7.7x; 121 ms in the first run) |
| pic_programmer | Refill (`B`) | 658 ms (2237 in the first run) | 257 ms (2.6x) | 137 ms (4.8x; 112 ms in the first run, 20x) |
| jetson-agx-thor-baseboard | Checks | 23,615 ms | 25,143 ms (0.9x, noise) | 433 ms (54x) |
| jetson-agx-thor-baseboard | Refill (`B`) | 4,573 ms | 4,424 ms (1.0x) | 401 ms (11x) |

The warm job (refill and DRC) takes about 1.0 s on pic_programmer and 33 to 48 s on jetson in this debug build. The bar of 5x after 1 s idle is therefore met only where the job is shorter than about 0.6 s, and no board here is. After the job has finished the bar is met on both boards (the one near miss is Refill on pic_programmer, 4.8x in the second run and 20x in the first, where the floor is the merge of the fills and the rebuild of the board, about 110 to 140 ms). The 1 s case on pic_programmer gains 1.9x for Checks and 2.6x for Refill, because the cancelled warm job has filled zones that the memo of the fill keeps. The 1 s case on jetson gains nothing. The honest floor of this design in a debug build: a click costs the old wait minus whatever the memo keeps while the job runs, and the full gain after the job's own time.

Drag frames (`what_a_drag_frame_costs_beside_the_warm_up`, scene frames of a drag of the largest footprint, 120 frames each):

| board | no warm-up | warm-up running beside | 120 frames right after the cancel | warm-up thread ended |
| --- | --- | --- | --- | --- |
| pic_programmer | p95 0.00 ms | p95 0.01 ms | p95 0.02 ms | 29 ms after the cancel |
| jetson | p95 0.54 ms, max 48.5 ms | p95 0.55 ms, max 0.59 ms | p95 0.52 ms, max 0.54 ms | 2,419 ms after the cancel |

These are scene frames only (no GPU), so they show that the main thread is not slowed by the job at the lowest priority, not the cost of a presented frame. Not proven: a presented drag frame next to a running job, and the latency of the cancel on jetson (2.4 s here in a debug build is one zone fill item; the fill checks for the cancel between items). In practice the job is cancelled by the first pointer move over the canvas, before the press.

## Not proven or not done

- The 5x at 1 s idle on the two boards (above): not met in a debug build.
- Priority lowering on macOS and Linux: not done (reason above).
- A presented drag frame (GPU) with the job running: not measured; the pointer move cancels the job first.
- The lane did not run a release build (rule of the PC seats).
