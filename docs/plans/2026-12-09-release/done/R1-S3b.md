# R1-S3b Verified checkpoints and verification timings
Lane: R-2   Model: Astra 6.3 High   Branch: int/R-2   Commit: 53ece4943
Files changed: 8, led by pcb_route_verify.rs, pcb_route_auto.rs, checkpoint.rs, job.rs and route_critic_tests.rs.
Steps done: 1 to 3, 4a and 4b. Steps open: 4c and 6 need the timed rows. Step 5 depends on 4c.
Ran: route-bench whole --row onair.cancel2000 before the change, using the 39f0a8939 optimized binary. Stop latency 24,513 ms, 11 kept, 0 new KiCad DRC.
Ran: cargo test -p kelvin-engine --lib -- a_stop_returns_the_last_verified a_prefix_that_passes crit_cancel_keeps max_seconds_stops discarding_a_job a_cancelled_autoroute a_stopped_job_still each_agent_run_of_the_router
Result: 9 passed, 0 failed, 0 ignored, 2797 filtered out.
Tests added: a_stop_returns_the_last_verified_prefix_without_checking_again, a_prefix_that_passes_the_gate_still_passes_when_taken_alone. Both failed with the old loop (no stop, all 40 and 16 routed).
Scenes: none.
Deviations: the verified log is copied because later rip-up can replace its entries. The zone test checks the saved board's connectivity after a stop. The cache compares copper too, since a modification can keep the same UUID.
Unsure about: time in a DRC pass or zone refill after the first stop, pending measurement.
Lead's verdict: open.
VME DDR4_24 f402e19b8 took 253.262 s wall. 12 checks, 59.470 s in checkpoints, 72.357 s in violations, 6.716 s in pours, 0 bisections. Times overlap. 19699b09d skips repeat verification of identical published entries and reuses the original-rule cache, with its time included. Proof pending.

b8898d50f private KiCad, single shared-PC observations at 500, 2000 and 5000 ms. OnAir stop latency 44.157, 191.337 and 4.871 ms, kept 0, 0 and 32. CM5 stop latency 29.250, 7.334 and 185.840 ms, kept 0, 8 and 16. All six kept boards have zero new DRC and overclaims. The 2000 ms OnAir check now returns before first copper. Quiet-machine and repeat proofs remain open.
ba8e8312c StickHub 3 runs, violations/pours/bisection seconds 2.956/5.542/23.169, 2.566/5.458/24.811, 2.465/6.733/32.945. Bisection shares 5.196%, 6.038%, 7.150%. Below 15% here. OnAir, CM5, interf_u pending.
8697a6f0a 120 s Finish controls without KiCad. Violations / pours / bisection seconds by trial.
OnAir 0.489/7.669/15.516, 0.324/17.782/68.325, 0.449/9.763/19.054. Shares 12.923%, 56.920%, 15.872%. 7, 16, 7 cuts.
CM5 1.078/7.742/22.204, 1.125/8.068/23.822, 1.272/8.368/26.838. Shares 18.485%, 19.834%, 22.354%. 8 cuts each.
Bisection count equals island cuts on each. The old timer included direct attribution. These early stops cross 15%. Full controls and Neon's ruling needed before changing cut search.
d807d5d00 and fd02cd613. Per inbox/neon-cut.md and root approval, checkpoints, power and DFM still verify, including the original-rule fallback, but skip culprit search. Repair callers retain first_prefix. Separate cut and fill-issue timers measure only actual searches. No leave-one-out.
Forcing attribution at a checkpoint made bisections 1 instead of 0 in r2-tee-red.log. Restored 41/42 in r2-tee-green.log. The original 3 mm rule let the first leg at y=103 and the pad at y=108 jointly cut the pour. Moved the break to y=100. r2-tee-restored.log passed the cut, intact pour and original-only cut with culprit 1. Both Stop tests, original safety cases, innocent entry and priority-zone checks passed.
4aa182d6f, private 120 s Finish. OnAir 32 kept, 316 to 284 open, stop latency 45.554 ms, 7 cuts, 0 bisections, 21 refills, checkpoint 8.084 s. CM5 32 kept, 208 to 176, 16.643 ms, 7 cuts, 0 bisections, 22 refills, checkpoint 9.091 s. Both reproduce a previous 32-connection copper hash. No new DRC, errors added, existing changes or overclaims.
interf timed out at 906.273 s, 164 to 37 open, 127 kept with no new DRC, existing edits or overclaim. Violations 3.730 s, pours 16.744, cut search 24.375 (2.69%), fill-issue search 2.143, checkpoints 17.074. 19 bisections and 89 cuts. The two stopped rows did not establish full repair cost. Keep step 5 open for that comparison.
Thor BGA32 private 4aa182d6f. 42 calls, 177 cuts, 24 bisections. Violations 57.604 s, pours 129.299, cut bisection 122.721 (13.102% of wall), fill issue bisection 15.546. Timed out, 10 kept.

84a42daec. The old progress check expected Checking even when retrying a rejected track left no copper. The test now distinguishes an empty retry from one that retains a valid second route. Changing RoutingAgain to Routing failed the first history. Both restored histories passed on seat-app1 in window-proof-3eab451a2/focused.log.
fd9b88c8f. Full Sonde plane cost on/off, cut attribution 0.665/0.690 s, 8.063/9.333% wall. Full StickHub 10.523/19.245 s, 2.946/2.611%. Below 15%. OnAir and CM5 full controls pending.

13 December. Step 3 waited for eight entries or two seconds even on jobs whose Stage B preview must arrive within 150 ms. Multi-connection jobs now try the first entry, then eight, sixteen and so on. The ordinary clean, settle, connectivity and high-voltage checks still apply. A one-connection job already checks that route at the end.
On Windows the original schedule failed to stop at the first verified connection. The first revision counted one ground split twice on a single-connection job. Skipping its duplicate check preserved the original assertion. First and 32nd stops return the exact board IDs and lengths after one and four checks. All 40 targeted tests passed and six scans were clear. See studio/pc-first-prefix.log and pc-prefix-targets.log.
The extra check costs one verification on a multi-connection job. See R1-S11b for preview measurements. Quiet timing and large-board Stop controls remain open.

fd9b88c8f 2892 plane cost on/off. Cut attribution OnAir 119.835/135.964 s (12.769/14.469% wall), CM5 58.846/100.669 s (6.315/11.290%), RoyalBlue 19.375/26.771 s (2.120/2.910%). Only CM5 off completed within the limit. No measured row exceeds 15%, no change to repair attribution.
d3b22d5c5 separates checkpoint cuts per net and consecutive observations of a net from track-only, via-only and mixed repair candidates. The same net in adjacent checkpoints need not mean the same physical break. A candidate is an affected-zone bounding box match, not proof of causality. Clearing checkpoint history yielded 0 instead of 1 repeat in 99083. PC 67719 restored the existing seven cases including the two checkpoints and one repair, retained original-rule fallback and unchanged Stop. The new feasible same-layer detour repro failed as expected.
55285935c Sonde whole. Two cuts, both same-layer track repair candidates on GND. No checkpoint cuts or repeat observations. 7 verification calls and 21 refills, unchanged. Repair attribution 0.646 s. No distinct-cut inference from raw totals.

13 Dec, fb9e7544e. Shared Windows perf, four threads. At Stop after 0.5, 2 and 5 s, OnAir returned in 78.660, 68.984 and 84.247 ms. CM5 took 102.074, 120.187 and 75.026 ms. Each board retained 0, 1 and 8 routed connections respectively. KiCad found no new DRC errors on any retained board. Zero overclaims.
See studio/route/stop-fb9e7544e.jsonl. Binary d171ed9cf8e6 matches 4b4c4e4a3, with unchanged engine and harness. The quiet comparison remains open.
Shared Windows first_copper_s on whole boards. PIC at 342c96889 took 0.087 and 0.059 s, StickHub at 2576fd207 took 0.352 s. No new KiCad DRC in any row. See studio/route/pin-boards/pic.jsonl and studio/route/stick-optimized.jsonl. These are separate runs on different builds.
