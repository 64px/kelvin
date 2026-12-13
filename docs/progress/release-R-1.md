# R-1: autorouter fixes, results, panel, agent contract

Lead [Kelvin R-1 · autoroute panel, results and repair](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A076b063d-5b76-4761-98ed-cc7fd88d1624) on `int/R-1`.

| Package | Builder | State | Branch | Batch |
| --- | --- | --- | --- | --- |
| R0a | lead | merged into v02 | int/R-1 | 1 |
| R0b | lead | merged into v02 (with the `video` merge fix) | int/R-1 | 2 |
| R0d | Astra 6.3 High | Baseline and KiCad cross-check complete. Release table awaits stage B sign-off. | int/R-1 | 5 |
| R0e | Ember, fixes by lead | merged into v02 (batch 3) | int/R-1 | 3 |
| R0c | [R0c autoroute panel](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aa3abe974-79eb-489a-ad61-61de31fba8c2%3Adelegate-task%3Ar1-r0c-lane-1), then Astra 6.3 High | Ready for integration. See the R-2 merge notes below. | int/R-1 | 4 |
| R1-S10a | Astra 6.3 Low | Pinned R-2 merged locally. Implementation in progress, Windows proof reserved after BATCH. | int/R-1 | 6 |
| R1-S10b | Astra | waits for S10a, S3c, S3b, S5a, X1 | | |
| R1-S10c | Astra | waits for S5a and S3b | | |
| R1-S11a | Astra | waits for S10a through S10c, S3b and S4a | | |
| R1-S11b | Astra | waits for S11a and S4b | | |

## Decisions

- R0b step 5: `Routed.entries` and `Routed.shoved` are left to R0c, their only reader. The R0c brief must name this.
- R0a went to `v02` with batch 1.
- R0c's brief must add `Routed.entries` and `Routed.shoved`, and show `not_applied` and `warnings`.
- Since 12 December use seat-app2 for app builds, tests and renders. Use seat-router for timings.

## R0a numbers (seat-router, 12-10)

| Board | Completion | Vias | Time (s) | Note |
| --- | --- | --- | --- | --- |
| probe pic_programmer from nothing (debug) | 80/86 to 83/86 | 0 to 2 | 69 | JP1.2 narrowed to 0.35 mm |

route-bench `--router auto --kicad-drc` (perf), before (v02 router) to after: existing_changed unchanged, other_nets_cut 0, no new DRC type.

| Board | Completion | Vias | Time (s) | Peak MB | result_hash |
| --- | --- | --- | --- | --- | --- |
| ecc83 | 1.0 | 0 | 0.46 to 0.12 | 3.9 | same |
| pic_programmer | 1.0 | 1 | 1.40 to 1.17 | 33.7 | same |
| multichannel_mixer | 1.0 | 0 | 0.87 to 0.79 | 26.7 | same |
| CM5_MINIMA_3 | 1.0 | 11 | 2.99 to 3.12 | 101.2 to 106.3 | changed (a3f2e820 to 0802df75) |
| vme-wren (ddr4) | 0.111 | 0 | 77 to 82 | 783 | same; 8 unconnected, existing_changed 4352 before and after |

## Open

- `video` with all tracks stripped, R0b fix (seat-eng, perf): merge ok, 1209 of 1345 routed, nothing in `not_applied`; 1,899 s, of which routing 1,108 s and three re-routes about 700 s.
- Remove the `~/Honey/kelvin-wt/r1-r0b` worktree after batch 2 is merged.

- Router preparation on stripped jetson, dev profile: Plan::read 0.25 s, read_spec 23.1 s, build_world 0.29 s. The stop point and count go into Spec::read (R0e lane told).

## Batch 4

- On 12 December the owner moved implementation to Astra 6.3 High. Use only seat-app2 for the app and seat-router for timings.
- `aaca32789` includes the second R0c pass and feedback routing. The previous seat-app2 log ends after `cargo test -p kelvin-app -- autoroute plugin keymap` with 91 passed, 0 failed, 9 ignored. The older scene set predates the fixes.
- The previous review-open fixture reported zero skipped connections, narrowed tracks and warnings. It used a keepout for the zone. The replacement uses pads, a filled zone and a narrow exit on a private copy of pic_programmer.
- `1f544a3f1` checks the exact set of copper and byte-identical undo. On seat-app2, ignoring the net selection failed both engine tests. Restoring the filter gave 266 passed, 0 failed, 21 ignored for the router and merge filters.
- All five app mutations failed their named tests. They removed the review lock, passed every net to Keep, changed the via cost, froze the revision or retained the review when leaving. The PC snapshot was restored after both runs. Logs in `$TMP/r1b4-{engine-red,engine,app-red}.log`.
- The recovered seat-app2 logs for snapshot `cc786144c` (code at `d63248dc7`) show the app built in 3m 03s. The autoroute tests passed 17, failed 0 and ignored 5. The comments check found 0 forbidden. Agent text passed with 4,487 B for tools/list, 2,499 B for instructions and no denied names.
- `cargo xtask scenes --only route-autoroute` rendered and probed 13 light scenes in 143 s with 0 skips, 0 failures and 0 identical groups. I inspected the PNGs. The gate missed time labels colliding and the Route button obscuring the last checkbox. `588a09a8d` wraps long labels and separates the scroll area from the footer.
- Scene files are in `corpus/cache/r1b4/` on the Mac and on seat-app2 under `$TMP/r1b4-setup/` for setup and `$TMP/r1b4-scenes/` for the rest, all 1440 × 900. Each row below gives the part after `route-autoroute-`. The scene command has no theme flag.

| PNG | Visual check against section 8 |
| --- | --- |
| setup.png | Selected items shows one connection. POWER is 0.80 mm. Time choices and both wrapped labels are clear of the Route button. |
| setup-pairs.png | StickHub shows /D+ and /D- as separate nets. The pair option is off. The four-connection button fits. |
| setup-nothing-selected.png | Whole board is on. Nothing selected is disabled and Route remains available. |
| setup-nets.png | Net- filters six visible rows. Both class chips, all counts and the three checked nets fit above the layer and width values. |
| setup-reading.png | The thin rule and Reading the board appear while Route is disabled. |
| running.png | The bar reaches five twelfths. The line reads 5 of 12 connections and 0:02. |
| checking.png | Elapsed time alone under Checking the result. The rule has no filled fraction. |
| stopping.png | Discard replaces Stop. The second line tells the user what Esc does. |
| review.png | The canvas shows the new strokes. The three ticks, 1 via, 29.3 mm and Keep 3 routes agree. |
| review-open.png | Keep 3 of 4 follows one unticked route. VCC failed, RETURN ends at a zone in amber, SENSE narrowed from 0.5 to 0.35 mm, and Checks names one isolated fill. |
| review-stopped.png | One routed connection and two untried connections. Keep 1 route stays available. |
| review-shoved.png | The three ticks are disabled. A line explains why the run stays together. |
| open.png | The VCC row names the track endpoints and the failed search distance. Route again sits below the row. |

The final seat-app2 build at `d16b4a818` (snapshot `600142971`) took 2m 30s. The five setup scenes rendered and passed all probes in 38 seconds, with no skips, failures or identical groups. The final inspection confirms that the time choices are separate and the last checkbox clears the footer. No duplicate test or benchmark run. The engine test numbers above precede the extraction of grouping and the change to refill timing.

### Integration with R-2

`99edcc7da` merged `4406ec001` into this branch only. The two conflicts in `pcb_route_auto.rs` and `pcb_route_auto_job.rs` retain R-2 warnings, intent and widths alongside the R0c grouped entries, shove permission and refill after filtering. Preview and run now use one preparation path for planes and skip overrides. R-2 batch 5 remains held for DRC. Do not merge it into v02.

## Batch 5. R0d evidence

The [baseline](../release/router-bench-baseline.jsonl) used an optimised build on the shared Windows x86-64 PC with 32 logical CPUs, 64 GB RAM and KiCad 10.0.8. Whole boards (`bc401fa48`) had all tracks and vias removed and zones refilled. Partial rows (`f465bd633`) had only the named nets stripped. KiCad counted the open connections. Times are medians on a busy machine. The three counts of 499 come from the input reports and may understate the true totals.

| Row | Scope | Runs | Open before | Open after | Added errors | Vias | Seconds |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ecc83 | whole | 3 | 14 | 0 | 0 | 0 | 0.35 |
| sonde | whole | 3 | 48 | 2 | 0 | 1 | 5.20 |
| pic | whole | 3 | 86 | 6 | 0 | 0 | 26.63 |
| mixer | whole | 3 | 173 | 16 | 3 starved thermals | 0 | 57.84 |
| interf | whole | 3 | 164 | 37 | 0 | 0 | 356.22 |
| stickhub | whole, pairs on | 3 | 128 | 27 | 0 | 27 | 178.23 |
| cm5 | whole | 3 | 208 | 53 | 0 | 58 | 562.91 |
| onair | whole | 1 | 316 | 95 | 0 | 13 | 586.34 |
| tinytapeout | whole, timed out | 1 | 352 | 144 | 0 | 8 | 900.79 |
| kit_dev | whole | 1 | 478 | 131 | 0 | 26 | 91.56 |
| video | whole, merge failed | 1 | 499 | unknown | unknown | unknown | unknown |
| royalblue | whole | 1 | 146 | 71 | 0 | 12 | 532.25 |
| thor | whole, timed out | 1 | 499 | unknown | unknown | unknown | 3660.00 |
| vme | whole, timed out | 1 | 499 | unknown | unknown | unknown | 3660.01 |
| vme.byte0 | partial | 1 | 9 | 8 | 0 | 0 | 58.71 |
| vme.ddr4_24 | partial, 22 nets | 1 | 22 | 22 | 0 | 0 | 89.96 |
| thor.bga32 | partial, timed out | 1 | 32 | 27 | 0 | 25 | 907.53 |
| onair.cancel500 | stop | 1 | 316 | 305 | 0 | 0 | 13.49 |
| onair.cancel2000 | stop | 1 | 316 | 305 | 0 | 0 | 24.68 |
| onair.cancel5000 | stop | 1 | 316 | 305 | 0 | 0 | 28.65 |
| cm5.cancel500 | stop | 1 | 208 | 198 | 0 | 2 | 3.90 |
| cm5.cancel2000 | stop | 1 | 208 | 198 | 0 | 2 | 5.97 |
| cm5.cancel5000 | stop | 1 | 208 | 198 | 0 | 2 | 10.39 |
| pic.nudge | moved part | 1 | 86 | 6 | 0 | 0 | 28.31 |
| stickhub.nudge | moved part | 1 | 128 | 27 | 0 | 27 | 189.76 |

- The 39 records yielded 36 measured results, all with zero overclaim. Kelvin reported 80 routed on pic. Only U4D of the six StickHub pairs met the 150 µm limit in all three runs.
- At 500, 2,000 and 5,000 ms, stop latencies were 12,980, 22,672 and 23,640 ms on onair and 3,392, 3,968 and 5,379 ms on cm5. The baseline contains no one-second Jetson or onair test. The nudge runs changed 100% of unrelated copper on pic and 99.8% on stickhub.
- On seat-app2, the private KiCad wrapper checked a scratch copy of `C:/kelvin-build/bench-r2/smoke-pic/pic/0/routed` with zones refilled. The retained record at `ae43bdfcf` and fresh DRC both count 6 open, 0 errors and 63 warnings, all `lib_footprint_issues`. The retained run and all three baseline pic runs have the same geometry hash `1fdbdfa210284a3e`. They were built from different commits. The user settings check passed. See `$TMP/r1b5-oracle.log` and `$TMP/r1b5-172152/check.json`.
- The stage B sign-off supplies `docs/release/router-bench-0.2.0.jsonl`. Replace the pending statement in the release notes with its table, including the timeouts, DDR4 subsets, StickHub pairs and new error types. Recheck the claims against the code at that revision.

## Batch 6. R1-S10a in progress

- Added keep and unlock arguments for nets and millimetre boxes. The file lock, keep, intent protection and skip take priority. Private locks stay out of the board and the shared routing world.
- A dry run or preview has a deterministic ID. An unrelated edit invalidates acceptance. An error preserves the previous result. The next dry run replaces it. Discard leaves the board and undo history untouched.
- App and command use the same filter. A region must contain all the entry’s copper. A partial keep compares connectivity and design rules on the refilled board, and rejects a new violation before the command can commit. Shove permission requires all or none. The next run is explicit.
- The Windows seat order is A-1, root, BATCH, R-1 on seat-eng. No Windows build or render for this batch yet. Rust syntax and git whitespace checks passed. Five new tests and one extended plane test remain uncommitted until their mutations fail. Check plane preparation, skip, filtered merge, rejection, refill and undo. The ignored local script `corpus/cache/r1b6/group.sh` groups the mutations, restores the disposable PC snapshot, runs focused gates, probes and renders. Pass its contents to pc-sh when the queue clears.
- Run `cargo xtask route-bench --probe protect --board sonde` and `--board onair` on scratch copies. The probes emit the four ledger values. Inspect review and setup renders, run agent-text, and post evidence through the inbox. S10b remains held for X1.

- Implementation through `e7cfeb279`. The masks use wide coordinate differences for reversed or large regions and evaluate final copper after removes and modifications. The ledger rejects a single protected-item mismatch even when the median would hide it. The historical R0d data has 36 records with zero existing items changed and three without a result (video, thor and vme). This is not a measurement of S10a.
- To resume on seat-eng after BATCH, use `PC_SEAT=seat-eng ~/kelvin-build/pc-sh int-R-1 "$(cat corpus/cache/r1b6/group.sh)"` from this worktree. The helper sends the two dirty test files as well. The script prints the scratch path under the seat’s TMP, restores only its two modified PC sources and stops on the first failed gate. Resume at that gate. No seat acquired as of 00:08 UTC. Do not rebuild before the handoff.

### 13 Dec, S10a and S10c on seat-eng

- BATCH handed over at 01:03:59 UTC. Integrated S10c e0a67bf89 by fast-forward after saving the two test edits. Restored both. Build fixes through 5a4766ea9.
- Windows evidence in C:/kelvin-build/tmp-v02-seat-eng/r1b6-1213-010824, local transcripts under corpus/cache/r1b6. On d245a6a8a, eight tests failed with the lock, selection, stamp, plane, classification, blocker and width mutations. The short-circuit test failed separately with the retained DRC comparison removed.
- Restoring the changes gave 60 passes, one ignored and three failures. Window comparison matched 200/200, p95 491.84 ms. Investigating channel geometry, region containment and the pair fixture. No Stage B sign-off.
- Root released opt-in repair against cf5f3d10a for comparison to six b8898d50f scoped rows only. Checkpoint, window and dirty fill APIs are present. Pending timing and dirty-zone correctness gates remain open. Return seat-eng to root before repair runs.
- Windows retry 2a55f8a9d showed NA reaches y=35.750001 and NB starts at y=4.25. The two keep boxes now cover each complete detour but neither covers NC. The pair nets had no shared footprint. They now share all three footprints at the unchanged pad locations. The field picked a corner at x=104.475004, 228869 nm from P3.1, rather than the narrowest pinch of the path. Compare paths by their minimum slack.
- StickHub had one blocked channel. VME Byte0 had four length failures and five untried rows. One-Air-Max routed all 16 connections in the first 12-net sample. Expand to 48 nets for open diagnostics. VME has no neck in a length failure. The package asks for three marked examples, so use actual necks including the synthetic channel.
- On e3ba5b6ab the temporary snapshot capture accidentally inserted a quote before let. Both test builds failed in this instrumentation. The checkout never had that quote. Corrected in corpus/cache/r1b6/run5.sh. Let run4.sh finish the independent probes, app and T1 first. Root next on seat-eng, followed by R-1 for S10b.
- Sonde 29/29 and One-Air-Max 553/553 kept items unchanged. Open counts with and without Keep 0/0 and 1/1. Partial board hashes equal, rerun changed 0/3. All four scoped ledger checks passed and one corrupted row failed. Agent-text and comments passed. App tests 17 passed, 5 ignored. Inspected all 9 setup and review PNGs and the StickHub marker. See done/R1-S10a.md and done/R1-S10c.md. Stopped review needed wrapping for unchecked rule names.

### 13 Dec 01:44 UTC, next seat-eng handoff

- Returned seat-eng to root at 01:40 UTC. Root acquired for U-2 and the Intel probe and reserved the next slot for R-1. No job remains running for R-1. Check ~/kelvin-build/release-exec/inbox/show R-1 at handoff. No other seat, local builds, paid benchmarks or new baselines.
- S10a/c source pin 69ac51e8fe01ec9262004dea58c5dc6b46c97218 precedes the S10b merge. T1 is finished on Windows e3ba5b6ab, local run4.log. Do not repeat it. Zero overclaims. Ecc83 100%, Sonde 95.833%, Pic 98.837%. Three plane splits and three fixes. Fourteen red rows listed in done/R1-S10c.md. Only the T1 completeness row passed. No sign-off.
- At handoff run PC_SEAT=seat-eng ~/kelvin-build/pc-sh int-R-1 "$(cat corpus/cache/r1b6/pinned.sh)" >corpus/cache/r1b6/run5.log 2>&1. It selects the S10a/c source only in the temporary PC snapshot, restores on exit and reuses the T1 JSONL. The embedded Rust now parses on the pin. Check green2.log, partial.log, stopped.log and s10c-ledger.log under C:/kelvin-build/tmp-v02-seat-eng/r1b6-1213-010824. Inspect stopped/route-autoroute-review-stopped.png and marked/*/mark.png by eye. The first StickHub PNG was inspected. VME Byte0 had length failures without necks. Do not invent a geometric marker. Use three real marked examples. Post S10a/c pin and proof only when verified.
- Separate merge 3b04d8ed7 of cf5f3d10a retained keepouts, protection, new filled DRC, retained DRC, both test tails and the ledger rows. S10b source through e54d5b6bf. Keep the two dirty edits core/mod.rs and core/repair_tests.rs until red proof. Run the same wrapper with corpus/cache/r1b6/repair.sh, then inspect red.log, green.log, bench.log and results/run.jsonl. No S10b build yet. See done/R1-S10b.md. Compare six b8898d50f rows from ~/kelvin-build/release-exec/rows-b8898d50f. The rotation reference also moves 0.5 mm. The harness includes separate paired rows for this reason.
- No approval of X1, Stage B, dirty-zone correctness or timing. Later work depends on these outcomes. Notify root through the inbox before giving up the seat.

### 13 Dec 02:08 UTC, proof recovery

- Source pin for S10a/c is 69ac51e8fe01ec9262004dea58c5dc6b46c97218 plus df5a21992e38419116ba5bd1c417852b1de2bcc6 and 110003d070484ceb8e5f9f8a4a878d08030d6579. Do not merge all of int/R-1. S10b is a separate unmeasured integration.
- C:/kelvin-build/tmp-v02-seat-eng/r1b6-return-0156 holds the restored 9/9 focused run (7.82 s) and 1/1 partial-board test (206.10 s). Local corpus/cache/r1b6/run6.log. The flat channel now reports 455 µm against 499 µm needed and routes at 0.20 mm. App build failed E0521 on an unknown DRC title. Fixed the borrow with a match in 110003d07. Returned eng to root, took it back after the 02:06:48 handoff with 35036 MiB free. run7.sh reuses saved results for the stopped scene, markers and ledger.
- S11a draft now in the checkout alongside the two pending S10b test edits. Never rerun s11/install.py. Run repair-pin.sh to isolate 110003d07 plus repair_tests.rs and its module from the S11a edits in the PC snapshot. Check the pin diff lists exactly those two files. Preserve all evidence. contract-proof.sh is separate. No runtime proof yet for either.

### 13 Dec 02:19 UTC

- S10a/c focused proof ready. Source order above. run7.log, extra.log and diagnose.log. Reviewed stopped panel and four markers. The combined ledger now reads both diag.complete 1 and diag.fix_true 1. Preserved all T1 failures. Records in done/R1-S10a.md and done/R1-S10c.md.
- S10b repair-1213-021034 mutations 3 failed as expected in 245.16 s. Healthy net rerouted, ignored lock ripped one track, expanded Pic refused a broken replacement. Restored 2 passed, 1 failed in 1.29 s. Pic refused to replace removed copper despite an empty failure list. No benchmark attempted. Running a scoped trace on seat-eng. Preserve pending S11a work and repair tests.

### 13 Dec 02:23 UTC, eng disk hold

- Returned seat-eng at the end of repair-1213-021928. Root ordered a C disk hold at 02:17 and an eng cache trim at 02:19. No jobs left. Check the inbox at handoff. Do not reacquire until root releases eng. No alternate seats.
- Trace in corpus/cache/r1b6/diagnose.log. Zero opens before and after removing two colliding Pic tracks. Fixed the empty replacement refusal in cbc3dd3c0f291fe9874f06c26a1475599faa5ab1. See done/R1-S10b.md. No measurements after this change. Pending tests in core/repair_tests.rs and its module declaration. Keep them.
- Next after release check free space with PC_SEAT=seat-eng ~/kelvin-build/pc-sh int-R-1 --peek 'df -m /c |tail -1'. Run PC_SEAT=seat-eng ~/kelvin-build/pc-sh int-R-1 "$(cat corpus/cache/r1b6/repair2.sh)" >corpus/cache/r1b6/repair2.log 2>&1. Script isolates cbc3dd3c0 and the two test edits. Check red, green, bench and ledger. Use corpus/cache/r1b6/repair-summary.py on the results JSONL. Only six paired comparisons. Preserve other runs.
- S11a is in the checkout, separate from S10b. See done/R1-S11a.md. Do not rerun s11/install.py. The draft and parked states now restore reports together with previews. The documentation covers all 29 arguments. Run contract-proof.sh on the full snapshot after S10b. No test commit before real mutations. All PC checks pending for S11a. No Stage B approval.

### 13 December, seat-eng returned at 02:24

- S10b db9cbd9c1 trims newly dangling ends and reconnects the surviving ends of a cut. Three mutation failures observed and all three restored tests passed in 13.14 s. PC repair-1213-023343 holds the repeated measurements. Pic 0.5 mm closed cleanly twice with 95.74% untouched copper in 3655 and 3778 ms. This misses 2 s. Larger moves and rotations include refusals. Stage B remains open.
- S11a contract-proof.sh follows the measurements. S11b controls, review, preview and move detection are in the working tree. Scenes, mutation checks and inspection remain. Root owns integration with R-2 e0ff9978f.
- 02:53. Root freed disk and lifted the build hold at 02:50:46. 20/30 rows saved. StickHub far refused twice. Trial in pcb_route_repair.rs narrows rip to detached endpoints and collisions. Do not mix its results with repair-1213-023343. S11a moved the voltage check from plan construction to run start so the app can read the question. S11b has seven scenes and five pending tests. Scripts contract-proof.sh and app-proof.sh follow the running job. See done/R1-S11b.md.
- 04:23. 30/30 original repairs saved. All six Stage B repair gates red. See done/R1-S10b.md. 19df829d3 preserves branches. Windows r1measure-1213-041641 Pic ignored regression passed in 7.04 s, Sonde move refused twice. No timing claim.
- S11a 028449d12. Five engine mutations and CLI checkpoint mutation failed, eight engine and one CLI checks passed. MCP Pic exposed that a successful no-edit draft was aborted, losing the held result. Updated plugins/run and core/draft. Windows r1measure-1213-041820 intentional 24 vs 23 page-count discrepancy failed, restored all three MCP projects covered all rows. 7/8 initial ledger entries green, One-Air-Max stop 223.85 ms vs 200. The 9-byte discard placeholder does not prove an accept reply. Measure actual Keep and discard outputs before sign-off.
- seat-eng released to root at 04:22 via inbox. Root assigned seat-app2 for app checks. One seat only. No direct integration of root DRC base. App proof started via corpus/cache/r1b6/app-proof.sh.
- 04:41. seat-app2 r1-ui-1213-042807, contract.jsonl and ledger.log. 7/8 contract gates green. Pic Keep 1384 bytes, VME Keep 377, One-Air-Max discard 39. All pages accounted for. Cancel 284.064 ms red. See done/R1-S11a.md. App2 jobs ended, C below 8 GiB. Root notified. Preserve TMP/stamp-ab-1213a.
- App images inspected at 1440×900. Paths under C:/kelvin-build/tmp-v02-seat-app2/r1-ui-1213-042807, each folder holds route-autoroute-<name>.png. Intent folder intent and intent-changed show three classified nets, legible Hard and confidence words, visible evidence, Changed marker, Reset and the expanded role controls. Pic has no inferred clock in this capture. The hv-banner folder shows two real voltage rows and the MAINS_N question with both answers and disabled Route. Repair-toast shows U5 moved and Repair. setup-nothing/route-autoroute-setup-nothing-selected.png shows Routing effort with a disabled selection and an open section.
- Same run, review-fix shows 0.46 vs 0.50 mm gap and full 0.20 mm retry text but unnecessary selection controls. running-preview shows one checked route at whole-board scale, too small. keep-area has the right two ticks but weak contrast and shortcut clips the label. Refinements in checkout. After C recovers use PC_SEAT=seat-app2 ~/kelvin-build/pc-sh int-R-1 "$(cat corpus/cache/r1b6/reframe.sh)" then inspect read-collapsed, running-preview, keep-area, review-fix. No latency evidence from images.
- 04:47 C recovered after root cleared idle caches. r1-focus-1213-044251 under C:/kelvin-build/tmp-v02-seat-app2. Inspected read-collapsed/route-autoroute-read-collapsed.png, one-line summary with three nets and five capacitors. keep-area/route-autoroute-keep-area.png shows a dark box around VCC and Net-(D1-K), two ticks, one empty box, full Keep and route the rest. review-fix/route-autoroute-review-fix.png shows 0.20 mm retry with no empty area controls. running-preview/route-autoroute-running-preview.png still used whole-board zoom. Moved framing after dock opening.
- Temporary headless runtime test in corpus/cache/r1b6/reframe.sh, removed by trap from the PC checkout. First visible copper Pic 2517.07 ms and Sonde 549.43 ms in debug. Above reference times. Root owns further MCP performance checks and the combined full DRC retest. No competing ledger or contract edits.
- 04:48. Inspected C:/kelvin-build/tmp-v02-seat-app2/r1-focus-1213-044728/running-preview/route-autoroute-running-preview.png. VCC ghost copper and via visible on the enlarged U5 detail. Card shows one of three routed and checked and one laid. All 13 render attempts across three runs completed. Local copies under corpus/cache/r1b6/<run>/<name>.png. App2 released with stamp-ab-1213a intact. Root review, combined DRC and timing remain open.

### 13 December, local tail reconnection
- 7e329ede6 on int/R-1. Windows seat-app2, evidence under C:/kelvin-build/tmp-v02-seat-app2/r1tails-1213-*. Trace 045124 reproduces Sonde losing Net-(U1D-O) at the halo boundary. Preserving the local ends fixes it. 045451 Sonde routed 2/2, zero protected changes, opens, new KiCad violations and overclaim. 1661 ms, 93.84% untouched. Pic output hash unchanged. 045637 mutation ripped three instead of one. All four restored repair tests passed. See done/R1-S10b.md. No sign-off.
- 050117 repeated Sonde 0.5 mm at 1758 ms, same d6a2d41074 hash and safety results. Sonde 2 mm retains five failed replacements. Pic 2 mm refused for an unconnected end. 050333 toggled the fix in a diagnostic build and found identical Pic dangling ends and rejection both ways. Seat-app2 released, stamp-ab-1213a present, C 9889 MiB below floor. No further builds.
- 9e8a1a54e, local only. Read 045451/050117, step 2 and neon-repair.md. Kept removal + modification + addition accounting. Sonde needs three fewer edits. Added a two-bend trial with original field trims as fallback. Pic warning checks reuse an exact-log pour and run concurrently. No change to acceptance or timing defaults. rustfmt parsed both files with --emit stdout and git diff --check passed. No build, seat or mutation run by request. See done/R1-S10b.md for prospective mutation. Root to verify both near rows, independent DRC and exact Undo before any claim.
- Follow-up on e90835352. Inspected studio/route/repair-{before,after}.jsonl and sonde-repair/{stripped,routed}.kicad_pcb. Both Sonde repeats scored 94.31%. The 0.210 mm U1D-O leg lies within the 0.4 mm end trim, hiding the horizontal approach. Continue the actual straight anchor toward the field offset when it points there. The three-leg candidate at width 0.4318 mm joins (136.525,90.805) via (136.825,91.105) and (136.825,93.98) to (135.89,93.98), matching the opposite U1B-E detour with one square corner. Analytic gaps in done/R1-S10b.md cover nearby pads and trunk only. No UUID, scoring, pour or acceptance changes. rustfmt parse and diff check only. Root needs to run both near rows and mutation.
