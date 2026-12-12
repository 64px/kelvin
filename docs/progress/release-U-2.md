# Group U-2: Screens, shared parts, copy, themes

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-2`, symlink `~/Honey/kelvin-wt/int-U-2`. Seat `seat-app2` (shared with U-1 and U-3; `seat-app1` after ten busy minutes). Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages, `done/U1a.md`.

## Packages

| Package | After | State | Lane task id suffix | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U2a | nothing | in batch 2 | `u2-lead-U2a-1` | `t3/U2a` | 2 |
| U2b | nothing | merged in `v02` | `u2-lead-U2b-1` | `t3/U2b` | 1 |
| U2e | nothing | merged in `v02`; 5b open | `u2-lead-U2e-1` | `t3/U2e` | 1 |
| U3a | U1a | merged in `v02` (135 rows; 56 left for a second pass) | `u2-lead-U3a-1` | `t3/U3a` | 1 |
| U2c, U2d | U2b | in batch 2 | `u2-lead-U2cd-1` | `t3/U2cd` | 2 |
| U2g | U2b | in batch 2 | `u2-lead-U2g-1` | `t3/U2g` | 2 |
| U2h | U2b | in batch 2 (U1d waits on it) | `u2-lead-U2h-1` | `t3/U2h` | 2 |
| U2j | U2b | in batch 2; frame-step record still owed | `u2-lead-U2j-1` | `t3/U2j` | 2 |
| U2f | U2a | lane running | `u2-lead-U2f-1` | `t3/u2f-numbers-units-names` | 3 |
| U5 | U2b, U2d | lane running | `u2-lead-U5-1` | `t3/U5` | 3 |
| U2i | U2a | waits for U2f to land | | | |
| U3c | W4A, W4B, U3a | waits | | | |
| U3d | T2b (T-C) | waits | | | |
| U3e | U3a | merged in `v02`; its two red engine tests are fixed on `int/U-2-fix` | `u2-lead-U3e-1` | `t3/U3e` | 1 |
| U3b | U3a, U3d | waits | | | |

Group U-3 waits on U2b, U2d, U2e, U2f, U2g: those come first.

## Decisions

- U3a starts now and leaves out the rows in files that U1b and U1c own and in `shell/confirm.rs` (U2e); a second pass does them once those are in `v02`.
- U2e leaves out step 5(b) (the detail card in `shell/checks.rs`): W3B rewrites that file. The lead does it once W3B is in `v02`.
- `disabled_with` is for hand-built controls only; kit buttons dim themselves, so U2e's kit-button sites keep `.disabled(true)` + `.help(reason)`.

## Open

- Batch 1 sent: merged with v02 `1abee5de3`; build ok, app tests 184, engine 39, plugins 1, cli 1; gates 0 except dead-pub 1 (`set_panic_in_undo_for_test`, v02's).
- On v02 itself: the two `lifecycle_tests::esc_during_a_held_*` drags fail (at `8a1074eed`); `appearance-dark-dialog` renders a clock time and differs between runs.
- MacBook disk is under `lane-cargo`'s 12 GB floor since 13:00: no Mac builds.
- Checked U2b, U2e and not fixed: checked radios and switches are still accent orange (taste call, the app's own toggle does the same); `draw-menu` status rail text runs into the Selection Filter (not from this group); a dialog with an empty page's own primary beside OK has two filled buttons (`schematic-setup-textvars`, as U2b step 4 asks).
- After U1b, U1c and U2e are in `v02`: the skipped U3a rows.
- Calculator error rows put a full sentence into a narrow output field (`calculator/panels/*`, strings the table mandates): not seen on screen; for the audit at the end.

## 2026-12-12

- Paused 2026-12-10 15:30 by the owner, resumed 2026-12-12; then a network outage 12:07-12:11.
- `int/U-2-fix` (from `v02`): the two engine tests red after U3e; a refused batch step keeps its reason in the app's toast (`words::clean` dropped the clause that named the command); theme-check 37/34 muted values back to 34.
- `int/U-2`: merged `v02` `0d77eda7e` onto U1a-U1c's one dialog shell (16 conflicts); U2d's fades, U2a's path field, U2g's busy rows and U2h's pin-side placement kept (`dialog_shell::dialog_at`).
- Finished lane worktrees removed (the MacBook has about 28 GB free); branches kept.
- Seen on `v02`, not from this group: the Checks tab prints a wall-clock run time, `board-setup-import` prints a temp path, three 3D scenes and `remote-symbols-signing-in` differ between two renders.
