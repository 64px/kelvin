# Group U-2: Screens, shared parts, copy, themes

Lead: Sonnet 5.5 on the MacBook Pro, branch `int/U-2`, symlink `~/Honey/kelvin-wt/int-U-2`. Seat `seat-app2` (shared with U-1 and U-3; `seat-app1` after ten busy minutes). Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages, `done/U1a.md`.

## Packages

| Package | After | State | Lane task id suffix | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U2a | nothing | sent back once in its thread (field look, `~` form and lost keystroke, Windows read-only warning, paths in titles) | `u2-lead-U2a-1` | `t3/U2a` | |
| U2b | nothing | sent back once in its thread: disabled controls lost their dim, gallery draws fakes, labels made full ink, two tautology asserts, new-symbol | `u2-lead-U2b-1` | `t3/U2b` | |
| U2e | nothing | accepted, merged into `int/U-2` with lead fixes (checker Ctrl+Z, destructive left of safe, conflict button words); 5b open | `u2-lead-U2e-1` | `t3/U2e` | 1 |
| U3a | U1a | accepted, merged into `int/U-2` with lead fixes (135 rows; 56 left for a second pass) | `u2-lead-U3a-1` | `t3/U3a` | 1 |
| U2c, U2d | U2b | waits (one lane for U2c and U2d, EXECUTION 9.3) | | | |
| U2g, U2h, U2j | U2b | waits | | | |
| U2f, U2i | U2a | waits | | | |
| U5 | U2b, U2d | waits | | | |
| U3c | W4A, W4B, U3a | waits | | | |
| U3d | T2b (T-C) | waits | | | |
| U3e | U3a | accepted, merged into `int/U-2` with lead fixes (argument template, step numbers from 1, two app readers); needs `cargo xtask agent-text --update` at the batch | `u2-lead-U3e-1` | `t3/U3e` | 1 |
| U3b | U3a, U3d | waits | | | |

Group U-3 waits on U2b, U2d, U2e, U2f, U2g: those come first.

## Decisions

- U3a starts now and leaves out the rows in files that U1b and U1c own and in `shell/confirm.rs` (U2e); a second pass does them once those are in `v02`.
- U2e leaves out step 5(b) (the detail card in `shell/checks.rs`): W3B rewrites that file. The lead does it once W3B is in `v02`.
- U2e uses `.disabled(true)` + `.help(reason)`; the lead switches those sites to U2b's `disabled_with` at the batch.

## Open

- Batch 1 build (U3a, U2e, U3e): engine setup tests 46, plugins 1, cli 1 passed and theme-check 0 on the Mac seat; the git-based gates and `agent-text` run only on a PC seat (the Mac seat checkout has no git).
- At the batch: switch U2e's `.disabled(true)` + `.help` sites (`dialog_shell.rs` `foot`, `pin_table/view.rs` `footer`) to `disabled_with` once U2b is in; see `ctrl_z_in_the_footprint_checker_brings_a_deleted_marker_back` fail without the lines in `shell/mod.rs` `on_key`.
- After U1b, U1c and U2e are in `v02`: the skipped U3a rows.
- Calculator error rows put a full sentence into a narrow output field (`calculator/panels/*`, strings the table mandates): not seen on screen; for the audit at the end.
