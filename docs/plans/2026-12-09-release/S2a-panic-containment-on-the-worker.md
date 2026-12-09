# S2a A panic on the engine worker no longer ends the app

| | |
| --- | --- |
| Track | Safety of the user's work (crash containment) |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5. It decides what state may be trusted after a panic and changes the thread that owns the open document. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 800 changed lines (engine 120, worker boundary 220, poison and save guard 100, dialog and toasts 150, thread-spawn fallbacks 80, tests 130) |
| Depends on | S1a, S1b (`core/save.rs`, `core/engine_apply.rs`) |
| Blocks | none |
| Owns | `crates/engine/src/core/engine_apply.rs` (`run_with`, `run_calls` call site), `crates/engine/src/core/commit.rs` (one field), `crates/engine/src/core/mod.rs` (`CommandError::Internal`, `Engine.poisoned`), `crates/engine/src/core/save.rs` (`save_allowed`), `crates/app/src/shell/engine_away.rs`, `crates/app/src/shell/words.rs` (`command_error_words`), `crates/app/src/shell/mod.rs` (one match arm in the places that match `Returned`), `crates/app/src/autosave.rs` (two guards), `crates/app/src/shell/confirm.rs` (one dialog builder), `crates/app/src/gerbview/mod.rs` (`spawn_gerbers`), `crates/app/src/viewer3d/mod.rs` (`start_3d_build`), `crates/app/src/viewer3d/raytrace.rs` (`Tracing::start`) |
| Shares | `crates/engine/src/core/engine_apply.rs`: after S1b (which edits `apply_with`). `crates/engine/src/core/save.rs`: after S1a and S1b. `crates/app/src/shell/engine_away.rs`: S1b adds one line in `take_engine_back`; this package owns the rest. |

## Outcome

- A command that panics inside the engine while the window runs it (move, delete, fill, route step, undo, plugin step) does not end the app. The user sees what ran and that nothing changed, and keeps working. This is the ordinary case: the engine puts the design back as it was before the command.
- A panic anywhere else on the worker (undo or redo bookkeeping, scene preparation) ends in a dialog that says the design in memory may be damaged and offers: Save a Copy, Reload from disk, Keep Working. Until the user reloads, the window refuses to write the original files and does not overwrite the last recovery copy.
- A failed thread start (Gerber reading, 3D build, ray trace, engine command) does not end the app. The engine command runs on the interface thread when no thread can be started; the 3D view shows its failed state; the Gerbers load inline.
- The document and its undo stack are never dropped because a thread died.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| SHELL-08 | S1 | A panic on the engine worker kills the app and loses the in-memory document | `crates/app/src/shell/engine_away.rs:328 send_away` (the closure owns the `Engine`; `command(&mut engine)` and `shown.prepare` are not wrapped), `:460 take_engine_back` (`running.join().unwrap_or_else(\|panic\| std::panic::resume_unwind(panic))` at `:464`); engine side `crates/engine/src/core/engine_apply.rs:179 run_with` (`catch_unwind`, `commit.revert()`, then `resume_unwind(panic)` at `:190`) |
| DLG-11 | S2 | Gerbview file loading panics if the reader thread cannot start | `crates/app/src/gerbview/mod.rs:524 spawn_gerbers` (`.expect("the Gerber reading thread starts")` at `:534`) |
| REND-06 | S3 | 3D build and trace thread spawns panic instead of degrading | `crates/app/src/viewer3d/mod.rs:500 start_3d_build` (`.expect("the 3D view thread starts")`), `crates/app/src/viewer3d/raytrace.rs:137 Tracing::start` (`.expect("the 3D trace thread starts")`) |

Re-anchoring result: all three hold. The audit's cause for SHELL-08 is right, with one correction that shapes the design: the engine already catches panics in the command loop and reverts (`engine_apply.rs:179-191`), then re-raises. The loss of the document happens because the re-raise unwinds the worker thread that owns the `Engine`, and `take_engine_back` re-raises again on the interface thread. The same `expect` on a failed spawn in `send_away` (`:351`) has the same effect and is added to this package: the closure that owns the engine is dropped when `spawn` fails. KNOWN-117 of `known-open.md` (a caught panic in `look` leaves previewed changes in the design, `core/draft.rs:197`) is the draft form of the same fault and is covered by the trust rules below.

## How the code works today

`State::send_away` (`engine_away.rs:328`) takes the engine out of `self.engine`, moves it into a closure and starts a thread `kelvin-engine-command` with an 8 MiB stack:

```rust
let running = std::thread::Builder::new().name("kelvin-engine-command".into()).stack_size(COMMAND_STACK)
    .spawn(move || {
        let returned = command(&mut engine);
        ...
        let back = shown.recv().ok().map(|shown| shown.prepare(&engine, &returned, || ...));
        (engine, returned, ran_ms, back)
    })
    .expect("the engine command thread starts");
```

`command` is one of: an `EngineCommand::run` (a batch through `apply_batch` or `apply_appending`, optionally followed by `zone.fill_dirty`), `engine.undo()` / `engine.redo()` for history, a plugin step, a settled drag. `Shown::prepare` (`:144`) builds the next board and sheet scenes on the same thread from pieces the UI moved into `Shown`. The UI polls `away`, and `take_engine_back` joins and takes the tuple. There is no `catch_unwind` on this path (the only others in the app are in the route worker, `shell/tools/route/worker.rs`, and `navlib`). The release and dev profiles do not set `panic = "abort"` (checked `Cargo.toml` profiles), so unwinding works.

Inside the engine, `run_with` (`engine_apply.rs:169`) wraps `run_calls(&mut commit, calls)` in `catch_unwind`; on a panic it calls `commit.revert()` (`put_data_in_previous_state` with the pickers collected so far), restores the route tool and `resume_unwind`s. The revision, the undo stack and the modified flags have not been touched yet at that point (`record` and the undo push come after `run_with` returns).

The CLI's MCP loop has its own catch (`crates/cli/src/mcp.rs:31 called`): on a panic it clears the session's engine ("closed without a save"). That behaviour stays; with the change below, panics inside commands stop reaching it.

## What may be trusted after a caught panic

This is the decision the package implements; put it in the commit message and the progress file, not in code comments.

| Where it panicked | State that may be trusted | State that may not |
| --- | --- | --- |
| Inside `run_calls` (any command or query run through `apply_*`, `preview_*`) | The design as it was before the batch (`commit.revert()`), the undo and redo stacks, the revision, the modified flags, the route tool as restored, all revision-keyed caches, the files on disk, the last recovery copy | Nothing is withheld; the batch simply did not happen |
| Elsewhere on the worker while the engine is borrowed: `undo`, `redo`, `restore`, `put_back`, bookkeeping after `run_with` (`record`, the undo push, `adopt_created_project`), `zone.fill_dirty` follow-up, a plugin step, `Shown::prepare` | The files on disk and the last recovery copy (the last autosave) | The design in memory, the undo and redo stacks, the revision, caches, indexes and the route tool: any of them can be half updated |
| Any panic caught while a draft is open (`engine.drafting()`) | As the row above | As the row above (KNOWN-117: previewed changes may still be in the design) |

So: a panic inside `run_calls` is an ordinary failed command. Any other caught panic marks the engine poisoned.

## Work, in order

1. **Engine: a panic in the command loop is an error, not a panic.** Add `CommandError::Internal(String)` with Display `internal error: {message}. The design was put back as it was before the command`. In `run_with` replace `resume_unwind(panic)` by building `BatchError { index, command, error: CommandError::Internal(text) }`, where `text` is the panic payload (`&str` or `String` downcast, else "no message") and `index` and `command` name the call that was running. To know the call: give `Commit` a `pub(super) current_call: usize` set at the top of each iteration of `run_calls` (`engine_apply.rs:280`); read it after the catch (the closure's borrow ended). Return `Err` after the existing `commit.revert()` and `self.route.restore(saved)`. Compile errors will show any exhaustive `match` over `CommandError` (the in-tree ones are `Display` and `command_error_words` in `shell/words.rs:91`); give the new variant an arm in each. Print the message with `eprintln!("kelvin: command {command} panicked: {text}")` so the log keeps it; the default panic hook has already printed the location.
   Trap: `catch_unwind` needs the closure to be `UnwindSafe`; it already uses `AssertUnwindSafe`. Do not catch in `preview_*` helpers separately: they go through `run`/`run_with` too.

2. **Worker: catch what is left.** In `send_away` wrap the body:
   ```rust
   let returned = catch_unwind(AssertUnwindSafe(|| command(&mut engine)));
   ```
   On `Err(payload)` do not call `prepare`; return `Returned::Panicked { message }` with `back = None`. Wrap `shown.prepare(&engine, &returned, ...)` in its own `catch_unwind`; on a panic return `back = None` and a flag `lost_scenes: true` on the tuple. The engine always comes back in the tuple. `Engine` is `Send`; `&mut engine` crosses `catch_unwind` with `AssertUnwindSafe`.
   Add to `Returned` the variant `Panicked { message: String }`. In `take_engine_back`, replace `running.join().unwrap_or_else(resume_unwind)` by a match: `Ok(tuple)` as today; `Err(_)` (a panic outside both catches, for example in `wake()`) cannot return the engine: in that case show the document-lost dialog of step 5 with the recovery copy offer and leave `self.engine = None`. This last branch is the only one that can still lose the document, and only for a panic outside `command` and `prepare`.
   When `returned` is `Panicked` or `lost_scenes`: call `engine.poison(format!("{message}"))` (step 3), restore the screen state the UI moved into `Shown` by running the whole-board rebuild path that `board_change(..) == BoardChange::Whole` takes (read `refresh`/`refresh_later` and the `rebuilding` field in `shell/mod.rs`; the scene pieces moved into `Shown` are gone with the panic). Trap: `reopen()` reloads from disk and would lose the unsaved edits; do not use it here. Verify with the injection test of the Proof section that the board is shown again after a panic in `prepare`.

3. **Poison.** `Engine` gets `poisoned: Option<String>` (three struct literals; see S1a step 1 for the list) with `pub fn poison(&mut self, why: String)`, `pub fn poisoned(&self) -> Option<&str>`. In `save_allowed()` (`save.rs:20`): when poisoned return `SaveError { path: design.dir, error: io::Error::other("Kelvin hit an internal error and the design in memory may be damaged. Save a copy under another name, or reload the project") }`. `save_board_copy` and `save_schematic_copy` (the copy routes) stay allowed. In the app: `autosave_tick` and `run_autosave` return early when `engine.poisoned().is_some()` so the last good recovery copy is never replaced by a damaged one (`autosave.rs:453` and `:575`). `leaving::left` already calls `close_autosave(keep)` which calls `run_autosave`; with the guard the previous copy stays on disk.
   Reason for not snapshotting the damaged state: the audit's "write an immediate autosave snapshot" is right for a state that can be trusted; here it cannot, and an unreliable snapshot would replace the one good copy. Reason for not snapshotting before every command: a board render per edit is hundreds of milliseconds on large boards and the first row of the trust table makes it unnecessary.

4. **Interpreting the result in the window.**
   - Ordinary: `Returned::Call(calls, Err(BatchError { error: Internal(..), .. }))` goes through the existing `engine_applied` (`shell/mod.rs:1792`) and `command_error_words` (`shell/words.rs:91`): toast "Not done" with "{command} hit an internal error and was undone. Nothing changed. The details are in the log." No dialog. Add the same text for history (`undo`/`redo` panics are poison, below).
   - Poison: `Returned::Panicked { .. }` or `lost_scenes`: `self.toast` nothing; open the dialog of step 5 once (a `bool` field `panic_reported` on `State`, a `Tab` field; mind `stack_tests.rs` 28,864 bytes).

5. **The dialog (`confirm.rs`).** `pub fn engine_failed(s: &mut State, what: &str, message: &str)` using `Dialog::new("Kelvin hit an internal error", ...)`: body "While running {what}, Kelvin failed: {message}. The design in memory may be damaged. Your files on disk are untouched, and the last recovery copy was kept." Buttons (labels name the action and scope, design bar): "Save a Copy…" (runs `request_save_board(true)`, `board_save.rs:11`, which already handles the schematic view), "Reload from Disk" (calls `reopen()`; the existing recovery check at open offers the autosave copy), "Keep Working" (dismiss; saves to the original stay refused with the toast from `save_allowed`). Default button: "Save a Copy…". Icon: `Icon::Error`. The quit flow must still work: `unsaved_work()` stays true, the unsaved-changes dialog's Save fails with the refusal text and the user can Save a Copy or Discard. Do not add a fourth button.
   If the document is lost (the last branch of step 2) use the same builder with the text "Kelvin lost the open project. Unsaved changes since {time of last autosave} may be in the recovery copy; Kelvin offers it when you open the project again." and one button "Close".

6. **Thread starts that must not panic (SHELL-08 adjacent, DLG-11, REND-06).**
   - `send_away`: use `kelvin_engine::threads::spawn_or_give_back` (`threads.rs:72`) for the command thread; on `Err(work)` run `work()` on the interface thread and keep its tuple in a new `Running::Done(Box<(Engine, Returned, f64, Option<Back>)>)` variant of `Away.running` (today a `JoinHandle`). `engine_running` treats `Done` as finished. This runs the command inline and never loses the document.
   - `spawn_gerbers` (`gerbview/mod.rs:524`): use `kelvin_engine::threads::run_on_thread_or_here("kelvin-gerbers", move || { ... })` (`threads.rs:154`), the same helper `zone_fill.rs:45` uses; keep `send`/`receive` and the job record.
   - `start_3d_build` and `Tracing::start`: use `spawn_or_give_back`; on `Err(_)` set `viewer.failed = Some("Kelvin could not start a thread for the 3D view. Close other programs and try again.")` (the field exists, `viewer3d/mod.rs:97`) and do not set `viewer.running`; for the trace leave `job` as `None` and set a `failed` text the same way (add a field if the struct has none; read how `Tracing.picture` is shown). Do not run the 3D build inline: it takes seconds.
   - Leave the scoped `expect`s inside `Shown::prepare` (`:174`, `:186`, `:209`): they now sit under the catch of step 2.

## Proof

Injection hook: add a `#[cfg(test)]` command constructor or a test-only `Call` name that panics inside `run_calls` (the engine's command table has debug-only entries in tests; if none exists add `"test.panic"` under `cfg(test)` in `core/commands.rs` with an `Effect` list of none). A second hook panics in `engine.undo()` via a `cfg(test)` flag on `Engine`.

| Finding | Reproduction before | After |
| --- | --- | --- |
| SHELL-08, ordinary | Test: open `pic_programmer` in `State`, `engine_send(Call { command: "test.panic" ... })` with `waker` set so the command goes away; poll to completion. Before: the test process panics on the join (`resume_unwind`). | `s.engine.is_some()`, `s.engine.as_ref().unwrap().revision()` unchanged, `can_undo()` unchanged, a toast "Not done" mentions the command, the next `engine_call` works. |
| SHELL-08, poison | Test: same with the history hook (`send_history_away(false)`). Before: process panics. | Dialog open (`s.confirm.is_open()`), `engine.poisoned()` is `Some`, `engine.save()` returns the refusal, `save_board_copy` to a scratch path succeeds and the copy opens, `autosave_tick` writes nothing, `reopen()` restores a healthy engine. |
| SHELL-08, `prepare` | Test hook panics in `Shown::prepare` (a `cfg(test)` flag read at its start). Before: process panics. | Board scene is present after the poll (`s.pcb.is_some()`), engine returned, poison and dialog as above. |
| DLG-11 | Test seam: a `cfg(test)` thread-spawn failure flag consulted by `run_on_thread_or_here` is not available; instead exhaust threads by calling `spawn_gerbers` with the process at a low `RLIMIT_NPROC` in a child test process, or test the `Err(work)` fallback of the helper directly. State which was used. | Gerbers load inline; no panic. |
| REND-06 | Same method for `start_3d_build`: before, panic; after, `viewer.failed` holds the text. | |

New tests, each broken-then-restored: `a_command_that_panics_is_undone_and_reported_and_the_document_stays` (pins SHELL-08), `a_panic_in_history_poisons_the_engine_and_blocks_saves_to_the_original` (guards a contract: the user's files), `a_poisoned_engine_never_replaces_the_recovery_copy` (guards a contract), `a_failed_command_thread_runs_the_command_inline_and_keeps_the_engine` (pins SHELL-08 adjacent), `a_3d_build_that_cannot_start_a_thread_shows_the_failed_state` (pins REND-06).

Scene to render with `--snap`: new scene `engine-failed` (beside `confirm::scene`, `confirm.rs:846`). The reviewer must see: the title, the sentence that says the files on disk are untouched, three buttons with the default on "Save a Copy…", no red wash, nothing that reads like a stack trace.

## Out of scope

- `shell/pcb/tables.rs:25,103` and `render/src/renderer/mod.rs:854` `joined` re-raise a panic of a scoped helper thread on the interface thread. Not in this track's findings; listed for the orchestrator. `shell/open.rs` is already safe: a panic on the open thread ends in "The loader stopped before it finished." (`shell/mod.rs:1262`).
- The CLI's `Recover for Session` (clears the engine on any caught panic): unchanged; panics in commands stop reaching it.
- The other crash sites of the track: S2b.
- Making `resume_unwind` of helper threads in the engine (`core/pcb_route.rs:210`) non-fatal.

## Owner decisions

None. Default taken: no pre-command snapshot; "Save a Copy" is the recovery offer for a poisoned engine; Keep Working is allowed but saves to the original stay refused.

## Dropped

None. Not verified: that `Engine` is `Send` in every field the poison flag adds (it is a `String`); that `refresh(BoardChange::Whole)` rebuilds the board from the engine when `self.pcb` is `None` (step 2 says to read and test it); whether `zone.fill_dirty` follow-up inside `EngineCommand::run` calls `apply_appending` after a panic-free first batch and can leave the first batch applied when the second fails (read at `engine_away.rs:34-47`; it does today, and is not changed).
