# Release 0.2.0, group A-3 (Agents: reach and the agent in the app)

Lead: thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ab1c55ec4-988d-4f69-9ade-72cf29d16c1d` (Sonnet 5.5), MacBook.
Integration branch `int/A-3` (worktree link `~/Honey/kelvin-wt/int-A-3`), cut from `v02` at `051e6bb96`. Seat: `seat-mac` through `~/kelvin-build/mac-seat` (shared with A-1, A-2, R-1 logic); app tests and renders on PC `seat-app1`.
Resume from this file, then `docs/plans/2026-12-09-release/LEAD-BRIEF.md` and `EXECUTION.md`.

## Packages

| Package | Builder | Level | After | State | Lane / branch / batch |
| --- | --- | --- | --- | --- | --- |
| A7c | lead | 2 | S3a (S-2, not in v02 yet), S1a (in v02) | preparing; builds when S3a is in v02 | int/A-3 |
| A6e | Ember | 4 | A2b, A3f (in v02) | lane running | `t3/A6e`, thread `thread:delegated-task:command%3Amcp%3A5f869713-5ce7-4aa5-856c-005849612fe5%3Adelegate-task%3Aa3-lane-a6e-1` |
| A7b | lead | 4 | A2a, A3f (in v02), A3d (A-2 next batch) | waits on A3d | |
| A6a | Ember | 4 | A2a, A3a (in v02), A7c | waits on A7c | |
| A7a | Ember | 4 | A1a, A2a, A3a (in v02), A7c | waits on A7c | |
| A6f | Ember | 5 | A3c (A-2) | todo; may share a lane with A8d | |
| A7d | Ember | 5 | A7a, A7b, A7c, U1a (U-1), W4A (W) | todo | |
| A6b | Ember | 9 | A3c, A4a, A4b, A6a, A8c | late | |
| A6c | Ember | 9 | A3d, A3e, A8c | late | |
| A6d | Ember | 9 | A3c, A8c | late | |

`crates/ax/src/do_tool.rs` and `crates/cli/src/surface.rs` are shared with A-2: check `docs/progress/release-A-2.md` before a lane of this group touches either.

## Decisions

- No paid agent runs (EXECUTION.md section 5). A7a's launch path is proven by test and `--dry`.

## Open

- Nothing yet.
