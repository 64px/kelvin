# R1-S2a The router benchmark: whole board, partial sets, synthetic boards, and the ledger
13 December. b0ac483d7. Mismatched inputs previously changed the mean completion and time ratio. Removing the check reproduced both errors. Windows 2e531ea19 passed 14 harness tests and six scans. The original baseline compared to itself showed warnings and ratio 1.000. The real mismatched VME input was excluded. Frozen inputs reported 4/9 each and ratio 5.391. See studio/pc-input-{compare,checks}.log.
Lane: group R-2 lead thread   Model: Sonnet 5.5   Branch: int/R-2   Commits: 5db6e8bb2..dea16586d
Files changed: 14, child.rs 374, router_bench.rs 340, ledger.rs 294, record.rs 190, strip.rs 123
Steps done: 1-8, 11.   Steps not done: 9 (Ember lane of R1-S2c seeds the rows), 10 (baseline runs now on the PC; result goes in the batch message).
Anchors that had moved or were gone: none that blocked; the app stack size was copied as 8 MB.
Ran: cargo test -p xtask router_bench (seat-router) -> 6 harness tests passed.
Ran: cargo build --profile perf -p xtask; route-bench whole --row ecc83 --determinism -> completion 1.0 (14 -> 0 open), 0.44 s, overclaim 0, file hash differs between two runs.
Tests added: stripping_named_nets_removes_their_tracks_and_vias_zoned_or_not_and_keeps_the_rest (partial strip), seen failing: yes
Tests added: completion_is_kicads_count_and_a_larger_claim_is_an_overclaim, seen failing: yes
Tests added: failures_that_differ_only_in_their_numbers_and_names_share_a_bucket, seen failing: yes
Tests added: a_row_that_was_green_and_is_red_fails_the_check, record_never_lowers_last_green, an_overclaim_makes_every_row_red, seen failing: yes
Scenes rendered and judged: none (no app or render change)
Deviations from the package: child.rs is one file more than named; stop and nudge rows run through `whole --set stop|nudge`.
Deviations from the package: Step 10 runs on the Windows PC (owner's lead brief), not on a quiet Mac, so seconds are indicative; the PC also builds other seats.
Deviations from the package: every_cell_of_the_spec_table_has_a_ledger_row belongs to step 9 and lands with the seeding.
Deviations from the package: check --close also fails on an unmeasured row; vme.ddr4_24 has 22 nets; thor.bga32 uses J1.
Unsure about: the stage columns and "red" for unmeasured rows (package asks Neon); first_copper_s before checkpoints is the first connection the job reports done.
Unsure about: a PC run must stay attached to its SSH session: detached with nohup on the PC, later child processes die with 0xC0000142.
Fixed after the first baseline run: boards were compared by net code, which differs per file; now by name (test boards_that_number_their_nets_differently_are_compared_by_net_name, seen failing: yes).
Lead's verdict: built by the lead; accepted in batch 1 once the baseline matches the spec within tolerance

8697a6f0a. Repeat zero saves the stripped fixture once in its fresh row directory. Every repeat, including zero, checks its own copy against the SHA-256 of the board and sidecars. The parent passes the first input digest to later children. The exit status now fails repeated output byte differences. The test that changes one byte with equal copper failed when the file check was removed. Restored r2-loops-green.log 5/5. Byte0 import differences remain recorded separately in router-risk-experiments.md. Reopen and stale fixture controls pending.

13 December. Orchestrator approval under R1-gate step 6 for one Stage A bound.
R1-S1c and R1-gate both require 6 of 9 Byte0 connections. The former 0.667 rejected 6/9. Use the exact f64 quotient 0.6666666666666666. This is a deliberate ledger diff. Keep check-ledger strict, Stage B at 9/9, and all last-green values unchanged.
On Windows the old value failed the 6/9 case. Corrected, 5/9 and 8/9 fail their respective stages while 6/9 and 9/9 pass. All 11 ledger and gate tests passed, six source scans clear. See studio/pc-byte-count.log. No new measured completion is implied.

13 December. Thor fdc4fb32e reached a checkpoint in 11.894 s but timed out with no result after 900 s plus 60 s grace. The benchmark recorded the timeout without requesting the last clean result. 1398de87e requests Finish at that same deadline. It preserves the time-limit reason and cannot undo a discard. The previous behaviour left the job in Run. Restored 17 engine and 22 router harness tests passed, as did the workspace and 11 source checks. See studio/pc-finish-test.log and pc-finish-merge.log.
At 1398de87e Thor returned 4/32 with zero added KiCad errors, overclaims or changed originals. Still a timeout. 599ffbd32 returned identical copper and was excluded. See studio/route/cap-release/thor*.jsonl.
