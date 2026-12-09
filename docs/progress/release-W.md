# Release 0.2.0: group W (the window)

Lead: Sonnet 5.5, thread `thread:delegated-task:...a18e7428-7288-4b69-a754-184766951023`. Orchestrator `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Branch `int/W` in this worktree (`~/Honey/kelvin-wt/int-W`). Seat `seat-app1` (shared with T-C and O-L). Brief: `docs/plans/2026-12-09-release/LEAD-BRIEF.md`.
Resume from this file.

## Packages

| Package | Builder | State | Lane thread | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| W1A | lead (Sonnet) | building | this thread | int/W | |
| W3C | Ember | lane running (started 22:55) | `...3b1b9a5d-6ed2-40c8-a6c9-b0f670c648b6` | t3/W3C | |
| W1B, W1D, W3A | Ember | wait for W1A | | | |
| W1C, W3B, W3D | Ember | wait (W1B; W3A, W3C) | | | |
| W5A | lead (Sonnet) | after W1A, W3A | | | |
| W4A, W5B, W4B, W5C | Ember | levels 4 and 5 | | | |
| W5D | not in this release | | | | |

## Decisions

- W3C takes seat-app1 under cases 1 and 3 of EXECUTION section 4.

## Open
