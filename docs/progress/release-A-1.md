# Release 0.2.0, group A-1 (Agents: the benchmark and review)

Lead: [A-1 lead](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ac6066488-9a96-44de-a2cb-f189dd3b3a2b) (Sonnet 5.5), MacBook.
Integration branch `int/A-1` (worktree link `~/Honey/kelvin-wt/int-A-1`), cut from `v02` at `737c7623b`. Seat: `seat-mac`.
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`. No paid agent runs.

## Packages

| Package | Builder | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- |
| A1a | lead | none | merged into v02 | `int/A-1`, record `done/A1a.md` |
| A1b | Ember | A1a (merged) | batch 2 merged into v02 | `t3/a1b`, record `done/A1b.md` |
| A9c | Ember | A1a, A1b (in int/A-1) | batch 3 merged into v02 | `t3/a9c` from `71a6f94a6`; task `node:delegated-task:command%3Amcp%3A53da640c-68f8-484b-a3bb-f29592719674%3Adelegate-task%3Aa1-lane-a9c-1` |
| A9a | Ember | A3d, A3c, A8c (in v02 at 4fe61fb5f) | lane resumed 2026-12-12 after the owner's pause | `t3/a9a`; task `node:delegated-task:command%3Amcp%3Ac9545b4d-5408-4ee0-b0a6-d9bc948947a0%3Adelegate-task%3Aa1-lane-a9a-1` |
| A9b | Ember | A1a, A9a, A3d, A7b, A3f | waits; decide from `docs/audit/2026-12-09/ax-transcripts.md` or wait for the campaign | |
| A9d | Ember | A1a, A6b, A6c, A7a, A6f | waits | |

## Decisions

- A1a's deviations are in its record.
- `file-size` and `test-bar` fail on `v02` at `0cb1a2c91` (A-2 batch 1): `crates/plugins/src/tests.rs`, `crates/engine/src/core/pcb_tests.rs` grew; `crates/cli/src/replay.rs::a_plan_where_only_the_second_step_answers_says_which` prints. Not A-1's files; told to the orchestrator.
- A1b started before A2a: its `session.rs` switch may conflict with A2a; the lead resolves it at batch time. Review first the fairness of the arms and the runner's caps (package header).
- A1b review (2026-12-10): sent back for a broken kicad-skill (pin regex matches 0 pins, zone recipe exits 139, no SetNet), a non-inferiority rule weaker than the package's, free timed-out runs, runner faults, and the ipc arm lacking the kicad skill. A second failure means the lead takes it.
- A1b reports phantom `kelvin-ax` compile errors in the shared `seat-mac` target and used a private `target-a1b`. Inferred, not verified: two worktrees share artifact names there. Tell the orchestrator with batch 2.
- Before the campaign: build the `xtask` and `kelvin` binaries from a checkout no other build syncs over. `bench-agent` reads its arm skills from the build checkout at run time (`CARGO_MANIFEST_DIR`); on the shared `seat-mac` another group's sync replaces them (a missing folder fails the run).
- Gates need git, so they cannot run inside `mac-seat`'s copy; run the seat-built `xtask` from the worktree.
- A9c's `agent-text` hash will fail once A2a's new text is merged in: the lead recomputes it after merging `v02` and writes the reason line.
- A9c review: the gate parsed `surface.rs` source and broke on A2a; the stop rule would end a night on three graded failures. A second failure means the lead takes it.
- `agent-text` pins the served text. Every later change of that text (any group) needs `agent-text --update` and a reason line in the same commit, or the daily gate fails.
- Batch 4 (2026-12-10): two design-job tests failed on the PC because KiCad's stock libraries there end lines with CRLF and A1a's symbol check wanted LF; every design job would have failed to generate on Windows. Fixed with a test. `seat-mac` alone does not show Windows faults.
- Blocked: A9a on A8c; A9b on A7b and A9a; A9d on A6b, A6c, A6f, A7a. The orchestrator says when they are in `v02`.
- 2026-12-12: the finished lanes' worktrees (a1b, a9c) were removed; their branches stay. Order from here: A9a, A9b, A9d.
