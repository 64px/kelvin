# 0.2.1 lane attach-live: the speed of the live attach loop

Plan: `docs/plans/2026-12-18-attach-agent-efficiency.md` (ranks 3, 4, 9, 6). Branch `021-attach-live`. Builds and tests ran on the PC seat `seat-app2` through `pc-sh`; nothing ran on the Mac.

## Measurement driver

`cargo xtask bench-attach [--board NAME] [--mode review|auto|trusted] [--kelvin BIN] [--steps FILE] [--label TEXT] [--out FILE]` (`xtask/src/bench_agent/app/drive.rs`, commits 0c7bda940 and 02e4e5aa5). It copies a demo board, starts the benchmark host (`kelvin-app --bench-agent-host`, which accepts every proposal at once), starts `kelvin mcp --attach PORT` against it, speaks MCP JSON-RPC through the real attach wire, and sends a fixed list of calls. For each call it records wall time, reply bytes and tokens (bytes / 4), picture bytes and tokens (width x height / 750). For the run it records the peak working set and the CPU seconds of the process tree (`xtask/src/proc_stats.rs`, 20 ms polling), and the sha256 of the saved board. `--out FILE` also writes `FILE.replies.json` with every reply text, so two runs compare reply for reply.

The scenario `pic_programmer` (63 parts, 370 tracks, one GND pour): `summary`, `focus-u1`, `move-1` and `move-2` (C1 by 1 mm and back), `place-4` (C2, C4, C5, C6 by 0.05 mm), `route` (rip up the first net of 2 to 12 tracks and `board.autoroute` it), `verify` (`open {check: true}`), `render`, `save`.

## Decisions

1. **Trusted is a third agent mode, not a change of Auto-apply.** Review stays the default, Auto-apply keeps its meaning (the owner chose it), and a person who trusts the session picks Trusted in the mode menu. Trusted runs the agent's `save`, `render` with `save`, plugin scaffold and a script's file writes inside the project without a proposal. Version control and project-file writes of an attached agent and a Python plugin run stay held. Out-of-project paths stay refused by the existing path checks. The run card keeps "undo run". Entry in `docs/deviations.md`.
2. **The saved check is not cached (reversed after the merge, branch `021-attach-live-fix`).** The first cache keyed the saved check on the content of the design files. The batch gate found that two engine tests guard a wider contract: `the_saved_check_sees_a_footprint_library_that_changed_beside_unchanged_design_files` and `every_asked_check_runs_the_engine_and_a_violation_number_runs_none` (both in `crates/engine/src/ax/tests/coverage.rs`). The saved check also reads the project and rules files, the library tables (project and global), the library folders and files they name, and environment paths. A key that covers all of them means hashing every footprint and symbol library of the install on each check (156 footprint and 224 symbol libraries on this PC), and stat keys are forbidden by `the_saved_check_keys_on_what_the_files_say_and_not_on_their_size_or_time`. That key is neither cheap nor certain, so the cache is gone: `saved.rs`, its tests and the `Slots` field are back to the state before the lane. Every other speed-up stays.
3. **ERC is skipped only for the default or `both` verify of a call that does not save, when the unsaved files are only board or custom-rule files.** `verify: "erc"`, `save`, and any unsaved schematic or project file run it as before. Entry in `docs/deviations.md`.
4. **No incremental scene DRC for the default verify.** `Scope::Board` DRC bypasses the maintained `Scene` on purpose (`crates/engine/src/ax/check.rs`): the `Scene` keeps only the `MAINTAINED` providers and an area-scoped run skips 18 board-wide codes (`REGION_SKIPS`). A scene result cannot equal a full check, and an incremental check that can disagree with a full one is a bug by the brief. The live full DRC stays.
5. **`propose()` (preview, then run again) does not serve `do {code}`**, the call that agents use. `do` goes through the wire tool `execute`, one run. It serves `edit`, the command tools and mixed plans. Those now apply once in Auto-apply and Trusted (no preview thread, no `aside()` clone); an edit that changes nothing still answers `applied: false`.
6. **The review strip waits for 1.5 s without a step.** `review_tick` rendered a 1440 px strip for each new revision while a run card existed. It now waits until the agent has been quiet for 1.5 s and then renders once. The ghost diff is no longer computed for a script that auto-commits without files.
7. **`.history` non-blocking is for file mode only.** `before_write()` of `crates/cli/src/recovery.rs` belongs to the `kelvin mcp` session without `--attach`; the attach `Remote` has no `Recovery`. Not changed here.
8. **Wire polling stays at 100 ms and 20 ms.** The plan names these two values as jitter. They are not: the reply wait is `recv_timeout`, which wakes the moment the reply is ready, so the values only bound how late a `cancel` line is seen. A first change to 4 ms and 1 ms was measured (A/B run 2: `summary`, `focus-u1` and the nothing-changed `do` went from 2 to 15 ms up to 22 to 30 ms) and reverted: on Windows a 1 ms socket read timeout rounds up to a timer tick of about 15 ms, and the host answers on a 5 ms tick, so the wait loop slept a full tick on most calls. A reader thread would be the real change; reads cost 5 to 30 ms, so it is not worth it here.

## Numbers

Conditions: debug build (the only profile the lane may use), the Windows PC while other lanes built on it (so absolute times swing by up to 2x), `pic_programmer`, the benchmark host (`kelvin-app --bench-agent-host`, 5 ms event loop, no window, software rendering). Before = `02e4e5aa5` (the driver commit; nothing else of this lane), after = branch `021-attach-live-fix` (main with the saved-check cache removed). Three runs of each, interleaved, minimum and median. The same scenario file drives both (`--steps`), so the before binary answers an unknown `look` argument with an error on `look-text`. The tables below replace the earlier ones, which had the cache.

What the tables say:

- A `do` that edits and checks (default verify) takes 12 to 21 % less (review mode, minimum of three): `move-1` 1996 to 1680 ms, `move-2` 2065 to 1637 ms, `place-4` 2014 to 1618 ms, `route` 3673 to 3096 ms. `save` is 3 % less in review mode and 13 % less in auto mode.
- **What dropping the cache costs.** With the cache the same runs gave `move-2` -30 %, `place-4` -32 %, `route` -18 %, `save` -19 % and DRC-only `move-drc` 1616 to 926 ms (-43 %). Without it `move-drc` is 1696 to 1613 ms (-5 %): the saved baseline (open the saved files, run DRC) is paid on every edit again, about 0.7 s of each call on this board. The ERC skip, the single `edit` run, the lighter review strip and the dropped ghost diff remain and give the 12 to 21 %.
- The floor of a `do` is about 1.0 s: `move-none` (`verify: "none"`) costs 1.0 s before and after, the zone refill of the one GND pour.
- An edit reply is 17 to 25 tokens shorter (148 to 123 for a move) because the ERC block is gone. The DRC block and its delta are identical.
- CPU of the process tree: 39.4 s before, 35.1 s after in review mode (-11 %), 36.9 to 33.1 s in auto (-10 %); peak working set 549 MiB before, 538 MiB after. (With the cache it was -20 %.)
- `look: "text"` for U1: 1159 bytes, 290 tokens, 11 to 16 ms. The picture of the same focus is 541 tokens (38 KB PNG), 142 to 186 ms once the renderer is warm. The first picture of a session costs 3 to 12 s here depending on the load of the PC and is unchanged.
- `tools/list` is 3797 bytes after the three wording trims (see "agent-text" below), 17 bytes more than before the lane.


### mode review: 3 runs before, 3 runs after (ms, min / median)

| step | before min | before med | after min | after med | change (min) | bytes before | bytes after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| summary | 9 | 14 | 10 | 16 | +15% | 682 | 682 |
| focus-u1 | 12 | 15 | 15 | 16 | +24% | 1153 | 1153 |
| move-1 | 1996 | 2068 | 1680 | 2026 | -16% | 589 | 493 |
| move-2 | 2065 | 2354 | 1637 | 2075 | -21% | 589 | 493 |
| noop | 12 | 12 | 4 | 14 | -62% | 9 | 9 |
| move-none | 1127 | 1253 | 989 | 1239 | -12% | 238 | 238 |
| move-drc | 1696 | 1818 | 1613 | 1710 | -5% | 495 | 495 |
| place-4 | 2014 | 2111 | 1618 | 1709 | -20% | 593 | 497 |
| route | 3673 | 4129 | 3096 | 3098 | -16% | 1029 | 933 |
| verify | 150 | 158 | 137 | 137 | -9% | 958 | 958 |
| render | 3847 | 4623 | 3315 | 3581 | -14% | 113 | 113 |
| render-2 | 186 | 249 | 164 | 188 | -12% | 135 | 135 |
| look-text | - | - | 11 | 11 | new | - | 1159 |
| save | 2169 | 2806 | 2107 | 2900 | -3% | 459 | 459 |

Steps both runs have, without the first render: before min 15976 / median 17522 ms, after min 13094 / median 15293 ms.
Process tree CPU seconds: before min 39.4, after min 35.1. Peak working set MiB: before max 549, after max 538.
Saved board sha256 values over all runs: 5b906f903abd, 80bed39fd91b

### mode auto: 3 runs before, 3 runs after (ms, min / median)

| step | before min | before med | after min | after med | change (min) | bytes before | bytes after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| summary | 6 | 13 | 9 | 13 | +52% | 682 | 682 |
| focus-u1 | 15 | 15 | 15 | 15 | -1% | 1153 | 1153 |
| move-1 | 1922 | 2016 | 1674 | 1723 | -13% | 589 | 493 |
| move-2 | 1992 | 2200 | 1621 | 1659 | -19% | 587 | 493 |
| noop | 12 | 12 | 2 | 14 | -81% | 9 | 9 |
| move-none | 980 | 1006 | 960 | 1036 | -2% | 238 | 238 |
| move-drc | 1608 | 1617 | 1568 | 1646 | -2% | 495 | 495 |
| place-4 | 1894 | 1911 | 1614 | 1656 | -15% | 593 | 497 |
| route | 3496 | 3585 | 3064 | 3076 | -12% | 1029 | 933 |
| verify | 144 | 145 | 142 | 142 | -1% | 958 | 958 |
| render | 2924 | 4313 | 2940 | 8082 | +1% | 113 | 113 |
| render-2 | 142 | 173 | 142 | 143 | +0% | 135 | 135 |
| look-text | - | - | 16 | 17 | new | - | 1159 |
| save | 2248 | 2458 | 1949 | 2225 | -13% | 459 | 459 |

Steps both runs have, without the first render: before min 15001 / median 15202 ms, after min 13199 / median 13505 ms.
Process tree CPU seconds: before min 36.9, after min 33.1. Peak working set MiB: before max 538, after max 547.
Saved board sha256 values over all runs: 5b906f903abd, 80bed39fd91b


### Equality of the checks and of the files

- On the lane head (with the cache, before the merge) the saved board had the same sha256 before and after in all 15 runs, `5b906f903abd...`. On this fix branch the scenario with `route` saves another board (`80bed39fd91b...` against `5b906f903abd...` before): the `route` reply differs (`length_mm` 14.3 to 15.5, 5 to 8 segments added) because main now carries the router changes of the other 0.2.1 lanes; the before binary is the build of `02e4e5aa5`. With the `route` step left out of the scenario, the before binary and this branch save the same board, `f540ce3f43db...` (`nr-base.json` and `nr-new.json`). Every other reply matches as below.
- Reply for reply (`ab4/ab-base-review-1.replies.json` against `ab4/ab-new-review-1.replies.json`, kept in `~/kelvin-build/021/attach-live/`): `summary`, `focus-u1`, `render`, `save` are byte-identical; for each edit the DRC block (`errors`, `warnings`, `worse`, `since_previous`, `unchanged_warnings`, `coverage`) is identical. What differs: the `erc` block is absent after board-only edits; `library_checks` and `revision` move from the `verify` level into the `drc` block because only one check is present (the same shape as `verify: "drc"`); `job:` ids; and the `route` numbers named above.

### Tests (PC, seat-app2, branch `021-attach-live-fix`)

| Set | Command | Result |
| --- | --- | --- |
| engine, the whole filter | `cargo te -- ax::` | 184 passed, 36 ignored, 0 failed (the two coverage tests pass again) |
| ax | `cargo test -p kelvin-ax --lib -- do_tool:: ax::` | 163 passed, 1 failed: `ax::ipc_docs::tests::contract_each_handled_kelvin_message_has_a_doc_with_the_fields_of_the_schema`. It names `KelvinOptimizeTracks` on one side only: the optimize lane's IPC message (commit `cfa93a7d3`), not this lane's |
| cli | `cargo test -p kelvin-cli -- session::remote` | 10 passed |
| app | `cargo test -p kelvin-app -- shell::attach shell::agentbar` | 79 passed, 4 ignored (not this lane's) |
| text | `cargo xtask agent-text` | ok, hash `e8cc5346...`, tools/list 3797 B (ceiling 3800), instructions 892 B |

New tests of the lane that remain: `ax::tests::spatial::the_text_view_names_the_part_first_and_offers_only_space_that_no_part_covers`, `ax::spatial::tests::{open_rectangles_avoid_every_taken_box_and_stay_inside_the_outline, the_largest_free_rectangle_is_found_in_a_known_layout}`, `do_tool::feedback::tests::an_edit_that_leaves_only_the_board_unsaved_runs_no_erc_and_one_that_touches_the_schematic_does`, `session::remote::tests::contract_an_edit_that_leaves_only_the_board_unsaved_asks_for_no_erc`, `shell::attach::tests::{a_trusted_run_saves_without_a_proposal_and_the_person_can_still_undo_it, a_trusted_execute_that_writes_a_file_runs_without_a_proposal, an_edit_in_auto_apply_runs_once_with_no_preview_and_a_no_op_still_says_nothing_changed}`. The saved-cache test `unchanged_saved_files_are_checked_once_and_a_changed_file_is_read_again` is gone with the cache.

Seen failing: the spatial test failed on its first run (`left: "P3" right: "U1"`: `Box2I::squared_distance` is KiCad's one-sided port and gave 0 to everything right of or below a box; the order now uses the true gap, `gap` in `spatial.rs`) and the overlap check of the open-rectangle test failed once (`Box2I::intersects` counts a shared edge). The mutation runs for the others are in `## Mutation proofs`.

### agent-text

`render` gained `"look": {"enum": ["text"]}` (25 bytes), which took tools/list from 3780 to 3805 B, over the ceiling of 3800 B. Three descriptions now say the same in 8 fewer bytes: the `render` `sheet` "Page number." became "Page no.", the `render` `side` "2D not mirrored" became "2D unmirrored", and the `open` `focus` "One part, pad, net or symbol." became "A part, pad, net or symbol." (`crates/ax/src/ax/surface.rs`, `crates/cli/src/surface.rs`). tools/list is 3797 B; hash re-pinned in `xtask/checks/agent-text-hash.txt` and named in `docs/ax/text-changes.md`. That leaves 3 bytes under the ceiling for the attach-text lane.

### Snapshot

`~/kelvin-build/021/attach-live/snap-agent-bar-mode-menu.png` (scene `agent-bar-mode-menu`, 1440x900 at scale 2, from the build of this branch): the mode menu lists Review (checked), Auto-apply and Trusted with their lines; nothing clips and the access line below it is unchanged. Judged by eye.

## Not done, with the reason

- **A cached saved-file baseline** (rank 4, item 1): removed after the merge, see decision 2. It would need a key over every input of the saved check; a cheap and certain one does not exist today. It was worth about 0.7 s of each edit call here.
- **Incremental scene DRC for the default verify** (rank 4, item 2): decision 4. A scene result cannot equal the full check.
- **Speculative background check and a zero-wait save** (rank 4, item 2): needs a cancel-and-join protocol between the attached app and the CLI, and `save` must still run the full gated check. The save step costs 2.0 s here (first ERC of the session is cold); not touched.
- **Lazy zone refill** (rank 4, item 3): DRC, render and save read zones as filled, so each of them would need a forced refill first, and the refill of a script's draft (`refill_damaged` in `crates/engine/src/core/draft.rs`) only knows the edits of that script. Only `verify: "none"` bursts would gain (about 1.0 s per call on `pic_programmer` in a debug build). A stale pour read by DRC is a wrong answer, so this waits for its own slice with a forced-refill seam.
- **`.history` baseline not blocking** (rank 4, item 4): decision 7, file mode only.
- **Parallel reads and a multiplexed wire** (rank 9, items 1 and 2): reads cost 5 to 30 ms each here against 1 to 3 s for an edit, so the wire saves at most about 100 ms of a turn, and the single-flight `Views` and the engine on the UI thread would have to change for it. The 4 ms answer wait is the part that costs nothing.
- **Stagnation cutoff for autoroute** (rank 9, item 3): `crates/engine/src/core/pcb_route_auto_job.rs` already has a `stalled` state and a ladder; the routing lane owns it. The progress tick stays at 2 s.
- **Shared app GPU for `render`** (rank 6): the first picture pays 9 to 12 s in this session-0 environment and 0.14 s afterwards; a window with a real adapter is needed to prove a gain, and a warm-up at connect would add RAM for the agents that never draw.
- **Throttled `refresh_after` on the UI thread** (rank 3, item 5) and moving the script off the frame loop: no effect is visible in a headless host, so there is nothing to measure it with.

## Mutation proofs

Each new test was run on the PC against the code with one changed line, and failed; the line was then restored (the checkout stayed clean). The two rows of the removed saved-check cache are gone with it.

| Changed line | Test that failed |
| --- | --- |
| `spatial.rs`: a cell is free even when a part covers it | `ax::spatial::tests::open_rectangles_avoid_every_taken_box_and_stay_inside_the_outline` and `ax::tests::spatial::the_text_view_names_the_part_first_and_offers_only_space_that_no_part_covers` |
| `do_tool.rs`: the board-only ERC skip never applies | `do_tool::feedback::tests::an_edit_that_leaves_only_the_board_unsaved_runs_no_erc_and_one_that_touches_the_schematic_does` |
| `remote.rs`: the attach side asks for ERC after a board-only edit | `session::remote::tests::contract_an_edit_that_leaves_only_the_board_unsaved_asks_for_no_erc` |
| `attach.rs`: a trusted `save` is a proposal again | `shell::attach::tests::a_trusted_run_saves_without_a_proposal_and_the_person_can_still_undo_it` |
| `plugins/run.rs`: a trusted script's file writes are held again | `shell::attach::tests::a_trusted_execute_that_writes_a_file_runs_without_a_proposal` |
| `attach.rs`: `propose` always previews first | `shell::attach::tests::an_edit_in_auto_apply_runs_once_with_no_preview_and_a_no_op_still_says_nothing_changed` |

`the_largest_free_rectangle_is_found_in_a_known_layout` pins the histogram method with a hand-computed answer and was not mutated.

## How to rerun

On the PC seat: `cargo build --locked --bin kelvin-app --bin kelvin`, then `cargo xtask bench-attach --board pic_programmer --mode review|auto|trusted --label NAME --out FILE`. For a before/after, copy the three binaries of the earlier commit to a folder and run its `xtask.exe` with the same `--steps` file.
