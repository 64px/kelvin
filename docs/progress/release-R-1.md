# R-1: autorouter fixes, results, panel, agent contract

Lead thread: t3 worktree `int/R-1`. Orchestrator: thread 7251b570-c231-4f37-b982-72f0ccc27bd5.

| Package | Builder | State | Branch | Batch |
| --- | --- | --- | --- | --- |
| R0a | lead | written (21b34839d), not built | int/R-1 | |
| R0b | lead | written (ffca5a592), not built; takes R0a fixes before its build | t3/R0b (`~/Honey/kelvin-wt/r1-r0b`) | |
| R0d | Ember | waits on R1-S2a (R-2), R0a, R0b | | |
| R0e | Ember | waits on R0b, S3a, S3d (S-2) | | |
| R0c | Ember | waits on R0a, R0b, R0e, W3A | | |
| R1-S10a, S10b | lead | not started | | |
| R1-S10c, S11a, S11b | Ember | not started | | |

## Decisions

- R0b step 5: `Routed.entries` and `Routed.shoved` are left to R0c, their only reader. The R0c brief must name this.
- R0a goes to `v02` only with its batch, so R-2's router baseline on the untouched tree stays clean until then.

## Open

- No build yet: `seat-router` has been held by R-2 lanes since 00:02 on 12-10. Asked the orchestrator for `seat-mac` at 00:45.
- `~/Honey/kelvin-wt/r1-before` (detached at the pre-R0a commit) is for the before probe. Remove it after the probe.
