# A save carries its export (Opus finding 6)

State: implemented, **not compiled or tested**. The delegate was told to run no builds.

## Contract

`do {code | setup, save: true, plan: [job.run, ...]}`:

1. Refused while parsing, before any project is created: a plan step other than `job.run`, a malformed `argv`, or a job or option outside the list. Without `save: true` the old "do takes one of" error stays, with one added sentence.
2. Refused before the checkpoint and the edit: a level below `project`, an input that is not the open board or root schematic, an output that exists or leaves the project, a wrong extension, two steps naming one output (case-insensitive).
3. The jobs run only when `persisted: true`, after `deliver` if both are given. A held, failed or previewed save reports `exports.skipped` and writes no file.
4. Receipt: `exports.written[{file, bytes, note?, also?, left?, log?}]`, with paths relative to the project and `log` limited to warning or error lines.
5. A job that fails after the save reports `exports.{failed, written, not_run, next}`. Files already written stay, so this case can leave a partial set.
6. A repeated `key` returns the usual "repeated" reply and runs neither the preflight nor a job.

A `plan` without `code` or `setup` behaves as before, including `{plan, save: true}`, which runs the plan and then saves.

## Changed

| File | Change |
|---|---|
| `crates/ax/src/do_tool/plan/exports.rs` | new: parse, preflight, run, receipt, 6 tests |
| `crates/ax/src/do_tool/plan.rs` | module line, shared `refused_job`, new wording of the "cannot follow a design step" hint |
| `crates/ax/src/do_tool/parse.rs` | accepts the shape and carries `Request::exports` (outside the assigned paths, needed because `validate_create` parses here) |
| `crates/ax/src/do_tool.rs` | preflight call and post-save run, 961 lines |
| `crates/ax/src/cli/bounded.rs` | `output_of`, a `preflight` request flag that skips only the saved-files check and writes nothing, one clause in the job's `about` |
| `crates/ax/src/cli/bounded_tests.rs` | 1 test |
| `crates/cli/tests/job_run.rs` | 1 end-to-end test |

`crates/cli/src/surface.rs` needs no change: its `query` arm already passes the whole request to `bounded::run`.

## To verify

```sh
cargo test -p kelvin-ax do_tool
cargo test -p kelvin-ax bounded
cargo test -p kelvin-cli --test job_run
```

The new tests have not been seen to fail. Break these once: drop the `save_ok` condition in `do_tool.rs` (the held-save test must fail), move `preflight` below the checkpoint (the refusal test must fail), pass `true` as `reads_disk` for a preflight (the `bounded` test must fail).

Also run the `search` tests in case a reply budget counts the 45 added characters of the `job.run` description.

## Wiring left for the parent

1. `crates/ax/src/do_tool/text.rs`, `START_LOCAL`: replace "Export saved files with job.run in plan." with "To export, add job.run steps in plan to the call that saves: {code,save:true,plan}." The 2,500-character instruction test applies.
2. `crates/ax/src/ax/shell.rs:613`: replace "Save edits in an earlier call." with "After an edit, send `code` or `setup` with `save: true` and the `job.run` steps in `plan`; they run only when the save persisted."
3. `crates/cli/src/surface.rs`, `do` description (optional): say that `plan` may hold `job.run` steps beside `code` or `setup` with `save`. The schema already allows it.
4. `crates/ax/src/do_tool/saving.rs` (yours): `validate` refuses a `rule_id` beside `plan`, so after a held save the approval and the export take two calls. To make it one, allow `plan` next to a `rule_id` there, and in `parse.rs` treat `save` + `expected_rules` + a `job.run`-only plan as exports after the save. If exact approval starts allowing `code` beside a `rule_id`, `plan` needs the same exemption.
5. Attached app: the app has no `job.run` query, so the preflight refuses the whole call and nothing changes. No action unless attached exports are wanted.
