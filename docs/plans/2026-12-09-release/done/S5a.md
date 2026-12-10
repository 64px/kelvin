# S5a Dialog input validation
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A1eba2ca9-6fb1-4994-9de3-4c2bdc1577da   Model: Ember 1.1   Branch: t3/S5a   Commits: dbd65be11..a741fd005
Files changed: 28, largest: setup/fields.rs, setup/profiles.rs, setup/teardrops.rs, setup/tuning.rs, setup/stackup.rs
Steps done: 1, 2, 3, 4, 5, 6 (6 = parity, no code change)   Steps not done: none
Anchors that had moved or were gone: none; every named anchor found by name (line numbers shifted slightly)
Ran: PC_SEAT=seat-eng cargo test (before, 13 new tests) "test result: FAILED. 0 passed; 13 failed"
Ran: PC_SEAT=seat-eng cargo test (after, 22 new + untouched-pages guard) "21 passed; 2 failed" (two test baselines), then fixed tests "2 passed; 0 failed"
Ran: PC_SEAT=seat-eng cargo test (existing pad typed tests) "2 passed; 0 failed"; ok_on_pages_that_nobody_touched_sends_no_command ok
Tests added: a_teardrop_max_length_that_is_not_a_length_is_an_error_not_zero + a_bad_teardrop_length_stops_ok_and_writes_nothing (DLG-02 page + apply_setup), tuning/mask_paste/defaults/stackup/constraint/sizes/net_classes/hatch/formatting/sch_annotation/sch_formatting/profiles variants, fields length/number/ratio/margin tests, a_typo_in_another_layers_primitives_refuses_ok (DLG-03), a_bad_cell_stays_in_edit x2 (DLG-08), adding_a_missing_script_keeps_the_form_and_says_why (DLG-10); all seen failing: yes (13 before-run failures; fields/hatch/formatting/sch/profiles tests only compile after the signature change)
Scenes rendered and judged: none (lane does not render); added board-setup-teardrops-error (crate::setup::scene_teardrops_error) for the lead to render
Deviations from the package: DLG-14 closed as parity (dialog_shim.cpp:1871 OnCharHook, plain Return falls through at :2032, Shift+Return non-multiline posts OK at :1912-1915, Ctrl+Return OK at :1951; no wxTE_PROCESS_ENTER in unit_binder); fault field names use view input keys; stackup thickness empty-after-typing errors but untouched empty stays 0; BOM empty nickname also keeps the form; scene_table.rs one-line registration (outside Owns)
Unsure about: Ratio::get validates with the evaluator but computes with the old prefix parser, so "1.5abc" for a ratio follows evaluator acceptance (untested on seat beyond "abc"); stackup display sums still read garbage as 0 for the on-screen total (args refuses at OK)
Lead's verdict: accepted in batch 1 as built; lead fix: the drive-letter literal in one test; scene board-setup-teardrops-error judged (the error shows, focus stays on the first field)
