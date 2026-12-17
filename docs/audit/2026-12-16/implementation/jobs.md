# K-CLI-05: export jobs in standalone `do` plans

Status: source changed, **not compiled and not run**. The task allowed no builds. `rustfmt` parses the changed Rust files; that is the only check that ran. No mutation below has run.

## Call

```json
{"plan": [{"command": "job.run", "args": {"argv": ["pcb", "export", "ipcd356", "-o", "out/board.d356", "board.kicad_pcb"]}}]}
```

Relative paths start at the project folder. The reply's step result has `written` (path, bytes, sha256), `source` (path, sha256) and `log` (20 lines at most). `preview: true` checks the request and replies `would_write` with no write.

## Offered jobs

| Job | Output ends in | Options beside `-o` |
| --- | --- | --- |
| `pcb export ipcd356` | .d356 .ipc | none |
| `pcb export ipc2581` | .xml, or .zip with `--compress` | precision, version, units, compress, BOM column names, BOM revision |
| `pcb export gencad` | .cad | the five GenCAD flags |
| `pcb export pos` | .pos .csv .gbr, by `--format` | side, format, units, variant, filter flags |
| `pcb export stats` | .rpt .txt, or .json | format, units, three flags |
| `sch export netlist` | by format | format (no spice, no spicemodel), variant |
| `sch export bom` | .csv .tsv .txt | the BOM options |
| `sch export python-bom` | .xml | none |
| `sch export pdf` | .pdf | variant, theme, font, pages, plot flags |

## Rules

| Risk | Rule |
| --- | --- |
| Arbitrary argv | Closed list of commands and exact option spellings. `--output=x`, `--define-var`, `--drawing-sheet`, `--report-path` and unknown words are refused |
| Policy | Needs level project, including preview. Every job step is checked before the first plan step runs, so a refusal leaves no earlier edit |
| Path escape | No `..`, `$`, `%`, `{` or leading `~`. The real path, links followed, must be in the project folder. No `.git` or `.kelvin` |
| Wrong input | The input must be the open board or root schematic |
| Stale claim | Refused with unsaved changes, with files changed on disk, or after a design step in the same plan. The input's digest must match before and after the job |
| Overwrite | An existing output is refused. The job writes into a new folder beside the target; the file is published by hard link, or by create-new copy where links fail |
| Partial output | A failed job publishes nothing and removes its folders. There is no rollback of any file that existed before |
| Design files | The extension list excludes every KiCad design, rules and library-table name |
| Undo | The reply says that undo does not remove the file |

I saw no program start or network call on the job paths I read. I did not read every callee, and no test proves it; `cargo xtask network-check` covers the network half for what runs under it.

## Code

- `crates/ax/src/cli/bounded.rs` (new): list, checks, staging, publish
- `crates/ax/src/cli/bounded_tests.rs` (new)
- `crates/ax/src/cli/mod.rs`: `pub mod bounded;`
- `crates/ax/src/do_tool/plan.rs`, `plan/files.rs`: step kind, up-front check, reply
- `crates/cli/src/session.rs`: one branch in `agent_query`, file stays at 1,000 lines
- `crates/cli/tests/job_run.rs` (new)

The runner is in `cli/` and not in `do_tool/plan/`, because `crates/cli` cannot reach that module without an edit to `do_tool.rs`.

## Proof commands

```sh
export KICAD_CLI=D:/KiCad/bin/kicad-cli.exe CARGO_TARGET_DIR=C:/kelvin-build/target-<stream> TMP=C:/kelvin-build/tmp-<stream> TEMP=C:/kelvin-build/tmp-<stream>
cargo test -p kelvin-ax bounded
cargo test -p kelvin-ax do_tool
cargo test -p kelvin-cli --test job_run
cargo check --workspace --all-targets
cargo xtask comments && cargo xtask file-size && cargo xtask dead-pub && cargo xtask swallow && cargo xtask test-bar && cargo xtask dup-fn
```

Use the package selection of rule 6 in `docs/briefs/lanes.md` if it differs. Then run the live call above on a copy of a real project and open the file.

## Mutations

Break one line, see the named test fail, restore it.

| Test | Mutation |
| --- | --- |
| `contract_every_offered_job_leaves_exactly_the_named_file_and_its_true_digest` | in `perform`, delete the `remove_dir_all(&ready.staging)` block |
| `contract_a_job_never_replaces_a_file` | in `publish`, replace the `hard_link` call with `fs::rename` |
| `contract_a_job_path_cannot_leave_the_project` | in `confine`, replace `.map_err(\|_\| outside())?` after `strip_prefix(&real_root)` with `.unwrap_or(&real)` |
| `contract_only_the_listed_jobs_and_options_run` | add `"--define-var"` to the ipc2581 `valued` list |
| `contract_a_job_does_not_export_a_design_that_differs_from_the_disk` | delete `saved(engine)?;` |
| `contract_a_job_needs_level_project_and_a_check_writes_nothing` | delete the `level.require` line; separately, delete the `check` branch in `run` |
| `contract_a_project_drawing_sheet_outside_the_folder_stops_the_pdf` | delete the `drawing_sheet_inside` call |
| `a_job_step_that_would_be_refused_stops_the_plan_before_any_step_runs` | delete the `check_jobs` call |
| `a_job_step_reports_the_file_it_wrote_and_that_undo_leaves_it` | in `job_done`, delete the `files_kept.push` |
| `a_job_cannot_follow_a_design_step_that_it_would_not_see` | delete the guarded `Some(JOB)` arm in `check_plan` |
| `contract_an_mcp_agent_exports_a_saved_board_through_do` | delete `saved(engine)?;` |
| `contract_an_mcp_agent_below_level_project_exports_nothing` | delete the `level.require` line |

## Limitations

- Not offered: STEP and every 3D format (they load model files that the board names, anywhere on disk), ODB++, gerbers, drill, PCB and other schematic plots (folder output or many files), DRC and ERC reports (`check` covers them; DRC can rewrite the board), imports, upgrades, jobsets, `fp` and `sym` exports. So the item's example, a STEP export, is still refused.
- Attached mode: the app has no `job.run` query, so the plan is refused before any step.
- A job can create `<input>.kicad_prl`, as KiCad does on project load. The reply lists it, or the error names it.
- Sub-sheets and project-referenced libraries are read where the open design already reads them, also outside the project folder.
- The drawing-sheet check covers the project setting. An embedded sheet is allowed.
- A check and the later write are not one atomic step. Another process that swaps a folder for a link between them is not defended against. The final publish still never replaces a file.
- A job does not observe the `do` time limit or cancel.
- A kill during a job can leave a `.kelvin-job-<pid>-<n>` folder beside the target.
- Output was not compared with the `kelvin` command line's. The PDF is plotted under the staging path with the same file name; check its metadata for that path.

## Wiring needed outside this task

- `crates/cli/src/surface.rs` (`do` description and schema) and `crates/ax/src/do_tool/text.rs`: name `job.run`, the offered jobs and "save first".
- `crates/engine/src/ax` search docs: add `job.run`, or `search` will not find it.
- `crates/ax/src/access.rs` `preflight` does not know `job.run`. The plan checks it instead; no change is required.
- `docs/deviations.md` needs no entry: no file format or `kicad-cli` output changes.
