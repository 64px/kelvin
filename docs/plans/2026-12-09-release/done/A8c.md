# A8c Cursors and byte budgets: no reply is cut without a way to the rest
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c   Model: Ember 1.1   Branch: t3/a8c   Commits: 96fbe5f4e..a614a9804 plus this record
Files changed: 26, 732 lines; largest: do_tool/parse.rs 113 (new, parse moved out of do_tool.rs), do_keys.rs 86, engine ax/tests/paging.rs 69, engine ax/check.rs 60, ax/ax/tests.rs 53
Steps done: 1 budget table (budget.rs); 2 find+check `from`/`next_from`; 3 search `from`/`next_from`, recipe only on page one; 4 cut script results kept whole (at most 24,000 B, last 8 as r1..) and paged by `do {job, from}`; 5 largest last (find rows, check rules, summary pours/classes/sheets); 6 corpus budget test
Steps not done: none
Anchors moved or gone: none gone. report.rs TOO_LARGE is at :15 and only the uncuttable branch says it (the cuttable hint the package quotes had changed); find ×4 hint was find.rs:386; search default limit is 5 (ax/mod.rs), not 8 as at defff1147; do_tool.rs stood at exactly 1,000 lines so its parse moved to do_tool/parse.rs; Jobs.finished holds only notable runs cut at 16 KB, so kept results are not stored there (see Deviations)
Ran (seat-mac; breaks restored after each):
- check -p kelvin-engine --all-targets: "Finished `dev` profile [unoptimized] target(s) in 51.79s"
- check -p kelvin-ax -p kelvin-plugins -p kelvin-cli --all-targets: no error lines (confirm run "Finished ... in 0.21s")
- test -p kelvin-engine paging names: "test result: ok. 2 passed; 0 failed" (0.38s)
- test -p kelvin-plugins report names: "test result: ok. 4 passed; 0 failed"
- test -p kelvin-ax named (kept, search page, budget, instructions): "test result: ok. 7 passed; 0 failed" (2.77s)
- test -p kelvin-cli --bin kelvin jobs names: "test result: ok. 3 passed; 0 failed" (3.86s)
- breaks: find skip(from+1) "FAILED. 0 passed; 1 failed"; store-first-6000 "FAILED. 0 passed; 1 failed"; 2 KB pad field per row FAILED, find replies 103807..104552 B over budget; find.rs diff empty after restore
- agent-text (built xtask+kelvin, from worktree): first pin 4440+3884=8324 B over the 8322 ceiling; cut 8 B; final "agent-text: ok, hash f24521a01b12df0cc5eb8cbe5e9c87f788f2c0b23d27498bae104132953816b0 (tools/list 4440 B, instructions 3876 B), no denied names"
- gates (built xtask): dead-pub 0, comments 0, file-size 0, test-bar 0, swallow 0, dup-fn 0 problems
Tests added:
- a_page_two_of_find_has_the_rows_after_page_one_and_nothing_twice (engine paging): pages for limits 1/7/50 concatenate to the unpaged list on pic_programmer; seen failing: yes
- a_check_page_two_continues_the_numbered_violations (engine paging): flat pages give n=1..=total on qa severities; seen failing: no (break not run)
- a_cut_script_result_can_be_read_to_the_end (do_keys): pages joined equal the 20 KB value; seen failing: yes
- a_cut_result_keeps_the_full_value_for_the_session_and_a_huge_one_does_not (plugins report): result_kept equals the full value at most 24,000 B, absent beyond with the too-large hint; seen failing: no
- a_cut_result_names_its_kept_id_and_the_call_that_reads_it (do_tool): first reply names r1 and the call, pages advance, r9 and j1 refused rightly; seen failing: no
- kept_results_keep_only_the_last_eight_and_name_the_held_ones (do_keys): eviction, held list, past-end refusal; seen failing: no
- a_second_page_of_search_continues_the_ranked_list_without_the_recipe (ax): page two equals unpaged[2..4] with no recipe; seen failing: no
- replies_stay_within_their_budget_on_the_corpus_calls (ax): 12 calls on pic_programmer, complex_hierarchy, jetson; seen failing: yes
Scenes rendered and judged: none (no screen changed)
Deviations from the package:
- Kept pages start at from: 0, not 6000: page one stays the existing structural compaction; following next_from from 0 joins to the full value, which is the package proof test's definition
- The store is the session Keys (do_keys.rs), paged in do_tool and reached from the cli mcp intercept by delegation; Jobs.finished still owns j-runs only. While a job runs, an r-read answers busy naming the wait-then-read call
- check: a from-mode page is a flat window over all violations with page size = per_rule (default 3); the no-from overview keeps the per-rule cap and its hint. from with per_rule: 0 or saved is refused
- Hint why texts stay static ("the next rows", "the next violations") because Hint.why is &'static str; the offset travels in next_from and in the rendered call's from argument
- No revision refusal for a stale cursor: from is a plain offset (step 2) and find/check recompute statelessly; kept pages are stored text and drop when a design opens
- Budgets stand at the package numbers: all 12 corpus calls measured within them on the first run, so step 1 set nothing higher. A summary budget (4 KB) is added because step 6 calls summary and the table did not; the picture entry has no corpus call because step 6 lists none
- result_kept rides only JSON execute replies: codemode strips it for TOON, the app agent text strips it, and plan mixed steps drop it through group_result as today
Unsure about: check's default page of 3 makes flat paging slow on a 499-violation rule and the package names no check page size; the budget test measures TOON texts while JSON-format replies run larger; the app crate was not built by this lane (batch builds it) and a parked plugin proposal Value still carries result_kept in UI state, unseen
Lead's verdict: accepted in batch 10 with fixes made by the lead. Fixed: the app removed `result_kept` from its replies, so `--attach` could never keep a cut result (strip removed); the MCP intercept read `r` ids on a second path that ignored extra arguments and a negative `from` (removed, `do_tool` reads them); the legacy tool list was 38 B over its cap (four legacy-only descriptions cut); the check paging test hung instead of failing when broken (it now fails). The five breaks the lane did not run were run: each test failed. Real server: 18,900 B read back identical in pages. Left: the legacy `execute` tool asked with `format: json` shows `result_kept` beside the cut result.
