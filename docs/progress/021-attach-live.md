# 0.2.1 lane attach-live: the speed of the live attach loop

Plan: `docs/plans/2026-12-18-attach-agent-efficiency.md` (ranks 3, 4, 9, 6). Branch `021-attach-live`. Builds and tests ran on the PC seat `seat-app2` through `pc-sh`; nothing ran on the Mac.

## Measurement driver

`cargo xtask bench-attach [--board NAME] [--mode review|auto|trusted] [--kelvin BIN] [--steps FILE] [--label TEXT] [--out FILE]` (`xtask/src/bench_agent/app/drive.rs`, commits 0c7bda940 and 02e4e5aa5). It copies a demo board, starts the benchmark host (`kelvin-app --bench-agent-host`, which accepts every proposal at once), starts `kelvin mcp --attach PORT` against it, speaks MCP JSON-RPC through the real attach wire, and sends a fixed list of calls. For each call it records wall time, reply bytes and tokens (bytes / 4), picture bytes and tokens (width x height / 750). For the run it records the peak working set and the CPU seconds of the process tree (`xtask/src/proc_stats.rs`, 20 ms polling), and the sha256 of the saved board. `--out FILE` also writes `FILE.replies.json` with every reply text, so two runs compare reply for reply.

The scenario `pic_programmer` (63 parts, 370 tracks, one GND pour): `summary`, `focus-u1`, `move-1` and `move-2` (C1 by 1 mm and back), `place-4` (C2, C4, C5, C6 by 0.05 mm), `route` (rip up the first net of 2 to 12 tracks and `board.autoroute` it), `verify` (`open {check: true}`), `render`, `save`.

## Decisions

1. **Trusted is a third agent mode, not a change of Auto-apply.** Review stays the default, Auto-apply keeps its meaning (the owner chose it), and a person who trusts the session picks Trusted in the mode menu. Trusted runs the agent's `save`, `render` with `save`, plugin scaffold and a script's file writes inside the project without a proposal. Version control and project-file writes of an attached agent and a Python plugin run stay held. Out-of-project paths stay refused by the existing path checks. The run card keeps "undo run". Entry in `docs/deviations.md`.
2. **The saved-file baseline is cached by file content, never by size or time.** The test `the_saved_check_keys_on_what_the_files_say_and_not_on_their_size_or_time` (commit 69f5edb97) forbids a stat key: a same-size, same-second rewrite must not be missed. The cache (`SavedCache` in `crates/engine/src/ax/saved.rs`, 4 entries) keeps the report and the rule state by (open file pair, check args, files, content hash of the asked files and the files that the saved engine opened). A hit still reads and hashes the files (a few ms) and skips `Engine::open` plus the full check.
3. **ERC is skipped only for the default or `both` verify of a call that does not save, when the unsaved files are only board or custom-rule files.** `verify: "erc"`, `save`, and any unsaved schematic or project file run it as before. Entry in `docs/deviations.md`.
4. **No incremental scene DRC for the default verify.** `Scope::Board` DRC bypasses the maintained `Scene` on purpose (`crates/engine/src/ax/check.rs`): the `Scene` keeps only the `MAINTAINED` providers and an area-scoped run skips 18 board-wide codes (`REGION_SKIPS`). A scene result cannot equal a full check, and an incremental check that can disagree with a full one is a bug by the brief. The live full DRC stays.
5. **`propose()` (preview, then run again) does not serve `do {code}`**, the call that agents use. `do` goes through the wire tool `execute`, one run. It serves `edit`, the command tools and mixed plans. Those now apply once in Auto-apply and Trusted (no preview thread, no `aside()` clone); an edit that changes nothing still answers `applied: false`.
6. **The review strip waits for 1.5 s without a step.** `review_tick` rendered a 1440 px strip for each new revision while a run card existed. It now waits until the agent has been quiet for 1.5 s and then renders once. The ghost diff is no longer computed for a script that auto-commits without files.
7. **`.history` non-blocking is for file mode only.** `before_write()` of `crates/cli/src/recovery.rs` belongs to the `kelvin mcp` session without `--attach`; the attach `Remote` has no `Recovery`. Not changed here.
8. **Wire polling stays at 100 ms and 20 ms.** The plan names these two values as jitter. They are not: the reply wait is `recv_timeout`, which wakes the moment the reply is ready, so the values only bound how late a `cancel` line is seen. A first change to 4 ms and 1 ms was measured (A/B run 2: `summary`, `focus-u1` and the nothing-changed `do` went from 2 to 15 ms up to 22 to 30 ms) and reverted: on Windows a 1 ms socket read timeout rounds up to a timer tick of about 15 ms, and the host answers on a 5 ms tick, so the wait loop slept a full tick on most calls. A reader thread would be the real change; reads cost 5 to 30 ms, so it is not worth it here.

## Numbers

Conditions: debug build (the only profile the lane may use), the Windows PC while other lanes built on it (so absolute times swing by up to 2x), `pic_programmer`, the benchmark host (`kelvin-app --bench-agent-host`, 5 ms event loop, no window, software rendering). Before = `02e4e5aa5` (the driver commit; nothing else of this lane), after = this branch. Three runs of each, interleaved (before, after, before, after, ...), the tables give the minimum and the median of the three. The same scenario file drives both (`--steps`), so the before binary answers an unknown `look` argument with an error on `look-text`.

What the tables say (final build; two earlier A/B runs of builds with the 4 ms wire wait are described under decision 8 and are not used):

- A `do` that edits and checks (default verify) takes 15 to 33 % less: `move-1` 2047 to 1703 ms (the first edit of a session still pays the one saved-file read), later moves 1968 to 1371 ms, `place-4` 2015 to 1380 ms, `route` 3462 to 2855 ms, `save` 2288 to 1864 ms (review mode, minimum of three). `move-drc` (DRC only) shows the saved-baseline cache alone: 1616 to 926 ms (-43 %).
- Reads are unchanged (`focus-u1` 15 ms before and after; `summary` within noise).
- The floor of a `do` is now about 1.0 s: `move-none` (`verify: "none"`) costs the same before and after, 1.0 s, and is the zone refill of the one GND pour (`zone fill: refilled 1 in this step (GND)`). The refill runs because DRC reads zones as filled. A lazy refill would only help `verify: "none"` bursts; see "Not done".
- An edit reply is 17 to 25 tokens shorter (148 to 123 for a move) because the ERC block is gone. The DRC block and its delta are identical (see below).
- CPU of the process tree: 38.1 s before, 30.5 s after in review mode (-20 %), 37.1 to 30.0 s in auto (-19 %); peak working set 546 MiB before, 539 MiB after. The changes that remove CPU work are the review strip (a 1440 px diff picture per revision, now drawn once after 1.5 s of quiet), the ghost diff that auto-apply computed and threw away, and the saved check that ran up to four times per edit; the run did not split the CPU between them.
- `look: "text"` for U1: 1159 bytes, 290 tokens, 4 to 18 ms. The picture of the same focus is 541 tokens (38 KB PNG), 142 to 181 ms once the renderer is warm. The first picture of a session costs 3 to 12 s here depending on the load of the PC (device and renderer creation in a headless session 0, software adapter) and is unchanged.
- `tools/list` is 25 bytes longer (`look` enum in the `render` schema); `initialize` and the instructions are unchanged.


### mode review: 3 runs before, 3 runs after (ms, min / median)

| step | before min | before med | after min | after med | change (min) | bytes before | bytes after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| summary | 9 | 17 | 6 | 9 | -32% | 682 | 682 |
| focus-u1 | 15 | 15 | 15 | 15 | -1% | 1153 | 1153 |
| move-1 | 2047 | 2085 | 1703 | 1719 | -17% | 589 | 493 |
| move-2 | 1968 | 2132 | 1371 | 1443 | -30% | 589 | 493 |
| noop | 10 | 12 | 8 | 17 | -20% | 9 | 9 |
| move-none | 1035 | 1082 | 1068 | 1097 | +3% | 238 | 238 |
| move-drc | 1616 | 1680 | 926 | 939 | -43% | 495 | 495 |
| place-4 | 2015 | 2085 | 1380 | 1422 | -32% | 591 | 497 |
| route | 3462 | 3582 | 2855 | 2886 | -18% | 1027 | 925 |
| verify | 144 | 145 | 144 | 150 | -0% | 958 | 958 |
| render | 3721 | 4241 | 3317 | 4489 | -11% | 113 | 113 |
| render-2 | 142 | 203 | 181 | 184 | +28% | 135 | 135 |
| look-text | - | - | 18 | 19 | new | - | 1159 |
| save | 2288 | 2364 | 1864 | 1975 | -19% | 459 | 459 |

Steps both runs have, without the first render: before min 15377 / median 15417 ms, after min 11672 / median 11784 ms.
Process tree CPU seconds: before min 38.1, after min 30.5. Peak working set MiB: before max 546, after max 539.
Saved board sha256 values over all runs: 5b906f903abd

### mode auto: 3 runs before, 3 runs after (ms, min / median)

| step | before min | before med | after min | after med | change (min) | bytes before | bytes after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| summary | 10 | 12 | 16 | 18 | +63% | 682 | 682 |
| focus-u1 | 15 | 16 | 15 | 16 | +2% | 1153 | 1153 |
| move-1 | 1951 | 2159 | 1656 | 1671 | -15% | 589 | 493 |
| move-2 | 1996 | 2058 | 1428 | 1635 | -28% | 587 | 493 |
| noop | 12 | 15 | 5 | 11 | -57% | 9 | 9 |
| move-none | 987 | 1058 | 1092 | 1100 | +11% | 238 | 238 |
| move-drc | 1642 | 1674 | 906 | 950 | -45% | 495 | 493 |
| place-4 | 1986 | 2008 | 1322 | 1368 | -33% | 593 | 497 |
| route | 3453 | 3485 | 2796 | 3005 | -19% | 1029 | 933 |
| verify | 130 | 140 | 139 | 146 | +6% | 958 | 958 |
| render | 3421 | 3445 | 3684 | 4368 | +8% | 113 | 113 |
| render-2 | 143 | 171 | 156 | 181 | +9% | 135 | 135 |
| look-text | - | - | 5 | 8 | new | - | 1159 |
| save | 2345 | 2547 | 1605 | 1914 | -32% | 459 | 459 |

Steps both runs have, without the first render: before min 15046 / median 15864 ms, after min 11197 / median 12171 ms.
Process tree CPU seconds: before min 37.1, after min 30.0. Peak working set MiB: before max 557, after max 540.
Saved board sha256 values over all runs: 5b906f903abd

### mode trusted (after only, ms, min / median)

| step | min | median |
| --- | ---: | ---: |
| summary | 5 | 12 |
| focus-u1 | 15 | 15 |
| move-1 | 1680 | 1691 |
| move-2 | 1365 | 1375 |
| noop | 7 | 16 |
| move-none | 1022 | 1099 |
| move-drc | 910 | 913 |
| place-4 | 1355 | 1441 |
| route | 2739 | 2857 |
| verify | 136 | 139 |
| render | 3538 | 4957 |
| render-2 | 182 | 186 |
| look-text | 4 | 7 |
| save | 1821 | 1862 |


### Equality of the checks and of the files

- The saved board after the whole scenario has the same sha256 before and after, in every mode and every run: `5b906f903abd...` (all 3 + 3 + 3 + 3 + 3 runs, `saved_board_sha256` in each `ab-*.json`). The scenario ends in a real save (`persisted: true`, the board is written).
- Reply for reply (`ab-base-review-1.replies.json` against `ab-new-review-1.replies.json`, kept in `~/kelvin-build/021/attach-live/ab/`): `summary`, `focus-u1`, `render` are byte-identical; for each edit the DRC block (`errors`, `warnings`, `worse`, `since_previous`, `unchanged_warnings`, `coverage`) is identical, including `place-4` and `route` with their `unconnected_items` spots. What differs: the `erc` block is absent after board-only edits; `library_checks` and `revision` move from the `verify` level into the `drc` block because only one check is present (the same shape as `verify: "drc"`); the `job:` line (a job id that the app gives to a call that runs longer than about 2 s) is present before and missing after on calls that got faster than that. The review, auto and trusted replies of the new build equal each other except timings and the job id.
- The unit test `unchanged_saved_files_are_checked_once_and_a_changed_file_is_read_again` runs the engine counter: an unchanged file set is not checked again, a one-byte layer change in the board is.

### Tests (PC, seat-app2, this branch)

| Set | Command | Result |
| --- | --- | --- |
| engine | `cargo te -- ax::tests::saved ax::spatial::tests ax::tests::spatial` | 13 passed |
| ax | `cargo test -p kelvin-ax --lib -- do_tool::` | 64 passed |
| cli | `cargo test -p kelvin-cli -- session::remote` | 10 passed |
| app | `cargo test -p kelvin-app -- shell::attach shell::agentbar` | 79 passed, 4 ignored (not this lane's) |

New tests: `ax::tests::saved::unchanged_saved_files_are_checked_once_and_a_changed_file_is_read_again`, `ax::tests::spatial::the_text_view_names_the_part_first_and_offers_only_space_that_no_part_covers`, `ax::spatial::tests::{open_rectangles_avoid_every_taken_box_and_stay_inside_the_outline, the_largest_free_rectangle_is_found_in_a_known_layout}`, `do_tool::feedback::tests::an_edit_that_leaves_only_the_board_unsaved_runs_no_erc_and_one_that_touches_the_schematic_does`, `session::remote::tests::contract_an_edit_that_leaves_only_the_board_unsaved_asks_for_no_erc`, `shell::attach::tests::{a_trusted_run_saves_without_a_proposal_and_the_person_can_still_undo_it, a_trusted_execute_that_writes_a_file_runs_without_a_proposal, an_edit_in_auto_apply_runs_once_with_no_preview_and_a_no_op_still_says_nothing_changed}`.

Seen failing: the spatial test failed on the first run (`left: "P3" right: "U1"`: `Box2I::squared_distance` is KiCad's one-sided port and gave 0 to everything right of or below a box; the order now uses the true gap, `gap` in `spatial.rs`) and the overlap check of the open-rectangle test failed once (`Box2I::intersects` counts a shared edge). The mutation runs for the other tests are in `## Mutation proofs`.

### Snapshot

`~/kelvin-build/021/attach-live/snap-agent-bar-mode-menu.png` (scene `agent-bar-mode-menu`, 1440x900 at scale 2, from the build of this branch): the mode menu lists Review (checked), Auto-apply and Trusted with their lines; nothing clips and the access line below it is unchanged. Judged by eye.

## Not done, with the reason

- **Incremental scene DRC for the default verify** (rank 4, item 2): decision 4. A scene result cannot equal the full check.
- **Speculative background check and a zero-wait save** (rank 4, item 2): needs a cancel-and-join protocol between the attached app and the CLI, and `save` must still run the full gated check. The save step costs 2.0 s here (first ERC of the session is cold); not touched.
- **Lazy zone refill** (rank 4, item 3): DRC, render and save read zones as filled, so each of them would need a forced refill first, and the refill of a script's draft (`refill_damaged` in `crates/engine/src/core/draft.rs`) only knows the edits of that script. Only `verify: "none"` bursts would gain (about 1.0 s per call on `pic_programmer` in a debug build). A stale pour read by DRC is a wrong answer, so this waits for its own slice with a forced-refill seam.
- **`.history` baseline not blocking** (rank 4, item 4): decision 7, file mode only.
- **Parallel reads and a multiplexed wire** (rank 9, items 1 and 2): reads cost 5 to 30 ms each here against 1 to 3 s for an edit, so the wire saves at most about 100 ms of a turn, and the single-flight `Views` and the engine on the UI thread would have to change for it. The 4 ms answer wait is the part that costs nothing.
- **Stagnation cutoff for autoroute** (rank 9, item 3): `crates/engine/src/core/pcb_route_auto_job.rs` already has a `stalled` state and a ladder; the routing lane owns it. The progress tick stays at 2 s.
- **Shared app GPU for `render`** (rank 6): the first picture pays 9 to 12 s in this session-0 environment and 0.14 s afterwards; a window with a real adapter is needed to prove a gain, and a warm-up at connect would add RAM for the agents that never draw.
- **Throttled `refresh_after` on the UI thread** (rank 3, item 5) and moving the script off the frame loop: no effect is visible in a headless host, so there is nothing to measure it with.

## Mutation proofs

Each new test was run on the PC against the code with one changed line, and failed; the line was then restored (the checkout stayed clean).

| Changed line | Test that failed |
| --- | --- |
| `saved.rs`: a hit needs `false` in place of the content equality of the asked files | `ax::tests::saved::unchanged_saved_files_are_checked_once_and_a_changed_file_is_read_again` |
| `saved.rs`: a hit always (`true` in place of both content equalities) | the same test (a rewritten board must be checked again) |
| `spatial.rs`: a cell is free even when a part covers it | `ax::spatial::tests::open_rectangles_avoid_every_taken_box_and_stay_inside_the_outline` and `ax::tests::spatial::the_text_view_names_the_part_first_and_offers_only_space_that_no_part_covers` |
| `do_tool.rs`: the board-only ERC skip never applies | `do_tool::feedback::tests::an_edit_that_leaves_only_the_board_unsaved_runs_no_erc_and_one_that_touches_the_schematic_does` |
| `remote.rs`: the attach side asks for ERC after a board-only edit | `session::remote::tests::contract_an_edit_that_leaves_only_the_board_unsaved_asks_for_no_erc` |
| `attach.rs`: a trusted `save` is a proposal again | `shell::attach::tests::a_trusted_run_saves_without_a_proposal_and_the_person_can_still_undo_it` |
| `plugins/run.rs`: a trusted script's file writes are held again | `shell::attach::tests::a_trusted_execute_that_writes_a_file_runs_without_a_proposal` |
| `attach.rs`: `propose` always previews first | `shell::attach::tests::an_edit_in_auto_apply_runs_once_with_no_preview_and_a_no_op_still_says_nothing_changed` |

`the_largest_free_rectangle_is_found_in_a_known_layout` pins the histogram method with a hand-computed answer and was not mutated.

## How to rerun

On the PC seat: `cargo build --locked --bin kelvin-app --bin kelvin`, then `cargo xtask bench-attach --board pic_programmer --mode review|auto|trusted --label NAME --out FILE`. For a before/after, copy the three binaries of the earlier commit to a folder and run its `xtask.exe` with the same `--steps` file.
