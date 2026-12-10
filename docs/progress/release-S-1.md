# Release 0.2.0, group S-1: files on disk and crashes

Lead: thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Aef65f59f-468d-4410-a384-145077d11fed` (Sonnet 5.5, MacBook). Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Integration branch `int/S-1`, worktree `~/Honey/kelvin-wt/int-S-1`, seat `seat-eng`.

| Package | Builder | State | Branch | Thread | Batch |
| --- | --- | --- | --- | --- | --- |
| S1a | lead | merged into v02 (b01c469d1) | int/S-1 | this thread | 1 |
| S1d | Ember | merged into v02 (b01c469d1) | t3/S1d | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1d-start | 1 |
| S1b | Ember | batch 2 handed over | t3/S1b | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1b-start | 2 |
| S1c | Ember | lane done (batch-built), reviewed, lead fixes a97216a1c | t3/S1c | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1c-start | 3 |
| S2a | Ember | lane done (batch-built), reviewed, lead fixes 239928e1f | t3/S2a | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s2a-start | 3 |
| S1e | Ember | lane done (batch-built), reviewed, lead fix dd6e32eb6 | t3/S1e | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1e-start | 3 |
| S2b | Ember | lane done (batch-built), reviewed | t3/S2b | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s2b-start | 3 |

## Decisions

- S1a: the lock holder takes a shared OS lock and a probe asks for it exclusively (an exclusive holder would stop KiCad and Kelvin from reading the owner on Windows). The CLI and `kelvin mcp` never take over another user's or host's lock. `kelvin pcb update|stitch --dry-run` and a table-only `pcb stackup` claim nothing. `open` of the open design reloads when its files changed on disk.
- S1a: `live_holder` of the package is not added (no caller); `held_by_other_process` covers it.
- S1a touched outside its list: `core/engine_apply.rs` (renote after file ops), `shell/workspace/shared.rs` ("Keep this copy" now accepts the other tab's change), three old tests that saved over an outside change.

## Open

- `seat-eng` is shared with group S-2 and often busy; waits of 20 to 60 minutes.
