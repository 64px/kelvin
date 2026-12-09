# Release 0.2.0, group R-2 (autorouter core, stages A and B)

Lead: Sonnet 5.5 thread on the MacBook. Branch `int/R-2` (worktree link `~/Honey/kelvin-wt/int-R-2`). Seat: `seat-router`, shared with R-1.
Orchestrator: thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.

## Packages

| Package | Builder | State | Lane / branch | Batch |
| --- | --- | --- | --- | --- |
| R1-S2a | lead | code written, first build pending | int/R-2 | 1 |
| R1-S2b | lead | todo | | |
| R1-S2c | Ember | todo, starts when the S2a skeleton is on int/R-2 | | |
| R1-S1d | Ember | todo, starts with S2c | | |
| R1-S2d | Ember | todo, after S2a S2b | | |
| R1-gate | Ember | todo, after S2a-d | | |
| R1-S1a | lead | waits on R-1: R0a R0b | | |
| R1-S1b, S1c, S3a, S4a, S3b, S3c, X1, S5a, S9a | lead | todo | | |
| R1-S4b, S5b, S9b | Ember | todo | | |

## Decisions

- Harness lives in `xtask/src/router_bench.rs` plus `router_bench/{child,rows,strip,record,reasons,compare,ledger}.rs`; `child.rs` is one file more than the package names.
- Stop and nudge rows run as `route-bench whole --set stop|nudge` or `--row NAME`; the package names no subcommand for them.
- Fixture boards are `xtask/fixtures/router/<name>.kicad_pcb` with `<name>.kicad_pro` (S2c builds them).
- `vme.ddr4_24` has 22 nets, `thor.bga32` uses J1 (no BGA-marked footprint): both noted in the ledger header.
- `check --close` also fails on a row that was not measured (the package says "red"; an unmeasured row must not close a stage).
- `seconds_check` is the route call's time minus field stamp, search and lay times (planning, checks, length closing), until R0b's phases exist.

## Open

- Step 10 baseline: not run yet.
- Step 9 ledger seeding: Ember lane.
- Step 11 `docs/bench/router.md`: not written.
