# Release 0.2.0, group T-C (tools, keys, convenience)

Lead: `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A0ccfb9ed-2821-41ca-b222-cfb3d4d264c4` (Claude Sonnet 5.5, MacBook). Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Integration branch `int/T-C` (symlink `~/Honey/kelvin-wt/int-T-C`). Seats: `seat-app1` (app, shared with W and O-L), `seat-eng` (engine, shared with S-1, S-2).
Build: `PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-T-C 'export KELVIN_REF=D:/kelvin/ref; <cmd>'`; exit 76 = busy, retry. The repo is not rustfmt-formatted: never run rustfmt.

## Packages

| Id | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- |
| T1a | handed to the orchestrator in batch 1 (done/T1a.md) | lead | `int/T-C` | 1 |
| T1b | lane done, reviewed, waits for batch 2 | `...tc-lane-t1b-1` | `t3/tc-T1b` | 2 |
| T1c | lane done, reviewed, waits for batch 2 | `...tc-lane-t1c-1` | `t3/tc-T1c` | 2 |
| T3a, T3b, T3c | lane done, reviewed, waits for batch 2 | `...tc-lane-t3-1` | `t3/tc-T3` | 2 |
| T2a | waits for O1 (group O-L) in v02 | | | |
| T2c | after T1b is in v02 | | | |
| C1 | waits for A3e (group A-2) in v02 | | | |
| T4b | waits for W3A (group W) in v02 | | | |
| C3 | after C1; also W3C, W3B | | | |
| C2 | after C3, A3e | | | |
| C6 | after C3, C1 | | | |
| T2b | after O3a, T2a, W1B | | | |
| T3d | after T3a to T3c and O3a | | | |
| C4 | after W3C, C2 (lane shared with C6 where dependencies allow) | | | |
| T4a | after O1, O2a, O3a, T2b, T2c (shared lane with T4b where possible) | | | |
| C5 | after C4, W3C | | | |

Lane ids are `thread:delegated-task:command%3Amcp%3Aad877be2-3b05-4573-b391-6500097279ee%3Adelegate-task%3A<id>`.

## Decisions

- T1a: a Move cancels on a cancelled release only when it saw the button down (`button_down`), which covers drag-started moves and an M-key move with the button held; a stray release from an older press leaves it.
- T1a: `selection_tool` drops a running dialog pick without restoring the dialog (as before); a tool start restores it through `pick::cancel`.
- T1a: Delete, zoom area, drill and grid origin, reference and sheet placement starts also switch tools, beyond the files the package lists.
- `file-size` lets no listed file grow (`shell/mod.rs` is at its 3716). New code goes into new files (T1a: `tools/lifecycle.rs`, `selection_prune.rs`); batch 2 must keep `shell/mod.rs` at or under 3716 after the T1b and T3 `mod` lines.

## Fixes for the batch that merges T1b (lead's, small)

- `delete_tool::primary`: a click while the menu is open dismisses it.
- `delete_tool::delete_at`: match on the slice, no inner `let-else`.
- `select_hold_tests.rs`: drop the redundant `assert_ne!` after the release.

For T3 (batch 2):

- `diff_selected_footprint` (`shell/checks/inspect.rs`) reads `self.selected`, which holds the footprint's symbol ids too: use `self.shown_selection()`.
- Share one `selected_schematic_symbol` helper between `diff_selected_symbol` and `enable.rs`.
- T3c's `cargo test -p kelvin-app calculator` was not run by the lane.

For T1c (batch 2):

- `item_delete`: fold the nested `if` into one let chain.
- Its nine tests were not seen failing: run them once with the five engine source files reverted (seat-eng).
