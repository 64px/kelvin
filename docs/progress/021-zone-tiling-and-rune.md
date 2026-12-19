# Lane 021-zone-tiling-and-rune

Spec: "Lane 5" of `docs/plans/2026-12-19-0.2.1-addendum.md`. Brief: `~/kelvin-build/briefs/021-zone-tiling-and-rune.md`. Evidence: `~/kelvin-build/021/zone-tiling-and-rune/`. Seats: `seat-eng2` (warm engine), `seat-eng` (this lane's cold seat).

Taken over from Sonnet at 2b9f512e9 on 2026-12-19 21:43 (Opus 5.5, high), by the owner's rule for a stalled Sonnet lane.

## State

Done at the honest floor of the addendum, for both parts.

- Zone-fill tiling: not shipped. Tiling one Clipper sweep is not byte-exact (this lane's measurement on jetson and vme-wren below, and the earlier proofs of `perf-pf-fill.md`), so no engine code changed. Fills unchanged: `zones-digest` jetson `e8309666b62c8fe1`, equal to the v02 baseline of 2026-12-08.
- Rune lib tests: they compile (2b9f512e9), but the build is pathological at the opt-level 2 that the workspace gives every non-member crate (40.8 GB RSS, killed while still in codegen), and 25 of 1,992 tests fail. Not a small fix; cause and numbers below.

## Why the previous agent's builds died with 0xffffffff

Not a source error and not memory. `pc-sh` stops processes that an earlier run left in a seat before it starts a new run. Its filter matched the command line against `*target-v02-<seat>*`, so a call on `seat-eng` also matched `target-v02-seat-eng2` and stopped that seat's rustc. `lock-steals.log` shows it: `12-19 21:41:34 seat-eng: ... stopped processes left in the seat by an earlier run: rustc.exe rustc.exe`, the same second in which the `seat-eng2` engine build (`trace-jetson.err`) and the `seat-eng` rune time-passes build both ended with `0xffffffff` (the exit code of `Stop-Process -Force`). Same fault for `seat-app` against `seat-app2`/`seat-app4`.

Fix (outside the repository, `~/kelvin-build/pc-sh`, backup `pc-sh.bak-1219-seatprefix`): the pattern is `*target-v02-<seat>[\/]*`. Checked on the PC: `target-v02-seat-eng2\debug` no longer matches `seat-eng`; `target-v02-seat-eng\debug` and `target-v02-seat-eng/debug` still match.

## Part 1: zone-fill tiling

### Profile (debug build, engine at opt-level 0, PC under other lanes' load)

The lane rule allows only the debug profile on the PC seats, so these timings are of a debug build: the engine is a workspace member and builds at opt-level 0, Clipper included. Share of stages differs from an optimized build (for example `board_index` is 1.72 s here and 0.067 s in the perf build of `perf-pf-fill.md`).

`KELVIN_FILL_TRACE=1 cargo xtask zones-digest <board>` on `seat-eng2`, code of 2b9f512e9:

| board | digest | fill wall | traced op time | ops | concurrency (mean traced ops) |
| --- | --- | ---: | ---: | ---: | ---: |
| jetson-agx-thor-baseboard | `e8309666b62c8fe1` (equal to the v02 baseline of 2026-12-08) | 14.64 s | 43.98 s | 43,001 | 3.14 |
| vme-wren | `c1eb3791925b825a` | 29.75 s | 101.03 s | 45,321 | 3.67 |

jetson, the stages on the critical path (s):

| stage | s |
| --- | ---: |
| first_pass | 8.92 (jobs 7.17, board_index 1.72) |
| first_pass job z105 In2.Cu (longest job) | 4.97: item clearances 1.36 (union of 251,032 vertices 1.04), prune 1.42 (inflate_simplify 99,026 in 0.82), inflate 0.77 (inflate_simplify 85,083 in) |
| refill | 3.45 (wave 0 2.29: z105 1.74, its prune 1.54 with inflate_simplify 99,026 in 0.85; wave 1 1.16: z110 1.05) |
| teardrops | 1.10 |
| reevaluate_flashing | 0.65 |

vme-wren, the stages on the critical path (s):

| stage | s |
| --- | ---: |
| first_pass | 16.74 (jobs 16.53) |
| first_pass job z115 In6.Cu (longest job) | 15.40: prune 6.51 (inflate_simplify 308,947 in 4.11), inflate 2.55 (inflate_simplify 231,589 in), triangulate 2.51 |
| refill | 7.48 (wave 0 6.58: z111 In5.Cu 6.26, its prune 4.26 with inflate_simplify 269,927 in 2.46) |
| teardrops | 2.38 |
| reevaluate_flashing | 2.18 |

Each long job is one chain of Clipper sweeps, each on the output of the one before. The files are `trace-jetson-debug-O0.err` and `trace-vme-debug-O0.err` in the evidence folder.

### Tiling: why it cannot be exact

The invariant is exact: `zones-compare` compares the fill point lists of each layer for equality (`compare_layer` in `xtask/src/zones.rs`), so the vertices, their order and the start point of each ring must equal KiCad's.

This lane's measurement: strip tiling of a clearance inflate. Experiment `scratch_tile_divergence` (an `#[ignore]` engine test, not committed; its source is `scratch/scratch_tile.rs` in the evidence folder): every saved fill layer of at least 20,000 vertices is inflated once whole, and once as 4 vertical strips (each strip clipped with a margin of 4 × the amount, inflated with round corners, max error 5 µm, simplify on, clipped to its strip, the strips united). Output `strip-tiling-divergence.log`:

| board | amount | layers | layers that differ | vertex multiset difference |
| --- | --- | ---: | ---: | --- |
| jetson | 149 µm (the prune amount) | 6 | 6 | 728 vertices against 8,401 in the whole results |
| jetson | 250 µm | 6 | 6 | 685 against 5,948 |
| vme-wren | 149 µm | 7 | 7 | 5,627 against 5,802 |
| vme-wren | 250 µm | 7 | 7 | 4,363 against 4,181 |

Cause: the strip edges cut the polygon edges at points rounded to the integer grid, and the union of the strips keeps those points (they are not exactly collinear) and builds its rings from other events than the whole sweep.

The earlier proofs (`docs/progress/perf-pf-fill.md`, round 2, 2026-12-06): a split of the jetson In2.Cu knockout union into its 1,610 bounding-box components changes 12 ring vertices of 2,240 rings; a polygon far away moves an intersection point by (5, 4) nm because the scanbeams of a part differ from the scanbeams of the whole; the largest component holds 66.9 % of the vertices, so even an exact cluster split would cap that union at 1.31x. A split into Y bands fails too: the active edge list is not sorted after a joined-pair skip, and hot edges pair adjacently on only 8.1 % and 2.1 % of the scanlines of the two largest sweeps.

So the >= 2x target is not reachable with byte-identical fills by tiling, and the addendum's honest floor applies: no speculative complexity shipped. What would still give exact speed is listed in `perf-pf-fill.md` under "Later" (a faster sweep kernel, checkpoints of the sweep for incremental prune); neither fits this lane.

### Non-divergent hot-path wins

None found that the earlier lanes have not taken. The candidate from the profile, reusing the first-pass prune of z105 in refill wave 0 (same vertex count in and out, 99,026 to 75,659), is what the fill memo already does when it is on (the app turns it on; CLI jobs and the gates leave it off); `perf-pf-fill.md` measured the memo on a cold jetson fill at 5.00 s against 5.39 s without it (7 %). On vme-wren the wave 0 prune input differs from the first pass (269,927 against 269,931 vertices), so nothing to reuse there.

## Part 2: `cargo test -p rune --lib`

The compile errors are fixed (2b9f512e9, the previous agent's commit: font paths under `assets/`, `log` as a Windows dependency for the DXBC test, the new `AppSpec` and `FrameTiming` fields in the test literals).

### Build cost (seat-eng)

| build | result |
| --- | --- |
| `cargo rustc -p rune --lib --profile test -- -Ztime-passes`, rune at opt-level 2 (what `cargo test -p rune --lib` does: `[profile.dev.package."*"]` gives every non-member crate opt-level 2) | monomorphization collector 187 s, 2.3 to 10.9 GB; partitioning 93 s, 12.2 GB; codegen to LLVM IR 145 s; `codegen_crate` 478 s; peak RSS 40.8 GB; still running after about 10 minutes, stopped (log `rune-timepasses-o2.log`) |
| `cargo test -p rune --lib --config "profile.dev.package.rune.opt-level=0" --no-run`, cold | 696 s, peak working set of the rustc 26.7 GB |
| test run of that build | 152 s: 1,955 passed, 25 failed, 12 ignored (`rune-o0-test.log`, `rune-o0-failures.txt`) |

Cause of the build cost: `Runtime<S>` (spread over `runtime.rs` and about 20 `impl<S: 'static> Runtime<S>` blocks) is generic over the app state, and the tests call `Runtime::new` at 715 sites with about 290 distinct state expressions (many `struct S`/`State` types local to a test module). Each state type instantiates the whole runtime again. The non-test library instantiates it once per app, so the app build is not affected. A fix is a change of Rune's test design (fewer state types, or a non-generic core in the runtime), not a small edit.

The `--config` override is safe for the build of other crates: it changes only the rune test unit; rune's dependencies stay at opt-level 2. Do not run the plain `cargo test -p rune --lib` on the PC: 40 GB of a memory-tight machine.

### The 25 failing tests

| group | tests | reading |
| --- | ---: | --- |
| focus and modals (`runtime::focus::tests`, `runtime::physical_dispatch::tests`) | 12 | focus lands on `surface` or `modal` where upstream expects the first item. Kelvin changed Rune's focus on purpose (`vendor/rune/KELVIN-CHANGES.md` lines 37 to 41: `autofocus` outside modals, modal opening order, `focus_fallback` only below the root, `preserve_focus_on_press`); the upstream tests assert the old behaviour |
| text editing (`edit::tests`) | 3 | caret stops one or two places off around a pill; Ctrl+K does not empty a pristine hidden multiline field |
| headless rendering (`render::breaker`, `render::layers::rebind_tests`, `render::layers::cache_tests`, `runtime::tests::picture_scale` x2, `runtime::tests::layout_rows`) | 6 | a pipeline with incompatible color targets, no outline store, glyphs not at scale; touches Kelvin's renderer changes (`KELVIN-CHANGES.md` lines 29 to 32) or the Windows adapter |
| platform (`input::keycaps` expects ⌘ on Windows, `text::macos::smoothing` runs on Windows) | 2 | macOS expectations in tests that are not gated to macOS |
| other (`runtime::drop_tests`, `runtime::tests::scroll_children`) | 2 | not read |

Each failure needs a decision per test: Kelvin's changed behaviour is right and the test is stale, or the change broke something. That is not a small fix; it is listed for the orchestrator.

## Remaining

1. Rune: decide the 25 failing tests (table above), and whether the gate runs rune's lib tests at opt-level 0 (`--config "profile.dev.package.rune.opt-level=0"`).
2. Zone fill: nothing in this lane. Exact speed needs a faster Clipper sweep (`perf-pf-fill.md`, "Later").

## Gates and checks (seat-eng2, tree of 2b9f512e9 plus this file, 2026-12-19 22:09 to 22:12)

- `cargo check --workspace --all-targets`: exit 0.
- `cargo xtask comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`: 0 each.
- `python3 ~/kelvin-build/021-size-check.py` (Mac): 0 over.
- `zones-digest`: jetson `e8309666b62c8fe1` (equal to the v02 baseline), vme-wren `c1eb3791925b825a`. No engine code changed in this lane, so `zones-compare` was not rerun.
- No test added, so no break-check.
