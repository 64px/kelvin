# S3e KiCad API and SWIG plugin processes: drain, stop, and never wedge the plugin gate

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: child-process lifecycle on three platforms, a shared "a plugin is running" gate, and a decision about wx windows. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 650 changed lines (api plugin 250, app runner 200, python runner 40, tests 160) |
| Depends on | none |
| Blocks | none |
| Owns | `crates/api/src/plugin/{python,jobs,mod}.rs`, `crates/api/python/pcbnew/_runner.py`, `crates/app/src/shell/plugin_runner.rs`, `crates/app/src/shell/palette` (one new command and its enable rule only) |
| Shares | `crates/app/src/shell/workspace/mod.rs` `why_busy` with S3b (S3b adds the console term; this package adds nothing there because `plugin_runs()` already counts both runs). No other overlap. |

## Outcome

- A plugin that prints more than 1 MiB to stdout or stderr finishes normally; its output beyond the first MiB is discarded, and the first MiB is what the user sees.
- Every plugin process Kelvin starts (action, SWIG run, virtualenv and requirements jobs) can be stopped from the app, and Kelvin ends them when the project closes or Kelvin quits. A stopped or finished run always clears "Another plugin is running".
- A SWIG plugin that returns from `Run()` and leaves a window open no longer holds the plugin gate: the run is reported finished, the window stays until the user closes it.
- A failed virtualenv or `pip` job clears its busy state, so reloading plugins retries it, and a failed environment is reported once with its cause.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| API-03 | S1 | Plugin output over 1 MiB deadlocks; actions have no stop or timeout | `crates/api/src/plugin/python.rs:73` `read_capped`, `:96` `finish`, `:107` `execute`; `plugin/mod.rs:232` (action thread, `python::execute`) and `:253` (`wait_with_output`); `plugin/jobs.rs:280` `run_job` (job thread holds `running`); `app/.../plugin_runner.rs:394` (`command.output()`) |
| API-09 | S3 | A failed environment job leaves `busy` set; the plugin never becomes ready | `plugin/jobs.rs:248` `finish` (`InstallRequirements => {}` at `:255`; `CreateEnv` failure still queues `SetupEnv` at `:251`), `:280` `run_job` (`let Some(plan) = guard.plan(&job) else { return guard }`), `:99` `process_plugin_dependencies` |
| API-11 | S2 | A SWIG runner can park in the wx main loop after `Run()` returns, and the app has no kill path | `crates/api/python/pcbnew/_runner.py:56` `_keep_windows_open`, `:83` `run_plugin`; `plugin_runner.rs:391` runner thread, `:339` `plugin_runs`, `:318` the gate message |

## How the code works today

`crates/api/src/plugin/python.rs` runs plugin Python and environment commands. `spawn` (`:84`) builds a `Command` with piped stdout and stderr; `finish(child)` (`:96`) starts a thread that reads stderr with `read_capped`, reads stdout on the calling thread with `read_capped` and drops the text, joins, then `child.wait()`. `read_capped` is `stream.by_ref().take(MAX_OUTPUT_LEN).read_to_end(..)` with `MAX_OUTPUT_LEN` one MiB (`:10`). After the cap is reached nobody reads the pipe, so a child that writes more blocks on a full pipe, `child.wait()` never returns, and the thread never ends. Stdout is read to its cap first and stderr on the other thread, so one full pipe wedges both.

Three callers: the job queue (`jobs.rs:run_queue` / `run_job`, serial, with a `running: bool` in `Shared` and `running_pids` for a cancel), the action runner (`plugin/mod.rs:232` for Python actions through `python::execute`, `:253` for executable actions through `child.wait_with_output()`, which does read to EOF and so does not deadlock but never times out), and the app's SWIG runner (`plugin_runner.rs:391`, a thread around `command.output()`).

`jobs.rs:248` `finish(job, result)`: on a non-zero code it reports, then `CreateEnv` queues `SetupEnv` and `SetupEnv` queues `InstallRequirements` regardless of the code; `InstallRequirements` clears `busy` and sets `ready` only if the code was 0; on failure the arm is empty. `run_job` returns early when `plan(&job)` is `None` (a `SetupEnv` after a failed `CreateEnv` has no plan) without calling `finish`. `process_plugin_dependencies` (`:99`) skips plugins in `busy`; `reload_plugins` clears `ready` but not `busy`.

In the app, `Plugins.running: Option<Running>` and `api_run: Option<Box<ApiRun>>` (`plugin_runner.rs:45`) are the gate: `run_api_plugin` and the SWIG start refuse with "Another plugin is running." while either is `Some`. They are cleared only when the thread's result arrives (`:409`, `:425`). `_runner.py:run_plugin` calls `plugin.Run()` and then, if any wx top-level window `IsShown()`, `application.MainLoop()`, which returns only when the last window closes.

## Work, in order

1. **Drain, do not stop reading.** In `python.rs` replace `read_capped` by `drain(stream, cap) -> String`: read into a buffer in chunks, keep the first `cap` bytes (`MAX_OUTPUT_LEN`), discard the rest, continue to EOF. Use it for stdout too, and read stdout on its own thread like stderr (two reader threads, join both). Mark in the returned text that output was cut ("... N bytes not shown"). Unchanged: the 1 MiB cap for what is kept, `last_lines` in the app.

2. **A kill path for every process Kelvin starts.** Introduce in `python.rs` `pub struct Spawned { child: Arc<Mutex<Option<Child>>> }` or return the pid and use the same technique `jobs.rs` already has for cancel (`running_pids`, `recreate_cancelled_plugin`): read it first and reuse it. Add `fn kill(&self)`: on Unix start the child in its own process group (`CommandExt::process_group(0)` on the `Command` in `spawn`) and kill the group, so `pip` helpers and plugin subprocesses end with it; on Windows kill the child and, if the project already has a job-object helper (grep `JobObject` and `AssignProcessToJobObject` under `crates/`), use it; if not, call `taskkill /T /F /PID` and say in the handback that the Windows path was not exercised unless it ran on `win-pc`. The action runner (`mod.rs:232`, `:253`) returns an `ActionHandle { thread: JoinHandle<()>, kill: Killer }` instead of the bare `JoinHandle`; `invoke_action` callers (`plugin_runner.rs:329`) and `ApiRun` adapt. The executable-action branch (`wait_with_output`) becomes spawn plus `drain` plus `wait`, so it is stoppable the same way.

3. **No automatic wall limit for actions; a limit for environment jobs.** KiCad runs action plugins with no time limit (they are interactive tools), so Kelvin does not invent one for actions; the user gets Stop (step 4). Environment jobs (`CreateEnv`, `SetupEnv`, `InstallRequirements`) get 15 minutes, a constant in `jobs.rs`; on expiry `kill()`, then `finish` with a failure "the step took longer than 15 minutes and was stopped". Reason for the split: a hung `pip` is a fault, a long-running plugin is a feature.

4. **Stop, in the app.** Add a palette command "Stop Plugin" (id `plugin.stop`, label "Stop Plugin"), enabled when `plugins.running` or `plugins.api_run` is `Some`, calling `kill()` on the run. Look at how `palette/enable.rs:43` builds enable rules for `autoplace_run` and follow it. The toast "Running…" (`plugin_runner.rs:330`) gets the hint "Stop Plugin in the command palette ends it". When the process is killed the thread returns, the gate clears, and the toast says "Stopped." not "Finished." (the result text must say stopped, so keep a `stopped: bool` in the run record). On project close and on app exit (`Drop` of `Plugins` or the existing exit path in `shell`), kill every live plugin process and the lingering ones of step 5.

5. **A SWIG run that leaves a window open (API-11).** Decision: keep the main loop, because a plugin that shows a modeless wx frame needs it to stay alive (KiCad runs such plugins inside its own wx loop), and drop the idea of removing it. Instead make the app stop treating "the plugin returned" and "the process ended" as one event. In `_runner.py:run_plugin`, print a single marker line to stderr, `KELVIN-PLUGIN-RETURNED`, after `plugin.Run()` returns and before `_keep_windows_open`, and flush; the save of the board (`pcbnew.SaveBoard` / `_flush`) must run before the marker, not after the main loop, so move the existing save block above `_keep_windows_open`. Replace `command.output()` in `plugin_runner.rs:394` by `spawn` plus a reader thread that watches stderr for the marker with `drain`-style capping; when the marker arrives the runner thread sends `Ok(())` as the run's result (the gate clears and the board is loaded again as today) and then the thread keeps waiting for the process in the background; the child moves to `Plugins.lingering: Vec<Killer>`, which is killed at project close, app exit, and by "Stop Plugin" when no run is active. Trap: a plugin that crashes after the marker prints a traceback that nobody reads; log it with `eprintln!` from the waiting thread. Trap: do not let the lingering process keep the socket token alive past project close.

6. **Job state on failure (API-09).** In `jobs.rs:finish`: a non-zero code on any step is terminal: report once, `busy.remove(identifier)`, do not queue the next step. `InstallRequirements` and `SetupEnv`: remove the empty arm. In `run_job`, when `plan` is `None`, call `finish` with a synthetic failure ("missing plugin environment") so `busy` is cleared. `reload_plugins` also clears `busy` for plugins that have no job queued. Reason: only success may set `ready`; any end must clear `busy`.

7. Delete tests that pinned the old shapes only if they cannot be made to pass with the new ones, and say which in the progress file.

## Proof

Commands: `blaze test -p kelvin-api plugin`, `blaze test -p kelvin-app plugin_runner`. The fixtures use the Python the other tests already use (`plugin_runner.rs:509` shows the pattern). Each new test is broken once to see it fail.

| Finding | Reproduction before, after |
| --- | --- |
| API-03, deadlock | `an_action_that_prints_two_mebibytes_finishes` in `crates/api/src/plugin/tests.rs` (pins the bug): a fixture action writes 2 MiB to stderr and 2 MiB to stdout and exits 0; the handle finishes within 10 s and the report has the first MiB and the "not shown" note. Before: the thread never ends. |
| API-03, stop | `a_running_action_can_be_stopped`: a fixture that sleeps for an hour; `kill()` ends the thread within 2 s, and the process (checked by pid with `kill -0`) is gone, also a child it started (process group). |
| API-09 | `a_failed_environment_step_clears_busy_so_a_reload_retries` (pins the bug): a fixture plugin whose `requirements.txt` fails; after the report, fix the fixture, `reload_plugins`; the plugin becomes ready. Before: never ready. |
| API-11 | `a_swig_plugin_that_leaves_a_window_open_finishes_the_run` in `plugin_runner.rs` tests (pins the bug): a stand-in `wx` module (the repository's test double, or a fixture `wx.py` on `PYTHONPATH` whose `GetTopLevelWindows()` returns a shown window and whose `MainLoop()` sleeps) and a plugin whose `Run()` returns at once; assert `plugins.running` is `None` within 5 s, the board is saved, and the lingering process is killed by `Stop Plugin`. Before: `running` stays `Some`. |

## Out of scope

- The JS and Python plugin host of `crates/plugins`: S3a and S3d.
- The API socket: S3b.
- Plugins' own sandboxing: KiCad's API plugins run as the user by KiCad's design; Kelvin keeps that.

## Owner decisions

None. Step 3 (no wall limit for actions) and step 5 (keep the wx loop) are decided above with reasons.

## Dropped

None. API-11 is kept but its fix differs from the audit's ("drop the MainLoop re-entry"): that would close modeless plugin windows the moment `Run()` returns. The audit marked the wx half "suspected" because it needs a wx window; I did not run one, so the claim that the loop parks is from reading `_runner.py:56`.
