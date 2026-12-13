# Independent cards, 12 December

Branch `t3/integrate-independent-cards` includes `5bc1d5074` on `27f9ec1ac`. The source plan and audit stay in the owner's checkout. See build-01.md through build-13.md for the individual mutations.

**The owner accepted card 08 at the measured 5.220 ms idle no-op p95.** The original goal was below 5 ms. Cards 01 through 13 are separate from the original 165 packages.

The Windows batch on d49c44ad6 passed 157 engine tests, 25 plugin tests, 13 AX tests, 13 CLI tests, 2 help tests, 8 MCP tests and 3 claim and statistics tests. The filters left 43 engine tests and one MCP timing test ignored. The quality gate rejected console output in three tests. On c142074fd the two benchmarks write optional evidence to new files, and the picture test no longer logs a path. The picture case and 8 MCP tests passed again. All nine source checks passed. See ~/kelvin-build/release-exec/studio/pc-card-join.log and pc-card-scans.log.

Final Rust and JavaScript source is `5bf9b10ffc19b36cafc313039be56356ceb6fc45`. The final seat snapshot came from `5bca75f3e0ba60a7cdc083c1461a7f344ae7b4bf`, which adds only this record. Evidence lives in `~/kelvin-build/release-exec/batch1212-inspected/`. The archive `proof.tgz` holds logs and raw samples, `final/` holds inspected PNGs and `harness/` holds disposable scripts and copies of the audit fixtures. Run the mutation scripts only inside a disposable seat snapshot.

| Card | Result |
| --- | --- |
| 01 | Passed collision, stale offer, interruption, failed rollback and Windows junction checks. See deviations.md. An outside writer can still race the final copy. |
| 02 | Passed intact and damaged archive checks, including changed drill, missing copper, duplicate, swapped layer, CRC and stale board. Full corpus gates stay with release. |
| 03 | Passed complete and paged unions, projected names and empty results. |
| 04 | Kept the cache after 96 ordered DRC comparisons matched. |
| 05 | Passed six approaches, direct jump, overshoot, stale edit, reopen and undo. |
| 06 | Passed both orders in three modes, inner trace, locked and blocked members, cancellation and undo. |
| 07 | Kept projected counts after isolated comparisons. Empty recipe returned [], tie returned +3V3 and GND at zero. |
| 08 | Functional checks passed. On an idle PC, p95 was 5.220 ms for no-op and 5.694 ms for U1. No-op still misses 5 ms. See build-08.md. |
| 09 | Passed focused side, explicit overrides, exact box, scale and finding comparison. |
| 10 | Passed both help and JSON integration cases. KiCad PCB and schematic help unchanged. |
| 11 | Passed both channel previews and existing multichannel tests. No optional topology optimization. |
| 12 | Kept KiCad's exact sort. No measured case justified replacing it. |
| 13 | Passed both offline tests and six synthetic replay cases. No paid runs. |

## PC, 13 December

Root released seat-eng at 00:12 UTC. The guarded Windows Cargo wrapper built baseline 27f9ec1ac in 86 s and candidate 6794d002c in 97 s. The seat has no Blaze executable. The 73-checkout overlap scan found only this branch and the original card owners on the 33 assigned paths.

The baseline failed 14 of 17 replay checks. The candidate passed all 14 in scope. The other three still create files on an empty, throwing or invalid preview (card 14). Logs are under `C:/kelvin-build/tmp-v02-seat-eng/batch1212`, before-replay.log and after-replay.log.

- 01 passed control, collision and stale edit. The stale response identifies the draft and asks for a refresh.
- 02 changed archive acceptance from true to false after replacing the ZIP with a README.
- 03 produced 94, 94, 63 and +1V8/GND. The separate unlimited union returned 50 of 94 in Node before 98995e2c0 and 94 afterward.
- 05 all six cursor histories saved 17.550501 mm in after-routing.log. Before-routing.log had six different values.
- 06 all six group moves saved [20,22,22] mm. All three single controls saved [20,22,20]. The three decoupling controls stayed identical.
- 13 accepted the control and refused repeats, model mismatch, missing cost, missing partner and duplicate runs.

Engine filter passed 157, failed 0, ignored 43. All five manual drag cases, the junction test, two channel previews, CRC, paging, net counts and class undo tests ran. Plugin filter passed 16 and failed 1. The old overlapping-glob test expected an implicit limit of 50 despite kelvin.d.ts promising every match. Updated it to check all 60 by default and exactly 50 with an explicit limit plus next_from 50. The rerun passed 17 of 17.

## Focused results

- 08 passed 8 MCP integration cases with 1 ignored, plus 13 CLI recovery and MCP unit tests. The explicit latency test missed its no-op target at p50 5.033, p95 6.608, max 12.831 ms. It exited before printing U1. Commit 5bf9b10ff reports both before enforcing the same limits. Separate instrumented debug builds over 50 warm pairs showed median worker completion to join falling from 29.985 to 0.121 ms for no-op and 29.481 to 0.131 ms for U1. Dispatch, execution and flush medians in microseconds were 239/1146/75 and 241.5/1547.5/75 before, 175/4343.5/47 and 178.5/4885/44.5 after. Logs old-phases.log and new-phases.log. Timing varies under concurrent PC load.
- 09 and 10 passed 13 AX cases and 2 empty-folder CLI cases. PCB and schematic help were byte-identical to baseline. Inspected front-part.png, auto.png, back.png (identical to auto), front.png, both.png and exact.png under kelvin-ax-u1-side-241852-1. Correct sides and frame, dim pad numbers. The final renders after c67e29e08 show readable numbers.
- 07 agent-text passed at 4,487 bytes for tools/list and 2,499 for instructions. The first timing harness incorrectly opened the same project twice and Kelvin refused the second session. The rerun used separate copies.
- 12 each of six boards matched all ordered guides over 31 runs. Only tinytapeout-demo reached the sort, one zero-pair call per run. Its warm p50/p95/max build was 201.112/270.518/295.473 ms, sort 0.0008/0.0013/0.0013 ms. issue24935, One-Air-Max, issue11814, issue14559 and complex_hierarchy had no sort calls. Keep the exact sort. The stress fixture below adds positive pairs.
- 13 both claim tests passed.

## Restored tests and measurements

The four mutation batches produced 23, 7, 3 and 2 failures respectively. For stale drag, disabling end_route and expire still left run_with dropping the tool. Disabling all three made the stale drop apply. Reversing the guide sequence failed on run 1. After restoring the source, the engine passed 157 with 43 ignored, plugins 17, AX 13, claim 2, help 2 and MCP 8 with 1 ignored. CLI unit tests passed 13 before mutation. The separate ignored MCP timing test failed. No full workspace or corpus run.

04 used the unchanged R8 rule for 30 alternating warm pairs after cold starts in each state. All violations, unconnected items and schematic parity lists agreed, including the three strict pairs. R7 measured 1.4220 mm. R8 was absent, measured 2.7272 mm after adding copper and changing the net, and was absent again after reverting both edits. Baseline warm missing-path p50/p95/max was 70/80/80 ms, undo 70/80/90 ms. Candidate times rounded to 0.00 s at 10 ms resolution. Both connected runs also rounded to 0.00 s. Peak working sets for missing were 62,365,696 and 60,321,792 bytes. See drc.log.

07 isolated the count change by restoring only ax/find.rs and ax/summary.rs from 27f9ec1ac on the same transport. All ordered answers matched over 30 alternating warm rounds per case. Median milliseconds for exact reads and one table follow. The small table on StickHub did not improve. Use exact reads for one net. The recipe returned GND with 49 vias on StickHub and 104 on Video. The engine tests checked all 47 and 588 nets. Logs iso1.log and iso2.log include raw data, p95, worst and peak working sets. Both processes started together, so their first reply times cannot compare startup.

| Board and reads | Exact before / after | Table before / after | Request bytes exact / table | Reply bytes |
| --- | --- | --- | --- | --- |
| StickHub 1 | 6.483 / 2.334 | 5.391 / 5.599 | 243 / 340 | 137 |
| StickHub 16 | 26.119 / 6.422 | 5.064 / 5.398 | 400 / 497 | 367 |
| Video 1 | 11.252 / 4.677 | 33.052 / 16.449 | 244 / 341 | 140 |
| Video 16 | 99.962 / 26.914 | 33.437 / 15.602 | 415 / 512 | 391 |

08 on the loaded debug seat, 1,000 warm alternating no-op/U1 calls in harness/measure.py gave p95 32.082/32.070 ms on 27f9ec1ac and 5.295/5.865 ms on the candidate. The Rust test measured 5.391/5.712 ms. Three more loaded runs gave 6.949/7.515, 7.136/7.589 and 6.753/7.245 ms. Removing the completion wake gave 32.141/32.167 ms. Keep the wake isolated on this branch. After seat assignment rerun the following on the idle PC at 5bf9b10ff. Keep the original 5/10 ms limits. See harness/profile.py for the separate worker timestamps, net1b.log for external timing and latency2.log and idle1.log through idle3.log for Rust samples.

```sh
PC_SEAT=seat-eng ~/kelvin-build/pc-sh build-1212 'KELVIN_OFFLINE=1 cargo test -p kelvin-cli --test mcp finished_calls_do_not_wait_for_more_input -- --ignored --nocapture'
```

09 inspected final/front-part.png, auto.png, back.png, front.png, both.png, exact.png and finding.png against the original audit. Auto matched back byte for byte. Both and exact retained their original pixels across the contrast change. On the back-side copy of far, finding F-ecda matched explicit B.Cu, including the mark and 9.6 to 30.4 mm box.

12 also ran StickHub, intersectingzones and zone_refill_cascading_islands. None reached the sort. The clusters fixture had 9 guides, 91 pairs across 9 calls, counts 1, 2, 4, 8 and 64 with ties. All 31 ordered sequences matched. Warm build p50/p95/max was 1.7873/2.3884/2.6212 ms and summed sort time 3.7/4.9/5.6 microseconds. No shared-zone case appeared. The original shared-zone and tie logic remains unchanged.
