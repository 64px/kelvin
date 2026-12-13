# R1-gate Who runs the router suite, on which machine, how long it takes, and what blocks a merge
Lane: group R-2 Ember lane (delegated task thread)   Model: Ember 1.1   Branch: t3/R1-gate   Commits: 99a7c94db..bc9f92f1e
Files changed: 6, gate.rs 130, docs/bench/router.md 53/3, router_bench.rs 53/2, ledger.rs 30/5, record.rs 4
Steps done: 1, 2, 3, 4, 6   Steps not done: 5 (script and merge-routine wiring live outside the repo and in AGENTS.md; spec under Deviations for the orchestrator, per lead instruction not to edit either)
Anchors that had moved or were gone: none gone; ledger `Op` was private (made `pub(super)` for gate.rs); `check-ledger` added to the two router_bench dispatch lists
Ran: `PC_SEAT=seat-router pc-sh R1-gate 'cargo test -p xtask router_'` -> exit 76 "another pc-sh call of seat-router still runs on the PC (pid 122186, lane int-R-1)"; PC then offline, lead redirected to Mac seat
Ran: `MAC_SEAT=seat-mac-eng mac-seat test -p xtask router_` (first) -> "error[E0603]: enum `Op` is private" / "error: could not compile `xtask`"
Ran: same, gate `loosens` inverted (mutation) -> "test result: FAILED. 16 passed; 1 failed" with `["tightening: sonde.seconds stage_b 2.0 -> 3.0"]`
Ran: same, indicative branch inverted (mutation) -> "test result: FAILED. 14 passed; 3 failed" with "left: Red right: Indicative"
Ran: same, clean -> "lane-cargo: only 11358 MB free on the disk (floor 12000 MB)" exit 75, retry after free space recovered -> "test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 86 filtered out"
Ran: no route-bench suite or row (lead instruction; EXECUTION section 6); measured totals remain the lead baseline's to publish
Tests added: loosening_a_target_fails_the_check (gate contract: loosened bound, stage_b->stage_c move and removed row fail; tightening, last_green raise and new row pass), seen failing: yes
Tests added: a_speed_row_from_a_loaded_machine_is_indicative_never_red (loaded speed row is indicative, never red; quiet row stays red past the bound), seen failing: yes
Scenes rendered and judged: none (no app or render change)
Deviations from the package: step 5 script spec for the orchestrator: create `~/kelvin-build/router-merge-run.sh` to `echo benchmark > ~/kelvin-build/slots-paused`, run the sign-off commands (`whole` sets with `--repeat 3 --require-release`, `check --stage <S> --close`, `check-ledger --base <REV>`), `rm` the pause file, and print the check output as the blocking list; wire it into the merge routine in AGENTS.md
Deviations from the package: the 15 % speed margin is page judgment at sign-off only; `check` stays strict at the bound (existing ledger tests pin that) and loaded speed rows are `indicative` in code
Deviations from the package: second test above is not named by the package; kept under the Verification bar (no gate reaches loaded-speed printing), lead may cut it
Deviations from the package: tests ran on `seat-mac-eng` (Mac), not `seat-router`, after the PC went offline; `SCHEMA` stays 1 with `#[serde(default)]` identity fields, and a record without `quiet` counts as loaded
Unsure about: on Windows `load_average_1m` reads 0 (no standard API), so `quiet` there rests on the slot count plus the operator's no-other-process check the page requires; the 15 % rule does not change the `check` exit code
Lead's verdict: accepted with one lead fix: `check --close` passed a stage whose speed rows were all measured on a loaded machine; indicative rows now fail `--close`. Step 5 goes to the orchestrator. The second test stays. The page gets the real run totals when the lead's baseline finishes.
Step 5, orchestrator's ruling 2026-12-10: not done. EXECUTION.md section 6 runs the suite three times in all, and AGENTS.md is not edited for this plan; no per-merge router run is wired. The stage sign-off uses `route-bench check-ledger`.

2026-12-13. On Windows 0e2e9e8cc the original check missed five bad inputs. It accepted new DRC outside the ledger, a new DRC after Stop, differing Pic repeats, a false hard intent and a failed run. It rejected an overclaim. All six record commands changed the target copy. The added test failed on the first unlisted board.
On e87802017 all six inputs failed check and record. Each copy stayed byte-identical. The valid control raised two targets in its copy. All 19 benchmark harness tests, 11 source scans and the offline guard passed. No targets loosened against ac20ca6fb. See studio/pc-ledger-regress.log and studio/pc-ledger-fixed.log.
