# project.md Git issues 1 to 3

Branch `v02`, edited in place, not committed. Nothing was built or tested. No Git command ran against a real repository. The five edited Rust files parse under `rustfmt --emit stdout`. The parent runs the proof on Windows.

## Changes

| Issue | Before | After | Where |
| --- | --- | --- | --- |
| 1. `vcs.remove` | `delete_history: true` replied `deleted: true` with no `.git` to delete | Refused. Nothing is deleted when `.git` in the project folder is missing, a file or a link. `false` still replies `deleted: false` | `vcs/init.rs` `remove_vcs` |
| 2. `vcs.revert` | No paths restored every tracked file of the repository | No paths restores the project folder. A project at the repository root behaves as before | `vcs/index.rs` `Repo::revert` |
| 3. `vcs.commit` | Could write a commit with the parent's tree | Refused with `Nothing to commit: no staged change.`, also for a first commit with an empty index | `vcs/index.rs` `Repo::commit` |

The descriptions of the three operations and of `COMMIT_PATHS` and `REVERT_PATHS` in `core/vcs.rs` say the same. Reply shapes in `change_returns.rs` did not change.

Every agent path (MCP, `do` plan, plugins, attached app) reaches these functions through `vcs_command` or `vcs_call`. The permission table did not change: all three still need level `all`.

The link and `.git` file cases also close a second false success: removing a linked `.git` deleted only the link and replied `deleted: true`.

## Reasoned exceptions

1. `vcs.revert` still restores a named path outside the project folder. The caller named it, the argument is documented as relative to the repository root, and the command needs level `all`.
2. `vcs.commit` still commits the whole index, including changes that someone staged in a neighbouring folder. That is Git's and KiCad's behaviour, and the description says so.
3. A refused commit has already run `git add` on the listed files. If a listed file had a staged version that differs from HEAD and its disk copy equals HEAD, the staged version leaves the index. The old code did the same and then wrote the empty commit.
4. `vcs.amend` still accepts an unchanged tree, because rewording a message is its use.
5. `vcs.revert` in a repository with no commit still replies success and changes nothing. It is outside issues 1 to 3.
6. The check is in `Repo::commit`, not in `commit_index`. Local history snapshots use `commit_index` and have their own check.
7. The app scene `vcs-none` (`app/src/vcs/scenes.rs` `none`) now prints a set-up line to stderr when its project has no `.git`. `vcs-clean` does the same on a repository with nothing to commit. Both scenes render the same state as before. The app was not edited.

## Seen, not changed: neighbour hazards in `vcs.amend`

- With no paths it runs `read-tree HEAD`, which drops staged changes of the whole repository from the index. Files on disk stay.
- With paths the new tree is the parent plus those files, so changes to a neighbouring folder that the amended commit held leave the history. Files on disk stay.

Both follow KiCad's amend. A fix needs its own decision.

## Proposed `docs/deviations.md` entries

The orchestrator decides these (rule 37 of `docs/briefs/lanes.md`). That file is outside this task's paths.

- **Commit with nothing staged.** KiCad's commit dialog offers only changed files and needs one selected, so its interface cannot make an empty commit. Kelvin's command could. No file that KiCad writes differs.
- **Revert with no path.** KiCad's project tree reverts only selected project files. Kelvin's empty selection now means the project folder. Reason class: loses or corrupts work.

`vcs.remove` needs no entry: KiCad also leaves a parent repository alone. Only the reply changed.

## Proof on Windows

```sh
export CARGO_TARGET_DIR=C:/kelvin-build/target-<stream>
export TMP=C:/kelvin-build/tmp-<stream> TEMP=C:/kelvin-build/tmp-<stream>
export KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
cargo te vcs
cargo te ax
cargo xtask vcs
cargo check --workspace --all-targets
cargo xtask comments
cargo xtask file-size
cargo test -p kelvin-app vcs
```

`cargo te ax` covers the search detail byte budgets, because three descriptions grew.

## Mutations

Make each change alone, run `cargo te vcs`, see the named test fail, then restore.

| Change | Test that must fail |
| --- | --- |
| `remove_vcs`: replace the `return Err(...)` for a non-directory with `return Ok(())` | `a_project_in_a_subfolder_keeps_its_neighbours_and_gets_no_success_for_nothing`, `removing_the_repository_deletes_only_the_git_directory_when_asked` |
| `Repo::revert`: push `"."` for empty paths, as before | `a_project_in_a_subfolder_keeps_its_neighbours_and_gets_no_success_for_nothing` |
| `Repo::commit`: delete the `if !staged` block | the subfolder test, `a_commit_keeps_the_message_and_signs_with_the_author`, `the_first_commit_of_a_repository_has_no_parent` |
| `Repo::commit`: in the `None` arm use `true` | `the_first_commit_of_a_repository_has_no_parent` |
