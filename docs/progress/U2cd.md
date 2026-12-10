# U2cd (U2c + U2d)

Branch t3/U2cd. U2c committed 571437c32, U2d committed f732c2f81, records in done/U2c.md and done/U2d.md. Seat verification done: kelvin-app test rows_height passed, floor->ceil mutation failed (308 vs 280), restored passed, cargo check -p kelvin-app -p xtask --all-targets Finished in 41.94s exit 0 (seat-app2).

## U2c

Twelve sites converted: gerbview print layers/mirror to Checkbox, modes/scales to RadioItem; draw-params scopes to RadioItem; new-project and clone-repository folder checks to Checkbox; jobset layer rows to Checkbox (hide_label, swatch row keeps press), jobset On/Off button to Switch; layers panel check_row to Checkbox; palette toggle_field to Switch (standard, On/Off words removed, Default word kept for the unset state), three_state_field to Checkbox with DASH glyph for Leave unchanged; form_many items to Checkbox (hide_label); 3D viewport and preset rows to RadioItem. Nested kit controls carry the same action as their row; pointer press lands on the topmost handler only (vendor/rune primary_target), so no double toggle. Helper fns checkbox/choice_row deleted in gerbview/print.rs and project_manager/new.rs.

Remaining CHECK_SMALL: start_wizard/view.rs:81 (tick helper, O2a-owned file), start_wizard/view.rs:122 (step badge), shell/agentbar/view.rs:63 (completed-step mark, not a control).

## U2d

chrome::scrolled wraps scroll + 24pt edge fade; scrolled_rows sets height via rows_height (floor to whole rows, capped at count). 115 sites wrapped by script (/tmp/u2d_transform.py, report /tmp/u2d_report.txt), review-fixed at sim_model_dialog params_list, vcs compare changes list, checks lower pane. Fade inserted at: 3 scroll_x sites (horizontal, helper is vertical), pcm reports stick_bottom:true. console.rs stick_bottom:true gained fade (script string-span quirk skipped it, hand-fixed). Nets list uses scrolled_rows with min_h 3 rows (was fractional list_h). Unused ScrollSpec imports removed in 66 files.

Bars: app-wide always injected in crates/app/src/main.rs scroll_argv (CLI --scroll-bars still overrides); scene runner already passes --scroll-bars always (xtask scenes run.rs). Per-element bars do not exist in Rune (runtime-global scope only). Preferences entry belongs to U4l.

Budget: scroll_no_fade in xtask theme_scan (zero; shell/chrome.rs exempt as the helper home). Python port of chain_around over the tree: 0 faults.

Exceptions to the helper form: the 3 scroll_x sites and 2 stick_bottom:true sites (pcm reports, console output) carry scroll_edge_fade directly because scrolled() is vertical stick-false; every other region uses scrolled/scrolled_rows or its pre-existing fade.
