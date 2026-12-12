# U1b Move the 22 simple hand-built dialogs onto the shell
Lane: Ember 1.1 (lead thread)   Branch: t3/U1b   Commits: 977cac104..2d1cf241f
Files changed: 28, 713 insertions, 821 deletions; largest: shell/sheet_sync.rs, shell/sheet_pin.rs, viewer3d/select_model.rs, image_converter/view.rs, setup/import.rs
Steps done: 1 (code only; scenes are the batch's per EXECUTION section 4), 2, 3, 4 (budget lowered; xtask run is the batch's)
Steps not done: 4's cargo runs and 5's scene renders: batch/lead per EXECUTION section 4; seat compile check attempted, seats busy (below)
Anchors that had moved or were gone: none gone; frame lines had moved (all 22 found by name); regulator_dialogs and report_dialog use .modal( so the theme detector never counted them
Ran: local frame count before "count=43", after "count=23" (matches lowered budget 23); edit strings parse-checked with rustfmt --edition 2024, no errors
Ran: PC_SEAT=seat-app2 pc-sh U1b (compile check, 4 attempts): "pc-sh: another pc-sh call of seat-app2 still runs on the PC (pid 297135, lane int-U-3, since 12-10 09:14)"; seat-app1 the same (pid 300083, lane int-U-1, since 12-10 09:23); check not run, batch-built
Tests added: none (package Proof: no new test; existing tests unchanged except sheet_draw callers of the new sheet_sync::view signature)
Scenes rendered and judged: none by lane (batch renders per EXECUTION section 4)
First row (database_settings): frame replaced by dialog_shell::dialog Fixed(560) Body::Scroll; path line is the footer summary; Close is Primary::Ready and Spec.close; Test/Reload stay in the body; Esc chip and width arithmetic deleted
Deviations: budget 43 to 23, not 41: only 20 of the 22 were counted frames (regulator and report used .modal(); both migrated anyway)
Deviations: board_statistics is Body::Fill (its report scrolls itself; package step 2 rule), not the table's Scroll; height_hint keeps total 660
Deviations: advanced_config gains Cancel; header X and Esc now cancel (discard uncommitted text edits) where Esc used to act as OK; toggles/resets already saved at once as before
Deviations: destination error text moved from a body row to the footer summary; primary Blocked while the path is empty ("Output path cannot be empty.")
Deviations: remote Save Blocked from empty destination/prefix with the handler's own sentences (typing does not clear the error fields, so blocking on them would deadlock)
Deviations: render primary Blocked while output empty ("Enter the output file."); image converter exports are footer extras with Close as primary (handlers no-op with no image; Enter now closes)
Deviations: select-model embed checkbox moved from the footer into the last body row; sheet-pin footer is an empty bar (Primary::None)
Deviations: window parameter threaded into setup import/prompt, sheet_pin, sheet_sync, regulator dialogs, report dialog and calculator::view (callers in shell/mod.rs, setup/mod.rs, drawing_sheet_editor, sheet_draw tests)
Unsure about: compile unverified (seats busy through 7 attempts): possible unused-import warnings for the batch to sweep (candidates: sheet_sync el); Fill pane heights (board statistics, image converter, symbol checker clean height 180) judged from code only, no pictures seen
Lead's verdict: accepted after lead fixes. The lane's code had not compiled (a shell `dialog` call hidden by a local `dialog` in five files; fixed). Image converter: Export to File is the default button again and is blocked with no picture, through `Primary::Built`; Close is the cancel; Export to Clipboard shows only with a picture. Sheet pin: Cancel in the footer. 3D Models: the blocked reason names the numbers. Symbol checker: the report box no longer runs past the dialog. Setup import: a shorter reason that fits. Remote symbols: the footer no longer repeats a reason that the field shows. Not compiled by the lane, seen by the lead: 61 renders at 1440x900. Scrim: kept; docs/design-bar.md has no scrim rule, and U1f removes it for modeless dialogs.
