# Release 0.2.0: group W (the window)

Lead: Sonnet 5.5, thread `thread:delegated-task:...a18e7428-7288-4b69-a754-184766951023`. Orchestrator `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Branch `int/W` in this worktree (`~/Honey/kelvin-wt/int-W`). Seat `seat-app1` (shared with T-C and O-L). Brief: `docs/plans/2026-12-09-release/LEAD-BRIEF.md`.
Resume from this file.

## Packages

| Package | Builder | State | Lane thread | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| W1A | lead (Sonnet) | built, tests pass; judging pictures | this thread | int/W | 1 |
| W3C | Ember | done by lane; lead fixed 4 review findings on t3/W3C (e.g. render drew 0 violations on broken rules); needs seat run of the new tests and 6 tests seen failing | `...3b1b9a5d-6ed2-40c8-a6c9-b0f670c648b6` | t3/W3C | 2 |
| W1B, W1D, W3A | Ember | wait for W1A | | | |
| W1C, W3B, W3D | Ember | wait (W1B; W3A, W3C) | | | |
| W5A | lead (Sonnet) | after W1A, W3A | | | |
| W4A, W5B, W4B, W5C | Ember | levels 4 and 5 | | | |
| W5D | not in this release | | | | |

## Decisions

- W3C takes seat-app1 under cases 1 and 3 of EXECUTION section 4.
- `pc-sh <lane>` always snapshots `~/Honey/kelvin-wt/<lane>`, whatever the current folder is.
- The seat is Windows, and the title bar has macOS geometry only on macOS. macOS-layout pictures come from a scratch worktree (lane `int-W-mac`) with an uncommitted patch that turns the `cfg!(target_os = "macos")` checks on in `titlebar.rs`, `main.rs` and Rune's `headless_chrome`.
- W3A fills `Frame::{sidebar, inspector, dock}`, removes `crowds_right_column`, and takes over the bar's sidebar toggle (it calls `Action::ToggleLayers` today). `canvas_origin` and the gerbview warp fallback assume the canvas starts at x = 0.

## Open
