# A8a Errors that teach: one contract and a sweep of the empty hints
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c   Model: Ember 1.1   Branch: t3/a8a   Commits: b2f9d2253..the commit that adds this record
Files changed: 43; error_tests.rs 269, empty_hint.rs 178, reference.rs 74, host.rs 44, error.rs 24 (lines changed)
Steps done: 1 counted 66 empty hints of 197 Failure::new sites; 2 Failure::teaches/choices/example; 3 five D (parse signature, unknown operation choices, nothing to apply example, mcp unknown tool as tool error); 4 seven C (violation, whole number, undo surface flag, verify none, outputs fix, invoke parameter); 5 sweep, only the 3 A6a refusals stay empty; 6 seeded table; 7 xtask empty-hint gate with host.rs count 3
Steps not done: none
Anchors that had moved or were gone: check.rs:352 "no check ran" is gone since A2a (violation runs on demand); the teaching fix landed on violation() out-of-range and on refused() (grade row 12, was check.rs:425). do_tool.rs:387 is now the refusal blocks of A2a; the verify:none escape is in the NewError and NotChecked whys. host.rs:339/388/116 now at 381/430/119
Ran (`~/kelvin-build/mac-seat`, gates from the worktree with the seat-built xtask):
- test -p kelvin-plugins --lib seed: "ok. 1 passed" thirty_bad_calls_each_teach_and_the_example_runs; break (example verb item.m0ve): "FAILED. 0 passed; 1 failed", restored
- test -p kelvin-plugins --lib: "ok. 127 passed"; test -p kelvin-ax --lib: "ok. 75 passed; 0 failed; 1 ignored"
- test -p kelvin-cli: "ok. 48 passed" and "ok. 4 passed"; test -p kelvin-engine --lib refused: "ok. 1 passed"
- check -p kelvin-app --all-targets: "Finished"
- file-size: "3 problems" (only the known base app files keymap.rs, shell/mod.rs, tools/draw.rs); test-bar, dead-pub, comments, swallow, dup-fn, empty-hint: each "0 problems" / "0 forbidden"
- eye proof, seat-built kelvin mcp on a pic_programmer copy: unknown tool answers isError listing "open, do, render, search"; stitchPlan({net:123}) cause "`net`: invalid type: integer `123`, expected a string" with the kelvin.d.ts signature; apply([]) example kelvin.apply item.move; query('frobnicate') hint kelvin.commands; do{undo:"undo"} on empty history names do {undo: "undo"}; render violation 99999 on 58 violations hints "run kelvin.drc() first"
Tests added (each seen failing: yes):
- thirty_bad_calls_each_teach_and_the_example_runs: 26 bad calls in crates/plugins/src/error_tests.rs (grade rows 1-17 minus 12, 22 x3, 23-29); break above
- a_refused_check_names_running_it_again_not_the_summary (engine check.rs): row 12, the summary hint is gone
- a_refusal_that_stops_the_save_names_verify_none_and_the_parse_errors_teach (ax do_tool.rs): rows 18, 19, 20
- the_unsaved_refusal_names_only_calls_of_the_do_surface (cli surface.rs): row 21; a_client_session_lists_and_calls_tools updated (cli mcp.rs): row 30
- a_failure_teaches_only_when_the_hint_says_more_than_the_cause, choices_name_at_most_eight_names, an_example_failure_names_the_fix_and_the_example (error_tests.rs): the builders
Scenes rendered and judged: none (no screen changed)
Deviations from the package:
- The 30-row table is split by crate layering: 26 entries in plugins, row 12 in engine, rows 18-20 in ax, rows 21 and 30 in cli. Only the cli crate sees all three surfaces, and crates/cli may not import kelvin-plugins
- Row 22 (the three A6a refusals in host.rs) stays empty per step 3; the seeded entries assert the allow list covers them, and teach-checks them once A6a fills them
- engine undo() gained a legacy flag (the surface is known to the ax and app callers); do_tool.rs stays at exactly 1000 lines by condensing the new test
- One plugins run flaked on a_stepped_run_blocks_nothing_and_can_be_cancelled (heavy counted 2 in the 300 ms loop under seat load); alone it passes
Unsure about: the generic fallback hint for plain script errors in sandbox describe (teaches() production caller) could mask a more specific hint a future error name deserves; the parse culprit search re-parses the args once per field on a bad call only
Lead's verdict: accepted into int/A-2 with lead fixes in the merge commit. Removed `verify: none` from the two refusal strings (A2a / AXT-10: a refusal never names it), pinned in `a_new_error_stops_the_save_and_names_the_rule` (seen failing); removed four tests that restated the code (the UNSAVED constant, the `refused` string, `teaches`, the `example` format) and `Failure::teaches` with them (deviation from step 2: the 30-row test states the definition itself); `parse` no longer clones the arguments of every host call; the facade and the host share one reader of serde errors; hints that guessed or contradicted themselves rewritten (violation, whole number: 12.0 is not accepted, fab runner, panel reread, stitch net, empty-history undo). `choices_name_at_most_eight_names` seen failing (take(9)).
