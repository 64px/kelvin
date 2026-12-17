# Writes over an open design: the gaps left by `project-safe.md`

**State: written, not built and not tested.** No cargo, xtask or `kelvin` process ran, and no test has been seen to fail. `rustfmt --emit stdout` reports no parse error in the edited Rust files. This note replaces the first three lines of "Limits" in `project-safe.md`.

## Behaviour

| Call | Before | After |
| --- | --- | --- |
| Attached `project.unarchive` or `project.from_template` over files of an open design | ran, over unsaved edits too | refused, clean or not, with the text that `project.import_board` gives |
| Attached `project.import` into a folder that holds files of an open design | ran | refused, same text |
| Attached, the files belong to a design in another tab | ran | refused |
| Unattached `project.import` into such a folder, unsaved edits | wrote over the design | refused, nothing written |
| The same, no unsaved edits | the session kept the old design | reads the files again and replies `reloaded: true` |
| `project.archive` with an `output` of a kind that the archive holds (`.kicad_pcb`, `.kicad_pro`, `fp-lib-table`, `.sch`, `.json`, `.pdf` and so on), or a link to such a file | replaced the file with a zip | refused |

`Engine::written_over_by` is the one check for the CLI and the app. `project_overwrites` is private now. For `project.import` the files cannot be listed before the source is parsed, so the check is on the destination: it holds when the folder of the new project file contains a held file, at any depth.

A refused call leaves the disk stamps alone, so the next checked save is not refused as "changed on disk". The CLI test asserts that `disk_changes` is empty.

`project.new` is unchanged: it writes only missing files. Importing or creating where no open design is held works as before.

The archive refusal is in the operation, so it also covers the app's Archive Project dialog. KiCad's dialog accepts any name, so the orchestrator may want an entry in `docs/deviations.md`.

## Other callers checked

`rg` over `crates` and `xtask` for `project_op`, `create_from_template`, `create_new_project`, `archiver::` and `import_into_project`:

- CLI tools, `do` plans and scripts reach project operations through `agent_project`, which runs the guard.
- Attached calls reach them through `State::agent_step`, on the first call and again after review.
- `ax` `do {create: true}` calls `project.new` only.
- Backup and first-save call `archiver::archive` with `.zip` names they build.
- `xtask` runs imports in its own scratch folders.
- The app's own menus are not guarded, see Limits.

## Proof to run on Windows

1. `cargo check --workspace --all-targets`.
2. New or changed tests:
   - `kelvin-engine`: `an_archive_is_never_written_over_a_design_file`
   - `kelvin-cli`: `unarchive_import_and_from_template_never_write_over_unsaved_edits`
   - `kelvin-app`: `an_attached_session_never_replaces_files_of_the_open_project` (needs `KELVIN_REF`)
3. Regression: `core::project` in `kelvin-engine`, `surface::` and `session::` in `kelvin-cli`, `attach::` and `project_manager::` in `kelvin-app`.
4. `cargo xtask comments`, `dead-pub`, `file-size`, `dup-fn`, `swallow`, `test-bar`.

The symlink case of the archive test is `cfg(unix)`: a Windows run does not reach it.

## Mutations to try

| One break | Test that should fail |
| --- | --- |
| `written_over_by` sends `project.import` to `holds_any` | CLI and app: the import refusal |
| `holds_under` returns `true` | CLI: the `create_folder: true` import must reach `has no` |
| `guard_reread` sets `overwrites` to `false` | CLI: unarchive `reloaded` |
| `guard_reread` tests `imports && session.has_unsaved()` | CLI: `unsaved changes` |
| `agent_step` drops the `written_over_in_a_tab` match | app: no refusal |
| `written_over_in_a_tab` returns `Ok(true)` | app: the `elsewhere` call |
| `archive` drops `wants(&output, true)` | engine: project file, board, missing schematic, table |
| `archive` drops `wants(&resolved, true)` | engine: the symlink (unix) |

## Limits

- **The app's own File > Unarchive Project and New from Template are not guarded** (`project_manager/mod.rs`, `project_manager/new.rs`). They are GUI paths, outside this task.
- The other-tab case has no test.
- `project.import` into a parent folder of an open project, without `create_folder`, is refused although it may write none of the design's files. Unattached and clean, it only rereads.
- The archive refusal goes by the output's extension or table name. An existing file of another kind, such as `README.md`, is still replaced, as before.
- A held file that is not on disk is matched by its spelled path, so a relative spelling of it can pass.
- The guard reads the zip or template before the operation does. A change between the two is not seen.
