# S3d done: plugin run lifecycle (PLUG-03 + PLUG-05)

Verdict: done. Branch t3/S3d, merged int/S-2 at 321b7eecb (batch 2) and at bac5e8e65 (batch 1) before that. Not pushed, not merged.

## What shipped

Step 1: `Session::stop_handle` returns the run clock; the app Run stores it and `cancel_plugin_run` stops it first; the panel footer says "Stopping" while cancel is set and the session is away, then the existing "Stopped" report line. Step 2: a watchdog thread per host call (50 ms tick, wakes instantly on completion) cancels an `Arc<ProgressReporter>` carried in HostState and on the engine; after the call the run checks cancellation before replying and discards partial results through the timed-out or cancelled path. Step 3: `Engine::interrupt` wired into the DRC/ERC queries in checks.rs, into the ax CheckJob (the plain kelvin.drc()/kelvin.erc() path and drc.local), and into fab preflight refill/DRC. Step 4: `extend_draft_until` with `CommandError::Interrupted`; the batch loop checks stop between commands. Step 6: `Outputs::write`/`write_text` provisional-write-record, `guard_folder` (2000 files / 256 MiB, sweep plus empty-folder removal on withdraw), parts writers provisional per planned file, ibom provisional before its build, blender picture and log provisional. Failed runs now put the fab folder, parts library files, and every other run output back as they were.

## Evidence

- `a_long_drc_stops_at_the_wall_limit` (plugins/tests.rs): passed on seat-router; seen failing before the ax wiring (4.03 s elapsed assert). The slow board is the KELVIN_SLOW_BOARD env-gated pause in the DRC provider loop.
- `cancel_during_a_long_call_ends_the_run_promptly` (app shell plugins tests): passed on seat-app1; asserts footer Stopping while away, finish under 1 s after Cancel, panel said cancelled.
- `a_batch_stops_between_commands` (engine draft tests): passed on seat-router. Break check: with the stop check disabled the test failed.
- `a_failed_run_leaves_the_fab_folder_as_it_was` (plugins export fab tests): passed on seat-router. Break check: with the guard_folder calls removed the test failed.
- `a_failed_run_removes_an_imported_part` (plugins tests): passed on seat-router, seeded KELVIN_PARTS_CACHE fixtures, no network. Break check: with the parts provisional loops removed the test failed.
- Step 5 measured on jetson-agx-thor-baseboard (largest demo board): drc 23.11 s, erc 4.13 s, find 0.11 to 0.19 s, zone.fill_dirty 2.81 s, panel.plan 1.08 s, fab plain 7.97 s, export.layers 4.74 s, export.model 10.55 s, board.autoroute 4.08 s. Over 5 s and not interruptible: kelvin.fab, kelvin.export.fab, kelvin.export.model; each gained a "cannot be stopped while it runs" sentence in kelvin.d.ts. Full table in docs/progress/S3d.md.

## Deviations

Watchdog checks stop-requested or wall over mid-call, not full must_stop (host time is credited after the call, so full must_stop would cancel legitimate calls over the CPU limit); slow-DRC hook is env-gated, not cfg(test) (cfg(test) in kelvin-engine is absent when kelvin-plugins tests link it); ax/check.rs and engine_apply.rs edited though unlisted (the DRC path and batch loop live there); a pre-existing S4a break (ArgKind::Length arm missing in plugins reference.rs) fixed in passing; outputs::write_staged kept for scratch staging writes that are not run outputs.

## Follow-ups

Plot and bundle jobs in the fab build take no reporter, nor do the model mesh builder, the zone.fill command path (fill rules progress), or the router on the command path. kelvin.panel.write, kelvin.export.render3d, kelvin.blender, kelvin.export.ibom, kelvin.parts.import/create, kelvin.drc.local inner phases, kelvin.near, and board.route were not timed (see the table notes in docs/progress/S3d.md).

## Lead's verdict

Accepted with lead fixes. The lane's tree had these faults:

- A failed fab run removed every new file under the output folder. With `folder: "."` that is the whole project, including files the run never wrote, and a project with more than 2,000 files could not export at all. The sweep now covers only new files in `out` and `out/gerbers` whose names start with the board name and are not design files (`a_failed_run_removes_only_the_bundle_files_it_added`).
- The batch loop and the nested-plugin check counted engine time against the 5 s script limit. Mid-call checks now use `Clock::must_interrupt`: a stop request or the wall limit (`a_batch_longer_than_the_script_limit_is_not_cut_off`).
- A stopped DRC or ERC was kept as the last report and its totals (`a_stopped_check_is_not_kept_as_the_last_report`).
- The reporter had one phase, which makes DRC run its providers one at a time.
- A watchdog thread per call slowed a loop of engine calls past the time-limit test's 3 s. `ProgressReporter::watching` reads the clock instead.
- Two files over 1,000 lines and one S3d test that still expected written files to stay.

Plain `cargo test -p kelvin-plugins` also had a memory-limit assertion that lost to the 0.2 s script limit under load; the memory cases now allow 10 s.
