# S1d Renames that overwrite, case-only renames, and half-written exports

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. Three bounded fixes with the steps and the proof spelled out, plus one mechanical change in many writers. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 500 changed lines (tree rename 40, same-file helper and footprint library 120, design block 120, export writers 60, tests 160) |
| Depends on | none |
| Blocks | none |
| Owns | `crates/app/src/project_manager/tree_ops.rs`, `crates/engine/src/same_file.rs` (new), `crates/engine/src/lib.rs` (one `mod` line), `crates/engine/src/core/design/libraries.rs` (`save_library_footprint`), `crates/engine/src/core/footprint_edit/library.rs`, `crates/engine/src/core/design_block.rs` (`set_properties`), `crates/engine/src/design_block/mod.rs` (`FileOp`, `apply`), `crates/engine/src/richio.rs` (`write_text`), the direct `fs::write` export sites listed in step 6 |
| Shares | `crates/engine/src/lib.rs`: one line; any lane may add a `mod`. No other shared file. |

## Outcome

- Renaming a file in the project tree to a name that already exists is refused with "A file with this name already exists." Names with a path separator, `.` or `..` are refused. A case-only rename (`Fab.pdf` to `fab.pdf`) works on macOS and Windows.
- Renaming a footprint or saving it under a name that differs only in case no longer deletes it on macOS and Windows. After Save the library holds one file with the new spelling and the footprint's content.
- `design_block.set_properties` with a case-only rename keeps the block with all its files under the new spelling.
- A plot, drill file, netlist, report, STEP, VRML, GenCAD or position file that is interrupted never leaves a half-written file under its final name, and a failed write does not truncate the old file.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| SHELL-12 | S1 | Renaming a file in the project tree overwrites an existing file silently | `crates/app/src/project_manager/tree_ops.rs:129 rename` (`std::fs::rename(path, &new)`), `:107 commit_name`; the path is `path.parent().join(name)` |
| ENG2-03 | S1 | A footprint renamed or saved under a case-only different name is deleted on save | `crates/engine/src/core/design/libraries.rs:161 save_library_footprint` (`same_file`, `same`, `claimed` use `cfg!(windows)` only); `crates/engine/src/core/footprint_edit/library.rs:207 footprint_exists`, `:305 make_room`, `:362 save_as`, `:380 rename` |
| ENG2-04 | S2 | `design_block.set_properties` with a case-only rename and `overwrite` deletes the block | `crates/engine/src/core/design_block.rs:342 set_properties` (the `io::save` then `io::delete` ops), `crates/engine/src/design_block/mod.rs:147 save`, `:179 delete`, `:113 exists` |
| KNOWN-104 | S2 | Engine job writers do not write through a temporary file; a kill leaves a partial file | `crates/engine/src/richio.rs:52 write_text` (`File::create` truncates in place) with 20 callers; direct `fs::write` sites in step 6 |

KNOWN-104 is a row of `known-open.md`, not an audit finding; it is in this package because it is the same "the user's file is replaced or truncated before the new content is safe" fault.

Re-anchoring: all four hold in the live tree. SHELL-12: confirmed that `rename` has no existence or name check; `can_change` (`tree_ops.rs:13`) already excludes the open project, schematic, board and drawing-sheet files, so only other kinds reach `rename`. ENG2-03: confirmed; `footprint_exists` uses `Path::is_file`, which on APFS finds `R_0402.kicad_mod` for `r_0402`.

## How the code works today

**Tree rename.** `commit_name` (`:107`) calls `rename(s, &path, &name)`; `rename` computes `new = path.parent().join(name)`, returns `Ok` when `new == path`, asks once about a changed extension, then `std::fs::rename(path, &new)`. `rename(2)` replaces an existing destination.

**Footprint library.** `save_library_footprint(index)` writes the entry's footprint to `entry.file()` (the target), then decides whether to delete the file it was loaded from (`on_disk`):

```rust
let same_file = |file: &Path| file == target || (cfg!(windows) && file.to_string_lossy().to_lowercase() == target.to_string_lossy().to_lowercase());
let keep = in_library && (entry.footprint.is_none() || entry.on_disk.as_ref().is_none_or(|(file, _)| same_file(file)));
...
if let Some((file, _)) = entry.on_disk.as_ref().filter(|_| !keep) && file.is_file() && !claimed(file) {
    std::fs::remove_file(file)?;
}
```

On a case-insensitive volume `R_0402.kicad_mod` and `r_0402.kicad_mod` are one file; `keep` is false, `file.is_file()` is true, nobody claims it, and the file just written is deleted. `make_room` (`library.rs:305`) loads the same file as a second document when `overwrite` is true and `leave_library`s it, which repeats the removal. Without `overwrite`, `footprint_exists` makes `rename` fail with "already exists" for the footprint's own file.

**Design block.** `set_properties` loads the block, applies the properties and, when the name changed, builds ops `io::save(new)` then `io::delete(old)`. `io::save` reads the block's source files into the ops (`FileOp::Write { text }`), so the content is held in memory before any op runs. `FileOp`s run in order in `design_block::apply` (`design_block/mod.rs:213`); there is no rollback. On a case-insensitive volume `block_dir(new)` and `block_dir(old)` are one directory, so the final `RemoveDir(old)` removes what was just written.

**Writers.** `richio::write_text(path, bytes)` is `write_text_mode(&mut File::create(path)?, bytes)`: the target is truncated at once and filled later. `atomic_file::write_with` (`atomic_file.rs:94`, `pub(crate)`) writes a sibling temporary file, syncs it and renames it over the target.

## Work, in order

1. **Tree rename (SHELL-12).** In `tree_ops.rs rename`, before the extension question: refuse when `name` contains `/` or `\`, equals `.` or `..`, or is empty after trimming, with "Names cannot contain path separators." Compute `new`; refuse when `new.exists()` and not `same_file_on_disk(path, &new)` (step 2) with "A file with this name already exists." The error goes into `s.manager.entry_error` through the existing `Err(String)` return, like the extension message. Reason for the same-file exception: a case-only rename must work on macOS, where `new.exists()` is true for the file itself. What stays: the extension confirmation, the directory rename, delete.

2. **`same_file_on_disk` (new `crates/engine/src/same_file.rs`, ENG2-03 and SHELL-12).** `pub fn same_file_on_disk(a: &Path, b: &Path) -> bool`:
   - both exist: on unix compare `(dev, ino)` from `std::os::unix::fs::MetadataExt`; on Windows compare `canonicalize` results; any metadata error returns `false`;
   - one or both missing: `a == b`, or, when `cfg!(any(windows, target_os = "macos"))`, equal after `to_string_lossy().to_lowercase()`.
   Reason: existing paths decide by inode so a case-sensitive APFS volume is handled correctly; missing paths cannot be asked, so the platform default decides. The app (`workspace/mod.rs:192`, `tree_ops.rs:299`) and the engine (`core/sch_remap.rs:42`, `sch/eeschema_helpers.rs:216`) each have their own `same_file`; do not touch them, but have the app's `tree_ops.rs` call the engine's new function as `kelvin_engine::same_file_on_disk` (export it in `lib.rs`). One `mod same_file;` line and one `pub use`.

3. **Footprint library (ENG2-03).**
   - `save_library_footprint`: replace both closures (`same_file`, `same`) with `same_file_on_disk` and delete the `cfg!(windows)` expressions.
   - After the write, when the old `on_disk` file exists, is the same file as the target by inode, but its directory entry has a different spelling than `target` (list the directory with `std::fs::read_dir` and compare the entry names byte for byte), rename it through a temporary name in the same directory (`old -> <target>.kelvin-rename -> target`) so the directory entry takes the new spelling. Trap: whether `rename(tmp, target)` over a differently cased existing entry keeps the old or the new spelling differs between APFS, HFS+ and NTFS and is not known here. The executor must run the test on the Mac mini (a case-insensitive APFS volume) and on the Windows PC and read the directory names, not trust `is_file()`.
   - `footprint_exists` and `make_room` (`library.rs:207`, `:305`): `rename` and `save_as` pass the current document; when `same_file_on_disk(file_in(dir, new_name), current_file)` the new name is the footprint's own file: skip `make_room` and the "already exists" refusal, and let the save rename it in place (the case change). Keep the refusal for a different file.
   - What stays: Linux behaviour (case-sensitive) is unchanged; `rename` and `save_as` for a different name are unchanged.

4. **Design block case-only rename (ENG2-04).** Add `FileOp::Rename { from: PathBuf, to: PathBuf }` to `design_block/mod.rs` and its arm in `apply` (`std::fs::rename`, error text `"Design block folder '{}' could not be renamed."`). In `set_properties`, when `block.name() != id.item_name` and `same_file_on_disk(block_dir(lib, new), block_dir(lib, old))` (this includes the case-only rename on any volume where the two are one folder): do not call `io::save` plus `io::delete`. Build `[Rename(old_dir -> new_dir), Rename(new_dir/old.kicad_sch -> new_dir/new.kicad_sch) and the same for `.kicad_pcb` and `.json` when the old file exists, then the metadata `Write` for the changed description, keywords and fields]`. The directory rename is a change of spelling of itself, which `rename(2)` allows on APFS and NTFS. Refuse (as today) when `overwrite` is false and a different folder exists; with the same-folder case there is nothing to overwrite, so `overwrite` is not needed and `exists()` must not refuse it. `design_block::apply` is not transactional; the rename ops lose nothing on failure, which is why this is chosen over "delete first, then write". What stays: the ordinary rename (different names) keeps `io::save` plus `io::delete`.

5. **`richio::write_text` becomes atomic (KNOWN-104).** Change the body to `crate::atomic_file::write_with(path, |file| write_text_mode(file, contents))`. Traps, in this order: (a) when `path` exists and is not a regular file (a device such as `/dev/null`, a FIFO, a directory) fall back to the old in-place `File::create`; check the oracle gates for `--output /dev/null`-style paths with `rg '/dev/null|NUL' xtask crates/engine/src`. (b) `write_with` refuses a read-only file (`refuse_read_only`); the old code failed with the OS error too, so the message changes only in wording. (c) the temporary file is created next to the target, so the target's directory must be writable; the old code needed that only for new files. Say this in the commit message. Bytes written are unchanged. The entry "Every write of a user file is atomic" (`docs/deviations.md:388`) already covers `FILE_OUTPUTFORMATTER` targets; add the plot, drill, netlist and export writers to its "KiCad source" line in the same commit, and leave its `Decided:` line as it is.

6. **Direct `fs::write` sites in export code (KNOWN-104).** Replace with `crate::atomic_file::write(path, bytes)` (same arguments, same `Result` handling) at each of: `crates/engine/src/pcb/export/step/mod.rs:84`, `.../vrml/mod.rs:106`, `.../vrml/exporter_vrml.rs:576-577`, `.../jobs.rs:342,347,358`, `.../gendrill_excellon_writer.rs:369`, `.../gendrill_gerber_writer.rs:239`, `crates/engine/src/sch/plot/job.rs:756`, `crates/engine/src/jobs/sch_bom.rs:191`, `crates/engine/src/jobs/destinations.rs:230`, `crates/engine/src/pcb/plot/brditems.rs:81` (the `binary` branch), `crates/ax/src/cli/sch_jobs.rs:127` (the non-text branch). These come from `rg 'fs::write\(' crates/engine/src/{sch,pcb/export,pcb/plot,jobs} crates/ax/src/cli`; run the same search again at the start and treat a site the list misses the same way, except tests, scratch files and cache files (`pcb/board_cache.rs`, `pcb/model3d/cache.rs`, `parts/stock.rs`: leave those). Not verified: that no oracle gate compares directory listings during an export (a temporary sibling exists for a moment).

## Proof

| Finding | Reproduction before | After |
| --- | --- | --- |
| SHELL-12 | In a scratch project folder create `a.txt` ("A") and `b.txt` ("B"); test calls `tree_ops::rename(&mut s, a, "b.txt")`. | Returns `Err("A file with this name already exists.")`; both files keep their text. `rename(a, "../x")` returns the separator error. `rename("Fab.pdf", "fab.pdf")` succeeds on macOS. |
| ENG2-03 | Scratch footprint library with `R_0402.kicad_mod`; `footprint.rename {"footprint":"Lib:R_0402","name":"r_0402","overwrite":true}`; `save()`. Run on macOS (or a case-insensitive scratch volume): the library is empty. | The library holds one entry whose name is `r_0402.kicad_mod` (read the directory) with the footprint's content; without `overwrite` the rename also succeeds. Also run the Windows PC build: same result. |
| ENG2-04 | Block `LDO` in a scratch design block library; `design_block.set_properties {"block":"Lib:LDO","name":"ldo","overwrite":true}`. Before: the folder is removed. | `design_block.list` shows `ldo` with its schematic, board and json under the new spelling. |
| KNOWN-104 | Export a plot to a path in a scratch folder with a failing writer (inject by making the output a directory of the same name, or kill the process during a large write); the old file is truncated or half written. | The old file is intact on failure; the new file appears whole. `cargo xtask oracle` kinds for plots, drill, netlist and positions still equal `kicad-cli` bytes. |

New tests, each seen failing with the named line broken:
- `rename_onto_an_existing_file_is_refused_and_keeps_both_files` (app, `tree_ops` tests): guards a contract, the user's files.
- `a_name_with_a_separator_is_not_a_rename_into_another_folder`: guards a contract.
- `same_file_on_disk_follows_the_inode_when_both_exist_and_the_platform_when_one_is_missing` (unix only for the inode half): logic no gate reaches, expectation by construction (hard link and symlink).
- `a_footprint_renamed_to_its_own_name_in_another_case_survives_the_save` (`#[cfg(any(windows, target_os = "macos"))]`): pins ENG2-03.
- `a_case_only_block_rename_keeps_every_file` (same cfg): pins ENG2-04.
- `an_export_that_fails_midway_leaves_the_old_file_whole` (writes to a path whose temp creation fails): pins KNOWN-104.

## Out of scope

- Disk stamps and locks: S1a. Library files changed outside: not covered.
- Other writers of user data that are already atomic (`atomic_file` callers).
- Cache and scratch files under `pcb/board_cache.rs`, `pcb/model3d/cache.rs`, `parts/stock.rs`.
- Renaming the open project, board or schematic from the tree: already excluded by `can_change`.

## Owner decisions

None.

## Dropped

None. Not verified: the spelling that `rename(2)` leaves on APFS, HFS+ and NTFS when the destination exists with different case (step 3 says to test it); whether `D:/kelvin/ref/kicad`'s `FILE_OUTPUTFORMATTER` oracle comparisons care about the temporary sibling file (step 6).
