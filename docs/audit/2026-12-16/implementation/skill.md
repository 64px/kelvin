# Agent skill text

State: `crates/ax/src/ax/shell.rs` edited. `rustfmt` parses it. Not compiled, and no test or gate ran.

## Added

| Text | From | Checked in source |
| --- | --- | --- |
| Skill, Details: search `kelvin-operations.d.ts` for one operation | `types.md`, `strict.md` | `ax/install.rs` writes the file |
| `setup --print` note: save both type files | follows from the skill link | `ax/plugin.rs` `api --operations` |
| `ipc` in a search query | `ipc.md` | `ax/ipc_docs.rs` wired in `codemode.rs` and `ax/mod.rs` |
| `job.run` plan step | `jobs.md` | `cli/bounded.rs`, `do_tool/plan.rs` |
| Attached app refuses `stop` | `drop.md`, `attached.md` | `cli/src/jobs.rs` `STOP_IN_APP` |
| `--fail-on` exit codes, numbered pictures, `search` needs no project | `ax.md`, `flags.md` | `ax/shell.rs`, `ax/diff.rs` |
| `pcb update`, `autoroute`, `stitch` save checks and `--force` | `cli-fixes.md` | `update.rs`, `autoroute.rs`, `stitch.rs` |
| `plugin test` exit 3, `run --if-clean` | `cli-fixes.md` | `ax/plugin.rs` |

`drop_copper` was already in "Long runs". `jsfix.md` needed no change: the guide states nothing that it made false.

## Budgets

The skill grew to 3,655 B and the workflows, without the command table, to 25,990 B. I found no byte limit on either. The `agent-text` hash and byte ceilings cover `tools/list` and the instructions only, so these edits do not move them. The deny list matches nothing in the two texts.

## Limits

- `setup --print --json` carries `kelvin.d.ts` under `types`, not the operation declarations.
- The `kelvin.d.ts` link says nothing about attached approval of `render`; the attached tool description does.
- The IPC and `job.run` search queries have not been run.
- `ax.md` says a change to this text needs `agent-text --update`. `xtask/src/agent_text.rs` `served_info` shows that it does not. The gate still scans the text for denied names.

## PC proof

```
cargo test -p kelvin-ax --lib ax::shell
cargo test -p kelvin-ax --lib ax::install
cargo test -p kelvin-cli --test ax_gate
cargo xtask agent-text
cargo xtask file-size
```
