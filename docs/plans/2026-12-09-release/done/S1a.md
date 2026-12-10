# S1a Disk stamps and the project lock
Lane: lead thread delegated-task ecd49ecc-e32f-4985-8129-a149e4b0dc7a/ef65f59f-468d-4410-a384-145077d11fed   Model: Sonnet 5.5   Branch: int/S-1   Commits: 122f261d4..5416ca58a (S1a commits), v02 conflicts resolved in 1f6fb3185
Files changed: 33, +716 -148; largest: crates/cli/src/session.rs, crates/engine/src/core/save.rs, core/save_tests.rs, core/disk_stamps.rs, project/lockfile.rs
Steps done: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10   Steps not done: none
Anchors that had moved or were gone: none
Ran:
- seat-eng at 1f6fb3185, `cargo test --no-fail-fast -p kelvin-engine -p kelvin-ax -p kelvin-cli -- <changed areas>`: engine `536 passed; 0 failed; 37 ignored`, cli `47 passed; 0 failed; 6 ignored`, ax `28 passed; 0 failed`, mcp `3 passed; 0 failed`; 23 result lines, none failed
- seat-app1 before the last v02 merge (A-2 batch 2), `cargo test -p kelvin-app -- <changed areas>`: `287 passed; 0 failed; 27 ignored`
- `cargo xtask roundtrip`: `byte-identical: 767, legacy format: 351, failed: 1` (qa `fakeboard.kicad_pcb`, a 29-byte placeholder that is not a board)
- `cargo xtask` comments, dead-pub, dup-fn, swallow: 0 problems; file-size (5) and test-bar (1) name v02 files this branch does not touch
- Two processes on Windows, copy of pic_programmer: with `kelvin mcp` holding it, `kelvin pcb update` exits 1 `is open in Kelvin (locked by mukes on MMHV). Use `kelvin mcp --attach``; after an outside write `do {save:true, verify:"none"}` answers `nothing was written: ... was written on disk after Kelvin read it`, board unchanged; after the first process was killed `pcb update` takes the stale lock, exit 0, `.kicad_pro` unchanged
Tests added (each seen failing with the named line broken, seat-eng):
- a_save_refuses_a_design_file_that_changed_on_disk_and_writes_nothing: the disk check at the save funnel (ENGL-02): seen failing: yes
- a_background_write_leaves_a_stamp_so_the_next_save_is_checked: stamps of background writes (ENGL-02): seen failing: yes
- a_file_changed_while_the_design_loaded_is_reported_at_the_first_save: the stamp taken before the read: seen failing: yes
- a_save_that_stops_at_one_sheet_does_not_refuse_the_next_save_for_the_files_it_wrote: the stamp after each write: seen failing: yes
- a_lock_held_by_a_live_handle_is_reported_and_a_dead_one_is_not: lock liveness and the second tab: seen failing: yes
- kelvin_ax_claim_refuses_a_project_whose_lock_a_live_process_holds_and_names_attach (AX-04): seen failing: yes
- attack3_a_track_added_on_disk_by_another_program_is_not_overwritten, extended with verify none and the legacy save (AX-03): seen failing: yes
- a_history_restore_in_a_full_tools_session_is_not_undone_by_the_next_save (ENGL-09, ENG2-12): seen failing: yes
- update_given_a_project_file_writes_the_board_and_leaves_the_project_file, stitch_given_... (AX-02): seen failing: yes
- open_of_the_open_design_keeps_the_undo_history (AX-17): seen failing: yes
Scenes rendered and judged: none (no scene changed)
Deviations from the package:
- The lock holder takes a SHARED OS lock and a probe asks for it exclusively, the reverse of step 6: an exclusive lock on Windows stops KiCad and Kelvin from reading the owner
- `live_holder` not added: nothing calls it; `held_by_other_process` covers it
- `claim::take` also refuses another user's or host's lock (the CLI has no prompt to override it) and is skipped for dry runs and table-only `pcb stackup`
- `open` of the open design reloads when its files changed on disk, also without unsaved edits
- Outside Owns: core/engine_apply.rs (renote after file operations), shell/workspace/shared.rs ("Keep this copy" accepts the other tab's change), ax/ax/tests.rs (a helper made pub(crate)); three older tests that saved over an outside change adjusted
- docs/deviations.md: the older pf-ax entry replaced by two release entries, `Decided: pending: orchestrator`
Unsure about:
- Library files are checked only after Kelvin wrote or loaded them in this session (as the package orders)
- Volumes that accept an advisory lock and ignore it (SMB, synced folders) are not probed
- `core/mod.rs` is close to the 1,000-line limit
Lead's verdict: the lead built this package; for the orchestrator's review
