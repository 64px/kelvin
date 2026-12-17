# Return shapes for non-query operations

`crates/engine/src/ax/reference/change_returns.rs` exposes `change_returns(name)`, which returns a compact TypeScript-style shape for each of the 519 non-query entries in `access-1216/registry.json`. `reference.rs` already declares the module and calls it from `operation_guide`. Nothing was built or run with cargo.

## Sources of the shapes

| Reply | Operations | Source |
| --- | --- | --- |
| `kelvin.apply` value | script-allowed commands | `plugins/src/host.rs` `apply`, `engine/src/core/mod.rs` `Applied` and `Diff` |
| `do.plan` step result | commands that scripts refuse | `ax/src/do_tool/plan.rs`, `engine/src/ax/edit.rs` `Edited`, `ax/src/ax/mod.rs` `edit` and `briefly` |
| Report rows in `output` | 96 commands | each `commit.output` call in `engine/src/core` |
| Project results | 22 | `engine/src/core/project.rs`, `project_pcm.rs`, `project_import*.rs` |
| Git results | 32 | `engine/src/core/vcs.rs`, `compare.rs`, `vcs/diff/report.rs`, `ax/src/ax/mod.rs` `query` |
| Route steps | 22 | `engine/src/core/route_steps.rs` `RouteStep`, `cli/src/session.rs` `route_step` |

A source-parsing script, outside the repository, found 150 explicit arms, no duplicate or unknown name, no missing project or Git name, and no command whose envelope disagreed with its effects and file arguments. All 22 route names are in `ROUTE_STEPS`.

## Limits

- The strings are static text. No type ties them to the handlers, so a handler change can make one stale.
- Fields without a type are names only. Check the handler before relying on a value type.
- Nested route reports, `vcs.compare` rows and DFM and intent blocks are summarized. Autoroute fields that need `timing` or `explain` are left out.
- The outer `execute` or `do` reply is not described. It can cut long results, replace a returned diff with counts, and add `autoroute` and `left_undone`.
- The full (legacy) MCP tools return raw engine JSON: `Applied` for a command and unpaged Git results. The strings describe the script, plan and route paths only.
- Commands with an optional `FileArg::Reads` argument (for example `drawing_sheet_embed`) are labelled `kelvin.apply`. With that argument given they run as a plan step and reply in the plan shape.

## Finding for the parent

`engine_docs` marks `board.import_netlist` and `footprint.set_equivalence_files` as `via: "edit"`, but scripts refuse their required read argument (`no_file_read` in `plugins/src/host.rs`). `change_returns` gives both the plan shape. `script_refused` in `reference.rs` does not check required `FileArg::Reads`.

## Suggested tests

Each needs its mutation run on the PC.

| Test | Mutation that must fail it |
| --- | --- |
| Every non-query registry name gets `Some`, and every query name gets `None`. | Delete the `"vcs.push"` arm. |
| For each command, a shape starts with `do.plan` exactly when `script_refused` is true or a required argument reads a file. | Change `"part.import"` to `applied!`. |
| Run `zone.fill`, `board.route` and `board.find` on a fixture board. Every key of each `output` row occurs in that command's string. | Rename `length_mm` in `pcb_route.rs`. |
| Run one plan with `project.lock` and one with `vcs.status` on a temporary repository. Every result key occurs in the string. | Rename `lock_file` in `project.rs`. |
| `search` with `detail: true` for `net.rename` shows `returns`. | Drop `change_returns` from `operation_guide`. |

The PC run should also run `cargo xtask comments`, `file-size` and `dup-fn`.
