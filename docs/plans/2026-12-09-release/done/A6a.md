# A6a Plan steps for files, programs and Git: the 122 operations that a script refuses get a route
Lane: A-3 lane A6a   Model: Ember 1.1   Branch: t3/a6a   Commits: 858fc6858..dc6aea53b
Files changed: 16, 703 insertions, 29 deletions; largest: crates/ax/src/do_tool/plan.rs 272 (new), crates/plugins/src/policy.rs 159, crates/ax/src/do_tool.rs 71, crates/cli/src/surface.rs 48, crates/app/src/shell/attach/level.rs 45
Steps done: 1, 2, 3, 4, 5, 6, 7   Steps not done: none
Anchors that had moved or were gone: host.rs refusal sites now at the query, apply-unknown and apply-refusal branches (were 363/395/400); `edit` cannot run VCS_COMMANDS (engine apply knows COMMANDS only), so Git commands take a new inner `vcs` tool instead of `edit` (the package's Dropped note)
Ran (seat-mac, foreground; quoted):
- `mac-seat test -p kelvin-plugins -- the_refusal_in_a_script_names_the_plan_route every_engine_doc_says... a_path_leaves... the_sandbox_has_no_way_out`: "test result: ok. 4 passed; 0 failed" (first runs FAILED on my test's apply-vs-query calls, seen and fixed)
- `mac-seat test -p kelvin-engine --lib -- search_finds_project_and_git_operations search_finds_the_command_for_a_need_in_the_top_three recipes_name_no_benchmark_task`: "test result: ok. 3 passed; 0 failed"
- `mac-seat test -p kelvin-ax --lib -- a_plan_step_that_a_script_refuses_runs_as_its_own_step a_plan_of_script_steps_alone_takes_the_old_path a_preview_does_not_run_a_project_step a_search_hit_that_a_script_refuses_prints_the_plan_form the_instructions_fit...`: "test result: ok. 5 passed; 0 failed"; neighbouring `do_tool::` + search-budget tests: "test result: ok. 22 passed; 0 failed"
- `mac-seat test -p kelvin-cli -- a_file_outside_the_project_is_refused_below_level_all open_of_the_open_design_keeps_the_undo_history`: "test result: ok. 2 passed; 0 failed"
- neighbouring plugins tests (mistakes, permissions, attempts, script-undo): "test result: ok. 4 passed; 0 failed"
- break-checks, each seen FAILED then restored: hint "" at the query site; Route::Project read as Script in the splitter; containment call dropped from Access::calls; PROJECT_OPS removed from engine_docs
Tests added (each seen failing: yes):
- a_plan_step_that_a_script_refuses_runs_as_its_own_step (do API contract; mixed design/project/import plan, stops at step 3)
- a_plan_of_script_steps_alone_takes_the_old_path (pure script plan keeps today's single execute call and reply)
- a_preview_does_not_run_a_project_step (preview runs no project step)
- a_file_outside_the_project_is_refused_below_level_all (sandbox limit: ../x.net and a symlink refused at project, allowed at all)
- the_refusal_in_a_script_names_the_plan_route (pins AG-01's empty hint at apply, query and download-adjacent sites)
- search_finds_project_and_git_operations (hand expectations over engine search ranking)
- a_search_hit_that_a_script_refuses_prints_the_plan_form (compact search line prints the do{plan} form)
- every_engine_doc_says_the_route_the_policy_decides + a_path_leaves_the_project_through_dots_or_a_link (route/via agreement; containment incl. symlink and project_needs)
Scenes rendered and judged: none; no app screen changed (attached dispatch only)
Deviations from the package:
- The level gate lives in the concrete runners (Access.admit for edit/query, session handlers for vcs/project, app agent_step), not in do_tool: do_tool is generic over the session state and holds neither level nor project folder. A7c's merged table governs (level_for over policy_gate.txt); that keeps board.export_specctra_dsn/board.export_vrml (TextPath queries) runnable below project, against the package's simplified restatement
- Step runners: COMMANDS via `edit`, refused queries via `query`, VCS_COMMANDS via new inner `vcs`, PROJECT_OPS via new inner `project`; attached, `query` already routes through the app's legacy query tool, and vcs/project are new branches in attach/level.rs. Attached project.import_schematic/import_board are refused in the app (they would stale the open engine); locally they reload the session
- engine_docs is in kelvin-engine and cannot call kelvin_plugins::route_of (layering): it mirrors the refusal predicate; a plugins test pins that the two agree for every doc
- Preview: project and Git-command steps are refused as not run (neither has a preview mode); a failed script group marks every step of the atomic group failed; `files_written` is collected from step results (written/files/path/archive keys through output) with sizes from disk
- search("commit history") returns vcs.log within the top 10, not the top 5 (name-hit docs outrank about-hits by design); vcs.log's description now says "commit history"
Unsure about: the app branch (agent_step in attach/level.rs) was not compiled here — seat-mac builds engine crates only, so the batch's app seat must check it; attached Git rewrites leave the app engine stale until the project is reopened (refresh only, as with a terminal git checkout); Route::Step.needs is the base level without args, runners recompute with args
Lead's verdict: accepted into int/A-3 with changes at the batch: attached, Git commands that rewrite files and the two project imports are refused (nothing there is a proposal); the two added sentences of tool text are removed (over the ceiling; the script hint and `search` name the plan form); the refusal test moved to error_tests.rs; checked by eye on a copy of ecc83: templates and log return data, the script call names the plan, vcs.commit needs level all
