# kelvin do: one script on one project, for shell agents without MCP

Date: 2026-12-17. Scope: current shared v02 only. Owner files: `crates/cli/src/once.rs` (new), `crates/cli/tests/once.rs` (new), wiring lines in `crates/cli/src/{main,help,surface}.rs`, one row in `KELVIN_COMMANDS` (`crates/ax/src/cli/mod.rs`), a JSON entry point in `crates/ax/src/do_tool.rs`. No Cargo, no git write, no change to MCP behaviour, `ax/shell.rs` or global docs.

**Status: written, not compiled.** The brief gave Cargo to the parent, so nothing here has been built or run. What was checked: `rustfmt --edition 2024 --check` parses `once.rs` and `tests/once.rs` and `do_tool.rs` without a syntax error, and the reply shapes that the tests assert were read from the baseline `~/kelvin-build/target-tokens16/debug/kelvin mcp` in a scratch folder (preview, save, held save, script error). Every test below is unproven until the parent runs it and applies its break.

## Interface

```
kelvin do PROJECT CODE [--save] [--json] [--level LEVEL]
```

| Part | Behaviour |
| --- | --- |
| `PROJECT` | `.kicad_pro`, `.kicad_pcb`, `.kicad_sch`, a name without extension, or a folder holding one design. Opened through `session::agent_open`, the open of MCP's `kelvin mcp PROJECT`: same project lock (`claim::take`), same `.kelvin/agent-level` pin, same recovery offer. A missing path is refused before anything opens: no implicit create. |
| `CODE` | the script (body of a function, `kelvin.*`), or `-` for standard input. Cap 4194304 bytes (`MAX_LINE_BYTES`, the line cap of `kelvin mcp`) on argv and on stdin; empty or non-UTF-8 refused. `-` on a terminal is refused, so the command never waits for a person. |
| default | preview: `do {code, preview: true}`. The script runs, its edits are reported and rolled back, nothing is written. |
| `--save` | `do {code, save: true}`: real run, DRC/ERC before and after, the checked save with every gate of MCP. |
| `--json` | one object on stdout: `ok, exit, mode, level, saved, dropped_unsaved_edits, reply` or `error` (the error as an object when `do` gave one), plus `recovery_draft` and `stopped` when they apply. The reply is nested under `reply`, so no `do` key can collide with the envelope. Without `--json` stdout is the toon reply of `do` and stderr ends with one `kelvin do: ...` status line. |
| `--level` | `read|design|project|all`, stricter of `--level` and `KELVIN_LEVEL` wins (`asked_level`), the project pin can only lower it, default project. `--level read --save` is refused before the script runs. |
| flags and code | exact words `--save`, `--json`, `--level X`, `--level=X` are flags anywhere; `--` ends flags; `-` alone is the stdin script; any other word that starts with `-` is refused (`unknown option`), so a script never gets read as a flag, and a flag never becomes a script. `--help` or `-h` anywhere is answered by `help::answer` first (it also runs before the project opens), so help opens nothing. |
| help sentence | "PROJECT ... only this path is opened, nothing is created, and a path outside its folder needs level all." (`help::answer` arm `["do", ..]`, text in `once::USAGE`) |

Exit codes: 0 done; 1 failed (script error, missing project, lock, level, draft in the way, job stopped); 2 bad command line or script; 3 `--save` did not save (checks held it, route stopped, save failed).

## Gates reused, none loosened

The call is `surface::do_once` -> `do_request` -> `do_tool::run_for`, the code of the MCP `do` tool. Level admission, project pin, project lock, `execute`'s `before_write` draft guard, the DRC/ERC delta gate, the library, parity and rules holds, and `checked save` are the MCP paths. The only differences are in `do_tool::run_for(.., once = true)`:

- `can_read_pages` false: no `next` hints, no kept-page reads, no `rule_diff_unchanged` or `unchanged_warnings` pointing at a job.
- the encoder is JSON and removes what dies with the process: `result_id` (adds `result_cut`), `retry_build`, `rule_id`, `rule_source`, `continue_id`, `dropped_key`, and any `hint` or `next` row that names a job, snapshot, result id, continue id, rule id, `expected_rules` or checkpoint.

## Risks and how each is bounded

| Risk | Handling |
| --- | --- |
| Unsaved work lost or a hidden draft | A refused or failed `--save` leaves edits in memory and `do_request` has already written an autosave copy. `once()` then calls `Recovery::leave` (the call that switching projects uses) so the copy is removed and no draft blocks the next run. Output says `NOT SAVED ... dropped` and `dropped_unsaved_edits: true`. Not kept on purpose: a CLI has no `recover`, so a draft would only lock the project for CLI agents. |
| Superseding an earlier draft | `--save` calls `before_write()` first: an offer from another session refuses with exit 1 and nothing runs. A preview is allowed (it reads the saved files, writes nothing) and returns the recovery note as `recovery_draft` / stderr. `execute` repeats the guard. |
| Stale ids after exit | Removed from the reply (above); `key`, `checkpoint`, `job`, `snapshot`, `undo`, `look`, `plan`, `plugin`, `deliver`, `setup`, `create`, `recover`, `accept`, `expected_rules` are not exposed at all. |
| Held saves | Rule changes, capped rules and unchecked files cannot be accepted: exit 3 with the reason in `reply.saved`. Use `kelvin mcp` for `accept` and `expected_rules`. Narrowing, not a loosening. |
| Runaway script | `job.bound(120 s)` (`do_tool::LIMIT_SECONDS`), the bound that `kelvin mcp` sets. It is cooperative, as in MCP: no watchdog kill, because a kill during the save could leave a half-written project. A stopped job exits 1 (3 with `--save`). A panic is caught, the session is dropped, exit 1. |
| Large reply | `do` cuts a result at 6000 bytes (`REPLY_RESULT_BYTES`). Without a kept page the rest is gone: `result_cut` says so, and the agent returns less. |
| Concurrent writer | project lock as in MCP; a project open in the app is refused with the `--attach` message. |
| Side effects of a save | The checked save writes `.history/` (local history) inside the project, as `kelvin mcp` does; seen with the baseline. A preview creates none (asserted). |

Not offered because unsafe or not achievable in scope: any command that needs a live session (job polling, kept results, undo, checkpoints, recover, create). Each fails as an unknown option or is simply not accepted.

## Proof (parent runs; each test has a one-line break)

`cargo test -p kelvin-cli --test once` and `cargo test -p kelvin-ax a_one_shot_reply`.

| Test | Break that must fail it |
| --- | --- |
| `contract_a_preview_returns_the_result_of_an_edit_and_writes_nothing` | in `once()` change `"preview": true` to `"save": true` |
| `contract_save_writes_through_the_checked_save_and_the_script_may_come_on_stdin` | in `once()` delete `"save": true` from the `--save` args |
| `contract_a_save_the_checks_hold_back_exits_three_changes_no_file_and_leaves_no_draft` | delete `session.recovery.leave(engine);`; or in `do_tool::run_for` pass `true` for `can_read_pages` (the `next` assertion fails) |
| `contract_a_script_error_exits_one_names_the_cause_and_changes_nothing` | change `Err(_) => FAILED` to `Err(_) => 0` |
| `contract_a_missing_project_is_refused_and_never_created` | delete the `!asked.exists() && ...` early return |
| `contract_a_bad_command_line_exits_two_and_opens_nothing` | change `word.len() > 1 && word.starts_with('-')` to `word.len() > 100 && ...` |
| `contract_the_stricter_of_level_and_the_environment_gates_a_save` | pass `None` instead of `variable.as_deref()` in `run()` |
| `contract_a_draft_left_by_another_session_is_never_replaced` | delete `draft = session.recovery.note(engine);` (the preview then loses `recovery_draft`) |
| `contract_help_says_how_the_path_is_opened_and_writes_nothing` | edit the sentence "only this path is opened, nothing is created" in `USAGE` |
| `a_one_shot_reply_names_no_id_that_dies_with_the_process_and_keeps_every_other_hint` (do_tool.rs) | delete `fields.remove("result_id")` |

Assertions about the reply (`reply.result`, `reply.saved.no == "new_error"`, `error.cause`) were copied from baseline MCP output. Unverified assumptions the parent should watch on the first run: (1) `Recovery::leave` really removes the autosave copy that the same call wrote, so the third step of the held test passes; (2) a save at `--level project` of a title edit passes the gate on the two-net board; (3) the draft test's `kelvin mcp` child writes its draft when stdin closes, as `input_closes` in `recovery.rs` does.

## Changes for the parent to review

- `crates/cli/src/once.rs` new, about 220 lines.
- `crates/cli/tests/once.rs` new.
- `crates/cli/src/main.rs`: `mod once;` and a `do` branch before `mcp` (written in the `argv.get(1).is_some_and(|command| command == "do")` shape that `kelvin_help_lists_every_command_the_binary_dispatches` reads).
- `crates/cli/src/help.rs`: one arm `["do", ..] => crate::once::USAGE`.
- `crates/cli/src/surface.rs`: `do_once`, and `do_request` takes `once: bool`, passed to `do_tool::run_for`; `do_local` passes `false` (MCP unchanged).
- `crates/ax/src/do_tool.rs`: `run_for`, `once_text`, `forget_session_ids`, one unit test.
- `crates/ax/src/cli/mod.rs`: one `KELVIN_COMMANDS` row. It adds a `kelvin do` doc to the shell search index (no argument rows; `doc_args::of_kelvin` falls through to an empty list). If a test counts shell docs or token budgets, it moves by one.

Not done, for the parent: add `do` to `KELVIN_PATHS` in `crates/cli/tests/help.rs` so the shared help contract also covers `do --help` and `-h`; I did not edit that file. The worktree holds many uncommitted edits by other agents in the same files (`surface.rs`, `main.rs`, `do_tool.rs`); my edits are the lines named above.
