# A9d Benchmark families for the rest of the product: setup, library, sim, fabcheck, app
Lane: [A-1 lead](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ac6066488-9a96-44de-a2cb-f189dd3b3a2b)   Model: Ember 1.1   Branch: t3/a9d   Commits: f7d0a121e..0c586a3e3 (sent back once, seven fixes in 65088ad5c and 0c586a3e3)
Integration: GPT-6.3 Astra High on `int/A-1` from `1704f9ef6` through `7640be8c4`.
Files changed: 21 including the records. Largest changes by line count are spec.rs, library.rs, sim.rs, fabcheck.rs and setup.rs.
Steps done: 1 to 4. The report separates families and lists unavailable simulation grades as unverified. Nightly keeps its four original families until the campaign. Step 5 waits for owner approval of the campaign under EXECUTION.md section 5. The costs in docs/ax/bench-agent.md are estimates.
Anchors that had moved or were gone: families live in xtask/src/bench_agent/ (A1a note), not bench_ax/families; BRIEF was crates/app/src/shell/agentbar/agents.rs:11 as named
Ran (seat-mac; KICAD_CLI=/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli where KiCad was needed):
- first submission: check -p kelvin-ax -p xtask "Finished `dev` profile [unoptimized] target(s) in 6.70s"; six tests "ok. 6 passed; 0 failed; finished in 33.40s"; with breaks (setup width tolerance, sim factor, refused take(0), kelvin_engine const, app --tools) "FAILED. 1 passed; 4 failed" plus launch alone "FAILED. 0 passed; 1 failed", restored green; xtask bench-agent list showed the five families
- after the send-back, proof through grade() against the old code: setup `"new_errors":{"drc":["clearance 0->21"]},"pass":false` (Default clearance 0.3 drawn, board routed at 0.25), then QFN-24 `"detail":"36 DRC errors"` (old corner-sharing layout); new sim refusal cases against the old blocklist: `assertion failed: refused_line("*#shell echo hi\nVin in 0 ac 1\n").is_some()`
- final: test -p xtask --bin xtask -- <the six test names below>: "ok. 6 passed; 0 failed; 0 ignored; 0 measured; 113 filtered out; finished in 72.74s"

Recovered from the previous integration run

- `test -p xtask --bin xtask -- bench_agent --include-ignored` on the Mac, "20 passed; 0 failed; 0 ignored; 0 measured; 99 filtered out". The separate library probe passed all 16 original combinations. The app check and CLI and xtask builds finished. The wider Mac xtask run had 117 passes, 1 failure in the unrelated PCB oracle crash test at pcb.rs:447 and 1 ignored test.
- `test -p xtask` on Windows, "116 passed; 2 failed; 1 ignored". Both failures needed ngspice. The next PC run was killed before producing a result. The PC has the independent console program in `.cargo/config.toml`, outside PATH.

Windows integration on seat-eng

- Windows, `test -p xtask --bin xtask -- --include-ignored a_fab_report_must each_generator_makes` before the fixes, "0 passed; 2 failed". The grader accepted double copper thickness and a guess that listed five layers.
- `cargo test -p xtask --bin xtask -- --include-ignored --test-threads=1 each_generator_makes the_sim_answer_matches a_grader_does_not_start the_app_launch_uses a_netlist_with_a_control every_end_point_of_a_closed a_fab_report_must a_suite_restart_does_not` returned "8 passed; 0 failed; 0 ignored; 0 measured; 112 filtered out; finished in 442.07s". No override for NGSPICE.
- `cargo build -p xtask --bin xtask` finished in 1m 21s. With the agent executable disabled, `bench-agent run --dry` passed on seed 0 for setup, library, sim, fabcheck and app change. QFN-24 seeds 20 and 32 gave 0.80 and 0.65 mm pitches.
- `bench-agent suite --dry` ran app review seed 4 without a design source. A two-arm plan scheduled both library runs and only the Kelvin app run. With ngspice absent, `report` excluded the unverified sim fixture. Regrading seed 1 with ngspice restored 1/1 (33,862.72 Hz measured, 33,862.75 Hz expected).
- `bench-agent grade` on two synthetic app change jobs using StickHub accepted J7 and J8 at 7.0 mm and rejected J6 and J8 at 14.0 mm against a 12 mm limit. Both inputs were 4.4 mm from the left edge. No live agent ran.

Tests added and seen failing

- `each_generator_makes_a_job_whose_answer_the_grader_accepts_from_a_reference_solution` checks setup, 24-pin DIP, SOIC and QFN, RC, all five fabrication faults and an app review. The missing-layer case goes through the full grader. The other four use the family grader. Broken answers fail.
- `the_sim_answer_matches_the_closed_form_within_5_percent` compares 20 seeds with standalone ngspice.
- `a_grader_does_not_start_kelvin` scans the five family files for engine imports and commands that launch Kelvin.
- `the_app_launch_uses_the_app_flags_and_a_headless_server` checks the allowed tools, brief, strict MCP configuration and headless launch.
- `a_netlist_with_a_control_or_include_line_is_refused_before_it_runs` covers unsafe directives and executable comments.
- `every_end_point_of_a_closed_outline_occurs_twice_until_one_segment_breaks` checks the outline edit.
- `a_fab_report_must_identify_one_affected_file` rejects lists of guesses and wrong mask filenames.

Scenes rendered and judged: none. The app re-exports the same brief from kelvin-ax. No screen changed.
Deviations from the package: the app uses the app launch flags and a headless `kelvin mcp <project>` server. No headless attach host exists. The harness saves the review and findings from a JSON reply because the app tools cannot write arbitrary files. Changes use a finished design run. The benchmark does not exercise the proposal card.
Unsure about: live pass rates, calls and costs are unknown until the campaign.
Lead's verdict: accepted in batch 6 for offline use. Live measurements wait for the campaign.
