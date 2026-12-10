# R-1: autorouter fixes, results, panel, agent contract

Lead thread: t3 worktree `int/R-1`. Orchestrator: thread 7251b570-c231-4f37-b982-72f0ccc27bd5.

| Package | Builder | State | Branch | Batch |
| --- | --- | --- | --- | --- |
| R0a | lead | passed, handed over | int/R-1 | 1 |
| R0b | lead | built, 219 engine router tests pass with int/R-1 merged; numbers and snapshots left | t3/R0b (`~/Honey/kelvin-wt/r1-r0b`) | |
| R0d | Ember | waits on R1-S2a (R-2), R0a, R0b | | |
| R0e | Ember | waits on R0b, S3a, S3d (S-2) | | |
| R0c | Ember | waits on R0a, R0b, R0e, W3A | | |
| R1-S10a, S10b | lead | not started | | |
| R1-S10c, S11a, S11b | Ember | not started | | |

## Decisions

- R0b step 5: `Routed.entries` and `Routed.shoved` are left to R0c, their only reader. The R0c brief must name this.
- R0a goes to `v02` only with its batch, so R-2's router baseline on the untouched tree stays clean until then.

## R0a numbers (seat-router, 12-10)

| Board | Completion | Vias | Time (s) | Note |
| --- | --- | --- | --- | --- |
| probe pic_programmer from nothing (debug) | 80/86 to 83/86 | 0 to 2 | 69 | JP1.2 narrowed to 0.35 mm |

route-bench before/after: batch 2.

## Open

- R0a route-bench table (small, medium, ddr4) at int/R-1 head.
- Remove `~/Honey/kelvin-wt/r1-before` once the before numbers are no longer needed.
