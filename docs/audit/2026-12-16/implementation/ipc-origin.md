# S-IPC-06, S-IPC-08, S-IPC-09

Status: written on the Mac, **not compiled and not run**. No mutation has been run.

## What changed

| Item | Result |
| --- | --- |
| S-IPC-06 | No code change. Commits stay per (connection, client name). Deviation recorded in `docs/deviations.md`. |
| S-IPC-08 | `GetKiCadBinaryPath("kicad-cli")` answers the sibling `kelvin` program when that file exists and no `kicad-cli` lies beside the running program (`common.rs`, `beside_program`). Other names are unchanged. |
| S-IPC-09 | Every IPC edit is recorded as `Author::Agent { name: client }`, through `editor.rs` `apply_as` (direct edits) and `push` (commits). An empty client name shows as `API client`. |

Proto files, replies and status codes are not changed by this work.

## Behaviour that follows from S-IPC-09

- IPC entries carry no agent run number, also when a run is open on the engine. An agent's "undo run" stops at them, as it did when they were recorded as the person's. This now holds for commits too, which took the open run before.
- `plugin_runner.rs` folds the undo entries of an action script with `merge_undo_since`, which refuses when an entry is the person's. A script's direct edits no longer count as the person's, so they fold into "Apply Action Script".
- `SetTextVariables`, `SetNetClasses`, `KelvinCommand`, `KelvinFillZones`, `KelvinImportSpecctraSession` and `RefillZones` are covered.

## Proof for the parent (Windows)

```sh
cargo test -p kelvin-api
cargo check --workspace --all-targets
cargo xtask kipy
```

| Test | Change that must make it fail |
| --- | --- |
| `tests::origin::a_direct_edit_is_recorded_under_the_client_…` | `editor.rs` `as_client`: delete `engine.set_agent_run(None);`. Second run: `pcb/info.rs` `handle_set_board_origin`: `engine.apply_batch(&[…])` in place of `apply_as`. |
| `tests::origin::kicad_cli_is_answered_with_the_kelvin_program_…` | `common.rs` `beside_program`: delete `candidates.push(own("kelvin"));` |
| `a_commit_dies_with_its_connection`, `two_connections_with_one_name_do_not_share_a_commit` (existing) | `editor.rs` `commit_key`: `(0, client.to_string())` |

Not covered by a test: that the returned `kelvin` path runs `version` over kipy (the S-IPC-08 verify line), and the app's history panel.

## Left open

- Orchestrator decision on both `docs/deviations.md` entries (rule 37).
- S-IPC-08 also asks `docs/ax/ipc.md` to say how a plugin detects Kelvin (`KelvinGetArcCenters` answers; KiCad answers `AS_UNHANDLED`). That file is outside this task and is not changed.
