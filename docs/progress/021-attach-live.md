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
8. **Wire polling**: the reply wait was 100 ms and the cancel poll 20 ms, so a reply could sit for up to 100 ms after it was ready. Now 4 ms and 1 ms.

## Numbers

(see below, filled in with the runs)

## Remaining

(see below)
