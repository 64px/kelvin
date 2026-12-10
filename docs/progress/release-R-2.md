# Release 0.2.0, group R-2 (autorouter core, stages A and B)

Lead: Sonnet 5.5 thread on the MacBook. Branch `int/R-2` (worktree link `~/Honey/kelvin-wt/int-R-2`). Seat: `seat-router`, shared with R-1.
Orchestrator: thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.

## Packages

| Package | Builder | State | Lane / branch | Batch |
| --- | --- | --- | --- | --- |
| R1-S2a | lead | built; harness tests pass, each seen failing; baseline running | int/R-2 | 1 |
| R1-S2b | lead | built, quality rows in the ledger; tests pass, each seen failing | int/R-2 | 1 |
| R1-S2c (+ S2a step 9) | Ember | accepted | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-s2c-1), t3/R1-S2c | 1 |
| R1-S1d | Ember | accepted | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-s1d-1), t3/R1-S1d | 1 |
| R1-S2d | Ember | merged for batch 2; Java 25 lookup merged; step 7 (Freerouting table) not run: the lane stopped while the seat was held, the lead runs it after the baseline | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-s2d-1), t3/R1-S2d | 2 |
| R1-gate | Ember | merged for batch 2 with one lead fix (`--close` fails on loaded speed rows); step 5 not done by the orchestrator's ruling | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-gate-1), t3/R1-gate | 2 |
| R1-S1a | lead | built on v02 with R0a and R0b, tests each seen failing, board proof run; waits for the orchestrator | int/R-2 | 3 |
| R1-S1b, S1c, S3a, S4a, S3b, S3c, X1, S5a, S9a | lead | todo | | |
| R1-S4b, S5b, S9b | Ember | todo | | |

## Decisions

- Harness lives in `xtask/src/router_bench.rs` plus `router_bench/{child,rows,strip,record,reasons,compare,ledger}.rs`; `child.rs` is one file more than the package names.
- Stop and nudge rows run as `route-bench whole --set stop|nudge` or `--row NAME`; the package names no subcommand for them.
- Fixture boards are `xtask/fixtures/router/<name>.kicad_pcb` with `<name>.kicad_pro` (S2c builds them).
- `vme.ddr4_24` has 22 nets, `thor.bga32` uses J1 (no BGA-marked footprint): both noted in the ledger header.
- `check --close` also fails on a row that was not measured (the package says "red"; an unmeasured row must not close a stage).
- S2b: pair pitch for `coupled_share` is the P net's class width plus gap (the router tool's rule-area sizes are not opened in the scorer); the board minimum clearance for the DFM margin is read from the `.kicad_pro`; plane state at a sample is the first filled zone on either adjacent copper layer.
- S2b: the scorer reports `bend_ratio`, `diag_cross_ratio`, `via_ratio`, `length_ratio`, `skew_mm` (worst pair), `coupled_share` (lowest pair) as scalars under `quality.result` for the ledger.
- `seconds_check` is the route call's time minus field stamp, search and lay times (planning, checks, length closing), until R0b's phases exist.

## Open

- Step 10 baseline: restarted 2026-12-10 about 01:15 on the PC (harness commit bc401fa48; the first run compared nets by code and was thrown away), router code unchanged, `C:/kelvin-build/bench-r2/baseline.sh` (log `baseline.log`, one folder and `.done` marker per set; `DONE` at the end). Start it again with `ssh win-pc "bash C:/kelvin-build/bench-r2/baseline.sh"` held open from a local nohup: finished sets are skipped. Router code = v02 at d3c8364ae (before R0a; only `share_of` made public). The binary `bench-r2/xtask-base.exe` is frozen: never rebuild it from a newer tree. v02 with R0a is merged into int/R-2 since 04:06. Small, partial, stop, nudge, medium and large are done (large: the `video` row fails with `board.merge_autorouted: no item has id ...`); xl is running.
- Batch 1 sent to the orchestrator at e764dcc7c: S2a, S2b, S2c, S1d. v02 up to A-2 batch 2 is in it.
- When the baseline is DONE: re-run the three partial rows on a harness holding d58a1ae4f built over bc401fa48 (router unchanged), write `docs/release/router-bench-baseline.jsonl`, send the table.
- Batch 2 sent 2026-12-10 04:16 at int/R-2 with S2d (without the step 7 table) and the gate.
- Batch 2 is merged into v02 (1478229ce). Rulings: no per-merge router run; the `video` merge_autorouted failure went to R-1 (R0b); xtask's kelvin-render dependency is logged for the final pass.
- Batch 1 is merged into v02. Freerouting is on the PC now (`C:/kelvin-build/freerouting/freerouting-2.6.0.jar`, Java at `C:/kelvin-build/jdk25`): the S2d lane runs step 7. It runs only on the PC, headless, never on the MacBook.
- R1-S1a, S1b, S1c and every package after them wait on R0a and R0b of group R-1.
