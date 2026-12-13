# Independent cards, 12 December

Branch `t3/integrate-independent-cards` includes `5bc1d5074` on `27f9ec1ac`. The source plan and audit stay in the owner's checkout. See build-01.md through build-13.md for the individual mutations.

| Card | Integrated change | Next proof |
| --- | --- | --- |
| 01 | Reserved restore paths and checked offers | Replay collisions and stale edits, interrupt writes, fail rollback |
| 02 | Hash and reopen ZIP | Swap drill and copper, corrupt CRC, change board |
| 03 | Page distinct unions once | Replay 94 parts, 63 matches and both nets |
| 04 | Cache empty searches | Compare ordered DRC and timed searches |
| 05 | Bound manual walk | Compare six saved endpoints and stale drop |
| 06 | Move every selected via | Compare both orders in all three modes |
| 07 | Project counts once | Compare one and sixteen reads, ties, rules, bytes and time |
| 08 | Wake MCP owner | Time 1,000 warm calls and test concurrent input |
| 09 | Infer focused side | Inspect six PNGs and compare bounds |
| 10 | Early help and JSON errors | Run empty-folder tests and compare KiCad help |
| 11 | Preview channel moves | Check rotated, ambiguous and skipped matches without writes |
| 12 | Instrument guide sort in tests | Count pairs and compare ordered endpoints over 31 builds per board |
| 13 | Validate matched claim data | Run control and five invalid synthetic sets |

## PC, 13 December

Root released seat-eng at 00:12 UTC. The guarded Windows Cargo wrapper built baseline 27f9ec1ac in 86 s and candidate 6794d002c in 97 s. The seat has no Blaze executable. The 73-checkout overlap scan found only this branch and the original card owners on the 33 assigned paths.

The baseline failed 14 of 17 replay checks. The candidate passed all 14 in scope. The other three still create files on an empty, throwing or invalid preview (card 14). Logs are under `C:/kelvin-build/tmp-v02-seat-eng/batch1212`, before-replay.log and after-replay.log.

- 01 passed control, collision and stale edit. The stale response identifies the draft and asks for a refresh.
- 02 changed archive acceptance from true to false after replacing the ZIP with a README.
- 03 produced 94, 94, 63 and +1V8/GND. The separate unlimited union returned 50 of 94 in Node before 98995e2c0 and 94 afterward.
- 05 all six cursor histories saved 17.550501 mm in after-routing.log. Before-routing.log had six different values.
- 06 all six group moves saved [20,22,22] mm. All three single controls saved [20,22,20]. The three decoupling controls stayed identical.
- 13 accepted the control and refused repeats, model mismatch, missing cost, missing partner and duplicate runs.

Engine filter passed 157, failed 0, ignored 43. All five manual drag cases, the junction test, two channel previews, CRC, paging, net counts and class undo tests ran. Plugin filter passed 16 and failed 1. The old overlapping-glob test expected an implicit limit of 50 despite kelvin.d.ts promising every match. Updated it to check all 60 by default and exactly 50 with an explicit limit plus next_from 50. Rerun pending.

## Focused results

- 08 passed 8 MCP integration cases with 1 ignored, plus 13 CLI recovery and MCP unit tests. The explicit latency test missed its no-op target at p50 5.033, p95 6.608, max 12.831 ms. It exited before printing U1. Commit 5bf9b10ff reports both before enforcing the same limits. Separate instrumented debug builds over 50 warm pairs showed median worker completion to join falling from 29.985 to 0.121 ms for no-op and 29.481 to 0.131 ms for U1. Dispatch, execution and flush medians in microseconds were 239/1146/75 and 241.5/1547.5/75 before, 175/4343.5/47 and 178.5/4885/44.5 after. Logs old-phases.log and new-phases.log. Timing varies under concurrent PC load.
- 09 and 10 passed 13 AX cases and 2 empty-folder CLI cases. PCB and schematic help were byte-identical to baseline. Inspected front-part.png, auto.png, back.png (identical to auto), front.png, both.png and exact.png under kelvin-ax-u1-side-241852-1. Correct sides and frame, dim pad numbers. Recheck contrast after c67e29e08.
- 07 agent-text passed at 4,487 bytes for tools/list and 2,499 for instructions. The first timing harness incorrectly opened the same project twice and Kelvin refused the second session. Retry on two disposable copies.
- 12 each of six boards matched all ordered guides over 31 runs. Only tinytapeout-demo reached the sort, one zero-pair call per run. Its warm p50/p95/max build was 201.112/270.518/295.473 ms, sort 0.0008/0.0013/0.0013 ms. issue24935, One-Air-Max, issue11814, issue14559 and complex_hierarchy had no sort calls. Keep the exact sort. Add a positive-pair stress fixture before closing.
- 13 both claim tests passed.
