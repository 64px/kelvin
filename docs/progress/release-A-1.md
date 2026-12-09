# Release 0.2.0, group A-1 (Agents: the benchmark and review)

Lead: [A-1 lead](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ac6066488-9a96-44de-a2cb-f189dd3b3a2b) (Sonnet 5.5), MacBook.
Integration branch `int/A-1` (worktree link `~/Honey/kelvin-wt/int-A-1`), cut from `v02` at `737c7623b`. Seat: `seat-mac`.
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`. No paid agent runs.

## Packages

| Package | Builder | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- |
| A1a | lead | none | batch 1 handed over | `int/A-1`, record `done/A1a.md` |
| A1b | Ember | A1a in v02; rebase on A2a for `crates/cli/src/session.rs` | waits | |
| A9c | Ember | A1a, A1b | waits | |
| A9a | Ember | A3d, A3c, A8c (group A-2) in v02 | waits | |
| A9b | Ember | A1a, A9a, A3d, A7b, A3f | waits; decide from `docs/audit/2026-12-09/ax-transcripts.md` or wait for the campaign | |
| A9d | Ember | A1a, A6b, A6c, A7a, A6f | waits | |

## Decisions

- A1a's deviations are in its record.
- `file-size` and `test-bar` fail on `v02` at `0cb1a2c91` (A-2 batch 1): `crates/plugins/src/tests.rs`, `crates/engine/src/core/pcb_tests.rs` grew; `crates/cli/src/replay.rs::a_plan_where_only_the_second_step_answers_says_which` prints. Not A-1's files; told to the orchestrator.
