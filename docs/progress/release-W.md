# Release 0.2.0: group W (the window)

Lead: Sonnet 5.5, thread `thread:delegated-task:...a18e7428-7288-4b69-a754-184766951023`. Orchestrator `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Branch `int/W` in this worktree (`~/Honey/kelvin-wt/int-W`). Seat `seat-app1` (shared with T-C and O-L). Brief: `docs/plans/2026-12-09-release/LEAD-BRIEF.md`.
Resume from this file.

## Packages

| Package | Builder | State | Lane thread | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| W1A | lead (Sonnet) | done; batch 1 (follow-ups in batch 2: search field, spacing tokens, file-size) | this thread | int/W | 1 |
| W3C | Ember | done; lead fixes | `...W-lane-W3C` | t3/W3C | 2 |
| W1D | Ember | done; lead fixes | `...W-lane-W1D-1` | t3/W1D | 2 |
| W1B | Ember | done; lead fixes; macOS code compiled on the Mac by the orchestrator | `...W-lane-W1B-1` | t3/w1b-native-menu-bar | 2 |
| W3A | Ember | done; lead fixes; batch 3 sent (61e3af5b9) | `...W-lane-W3A-1` | t3/W3A | 3 |
| W1C | Ember | done; lead fixes; merged into int/W, tested; its macOS code not compiled | `...W-lane-W1C-1` | t3/W1C | 3 |
| W3B | Ember | lane done; lead merge fix 6e16f5f8d; needs the newest int/W, a build and renders | `...W-lane-W3B-1` | t3/w3b-checks-panel | 4 |
| W3D | Ember | lane done; lead fix; merged into t3/w3b-checks-panel for batch 4 | `...W-lane-W3D-1` | t3/W3D | 4 |
| W5A | lead (Sonnet) | built, in test | this thread | t3/w5a-split (`~/Honey/kelvin-wt/w5a`) | 4 or 5 |
| W4A, W5B, W4B, W5C | Ember | levels 4 and 5 | | | |
| W5D | not in this release | | | | |

## Decisions

- W3C takes seat-app1 under cases 1 and 3 of EXECUTION section 4.
- `pc-sh <lane>` always snapshots `~/Honey/kelvin-wt/<lane>`, whatever the current folder is.
- The seat is Windows, and the title bar has macOS geometry only on macOS. macOS-layout pictures come from a scratch worktree (lane `int-W-mac`) with an uncommitted patch that turns the `cfg!(target_os = "macos")` checks on in `titlebar.rs`, `main.rs` and Rune's `headless_chrome`.
- W3A fills `Frame::{sidebar, inspector, dock}`, removes `crowds_right_column`, and takes over the bar's sidebar toggle (it calls `Action::ToggleLayers` today). `canvas_origin` and the gerbview warp fallback assume the canvas starts at x = 0.

## Open
- Batch 3 sent: int/W 61e3af5b9, 245 app tests and 9 canvas tests passed, every gate 0.
- Batch 4: t3/w3b-checks-panel (`~/Honey/kelvin-wt/W3B`) holds W3B, W3D and int/W. Next: build, render the checks and rail scenes, verdicts.
- Proofs that need a Mac window (W1B menu bar, W1D frame and edited dot) go to L2.
- Run `cargo xtask file-size` and `theme-check` in every batch.
- Batch 2 merged by the orchestrator from 6d73f45bf (v02 a897e743e). The later `53a728a74` recheck passed (77 app tests, every gate 0); it was not merged.
- Before each batch: merge v02 into int/W and check `git diff v02 int/W -- README.md` is empty (README waits for the release pass).
- W1C in batch 3: macOS `application:openURLs:` code needs a Mac compile and the by-hand proofs (SHELL-04, -06, -07). Its tests: 20 passed on seat-app2, three new ones seen failing when broken.
