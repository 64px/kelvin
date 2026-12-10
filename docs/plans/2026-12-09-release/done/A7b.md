# A7b A run as a unit: the change list, checkpoints, undo of all, and a record in the project
Lane: lead of group A-3   Model: Sonnet 5.5   Branch: int/A-3   Commits: 70a1b2c36..the commit that adds this record
Files changed: 30; engine core/runs.rs 164 (new), ax/changes.rs 112 (new), ax tests.rs 60, do_tool.rs 63, ax/mod.rs 70
Steps done: 1, 2, 3, 4, 5, 6   Steps not done: none
Anchors that had moved or were gone: merge_undo_since moved to core/runs.rs; do_tool.rs gained A8b's `key` while this was built
Ran (`~/kelvin-build/mac-seat`, gates from the worktree with the seat-built xtask): see the batch message for the final numbers
Tests added (each seen failing: yes):
- changes_equal_the_diff_of_the_files_on_disk_after_a_save (break: the board left out of the list)
- undo_all_stops_at_a_persons_change (break: the run check removed)
- a_checkpoint_returns_the_board_it_named_and_redo_returns_the_run (break: one entry's changes dropped from the fold)
- an_agent_save_titles_the_local_history_and_writes_the_same_bytes_as_an_untitled_save (break: title not recorded)
- do_returns_to_a_named_checkpoint_and_undo_all_to_the_start_of_the_session (break: "all" sent as a plain undo)
- a_change_picture_is_at_most_1000_pixels_on_its_long_side (break: no cap)
Scenes rendered and judged: no app screen changed. `render {changes:true}` on the jetson board (85 MB, R1 and C1 moved): before, after and changes crops are clear and each part is numbered; 792x1000
Timings (debug build, jetson board): checkpoint 1.8 s (first call 7 s); changes since checkpoint 3.2 s; changes since disk 13.8 s; render changes 22 s. Release not measured
Deviations from the package:
- the run id is on Engine and the history entry, not on Transaction
- no cache by revision for the rendered text: it renders once per call; a cache would hold 85 MB on the largest board
- a checkpoint holds every board and sheet text, not only the modified ones
- the reply of a changing do says `session_changes` (`changes` is taken); an undo reply is the edit list plus `steps` and `stopped_at`
- the history title is written by SaveArgs.author in the CLI and by the autosave tag title in the app
- the legacy ten-tool `undo` accepts `all` and `to` but its schema does not list them (byte cap)
Unsure about: changes since disk is four times slower than since a checkpoint on the 85 MB board (the diff reads the saved side from disk); the app's autosave title has no test
Lead's verdict: built by the lead; accepted in batch 1
