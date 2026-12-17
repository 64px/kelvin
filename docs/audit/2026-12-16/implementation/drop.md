# K-MCP-02, K-MCP-08, K-DO-01

**State: written, not built and not tested.** No cargo, xtask or `kelvin` process ran, and no test has been seen to fail. `rustfmt --check` reported no parse error in `surface.rs`, `jobs.rs` and `parse.rs`. `session.rs` and `do_tool.rs` stay at 1,000 lines.

## Edits needed outside this task

1. **Schema.** `do_schema` (`crates/cli/src/surface.rs`) lists neither `drop_copper` nor `replace_missing`. Both work when sent, but no client can discover them. Add `drop_copper` to the local and attached schemas and `replace_missing` to the local one. Keep `discard` for one release, then check the 3,800 B budget.
2. **Recipe.** `crates/ax/src/ax/shell.rs`, "Long runs", still says `discard: true` beside `stop`. It should say `drop_copper: true`.
3. **Connected app.** In an attached session, `do {job, stop}` and `drop_copper` act on a `Job` inside the `kelvin` process. `Remote` sends the app nothing for them: its canceller runs only on `notifications/cancelled`. Stopping a route in the app, and dropping its copper, needs a message that carries both and an app handler. This was so before this change. It comes from reading the source, not from a run.
4. **`crates/cli/src/mcp.rs`.** Once a job has ended, `do {job: "j1", stop: true, drop_copper: true}` returns the kept answer and ignores both flags, with no deprecation note. It should refuse `drop_copper` there.

## Behaviour

| Request | Before | After |
| --- | --- | --- |
| Full-tools `project_*` | level all for every operation | `agent_project`: the same level and reread as `do` |
| Import with unsaved edits, full tools or a `do` plan | the reread in `do` dropped them | refused before anything is imported |
| `open` of the open project after an outside write | plain summary | note naming the changed files and saying undo history starts there |
| `do {create, replace_missing: true}` | unknown argument | replaces a deleted project's unsaved draft |
| `do {job, stop, drop_copper: true}` | keeps the copper | drops it |
| `discard` in either of those two places | worked | works, and the reply says it is deprecated |
| `discard`, `drop_copper` or `replace_missing` anywhere else on `do` | `discard` was ignored | refused before anything opens |
| Old and new names that disagree, or a value that is not true or false | ignored or read as false | refused, job untouched |
| `drop_copper` without `stop`, or for a job that is not running, while one runs | ignored | refused |

`open`'s `discard` keeps its name and meaning. `guarded_open` is unchanged.

`jobs.rs` is edited although the task did not name it: the running-job stop is handled there.

## Tests to run

`kelvin-cli`, binary `kelvin`. New:

- `surface::tests::full_project_tools_share_the_level_gate_of_do_and_an_import_never_drops_edits`
- `surface::tests::open_after_an_outside_write_names_the_file_it_read_again`
- `surface::tests::replace_missing_replaces_a_deleted_project_and_a_misplaced_flag_does_nothing`
- `jobs::tests::drop_copper_needs_stop_and_the_old_name_says_it_is_deprecated`

Regression filters: `surface:: session:: jobs:: recovery::` in `kelvin-cli`, and `do_tool` in `kelvin-ax`. Then `cargo xtask comments`, `dead-pub`, `file-size`, `dup-fn`, `swallow` and `test-bar`.

## Mutations to try

| One break | Test that should fail |
| --- | --- |
| `project` in `session.rs` calls `session.require(Level::All, def.name)?` again | full project tools: the in-folder archive |
| `guard_reread` tests `if false` in place of the unsaved check | full project tools: the second import |
| `agent_project` never calls `reload` | full project tools: `reloaded` |
| `open_local` drops the `if let Some(files) = changed` block | outside write |
| `do_request` tests `args["discard"] != true` again | replace missing: the new name |
| `renamed_flag` returns `None` for the note | replace missing and drop copper: `deprecated` |
| `do_local` drops `refuse_misplaced_flags` | replace missing: the project switches first |
| `parse_request` drops `refuse_misplaced_flags` | replace missing: the attached call reaches a tool |
| `take_call` tests `arguments["discard"]` again | drop copper: `discarded()` |
| `stop_flags` drops the `drop_copper` without `stop` check | drop copper: the first two requests |

## Limits

- The job test drives `Running::take_call` and `Jobs::file` with a bare `Job`. It proves the flags and the reply, not that the router removes its copper.
- An import rereads the open design even when its target is another project, as `do` did before. It therefore refuses on unsaved edits for any target.
- `project.unarchive` and `project.from_template` can overwrite the open project at level all without a reread.
- Other arguments beside a running job id, such as `code` or `save`, are still ignored. So is `stop` on a `do` with no job.
- The `discarded` and `interrupted` scenarios of `docs/audit/2026-12-14/workflows.py` did not run.
