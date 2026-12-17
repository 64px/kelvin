# Project scope and misleading outcomes: items 4 to 7, and writes under an open design

**State: written, not built and not tested.** No cargo, xtask or `kelvin` process ran, and no test has been seen to fail. `rustfmt --emit stdout` reports no parse error in the seven edited Rust files.

## Behaviour

| Item | Before | After |
| --- | --- | --- |
| 4. `project.import_schematic` with `sch_id: ""` | passed `""` to the loader as an id | treated as left out, as `project.import` does |
| 5. `pcm.pin` on a package that is not installed | changed nothing and replied with the asked value | refused: `'x' is not installed` |
| 6. `ds_preview.set` with a new width or height | page becomes `User` | unchanged, see below |
| 7. `project.tree` with a relative `dir` | resolved against the process folder | resolved against the folder of `project` |
| 7. `project.tree` with a `dir` outside the project, or missing | listed it, or replied `items: []` | refused: `is not a folder in the project` |
| `project.unarchive` or `project.from_template` over an open design with unsaved edits | wrote the files | refused, nothing written |
| The same over a clean open design | the session kept the old design | reads the files again and replies `reloaded: true` |

Item 6 stays. `set_width_mils` in `drawing_sheet/page_info.rs` is the port of `PAGE_INFO::SetWidthMils`, which sets the page type to `User` when the value changes. The argument texts of `ds_preview.set` already say so.

Item 5 does not touch the port: `ContentManager::set_pinned` is unchanged and the app calls it directly. No `docs/deviations.md` entry: these are replies of Kelvin's own operations, and no KiCad file or output differs.

## How the guard decides

`project_overwrites` lists the files a call can write: the zip entries, or the template's destination files plus the three project files. `Engine::holds_any` compares them with the files the open design reads or would save. A call that writes elsewhere still runs while edits are unsaved. The import refusal is unchanged: it refuses on unsaved edits for any target.

A symlinked folder inside the project still lists, as in KiCad's tree. A link that leads outside still needs level all at the access gate.

One edit is outside the named files: `project_needs` in `crates/plugins/src/policy.rs` now resolves a relative `project.tree` `dir` against the project. Without it, level project refused every relative `dir` unless the process ran in the project folder.

## Proof to run on Windows

1. `cargo check --workspace --all-targets`.
2. New tests:
   - `kelvin-engine`: `project_tree_reads_a_relative_folder_from_the_project_and_refuses_one_outside_it`, `an_empty_schematic_id_imports_into_a_project_like_a_left_out_one` (needs `KELVIN_REF`), `pinning_a_package_that_is_not_installed_is_refused`
   - `kelvin-cli`: `unarchive_and_from_template_never_write_over_unsaved_edits`
3. Regression: `core::project` and `drawing_sheet` in `kelvin-engine`, `policy::` in `kelvin-plugins` (one assert added to `a_path_leaves_the_project_through_dots_or_a_link`), `surface::` and `session::` in `kelvin-cli`.
4. `cargo xtask comments`, `dead-pub`, `file-size`, `dup-fn`, `swallow`, `test-bar`.

## Mutations to try

| One break | Test that should fail |
| --- | --- |
| `guard_reread` tests `imports && session.has_unsaved()` | unarchive and from_template: `unsaved changes` |
| `guard_reread` returns `Ok(imports)` | unarchive and from_template: `reloaded` |
| `holds_any` returns `true` | unarchive and from_template: the `elsewhere` call |
| `folder_in_project` builds `dir` from `Path::new(named)` alone | project tree: the relative folder |
| `folder_in_project` returns `Ok(dir)` before the `match` | project tree: the refusals |
| `import_schematic` drops the `sch_id` filter | empty schematic id |
| `set_installed_pin` drops `require_installed` | pinning |
| `project_needs` passes `Path::new(named)` to `inside_project` | the policy path test |

The `from_template` case runs without `overwrite`, so a broken guard meets the existing-files refusal and writes neither the project nor `kicad.json`.

## Limits

- **Attached sessions are not covered.** `agent_step` in `crates/app/src/shell/attach.rs` still runs `project.unarchive` and `project.from_template` in the app, over unsaved edits too. It can use `project_overwrites` and `Engine::holds_any` in the same way as `guard_reread`.
- **`project.import` is not covered.** A `path` that names the open project writes over it, unsaved edits or not.
- `project.archive` with an `output` that names a design file replaces it with a zip. Not checked here.
- A project whose files were deleted while edits are unsaved: unarchiving into that folder is now refused. `do {create: true, replace_missing: true}` or a restore outside Kelvin still works.
- A held file that is not on disk yet is matched by its spelled path, so a relative spelling of it can pass.
- The guard reads the zip or template before the operation does. A change between the two is not seen.
