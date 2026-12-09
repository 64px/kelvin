# S3d Plugin runs: stop on time, stop on Cancel, and leave no half-written exports

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it adds a cancellation path through the engine boundary and changes how files are rolled back. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 900 changed lines (plugins crate 350, engine hooks 200, app 100, tests 250) |
| Depends on | S3a (it edits `host.rs`, `run.rs` and `invoke.rs` after S3a) |
| Blocks | none |
| Owns | `crates/plugins/src/{run,clock,outputs,host,parts,panel}.rs`, `crates/plugins/src/export/*.rs`, `crates/engine/src/core/draft.rs` (the batch loop), `crates/engine/src/core/checks.rs` (progress plumbing only), `crates/app/src/shell/plugins/run.rs`, `crates/app/src/shell/plugins/mod.rs` (`Run` struct only) |
| Shares | `crates/plugins/src/host.rs` and `run.rs` with S3a: S3a lands first and edits `:216` to `:228` and `:368`. `crates/engine/src/core/draft.rs` with nobody in this track. |

## Outcome

- A plugin whose first call is a long check or a long batch stops at its time limit, not minutes after it, and the Cancel button and Esc stop it at the next safe point. The panel says "Stopping" at once.
- A run that fails or times out after writing exports leaves the output folder as it was before the run, including the fab bundle, layer pictures, 3D model, rig script and imported parts.
- Where an engine operation cannot be interrupted, the plan says which, with a measured time, and does not pretend otherwise.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| PLUG-03 | S1 | One host call is uninterruptible: the wall limit and Cancel do nothing until it returns | `crates/plugins/src/run.rs:265` `answer` (and `:166` `step`), `clock.rs:70` `over`, `:88` `must_stop`, `crates/app/src/shell/plugins/run.rs:83` `step_plugin`, `:92` `step_plugin_away`, `:131` `cancel_plugin_run`, `host.rs:395` the batch (`extend_draft`) |
| PLUG-05 | S2 | A failed run keeps half-written exports; only panel writes roll back | `run.rs:233` `finish` (the `withdraw` call at `:234`), `outputs.rs:40` `provisional`, `:51` `withdraw`, `outputs.rs:204` `write`, sole `provisional` caller `panel.rs:293`, `export/fab.rs:54` `fab` and `:85` `record`, `export/{layers,model,render3d,blender,ibom}.rs`, `parts.rs:75` `added`, `:112` `create`, `:96` `import` |

## How the code works today

**Run loop.** `Session::step` (`run.rs:166`) loops: it takes the next event from the guest (a JS interpreter or a Python worker) with a timeout bounded by `clock.remaining() + GRACE`, and for an `Event::Call` runs `answer` (`:265`). `answer` counts calls, adds the wait time to the clock, checks `clock.over()` before the call, executes `Host { engine, state }.call(&op, args)` inside `catch_unwind`, adds the elapsed host time, and replies. The clock (`clock.rs`) has `limits.wall` (default 120 s) and `limits.cpu`; `over()` is compared only before a call and in the `Event::Quiet` branch. The QuickJS interrupt handler cannot interrupt Rust code, so a call into the engine runs to its end.

**Who runs the engine.** `step_plugin` (`app/.../plugins/run.rs:83`) steps on the UI thread with `heavy=false`; a call that is not `engine_free` (`run.rs:343`) returns `Progress::Heavy`, and `step_plugin_away` (`:92`) moves the session to the engine worker thread (`send_away`) when `may_go_away()` holds, or runs it on the UI thread otherwise. While away, `run.session` is `None`, so `cancel_plugin_run` (`:131`) sets `run.cancel = true` and does nothing else; the session is finished when the worker returns.

**Engine side.** A host batch (`kelvin.apply`) goes to `Engine::extend_draft(&mut draft, &calls)` (`engine/src/core/draft.rs:92`), which runs all calls through `self.run(...)` with no check between them. `reads::report` (`plugins/src/reads.rs:252`) runs `engine.query("drc.markers" | "erc.markers", ...)`. The DRC provider has a cancel flag, `ProgressReporter` (`engine/src/progress_reporter.rs:19`, `cancel()` at `:85`, `is_cancelled()` at `:89`), honoured in `pcb/drc/provider.rs:205` (`while !rest.is_empty() && !self.cancelled`), and `DrcInput::run(options, progress, ..)` takes `Option<&ProgressReporter>` (`core/checks.rs:342`). The zone fill takes one too (`checks.rs:330`). Nothing hands the plugin host's clock to any of them.

**Exports.** `Outputs` (`plugins/src/outputs.rs:24`) keeps `files: Vec<Written>` for the report and `replaced: Vec<(PathBuf, Option<Vec<u8>>)>`. `provisional(op, path)` records a file's bytes before the first write; `withdraw()` puts them back (or removes a new file) when the run fails (`run.rs:234`). Only the panel writer calls `provisional` (`panel.rs:293`). All exports write through the free functions `outputs::write` and `outputs::write_text` (`:204`, `:198`), which have no access to `Outputs`, and then `written.record(path)` (`export/fab.rs:85`, `parts.rs:78`, `blender.rs:186`). The fab export hands a folder to the engine's `build(&options)` (`fab.rs:68`), which writes the bundle (zip, bom, cpl, preflight, report, `gerbers/`) and returns paths; the plugin code does not know the paths before the build.

## Work, in order

1. **A stop handle for a run.** In `clock.rs` the clock already has `stop()` and `must_stop()` (`:84` to `:90`). Add to `Session` a method `stop_handle(&self) -> Arc<Clock>` (or a thin `Stop` newtype around `Arc<AtomicBool>` shared with the clock) that the app can clone before the session leaves for the worker. In the app, `Run` (`mod.rs`, field list at `:78`) stores it: `run_session` (`run.rs:70`) takes `session.stop_handle()` and puts it in `Run`. `cancel_plugin_run` calls `stop.stop()` first, in every state (away or not), then keeps its present logic. The footer (`panel.rs:405`) shows "Stopping" in place of the elapsed time when `run.cancel` is set and the session is still away. Reason: Cancel must have an effect the moment it is pressed, even though the engine call it cannot break still runs.

2. **A watchdog around every host call.** In `Session::answer` (`run.rs:265`), around the `Host::call`, start a scoped thread that every 50 ms checks `clock.must_stop()` (the stop flag, or `over()`), and when it fires calls `interrupt.cancel()` on an `Arc<ProgressReporter>` that `Host` carries in `HostState` (new field `interrupt`), and exits when the call returns (use a `std::sync::mpsc` channel or an `AtomicBool` for the call's end; no thread outlives the call). Reason: it needs no change to the engine's loops except where they already look at a reporter. After the call, if the reporter is cancelled, discard its result and fail the run through the existing `sandbox::timed_out` path (time) or the `cancelled` path (user), with the draft rolled back by the existing `abandon`. Trap: a cancelled DRC returns a partial report; it must never reach the script. Check `is_cancelled()` after the call and before replying.

3. **Hand the reporter to the engine operations that already accept one.** Add `Engine::interrupt(&self) -> Option<Arc<ProgressReporter>>` and `Engine::set_interrupt(&mut self, Option<Arc<ProgressReporter>>)`; `HostState` sets it before a call and clears it after (a drop guard). In `core/checks.rs`, wherever `DrcInput::run`, the ERC runner (`run_erc`, `:702`) and `refill_zones` are reached from a query or a command with `progress: None`, use `engine.interrupt()` instead. Grep `Option<&ProgressReporter>` and `progress: &ProgressReporter` across `crates/engine/src` and list in the progress file each place where a query, command or draft step can reach an operation that takes a reporter. Wire those. Unchanged: the app's own DRC and fill jobs, which have their own reporters and their own cancel buttons.

4. **A check between the commands of a batch.** `extend_draft` (`draft.rs:92`) and the loop it calls (`self.run`) gain a `stop: &dyn Fn() -> bool` parameter (default `&|| false` in the existing callers; use a wrapper `extend_draft_until`). The loop checks it before each command of the batch and, when set, returns `BatchError` with a new kind `Interrupted`; the existing rollback (`rewind_draft(&mut draft, mark)`, `host.rs:401` onwards) takes the batch back. `Host::apply` passes `|| state.clock.must_stop()`. Trap: a single command that takes ten minutes is still one command; step 3 covers the ones that have a reporter.

5. **Measure what stays uninterruptible.** On the lane's machine, with the largest corpus boards (use the ones the speed benchmarks use: `docs/speed/`), time every `kelvin.*` operation that reaches the engine: `drc`, `erc`, `find` with wide kinds, `apply` with `route`, `zone.fill_dirty`, `board.autoroute`, `export.*`, `panel.*`, `near`. Put a table in `docs/progress/` (operation, time, interruptible yes or no and by which hook). Every operation above 5 s that is not interruptible goes to the orchestrator as a follow-up with its time, and the plugin reference text (`plugins/src/reference.rs`) gets one sentence saying "kelvin.<op> cannot be stopped while it runs". Do not hide the remainder.

6. **Exports roll back (PLUG-05).** (a) Give `Outputs` the writing: add `Outputs::write(&mut self, op, path, bytes)` and `write_text` that call `self.provisional(op, path)` then the free writer then `self.record(path)`; delete the free `outputs::write` and `write_text` after moving every caller (`export/render3d.rs:69`, `model.rs:63`, `layers.rs:101`, `blender.rs:185`, `fab.rs:78`, `panel.rs:295`, `:296`, `:298`) to the methods; they already hold `written: &mut Outputs`. (b) Add `Outputs::guard_folder(op, dir)`: before `build(&options)` in `fab.rs` and before the parts writers, snapshot every regular file under `dir` (recursively, at most 2,000 files and 256 MiB; refuse beyond with a `Failure` naming the limit) into `replaced` with its bytes, and remember the folder; `withdraw` then also deletes files that are in the folder now and were not in the snapshot, and removes empty folders the run created. The fab bundle path calls `guard_folder(out)` and `guard_folder(out/gerbers)`. (c) Parts: `parts::import` and `create` (`parts.rs:96`, `:102`) call `provisional` for every `FileWrite` path of `planned.writes` before `write_all`. (d) A run that succeeds keeps `replaced` out of the report: `withdraw` is only called on failure (`run.rs:233`). Trap: `withdraw` currently reports "removed" or "put back" lines; with folder deletion keep those lines short ("12 files removed from fab/jlcpcb"). Trap: the failure text at `run.rs:240` lists kept files; with rollback the list is empty and the text must not claim files stay. Unchanged: confinement checks (`outputs::confined`, `inside`, `replaceable`), which the audit found sound.

## Proof

Commands: `blaze test -p kelvin-plugins`, `blaze test -p kelvin-engine draft`, `blaze test -p kelvin-app shell::plugins`. Each new test is broken once to see it fail.

| Finding | Reproduction before, after |
| --- | --- |
| PLUG-03, time | `a_long_drc_stops_at_the_wall_limit` in `crates/plugins/src/tests.rs` (pins the bug): the plugin's first call is `kelvin.drc()` on the largest board of the fixtures that takes more than 3 s, with `Limits { wall: 500 ms, .. }`; the run fails with the time-limit failure within 1.5 s of the start and the draft is clean. Before: it returns after the whole check and then fails. If no fixture board takes 3 s, use a test hook in the DRC provider that sleeps in its loop (`#[cfg(test)]`, and say so). |
| PLUG-03, Cancel | `cancel_during_a_long_call_ends_the_run_promptly` in `app/.../plugins/tests.rs`: start such a run on the away worker, press Cancel, assert the run ends within 1 s and the panel says "Stopped". Before: it ends when the check ends. |
| PLUG-03, batch | `a_batch_stops_between_commands` (`crates/engine/src/core/draft.rs` tests): a 1,000-command batch with a stop flag set after 10 commands applies at most those 10 and rolls back. |
| PLUG-05 | `a_failed_run_leaves_the_fab_folder_as_it_was` (pins the bug): pre-create `out/top-F_Cu.gtl` with sentinel bytes plus an older sibling, run a plugin that calls `kelvin.export.fab({folder: "out"})` then throws; assert the folder is byte-identical to before (same files, same bytes, no new ones). Before: new files and a changed `gtl` remain. And `a_failed_run_removes_an_imported_part` for `parts.import` with the network stubbed by the existing `http_lib` test double. |
| Table | The measured table of step 5 is part of the handback. |

## Out of scope

- Trust and consent: S3a. Python worker handling: S3a.
- The app's own DRC and zone-fill cancel buttons: unchanged.
- Making every engine loop interruptible. This package covers the operations that already have a reporter and the batch boundary, and reports the rest.

## Owner decisions

None. If step 5 finds operations that run for minutes and cannot be stopped, the orchestrator decides whether a follow-up package (an engine-wide cancel token) is worth it; it is not decided here.

## Dropped

None.
