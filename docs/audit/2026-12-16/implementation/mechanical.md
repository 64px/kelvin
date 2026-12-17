# K-CLI-05: STEP and ODB++ archives in standalone `do` plans

Status: source changed, **not compiled and not run**. `rustfmt` parses `bounded.rs` and `bounded_tests.rs`. No test or mutation below has run.

This adds to [jobs.md](jobs.md). Where jobs.md says STEP and ODB++ are not offered, this file replaces it. Level project and the single-file rules are unchanged.

## Calls

```json
{"plan": [{"command": "job.run", "args": {"argv": ["pcb", "export", "step", "--board-only", "-o", "out/board.step", "board.kicad_pcb"]}}]}
{"plan": [{"command": "job.run", "args": {"argv": ["pcb", "export", "odb", "-o", "out/board-odb.zip", "board.kicad_pcb"]}}]}
```

| Job | Output ends in | Options beside `-o` |
| --- | --- | --- |
| `pcb export step` | .step .stp | `--board-only` (required); origin: `--grid-origin --drill-origin --user-origin`; geometry: `--include-tracks --include-pads --include-zones --include-inner-copper --include-silkscreen --include-soldermask --no-board-body --cut-vias-in-body --fuse-shapes --fill-all-vias --no-extra-pad-thickness --no-optimize-step --min-distance --net-filter` |
| `pcb export odb` | .zip, or .tgz with `--compression tgz` | `--precision --compression --units --variant` |

## Why these stay inside the old permission

- **STEP reads no component model.** `--board-only` is required. It is checked on the built job (`job.board_only`), not only on the words. `prefetch_models` and `add_components` in `step/component.rs` return before they resolve a model path when it is set. The reply carries `note: bare board: component 3D models are not in this file`. No level above project is offered for component models.
- **ODB++ writes one archive.** `--compression none` writes a folder and is refused. `--check-zones` (refills in memory, so the output would differ from the saved board) and `--drawing-sheet` are refused.
- **A stopped or overdue call publishes nothing.** This applies to every `job.run` export. The call's run job (`engine.run_job()`) is read after the export and just before the file is published. The staging folder and new folders are removed.

## Proof on the PC

```sh
export KICAD_CLI=D:/KiCad/bin/kicad-cli.exe CARGO_TARGET_DIR=C:/kelvin-build/target-<stream> TMP=C:/kelvin-build/tmp-<stream> TEMP=C:/kelvin-build/tmp-<stream>
blaze test -p kelvin-ax bounded
blaze test -p kelvin-ax do_tool
blaze test -p kelvin-cli --test job_run
blaze check --workspace --all-targets
cargo xtask comments && cargo xtask file-size && cargo xtask dead-pub && cargo xtask swallow && cargo xtask test-bar && cargo xtask dup-fn && cargo xtask agent-text
```

Then, on a copy of a real project with 3D models on its footprints, run both calls above through `kelvin mcp --level project`:

1. STEP: the reply has `note`, and `log` has no `3D model` line. Compare the file with `kcli pcb export step --board-only` on the same board.
2. ODB++: unpack the zip and compare the tree with `kcli pcb export odb` on the same board.

## Mutations

Break one line in `bounded.rs`, see the named test fail, restore it.

| Test | Mutation |
| --- | --- |
| `contract_a_step_job_takes_no_component_model_from_disk` | in `extensions`, delete `&& job.board_only` |
| `contract_a_stopped_or_overdue_call_publishes_nothing` | delete the `run.cancelled()` block in `staged_job` |
| `contract_every_offered_job_leaves_exactly_the_named_file_and_its_true_digest` | in `extensions`, change the `Tgz` arm to `&["zip"]` |
| `contract_only_the_listed_jobs_and_options_run` | add `"--subst-models"` to the STEP `flags`; separately, add `"--check-zones"` to the ODB++ `flags` |

## Limits

- STEP is the bare board. There is no component STEP, STEPZ or other 3D format. The kelvin command line does those.
- ODB++ uses the zone fills as saved.
- The exporter does not watch for a stop. A stopped export runs to its end and is then thrown away. A large board can pass the `do` limit; the caller raises `limit` (900 at most).
- A stop that arrives between the check and the publish is not seen.
- `--include-silkscreen` draws text. I did not check which font files that reads.
- `--precision` has no upper bound, as for IPC-2581.
- `surface.rs` and `do_tool/text.rs` still do not name `job.run`. `search` shows the new jobs and the `--board-only` rule through `bounded::doc`.
