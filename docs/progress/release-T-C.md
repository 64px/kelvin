# Release 0.2.0, group T-C (tools, keys, convenience)

Lead: `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A0ccfb9ed-2821-41ca-b222-cfb3d4d264c4` (Claude Sonnet 5.5, MacBook). Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Integration branch `int/T-C` (symlink `~/Honey/kelvin-wt/int-T-C`). Seats: `seat-app1` (app, shared with W and O-L), `seat-eng` (engine, shared with S-1, S-2).
Build: `PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-T-C 'export KELVIN_REF=D:/kelvin/ref; <cmd>'`; exit 76 = busy, retry. The repo is not rustfmt-formatted: never run rustfmt.

## Packages

| Id | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- |
| T1a | handed to the orchestrator in batch 1 (done/T1a.md) | lead | `int/T-C` | 1 |
| T1b | done, batch 2 | `...tc-lane-t1b-1` | `t3/tc-T1b` | 2 |
| T1c | done, batch 2 | `...tc-lane-t1c-1` | `t3/tc-T1c` | 2 |
| T3a, T3b, T3c | done, batch 2 | `...tc-lane-t3-1` | `t3/tc-T3` | 2 |
| T2a | done, batch 3 (T2b joins the lane later) | `...tc-lane-t2a-1` | `t3/tc-T2a` | 3 |
| T2c | done, batch 3 | `...tc-lane-t2c-1` | `t3/tc-T2c` | 3 |
| C1 | done, batch 4 | `...tc-lane-c1-1` | `t3/tc-C1` | 4 |
| T4b | done, batch 6 | `thread:delegated-task:command%3Amcp%3Ae241c5f0-92d1-4b08-8036-888aca275e3f%3Adelegate-task%3Atc-lane-t4b-1` | `t3/tc-T4b` | 6 |
| C3 | done, batch 8 | `thread:delegated-task:command%3Amcp%3A1cc5e1c7-f365-4a4b-8f04-7d6555e5f2a3%3Adelegate-task%3Atc-lane-c3-1` | `t3/tc-C3` | 8 |
| C2 | lane running (base includes C3) | `thread:delegated-task:command%3Amcp%3A8691df8e-7c80-42ab-a53a-8ba433861151%3Adelegate-task%3Atc-lane-c2-1` | `t3/tc-C2` | |
| C6 | done, batch 9 | `thread:delegated-task:command%3Amcp%3A8691df8e-7c80-42ab-a53a-8ba433861151%3Adelegate-task%3Atc-lane-c6-1` | `t3/tc-C6` | 9 |
| T2b | done, batch 8 | `thread:delegated-task:command%3Amcp%3Aab13b48e-740d-4505-b8ab-33c95f235f7b%3Adelegate-task%3Atc-lane-t2b-1` | `t3/tc-T2b` | 8 |
| T3d | done, batch 7 | `thread:delegated-task:command%3Amcp%3Aab13b48e-740d-4505-b8ab-33c95f235f7b%3Adelegate-task%3Atc-lane-t3d-1` | `t3/tc-T3d` | 7 |
| C4 | after W3C, C2 (lane shared with C6 where dependencies allow) | | | |
| T4a | after O1, O2a, O3a, T2b, T2c (shared lane with T4b where possible) | | | |
| C5 | after C4, W3C | | | |

Lane ids are `thread:delegated-task:command%3Amcp%3Aad877be2-3b05-4573-b391-6500097279ee%3Adelegate-task%3A<id>`.

## Decisions

- T1a: a Move cancels on a cancelled release only when it saw the button down (`button_down`), which covers drag-started moves and an M-key move with the button held; a stray release from an older press leaves it.
- T1a: `selection_tool` drops a running dialog pick without restoring the dialog (as before); a tool start restores it through `pick::cancel`.
- T1a: Delete, zoom area, drill and grid origin, reference and sheet placement starts also switch tools, beyond the files the package lists.
- `file-size` lets no listed file grow (`shell/mod.rs` is at its 3716). New code goes into new files (T1a: `tools/lifecycle.rs`, `selection_prune.rs`); batch 2 must keep `shell/mod.rs` at or under 3716 after the T1b and T3 `mod` lines.

## Batches

- Batch 1: T1a at 2d496c1ae.
- Batch 2: T1b, T1c, T3a-c. Assembled on `t-c/batch`; `int/T-C` moves only to verified commits (batch 1's merge picked up unverified lane merges from the branch tip).

- Batch 3: T2a, T2c with lead cleanup. Mac build seats closed by the orchestrator (disk floor): build on the PC seats only.
- Left for later: the macOS-only pan arm of `a_precise_scroll_zooms_when_the_pan_switch_is_off` has not been seen failing.

- Batch 4: C1. After it, all nine other packages wait on groups W (W1B, W3A, W3B, W3C) and O-L (O2a, O3a): T2b (O3a, W1B), T3d (O3a), T4a (O2a, O3a, T2b), T4b (W3A), C3 (W3C, W3B), C2 and C6 (C3), C4 (W3C, C2), C5 (C4).
- Batch 5: two app tests the orchestrator's full run found failing on v02. Neither was a code fault: `view_control_tests` expected the pointer warp without W1A's title bar (window y is canvas y + `frame::BAR_H`), `symbol_text_tests` clicked on a never-sized canvas, 6.4 m out, which S4a's 2.1 m length limit now refuses. Both tests changed and seen failing. W3C is in v02; C3 still waits on W3B.
- Batch 6: T4b. The five app tests failing on it also fail on v02 without it (W3A; the orchestrator routed them to W).
- Paused by the owner 2026-12-10 15:3x, resumed 2026-12-12: C3, T2b, T3d resumed in their threads; int/T-C merged v02 7374df6b6; the seven finished lanes' worktrees removed (branches kept). Order: C3, T2b, T3d, then C2, C6, C4, C5; T4a after O2a is fully merged.
- Batch 7: T3d with three lead fixes (highlight offsets, KiCad key note on menu hits, menu hits only where the command is listed).
- Batch 8: C3 and T2b with lead fixes (cancelled DRC, simulator key routing, per-platform differences list, key names off the Mac).
- The PC seat lock failed once on 2026-12-12: compare `git rev-parse HEAD` at the start and end of a run, and treat exit 77 as no result.
- Batch 9: C6 (advice rows) with copper shapes counted. Step 4 (via aspect ratio) skipped: no house page gives a plain figure.

## Seen in batch 3

- Ember lanes pack several statements or match arms onto one line to get under `file-size`. Reject it in review: move code to a new file.

## Seen in batch 2

- Lanes that build nothing sent tests that did not compile or did not hold on the real board. A batch needs a green run, then the fail-first runs.
- A lane that touches a full file (`shell/mod.rs`, `keymap.rs`, `tools/mod.rs`, `tools/draw.rs`, `sheet_draw.rs`) must put new code and tests in new files.
