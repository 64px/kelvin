# S3d progress

State: all steps implemented. Merged int/S-2 at 321b7eecb (batch 2) after the first merge at bac5e8e65.
Evidence: on seat-router (PC), `a_long_drc_stops_at_the_wall_limit`, `a_failed_run_leaves_the_fab_folder_as_it_was`, `a_failed_run_removes_an_imported_part` passed (3 passed in 16.98 s); `a_batch_stops_between_commands` passed on seat-router and earlier on the Mac overflow seat. On seat-app1, `cancel_during_a_long_call_ends_the_run_promptly` passed (1 passed). Break checks on seat-router: with guard_folder calls removed, parts provisional loops removed, and the batch stop check disabled, all three tests failed (`test result: FAILED` for fab, parts, batch); fixes then restored. The timeout test was also seen failing before the ax wiring (4.03 s elapsed).

## Step 3 wiring list (operations that take a reporter, reached with None before)

Wired to `engine.interrupt()`:
- `checks.rs` `with_drc` (drc.markers query), `drc_report`, `with_erc` (erc.markers), `erc_report` (were `None`).
- `ax/check.rs` `CheckJob::evaluate` board run (was `input.run(options, None, ..)` at old :421) and ERC run (`erc_run` was `run_erc(loaded, None, ..)`). This is the plain `kelvin.drc()` / `kelvin.erc()` path (`reads::report` -> `listed_check` -> CheckJob) and `kelvin.drc.local` (`run_aside`). CheckJob gained a `progress` field set from `engine.interrupt()` at construction.
- `export/fab.rs` `drc_rows`: refill and DRC run now use `engine.interrupt()` when set (was a fresh local reporter / `None`).

Not wired (no reporter parameter exists, or unchanged by the package):
- `ScopedDrc::run` (ax scene region checks): no progress parameter.
- `zone.fill` / `zone.fill_dirty` / `zone.fill_selected` commands: `fill()` takes `FillRules` with `progress: None` from `with_board_rules`; the command path has no reporter to pass. The app's zone-fill job passes its own reporter (unchanged).
- `board.autoroute` / `board.route`: router jobs take no ProgressReporter on the command path; the app autoroute job passes its own running handle (unchanged).
- App DRC window and zone-fill jobs: own reporters, own cancel buttons (unchanged, per package).

## Step 5 table (measured)

Measured on the Windows PC (seat-router) on the largest demo board by .kicad_pcb file size, jetson-agx-thor-baseboard, by a temporary probe test appended to crates/plugins/src/tests.rs, run with --nocapture, then removed. Each operation ran on a fresh copy of the project on its own thread with a 120 s timeout (180 s for autoroute). Probe output: drc 23.11 s ok, erc 4.13 s ok, find-footprint 0.11 s ok, find-pad 0.19 s ok, near 0.00 s failed fast (bad arguments from the probe, not a timing), zone.fill_dirty 2.81 s ok, board.route net GND 0.01 s failed fast (refused, already routed), panel.plan 1.08 s ok, fab plain 7.97 s ok, export.layers 4.74 s ok, export.model 10.55 s ok, board.autoroute 4.08 s ok. Not measured: kelvin.panel.write (plan measured; write is plan plus build plus three file writes), kelvin.export.render3d and kelvin.blender (need a graphics adapter / Blender program on the seat), kelvin.export.ibom, kelvin.parts.import/create (network cache fixtures only in tests).

| Operation | Time | Interruptible | Hook |
| --- | --- | --- | --- |
| kelvin.drc() (plain and with options) | 23.11 s | yes | watchdog cancels reporter; DRC providers stop between units and phases |
| kelvin.erc() | 4.13 s | yes | watchdog cancels reporter; ERC stops between tests |
| kelvin.drc.local | not measured | between providers only | CheckJob progress wired; ScopedDrc has no reporter for its inner phases |
| kelvin.find (any kind) | 0.11 to 0.19 s | no | no reporter in the find path; one call, checked after |
| kelvin.near | not measured (probe args refused) | no | no reporter |
| kelvin.apply batch (any commands) | per command | between commands | extend_draft_until stop check; one long command still runs out unless step 3 covers it |
| zone.fill_dirty via apply | 2.81 s | no | fill rules carry no reporter on the command path |
| board.route via apply | not measured (probe refused fast) | no | router command path takes no reporter |
| board.autoroute via apply | 4.08 s | no | same |
| kelvin.fab / kelvin.export.fab (plain measured; house bundle not measured) | 7.97 s plain | no during build | bundle build and plot jobs take no reporter; preflight DRC/ERC inside fab do take the interrupt |
| kelvin.export.layers | 4.74 s | no | render takes no reporter |
| kelvin.export.model | 10.55 s | no | mesh generation takes no reporter |
| kelvin.export.render3d / blender / ibom | not measured | no | render and mesh generation take no reporter |
| kelvin.panel.plan / panel.write | 1.08 s (plan) | no | plan/build take no reporter |
| kelvin.parts.import / create | not measured | no | download and write take no reporter |

Operations over 5 s that are not interruptible: kelvin.fab and kelvin.export.fab (7.97 s plain package on the largest demo board; the house bundle adds a zip and placement generation), and kelvin.export.model (10.55 s). Each gained a `cannot be stopped while it runs` sentence in crates/plugins/kelvin.d.ts (surfaced by reference.rs): kelvin.fab, kelvin.export.fab, kelvin.export.model. Follow-ups for the orchestrator: plot and bundle jobs in the fab build, the model mesh builder, the fill-rules progress on the zone.fill command path, and the router on the command path.

## Deviations from the package

- Watchdog checks stop-requested or wall-time over, not `clock.must_stop()` whole: mid-call the script-time budget still counts host time (host time is credited after the call), so `must_stop()` would cancel legitimate engine calls longer than the CPU limit. The after-call check uses full `must_stop()` with credited time.
- Slow-DRC test hook is gated by the `KELVIN_SLOW_BOARD` env var naming the board file, not `#[cfg(test)]`: cfg(test) in kelvin-engine is not compiled when kelvin-plugins tests link the engine, so the hook would be absent. Inert unless a test sets the variable (board file name must also match).
- `crates/engine/src/ax/check.rs` and `crates/engine/src/core/engine_apply.rs` edited although not in Owns: the plain drc path (listed_check -> CheckJob at old :421) and the batch loop (`run_with`/`run_calls`) live there, not in checks.rs/draft.rs. Anchors named in the package were found by name; line numbers had moved.
- `Run` struct lives in app plugins/run.rs, not mod.rs as the package Owns line says.
- Pre-existing break in the base tree fixed in passing: `ArgKind::Length` (from S4a) had no arm in plugins reference.rs `type_name`; added `Integer | Length => "int"` matching engine ax reference.
- `outputs::write_staged` kept for scratch staging writes (fab schematic copy): those files are not run outputs and must not enter the report or rollback.
- `kelvin.export.ibom` gained `provisional` before its build (not in the package caller list): the build writes the target itself, so per-file snapshot is the rollback hook.
