# U3c Display names and actionable errors
Lane: [Kelvin U3 · platform keys, errors and glossary](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A46d6f9cb-dcf5-4c0c-bd60-5a16542223f6)   Model: Astra 6.3 High   Branch: t3/kelvin-0-2-u3c-u3d-u3b   Commits: 0baef2370b
Files changed: 39 under crates/app/src. Largest by lines changed are shell/names.rs (139), shell/explain.rs (99), project_manager/jobset.rs (56), vcs/mod.rs (55), shell/attach/outside.rs (47).
Steps done: 1–5, 7–8. Step 6 ships with U3b.   Steps not done: none in code.
Anchors that had moved or were gone: The form header tag was already gone. The palette tag remains. Cancel already uses the shared footer. The pad layer picker lives in dialogs/pcb/pad_properties.rs, with the header in pad_table/view.rs. Proposal lines come from shell/attach/outside.rs.
Lane run deferred to the group results below.
Source evidence: All 89 advanced keys have titles. The canonical keys and layer names remain the values used for edits. Rustfmt parsed the changed files and git diff --check passed.
Tests added: write_failure_keeps_the_path_and_os_code_out_of_the_cause pins the basename, reason and raw details. schematic_label_kinds_have_distinct_kicad_names pins the four label names. Seen failing in the U-2 mutation run.
Batch mutations: Show the full path in the cause, then change the global label to a local label. Run the respective new test against each change and restore.
Batch kelvin-app filters: the two tests above, an_attached_edit_writes_a_staged_file_only_inside_the_project_and_shows_its_path, a_waiting_proposal_keeps_the_talk_and_takes_a_click_on_accept_or_reject, the_keyboard_alone_reaches_accept_and_presses_it, a_proposal_that_went_stale_before_it_was_drawn_still_says_why, a_toast_is_shown_alone_and_errors_stay, a_prefilled_length_field.
Batch kelvin-app filters: gerbview::tests, the_bom_dialog_runs, run_jobs_runs, cloning_a_local_repository, the_status_line_says_why_external_plugins, a_cancelled_turntable, cancel_during_encoding, state_stays_small. Check xtask words after U3b.
Scenes rendered and judged: none. U-2 to check section 8, readable causes and next steps, names, and one proposal decision.
Batch scenes: proposal, agent-ghost, import-netlist, draw-textbox-form, long-command-form, pad-padstack, via-padstack, board-setup-stackup, manager-jobset, manager-jobset-plot.
Batch scenes: manager-clone-error, manager-jobset-log, 3d-capture, class-label-form, gerber-export-pick, gerber-menu, 3d-menu, edit-advanced-config, vcs-error, symbol-broken.
Deviations from the package: W4B uses Action. Capture offers Retry. Other sites give the next step in text or use existing controls. Details uses Rune help. String-only workers log raw details and return the cause. The presenter reuses io_reason with wider sibling visibility, carries typed command errors and handles job errors.
Deviations from the package: job_title uses the engine description and returns String. Unknown item kinds borrow their input. The standalone proposal retains decisions when no waiting agent bar is visible.
Unsure about: Verify help access and wrapping at smaller sizes, general job and plugin messages, and the state size budget after adding details. The scanner cannot establish coverage of dynamic fallbacks.

On PC snapshot d1b2a377f both deliberate changes failed their respective tests. The cause exposed the full path and the global label appeared as local. Restoring both passed the pooled app run, 54 passed and 0 failed.

Inspected the 20 named scenes in shots and pairs. The proposal shows one Reject and Accept pair. Clone, job and VCS errors carry the cause and a next step above Details. The long command wraps. The pad and via dialogs name their layer modes, and the advanced settings list uses titles. The stackup material arrow reached the thickness field. 7fa88e870 removed the redundant ellipsis and made space for the chevron. The old VCS scene still demanded raw Git output. 0f66c238c now checks the actionable message and Details. The 3D progress repeat differed in 6,707 pixels within the board preview, outside the progress label.

On b439e6e4a the material selector and thickness field no longer touch. The VCS scene and its repeat passed. The second 3d-capture-progress repeat again differed only in the board area from (412,176) to (1029,719). The four RGB strips below y740 share SHA1 prefix 300058bc84, including the progress bar, frame count and Cancel. Reported the 3D rendering issue to root. The automated repeat remains a failure.

In the final table and route pictures the labels, routing totals and Keep and Discard actions fit. The 3D board repeat remains open with root.

U-2 accepts the copy changes with the separate 3D repeat failure recorded.
