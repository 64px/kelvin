# Item 6: a returned failed build takes back the whole script

Status: implemented in `crates/plugins/src/run.rs`. Not compiled and not run. The sub-agent had no build or Cargo access, so every test below is unproven until the parent builds.

## Reproduction (before the change)

Command, in scratch, offline:

```
KELVIN_OFFLINE=1 python3 -I -B docs/audit/2026-12-16/round3/opus/rollback.py ~/kelvin-build/target-tokens16/debug/kelvin <scratchpad>/rb
```

| call | script | R1 x (nm) |
| --- | --- | --- |
| a | read | 87630000 |
| b | move +5 mm, then `throw` | error, `changed: nothing` |
| c | read | 87630000 |
| d | move +5 mm, `save: true`, `return kelvin.build({parts:[{ref:"U9", symbol:"MCU_Microchip_ATmega:ATmega328P-AU"}], nets:{}})` | `applied: true`, `blocked: true`, `build_failed: ...`, `persisted: false` |
| e | read | **92630000** |

The throw rolls back (c equals a). The returned failure does not (e is 5 mm off). The scratch run wrote its evidence to the scratchpad, not to the repo.

## Cause

`kelvin.build` returns a failure as data. The prelude wrapper (`prelude.js:12-31`) sees `error === "spec"` or `finish.blocked` and calls the host op `build_failure`. The host stores it in `outputs.build_failure` (`host.rs:614`). `Session::finish` ignored that field when it chose between commit and abort, so the draft kept the script's other edits. The ax layer only added the `build_failed` hold (`do_tool.rs:523`) and the `build_failed` key (`codemode.rs:219`). A throw returns `Err`, which skips `draft_diff`, and the draft aborts.

## Change

All in `Session::finish`, `crates/plugins/src/run.rs`.

- `taken_back = result.is_ok() && outputs.build_failure.is_some()`. The only trigger is the host op that the build wrapper calls on a real build result. Returned data that looks like a failed build never sets it, and a script cannot call the op.
- When `taken_back`: skip the outside-write staging check and the zone refill (nothing will be committed), compute no diff, and `engine.abort_draft(draft)`. This is the exact path a throw takes.
- Independent earlier work is safe. A draft holds only this script's pickers. Earlier unsaved steps are already committed history, so they stay. `abort_draft` also restores the route state held at the first route command of the draft.
- Evidence kept: `result` (the returned `problems`), `outputs.build_failure` (reason and spec, so `build_failed` and `build_spec_kept` still appear), logs, warnings, written files (`outputs.files`, `logs.files`). A throw calls `outputs.withdraw()`. This path does not, so file effects stay and stay reported.
- Dropped as stale: `reports` and `outputs.autoroute` digests, because they describe copper that no longer exists. The throw path drops reports too.
- `outputs.unchanged_edit` carries the note `Nothing kept: kelvin.build returned a failure, so every edit this script made was taken back, as a throw does. Earlier steps and files this script wrote stay. Correct the spec and run the whole script again.` The reply shows it as `changes: none` and `undo: <note>`. Existing reply code needs no edit.
- Handled attempts need no new code. `kelvin.attempt` rewinds through `Savepoint::rewind` (`host/savepoint.rs`), which clears `build_failure` unless it was already set at the mark. A nested plugin that fails does the same through `Outer.mark`.

## Effects on the ax layer (checked by reading, no wiring needed)

- `applied` comes from the diff, so it is absent. `save_advice: "...Do not repeat the edit."` (`do_tool.rs:592`) needs `applied`, so it does not appear. That advice would be wrong here, because the edit must be repeated.
- The `undo` hint (`do_tool/feedback.rs`) needs `applied`, so a model is not pointed at `do {undo}`, which would undo an earlier independent step.
- `save: true` still returns `saved: {no: build_failed}` and `persisted: false` (`do_tool.rs:523`).
- Expected reply to `rollback.py` call d: `ok`, `changes: none`, `undo: Nothing kept...`, `build_failed: ...`, no `applied`. Call e reads 87630000.

## Proof cases (new tests in `run.rs`, module `build_rollback_tests`)

| test | proves |
| --- | --- |
| `a_returned_failed_build_takes_back_every_edit_of_the_script_and_keeps_the_step_before` | two moves plus a failed build leave the board and `undo_depth` as before the script; the earlier step is intact; `build_failure` reason and spec stay; the `console.warn` warning stays; reports are empty; the script's returned `error: "spec"` stays; undo then reverts only the earlier step |
| `a_failed_build_in_a_preview_shows_no_change` | no diff, nothing parked |
| `a_successful_build_beside_another_edit_keeps_both` | control: build then move keeps both, no note |
| `a_speculative_build_that_the_script_rewinds_does_not_take_back_its_other_edits` | control: `kelvin.attempt(() => !kelvin.build(BAD).error)` then a move keeps the move and sets no `build_failure` |
| `data_that_only_looks_like_a_failed_build_takes_nothing_back` | control: a returned `{error:"spec", finish:{blocked:[...]}}` after a move keeps the move |

Run: `cargo test -p kelvin-plugins build_rollback` (plus `tests_build` and `refill_tests`, which exercise the same `finish`).

## Mutations to run (not run)

Each should turn the named test red. Restore afterwards.

1. `let taken_back = false;` in `finish`: the first and second tests fail.
2. Remove `&& !taken_back` from `if result.is_ok() && !taken_back { diff = ...}`: the first test fails (`diff` not empty).
3. Delete the `if !mark.build_failed { self.outputs.build_failure = None; }` block in `host/savepoint.rs`: the attempt control fails.
4. Key `taken_back` on the returned value (`result` has `"error": "spec"`) instead of `outputs.build_failure`: the lookalike control fails, and the first test still passes. That is the false-match mutation.
5. Call `self.state.outputs.withdraw()` or clear `self.state.logs` on the take-back path: the warning assertion in the first test fails.
6. Not covered by any test: removing `self.state.outputs.autoroute.clear()`, and the skipped staging check. Both have no case yet (see risks).

## Remaining risks

1. Nothing here is compiled or run. A name or type slip in `run.rs` is possible. I read each edited line against the surrounding code.
2. **Retry after a failure in the same script.** If a script's first `kelvin.build` fails, and the script then builds a corrected spec successfully, `outputs.build_failure` stays set (`get_or_insert`, never cleared by a later success). The whole script, including the good retry, is now taken back. Before, it applied the edits with a stale `build_failed` hold. The cost is one more call. No data is lost or corrupted. Clearing on a later success needs a prelude signal, and it is unsafe as a plain rule: a `dry_run` or an unrelated second build would also clear a real failure. I recommend no wiring. If the parent wants the supersede rule, it needs a decision on that case first.
3. Design files that a script writes directly (`outputs.replaced`, withdrawn on a throw) are not withdrawn here, and stay on disk and in `files`. Exports and library imports stay too, by design. If a script writes a design file and then a build fails, the draft rolls back while the file stays. The reply lists the files.
4. A nested plugin whose script returns a failed build rolls back the outer script as well. This follows the rule, but the outer script has no way to opt out except `kelvin.attempt`.
5. Route state. `abort_draft` restores the route state saved at the draft's first remembered route command (`draft.rs:161-173`: only when the last call of a batch is `board.autoroute`, `board.merge_autorouted` or `board.autoroute_accept`). A route command that is not last in its batch is not remembered. This is engine code outside my scope and has no test. No stale route data appears through the host: `Savepoint` truncates `reports`, `refilled` and `outputs.autoroute`, and my path clears `outputs.autoroute` and `reports` itself.
6. Checkpoints. On this path `abort_draft` drops the draft, so no checkpoint survives. In `rewind_draft` (`draft.rs:274-290`, used by `kelvin.attempt`) the early `return` when `mark.0 >= pickers.len()` skips `checkpoints.retain`. A `kelvin.checkpoint` taken after the mark with no new edit stays after a rewind. Outside my scope, and not reachable through the new path.
7. Host restarts: `Session` keeps one draft and one `state` for the whole run. I found no restart that discards `build_failure` or the savepoint stack. A cancelled run goes through `cancel`, which has `result: Err`, so it never takes this path.
8. `run.rs` carries other uncommitted edits from the parent session (imports, `Outer`, `Session`). My hunks are the `taken_back` lines in `finish`, the `TAKEN_BACK` constant, and the test module at the end.

## Wiring outside my scope

None required.
