# SIG-NOT-UNDOABLE: file steps in `do` plans

Status: source changed, **not compiled and not run**. The task allowed no builds.

## What is staged, what stays, what undo takes back

| Command | Staged | If a write fails | Undo step | Evidence |
| --- | --- | --- | --- | --- |
| `part.import` | `FileOp::Parts` only | `parts::write_all` puts back what it wrote; it ignores put-back errors | none | `parts_library.rs` `part_import`; `engine_apply.rs` returns before `push_entry` when there are no pickers; `parts/library.rs` `write_all` |
| `project.create` | `.kicad_pro`, then `.kicad_prl` | the first file stays | none; the engine also keeps the project open | `sch_project.rs` `create`; `design_block/mod.rs` `apply` has no rollback |
| other `StagesFiles` commands | file operations, some with design changes | earlier writes stay | design changes only | `design_block.rs`, `sch_remap.rs`, `sch_rescue_legacy.rs` |
| preview of any of them | staged, then dropped | nothing written to the project | none | `engine_apply.rs` `preview_batch_output` |

## A defect the audit found

`project.create` could not run from a `do` plan. It takes no path argument, so `route_of` sent it to a script, and `Engine::extend_draft_until` refuses any staged file ("the command writes files outside the design"). The bus-alias save warning points agents at exactly this call. The same held for `design_block.delete`, `set_properties`, `save_selection`, `update_from_selection`, `save_to_linked`, `save_board`, `update_from_board`, `save_sheet`, `update_from_sheet`, `project.rescue_symbols` and `project.remap_symbols`.

**Behaviour change for review:** all of these now run as `edit` steps, so `do {plan}` can write their files. Access checks are the ones `edit` and `Access::preflight` already apply.

## What the plan reply says now

- Each file step that ran or previewed has `undo` on its entry.
- The reply has `undo` naming the file steps, and which plan steps `{undo: "undo"}` takes back, latest first.
- `effects.design` stays `unchanged` for `part.import` and `project.create`. Before, a `part.import` step reported `changed`.
- A failed file step loses "nothing changed", reports `effects.disk: unknown` and has `files` saying what to inspect. Argument, name and permission errors are left as they were.
- `part.import` paths appear in `files_written`.
- A `route.start`-style step is named as an interactive routing step, with its `--full-tools` tool name.

No change to: script grouping, one undo entry per edit step, preview, permissions, save checks, key and replay handling, or what gets written by commands that already ran.

## Code

- `crates/ax/src/do_tool/plan.rs`
- `crates/ax/src/do_tool/plan/files.rs` (new)

## Proof

Run `cargo test -p kelvin-ax do_tool` (with this machine's wrapper and target directory). Then break each line below, see the named test fail, and restore it.

| Test (in `plan.rs`) | Mutation |
| --- | --- |
| `a_file_step_in_a_plan_says_its_files_stay_and_which_steps_undo_takes_back` | drop `.rev()` in `files::undo_line` |
| `project_create_runs_as_an_edit_step_and_is_not_reported_as_a_design_change` | delete the `files::stages(name) => Kind::Edit` arm in `kind_of` |
| `a_failed_file_step_does_not_claim_the_disk_is_untouched` | delete `*disk = json!("unknown")` |
| `a_preview_of_a_file_step_warns_before_the_files_exist` | make `done_note` ignore `preview` |
| `a_routing_step_in_a_plan_names_its_full_tool` | delete the `find_route_step` arm in `check_plan` |

These use a stand-in for the tools. One live proof is still missing and needs a file outside this task: in `crates/cli`, open a schematic that has no project, call `do {plan: [{command: "project.create"}]}`, check that both files exist, call `do {undo: "undo"}`, and check that they are still there.

## Left alone

- `design_block.place` and `place_linked` stay in script groups. They declare `StagesFiles` but write only when a library table row is added (`sch_import.rs` `check_libraries`), and that case is still refused in a script. Moving them would split design undo grouping.
- `kelvin.apply("project.create")` inside `do {code}` is still refused, and the refusal does not point to the plan form (`plugins/src/host.rs`).
- Help and schema metadata belong to the parent task.
