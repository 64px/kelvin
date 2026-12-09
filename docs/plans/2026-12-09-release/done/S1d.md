# S1d Renames that overwrite, case-only renames, and half-written exports
Lane: lead thread delegated-task ecd49ecc-e32f-4985-8129-a149e4b0dc7a/ef65f59f-468d-4410-a384-145077d11fed   Model: Ember 1.1   Branch: t3/S1d   Commits: 9d4de479f..310397b12 (+ this record)
Files changed: 28, 274 insertions, 36 deletions; largest: crates/engine/src/same_file.rs (64), crates/app/src/project_manager/tree_ops.rs (59), crates/engine/src/core/footprint_edit/tests.rs (27), crates/engine/src/core/design/libraries.rs (24+4), crates/engine/src/core/design_block/tests.rs (24)
Steps done: 1, 2, 3, 4, 5, 6   Steps not done: none in code; post-fix compile/tests not returned by the seat (see Ran)
Anchors that had moved or were gone: make_room is library.rs:339 (package said 305); tree_ops.rs has no same_file at :299 (the app helper stands at shell/workspace/mod.rs:192 and was left untouched, as the package orders)
Ran:
- APFS probe (python3, MacBook scratch, case-insensitive APFS): Q1 `rename(Fab.pdf->fab.pdf) listing: ['fab.pdf']`; Q2 (the step-3 trap) `rename(tmp->r_0402.kicad_mod) over R_0402 listing: ['R_0402.kicad_mod', 'fab.pdf']` with content NEW — rename over a differently cased entry keeps the OLD spelling, so the two-step restyle is required; Q3 two-step `listing: [..., 'steps.kicad_mod']`; Q4 dir rename `listing: [..., 'ldo.kicad_block']`
- Pre-fix, seat-eng, `cargo test -p kelvin-engine -- a_footprint_renamed_to_its_own_name_in_another_case_survives_the_save a_case_only_block_rename_keeps_every_file an_export_that_fails_midway_leaves_the_old_file_whole`: `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 2623 filtered out` (block: `left: [] right: ["ldo.kicad_block"]` at tests.rs:166; footprint: panic `an open library footprint document holds its footprint` at libraries.rs:149; richio test cfg(unix), 0 matched on Windows)
- Post-fix attempt on seat-eng (before the last two fix commits): `error: could not compile kelvin-engine (lib test) due to 2 previous errors` (the exhaustive FileOp match in write_targets.rs and the cfg tail-blocks in same_file.rs; both rewritten, commit 310397b12)
- Everything after that: batch-built (seat-eng stayed busy with S3b/S3e/int-S-1/tc-T1c through repeated exit-76 retries; lead took the batch)
Tests added:
- rename_onto_an_existing_file_is_refused_and_keeps_both_files (app tree_ops): pins SHELL-12; break by deleting the exists refusal in rename; seen failing: no, for the batch
- a_name_with_a_separator_is_not_a_rename_into_another_folder (app tree_ops): pins the separator contract; break by removing the separator check in rename; seen failing: no, for the batch
- same_file_on_disk_follows_the_inode_when_both_exist_and_the_platform_when_one_is_missing (engine same_file): logic no gate reaches; break by returning a == b always (hard-link assert fails) or by dropping the lowercase missing branch; seen failing: no, for the batch
- a_footprint_renamed_to_its_own_name_in_another_case_survives_the_save (engine footprint_edit tests, cfg windows/macos, overwrite true and false, directory names read): pins ENG2-03; break by removing the restyle_to_target call (spelling assert fails) or restoring exact-path keep (file deleted on macOS); seen failing: no, for the batch (pre-fix failure quoted under Ran)
- a_case_only_block_rename_keeps_every_file (engine design_block tests, cfg windows/macos, directory names read): pins ENG2-04; break by removing the same-folder branch in set_properties (folder deleted, listing []); seen failing: no, for the batch (pre-fix failure quoted under Ran)
- an_export_that_fails_midway_leaves_the_old_file_whole (engine richio tests, cfg unix): pins KNOWN-104; break by restoring File::create in richio::write_text (write succeeds, content "new"); seen failing: no, for the batch
Scenes rendered and judged: none (no scene changed; the tree rename error shows in the existing entry_error line, worded by the package)
Deviations from the package:
- Step 3 restyle condition generalised: it runs for a live in-library entry (footprint present) whose directory entry spelling differs from the target, not only when on_disk exists; save_as's new entry has on_disk None and would otherwise keep the old spelling on APFS (Outcome requires the new spelling for save-as too)
- Step 3: footprint_exists itself unchanged; the own-file skip lives in make_room only (new/duplicate/paste must still treat a case-insensitive hit as taken)
- Step 6 sites the package list missed, treated the same way per its instruction: jobs/project_files.rs (local settings), ax jobset_run.rs (recorded stdout), ax pcb_render.rs and pcb_studio.rs (PNGs), ax sim.rs (output text); five now-unused `use std::fs;` imports dropped
- crates/engine/src/core/write_targets.rs (outside Owns): its exhaustive FileOp match gained the Rename arm (from and to both listed), forced by step 4's new variant
- Step 5 trap (a) implemented as: existing non-regular file (metadata follows links, so a link to /dev/null also falls back) keeps File::create; the rg for /dev/null and NUL found no oracle path, only git hook config in vcs/remote.rs
Unsure about:
- Current head never compiled on the seat: the two errors seen were fixed by construction (write_targets arm; same_file rewritten with cfg-gated helper fns like atomic_file's) but no compiler has confirmed the result; the batch build is the first compile
- NTFS rename-over spelling not probed (APFS probed above); the two-step restyle gives the target spelling on either outcome by construction, and the engine test reads NTFS directory names in the batch
- Whether an oracle gate compares directory listings mid-export and minds the temporary sibling (the package's own not-verified)
- Window in save_library_footprint: if the process dies between the restyle's two renames, the file sits at `<target>.kelvin-rename`; named so a human spots it, never deleted by code
Lead's verdict:
