# S3d progress

State: steps 1, 2, 3, 4, 6 implemented. Step 5 measured table pending a seat (lead held all seats for the S-2 batch at 03:10; PC seats saturated before that).
Evidence so far (Mac overflow seat, before it closed): `a_long_drc_stops_at_the_wall_limit`, `a_failed_run_leaves_the_fab_folder_as_it_was`, `a_failed_run_removes_an_imported_part`, `a_batch_stops_between_commands` passed. App cancel test not yet run (seat-app1 never free in ~500 attempts; words.rs compile error it exposed is fixed, uncompiled since).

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

## Step 5 table (times pending)

Interruptible column is from the code after steps 2 to 4; times were not measured in this lane (seats held; corpus is PC-only at D:/kelvin/ref). The probe test that measures them is appended temporarily by the batch: it walks `KELVIN_REF/kicad/demos` for the largest .kicad_pcb, copies its project per operation, and times drc, erc, find footprint/pad, near, zone.fill_dirty, board.route (net GND), panel.plan, fab plain, export.layers, export.model, and board.autoroute last, each on a thread with a 120 s (180 s autoroute) timeout. Probe source kept by the lane at /tmp/s3d-probe.rs during the run; re-add it to crates/plugins/src/tests.rs to measure, then remove it.

| Operation | Interruptible | Hook |
| --- | --- | --- |
| kelvin.drc() (plain and with options) | yes | watchdog cancels reporter; DRC providers stop between units and phases |
| kelvin.erc() | yes | watchdog cancels reporter; ERC stops between tests |
| kelvin.drc.local | between providers only | CheckJob progress wired; ScopedDrc has no reporter for its inner phases |
| kelvin.find (any kind) | no | no reporter in the find path; one call, checked after |
| kelvin.near | no | no reporter |
| kelvin.apply batch (any commands) | between commands | extend_draft_until stop check; one long command still runs out unless step 3 covers it |
| zone.fill_dirty via apply | no | fill rules carry no reporter on the command path |
| board.route via apply | no | router command path takes no reporter |
| board.autoroute via apply | no | same |
| kelvin.export.fab (house and plain) | no during build | bundle build and plot jobs take no reporter; preflight DRC/ERC inside fab do take the interrupt |
| kelvin.export.layers / model / render3d / ibom | no | render and mesh generation take no reporter |
| kelvin.panel.plan / panel.write | no | plan/build take no reporter |
| kelvin.parts.import / create | no | download and write take no reporter |

Operations over 5 s that are not interruptible: pending measurement. The `cannot be stopped while it runs` sentences in the plugin reference (crates/plugins/kelvin.d.ts doc comments, surfaced by reference.rs) are added only for those the measurement confirms.

## Deviations from the package

- Watchdog checks stop-requested or wall-time over, not `clock.must_stop()` whole: mid-call the script-time budget still counts host time (host time is credited after the call), so `must_stop()` would cancel legitimate engine calls longer than the CPU limit. The after-call check uses full `must_stop()` with credited time.
- Slow-DRC test hook is gated by the `KELVIN_SLOW_BOARD` env var naming the board file, not `#[cfg(test)]`: cfg(test) in kelvin-engine is not compiled when kelvin-plugins tests link the engine, so the hook would be absent. Inert unless a test sets the variable (board file name must also match).
- `crates/engine/src/ax/check.rs` and `crates/engine/src/core/engine_apply.rs` edited although not in Owns: the plain drc path (listed_check -> CheckJob at old :421) and the batch loop (`run_with`/`run_calls`) live there, not in checks.rs/draft.rs. Anchors named in the package were found by name; line numbers had moved.
- `Run` struct lives in app plugins/run.rs, not mod.rs as the package Owns line says.
- Pre-existing break in the base tree fixed in passing: `ArgKind::Length` (from S4a) had no arm in plugins reference.rs `type_name`; added `Integer | Length => "int"` matching engine ax reference.
- `outputs::write_staged` kept for scratch staging writes (fab schematic copy): those files are not run outputs and must not enter the report or rollback.
- `kelvin.export.ibom` gained `provisional` before its build (not in the package caller list): the build writes the target itself, so per-file snapshot is the rollback hook.
