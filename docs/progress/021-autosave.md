# 0.2.1 lane autosave

Source: Backplane_KiCad PR 53 (`HeadNewerThanProjectFiles`, `wxNO_DEFAULT`).

## Audit result (probes run on the PC)

- crash (files older than the autosave): offered, plain form. Correct.
- file saved outside after the autosave (bytes differ): offered in the warning form (Keep Current Files default). Correct, already so.
- time-only move (sync, `git pull` of the same bytes) or only `.kicad_prl` rewritten: offered plain, but the dialog named a "last saved" time after the auto-save time ("newer than the saved project files" with an older auto-save). This is the real part of gap 1. Hiding the offer on file times was tried and rejected: the existing test `files_whose_times_alone_moved_after_the_autosave_still_leave_the_work_offered` pins that a sync must not hide unsaved work. Fixed the time shown instead (`checked_recovery_offer`): never later than the auto-save, never from view state.
- `check_autosave_files`: default Restore, marked destructive. Gap 2, fixed: default Keep Current (`autosave.rs`).

## Decisions

- The plain crash dialog (`after_crash`) keeps Restore as default. It shows only when no file changed since, Restore keeps a copy of the current files, and 5 existing tests pin Enter = Restore there. The PR changed the default of its only dialog, which has no warning variant.
- No history snapshot or tag when the offer is dropped (the PR does this): Kelvin's offer is a pure query, also run under lock to verify an offer.
- Mtime is not a decision input (see above); content (blobs) decides, as before.

## Tests (new)

- `crates/app/src/autosave/tests.rs`: `enter_on_the_auto_saved_files_dialog_keeps_the_current_files`.
- `crates/engine/src/vcs/tests_history.rs`: `an_autosave_is_offered_after_a_crash_and_with_a_warning_after_a_save_outside_but_not_when_the_files_match_it` (the three states of the PR's QA case), `a_project_file_that_only_moved_in_time_after_the_autosave_stays_offered_without_a_later_saved_time`, `a_view_state_file_rewritten_at_close_does_not_date_the_last_save_of_the_project_files`.

## Gate numbers

First run on seat-eng (before the time-rule rewrite): `cargo te vcs::tests_history` 18 passed; `cargo test -p kelvin-app autosave::` 39 passed, 1 failed (the time-only test above, which led to the rewrite).
