# R1-S3c Local routing checks
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: 3728521e6, 690568978
Files changed: four, including pcb_route_verify/window.rs, window/tests.rs, pcb_route_verify.rs and ax/region.rs.
Steps done: 2 and 3 plus the window comparison. Open: area and refill probes, timing gate and downstream trials.
Anchors: reused region membership and the existing board frame. Rules outside a local scope defer to the full check.
Ran: seat-router r2-resume-red.log. Removing the halo lost a clearance on sonde. Removing length from the deferred codes returned an empty list.
Ran: r2-resume-clean.log. Length deferral passed. Pic and sonde each matched 50/50. StickHub lacked the last planted marker. The revised setup selects a marker naming both tracks of one of twelve planted pairs.
Ran: seat-router r2-b6-saved.log matched 50/50 on each of pic, sonde, StickHub and One-Air-Max. The 50 One-Air-Max 10 mm windows took 1038.14 ms at p95 on shared debug PC. The combined test run had three unrelated failures.
Tests added: a_window_check_equals_the_full_check_inside_the_window and a_window_never_answers_clean_for_a_whole_board_code, both seen failing.
Scenes: none.
Deviations: timing on the shared PC cannot establish the quiet Mac release threshold.
Unsure about: whether a quiet optimized build can meet 100 ms.
Lead's verdict: open.

f402e19b8 perf probe on shared PC. Cold then cached AX area check, ms. One-Air-Max 92.906 / 1.3184, VME 1578.9629 / 1.7321. These are two individual calls, not window p95.

a96f84682. Repair now uses whole-board verification before acceptance. Initial conflict detection and manufacturing, power and drop candidates use check_edit. Only the proven placement and size codes run locally. Solder mask and nonlocal rules require the full board. The cropped check starts with propagated nets and retains zone identities. Removing the full fallback lost the sole length violation outside the edit area. Restored on seat-app1 in window-proof-3eab451a2/focused.log.

fad90a7f7. The two new ledger rows require exact agreement and a p95 of at most 100 ms. Removing the worst-case comparison hid one miss in three observations. Counting the wrong Windows seat also failed its regression test. All 18 restored harness tests passed on the PC. The older dispatcher initially rejected the new subcommand. Registering it in route_bench.rs made the live command reach the test.

Run `xtask route-bench window --out-dir DIR` with a fresh directory and the same offline and private KiCad settings as other probes. Use the perf binary on a quiet machine for a speed verdict. The command runs the one engine test and writes run.jsonl for the stage B check. A second call refused the existing evidence file and left its bytes unchanged.

The Windows debug trial matched 200/200 areas on Pic, Sonde, StickHub and One-Air-Max. It compared code, layer, position, item IDs and multiplicity. The next 50 One-Air-Max areas (10 mm square) included constructing the window each time. Two other seats were active. The stage check reported window.equal_full green and window.ms_p95 468.0518 ms indicative. Evidence in ~/kelvin-build/release-exec/studio/window-live-95d3f8523/run.jsonl. No speed sign-off.

2026-12-13. Temporary timers over d4cac7f98 on shared Windows seat-app1, optimized engine, s3c.jdbvmK and studio/pc-area-timing.log. The timers were removed and the PC source diff was empty.
10 mm AX area on One-Air-Max. Scene setup 19.000 ms, DRC 47.579 ms, cold filter 0.038 ms, cached filter 0.031 ms.
VME. Scene setup 158.683 ms, DRC 1270.429 ms, cold filter 0.094 ms, cached filter 0.052 ms.
The local property test passed all 200 comparisons. Of 50 separate 10 mm windows on One-Air-Max the 48th took 124.607 ms. Setup took 60.697 ms, crop 16.370 ms, checking 45.226 ms, filtering 0.010 ms and other work 2.304 ms in that sample. The quiet 100 ms gate remains open.

Windows da5d584fc, studio/pc-stale-proof.log. Ignoring stale fill reported one open instead of zero. Ignoring the unsaved 5 mm clearance hid the split, zero instead of one. The original candidate stayed unfilled. Restored window, repair, contract and plane tests passed 11/11, workspace check passed and the guard recorded no network attempts. An incomplete fill now triggers preparation of all enabled zones on a private board. Failed preparation refuses the operation.

13 December, c41dd483b Windows perf on a shared PC. Local and full checks agreed in all 200 cases. One-Air-Max 10 mm windows, p95 of 50, 55.815 ms. The alternative skipped the ratsnest and built bounding boxes in parallel. It agreed in all 200 cases but took 67.923 ms. Left the existing implementation in place. See studio/pc-window-ab.log. Quiet-machine timing remains open.
