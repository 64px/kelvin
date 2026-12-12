# R-1: autorouter fixes, results, panel, agent contract

Lead [Kelvin R-1 · autoroute panel, results and repair](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A076b063d-5b76-4761-98ed-cc7fd88d1624) on `int/R-1`.

| Package | Builder | State | Branch | Batch |
| --- | --- | --- | --- | --- |
| R0a | lead | merged into v02 | int/R-1 | 1 |
| R0b | lead | merged into v02 (with the `video` merge fix) | int/R-1 | 2 |
| R0d | Astra 6.3 High | Baseline read. Final numbers depend on the stage B sign-off. | int/R-1 | 5 |
| R0e | Ember, fixes by lead | merged into v02 (batch 3) | int/R-1 | 3 |
| R0c | [R0c autoroute panel](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aa3abe974-79eb-489a-ad61-61de31fba8c2%3Adelegate-task%3Ar1-r0c-lane-1), then Astra 6.3 High | Both passes merged. Checking the fixes on seat-app2. | int/R-1 | 4 |
| R1-S10a | Astra | R1-S1a is in v02. The parent will flag the R1-S4a merge into v02 before work starts. | | |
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
- Next, inspect the 13 integration renders and confirm the restored app tests, then check the retained pic board against KiCad for R0d. R1-S10a needs R1-S4a in v02. The parent will report the merge.
