# A7d The run in the app

Lane `t3/a7d` integrated into `int/A-3`. Ember 1.1 through 54ab785f2, resumed on Astra 6.3 High. Commits 0ffa8cbca..633b710d7.
Files changed against 83d565d69 in the batch, 41. Largest by lines changed were `attach.rs`, `attach/review.rs`, `attach/tests.rs`, `agent.rs` and `history.rs`.
Steps 1 through 6 implemented. Plugin settlement now lives in `shell/plugins/{run,ghost}.rs`. The keymap and palette own the two run actions.
Review each change stays the default. Only the person selects a mode, stored with the project conversation. Loading a project restores its choice before dispatch.
A script parks its draft and rolls the open design back. A safe run commits that draft immediately under the current run ID. A proposal keeps it parked until the person accepts.
File effects pause before the host runs them. Approval releases one call. The usual host and project permission checks still apply. An export following an unaccepted edit is refused.
Keep ends the current run in memory. A new run in the same session gets a fresh ID. Undo stops at another author and leaves earlier work for review.

## Proof on PC seat-app1, offline
- The inherited save and undo tests timed out after the mode reset. With bounded receives the baseline was 5 passed, 2 failed.
- `cargo test -p kelvin-app --bin kelvin-app -- <eight focused tests>` reported `8 passed; 0 failed; 0 ignored; 0 measured; 1195 filtered out; finished in 10.33s`.
- All eight failed with the activity, length, permission, save, export and run checks broken in the seat snapshot. `0 passed; 8 failed; 0 ignored; 0 measured; 1195 filtered out; finished in 7.86s`.
- Restored and checked a clean diff. The broader attachment, run, agent bar and plugin filters reported `61 passed; 0 failed; 2 ignored; 0 measured; 1140 filtered out; finished in 20.69s`. The ignored cases cover off-frame ghost construction and random sheet highlights.
- `an_undo_run_takes_back_every_step_and_stops_at_a_persons_change` leaves U1 at +7 mm after the person's +5 mm move.
- `forty_calls_need_one_decision_and_undo_run_leaves_kept_work_alone` keeps a +1 mm move, then combines one script and 39 edits. Stop refuses another edit. One undo leaves +1 mm and one redo restores +41 mm.
- `apply_then_review_never_writes_a_file_until_the_person_saves` checks disk bytes through rejection, a stale approval and a fresh approval.
- `apply_then_review_refuses_what_the_level_refuses_before_applying` checks read-only edit and script calls against the revision.
- `an_execute_that_writes_a_file_stays_a_proposal_in_apply_then_review` and the plugin export fixture check actual HTML output before and after review.
- `the_presence_line_never_shows_a_tool_name` and `why_reaches_the_inner_call_truncated_at_eighty_characters` pin tool descriptions and the 80-character limit.
- `cargo xtask agent-text --kelvin "$CARGO_TARGET_DIR/debug/kelvin.exe" --update` pinned 95f55b2f16aef4be614920ae1beaa81ae72bcc2698828490100df65024e6f29e (tools/list 4432 B, instructions 2499 B).
- Final CLI verification is queued on seat-app1.

## Scenes
The scene comparisons remain open.
Deviations and limits. The preview compares all open changes with disk, including the person's edits. It lists the first 30 items per document and reports any remaining count. A concurrent second session proposes changes while the first run awaits review.
Verdict pending the filtered CLI gate and visual verification.
