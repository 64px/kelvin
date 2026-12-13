# A7d The run in the app

Lane `t3/a7d` integrated into `int/A-3`. Ember 1.1 through 54ab785f2, resumed on Astra 6.3 High, final CLI and visual checks on Astra 6.3 Low. Commits 0ffa8cbca..caa68d921.
Files changed against 27f9ec1ac in the batch, 42. Largest by lines changed were `attach.rs`, `attach/review.rs`, `attach/tests.rs`, `agent.rs` and `history.rs`.
Steps 1 through 6 implemented. Plugin settlement now lives in `shell/plugins/{run,ghost}.rs`. The keymap and palette own the two run actions.
Review each change stays the default. Only the person selects a mode, stored with the project conversation. Loading a project restores its choice before dispatch. A script parks its draft and rolls the open design back. A safe run commits that draft immediately under the current run ID. A proposal keeps it parked until the person accepts.
File effects pause before the host runs them. Approval releases one call. The usual host and project permission checks still apply. An export following an unaccepted edit is refused. Keep ends the current run in memory. A new run in the same session gets a fresh ID. Undo stops at another author and leaves earlier work for review.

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
- `cargo test -p kelvin-cli -- the_default_surface_is_four_tools an_attached_server_does_not every_name_in_the_always_on_text --nocapture` reported `3 passed; 0 failed` and MCP `1 passed; 0 failed`. Local and attached tools/list measured 4432 B and 4121 B.
- `cargo build --bin kelvin` and `cargo xtask agent-text --kelvin "$CARGO_TARGET_DIR/debug/kelvin.exe"` exited 0. The pinned hash matched and no denied names appeared.

## Scenes
At c5a59e9d5, 19 renders and 11 probes passed. Inspecting the PNGs exposed a covered sync notice, a clipped project title and part names below a tall preview. At 3c721847b the card clears the measured notice, the search field collapses at 1440 px with an active agent and grouped changes precede the image.
Deviations and limits. The preview compares all open changes with disk, including the person's edits. It lists the first 30 items per document and reports any remaining count. A concurrent second session proposes changes while the first run awaits review.
Integrated 27f9ec1ac at 06e73a164. At 4a5f310d4 the offline app run reported `53 passed; 0 failed; 2 ignored; 0 measured; 1164 filtered out; finished in 11.47s`. The app built. Only an unused Diff import and records changed after that build.
Inspected all 20 PNGs under `C:/kelvin-build/tmp-v02-seat-app1/a7d-final/`. Three scene filters produced 10 + 3 + 7 renders, 12 probes, zero skipped, zero failures, exit 0.
- `agent-{run,run-stale,run-history,presence}{,-dark,-small}.png`. Full project name and activity fit. Named moves precede the strip. The warning clears sync, both decisions fit and one row holds 12 steps.
- `agent-run-split.png`. The card and both buttons stay inside the focused board pane beside the schematic.
- `agent-bar{,-dark,-small,-empty,-no-project,-waiting,-waiting-stale}.png`. Both settings fit. A stale proposal only offers dismissal.
Lead verdict. Ready for orchestrator review, including the automatic apply boundary and the combined proposal-card move.

## Integrated Windows check on 13 December

The first run on `3aed2ba8a` rendered ten run-card pictures and checked five repeat pairs. One pair failed. The stale case caught the board comparison in progress once and complete once. The only changed area was the status pill. The corrected scene asks for the actual check and waits for completion. The scene contract requires its one pending board update as well as the warning about the manual edit.

On `d9c20b894` all three stale images and the repeat showed the result and the warning. They matched the original approved images byte for byte. Inspected `agent-run-stale.png`, `agent-run-stale-small.png` and `agent-run-stale-dark.png`. The warning, Undo run and Keep fit at both sizes. Also inspected `proposal.png`, `plugin-proposal.png`, `plugin-proposal-dark.png` and `plugin-proposal-sheet.png`. All four repeat pairs matched.

The legacy attached tool list now explains when saving an image or design needs approval. The CLI test checks these rules and the current edit and execute policy. The frame scan counts a headless-only file read and a worker join guarded by `is_finished()`. The initial workspace app process stopped with Windows heap corruption. The 32 tests around the failure passed twice on that binary. See the execution log for the separate full app run and remaining risk.
