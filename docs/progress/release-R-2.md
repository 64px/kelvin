# Release 0.2.0, group R-2 (autorouter core, stages A and B)

Lead through batch 5 implementation: Sonnet 5.5. Astra 6.3 High took over at 164cd8ec6. Branch `int/R-2` (worktree link `~/Honey/kelvin-wt/int-R-2`). Seat: `seat-router`, shared with R-1.
Orchestrator: thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.

## Packages

| Package | Builder | State | Lane / branch | Batch |
| --- | --- | --- | --- | --- |
| R1-S2a | lead | built; baseline done and kept in docs/release/router-bench-baseline.jsonl | int/R-2 | 1 |
| R1-S2b | lead | built, quality rows in the ledger; tests pass, each seen failing | int/R-2 | 1 |
| R1-S2c (+ S2a step 9) | Ember | accepted | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-s2c-1), t3/R1-S2c | 1 |
| R1-S1d | Ember | accepted | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-s1d-1), t3/R1-S1d | 1 |
| R1-S2d | Ember | merged; step 7 run on five boards (docs/progress/release-R-2-router-vs-freerouting.md), the report fix waits for the orchestrator | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-s2d-1), t3/R1-S2d | 2 |
| R1-gate | Ember | merged for batch 2 with one lead fix (`--close` fails on loaded speed rows); step 5 not done by the orchestrator's ruling | [lane](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8b527d01-44a9-46be-bfad-212e688d8b32%3Adelegate-task%3Ar2-lane-gate-1), t3/R1-gate | 2 |
| R1-S1a | lead | built on v02 with R0a and R0b, tests each seen failing, board proof run; waits for the orchestrator | int/R-2 | 3 |
| R1-S1b | lead | built, tests seen failing, five-board comparison run; step 5 (check after the lay) dropped with numbers; sent in batch 4 | int/R-2 | 4 |
| R1-S1c | lead | held for correctness. Mixer and VME private checks clean after fixes, Byte0 1/9, Thor timed out | int/R-2 | 5 |
| R1-S3a | lead | PARTIAL: steps 1 and 2; same copper, stickhub stamp 244 -> 201 s (target 3.0); step 3 threshold not met, step 4 requires its measurement | int/R-2 | 5 (steps 1, 2) |
| R1-S3b, S3c | Astra | six clean stops and 200 window comparisons, bisection timings open | int/R-2 | 6 |
| R1-S4a, S4b | Astra | frozen labels, original holdout failed, dev retest underway | int/R-2 | 6 |
| R1-X1 | Astra | nudge baselines complete, placement and timing experiments running | int/R-2 | 6 |
| R1-S5a, S5b | Astra | drops, planes and width ladder implemented, paired checks open | int/R-2 | 6 |
| R1-S9a, S9b | Astra | T1 missed acute and margin targets, shared-pad repair under test | int/R-2 | 6 |

## Decisions

- Harness lives in `xtask/src/router_bench.rs` plus `router_bench/{child,rows,strip,record,reasons,compare,ledger}.rs`; `child.rs` is one file more than the package names.
- Stop and nudge rows run as `route-bench whole --set stop|nudge` or `--row NAME`; the package names no subcommand for them.
- Fixture boards are `xtask/fixtures/router/<name>.kicad_pcb` with `<name>.kicad_pro` (S2c builds them).
- `vme.ddr4_24` has 22 nets, `thor.bga32` uses J1 (no BGA-marked footprint): both noted in the ledger header.
- `check --close` also fails on a row that was not measured (the package says "red"; an unmeasured row must not close a stage).
- S2b: pair pitch for `coupled_share` is the P net's class width plus gap (the router tool's rule-area sizes are not opened in the scorer); the board minimum clearance for the DFM margin is read from the `.kicad_pro`; plane state at a sample is the first filled zone on either adjacent copper layer.
- S2b: the scorer reports `bend_ratio`, `diag_cross_ratio`, `via_ratio`, `length_ratio`, `skew_mm` (worst pair), `coupled_share` (lowest pair) as scalars under `quality.result` for the ledger.
- `seconds_check` is the route call's time minus field stamp, search and lay times (planning, checks, length closing), until R0b's phases exist.

## Open

- Baseline done 2026-12-10 06:45: `docs/release/router-bench-baseline.jsonl` (39 records, router bc401fa48; the 3 partial rows measured with harness f465bd633). PC copies in `C:/kelvin-build/bench-r2/`. The PC was shared with other builds, so times are indicative.
- Batch 1 sent to the orchestrator at e764dcc7c: S2a, S2b, S2c, S1d. v02 up to A-2 batch 2 is in it.
- Batch 2 sent 2026-12-10 04:16 at int/R-2 with S2d (without the step 7 table) and the gate.
- Batch 2 is merged into v02 (1478229ce). Rulings: no per-merge router run; the `video` merge_autorouted failure went to R-1 (R0b); xtask's kelvin-render dependency is logged for the final pass.
- Batch 1 is merged into v02. Freerouting is on the PC now (`C:/kelvin-build/freerouting/freerouting-2.6.0.jar`, Java at `C:/kelvin-build/jdk25`): the S2d lane runs step 7. It runs only on the PC, headless, never on the MacBook.
- R0a and R0b are in v02 since 2026-12-10; R1-S1a and R1-S1b are built; R1-S1c is in batch 5.

- Batch 5 recovered at 164cd8ec6. The last repeat was waiting for a seat (exit 76). No engine or router harness changes since the tested tree at 3fb2e0d17. Verified all eight saved records on seat-router. See done/R1-S1c.md and done/R1-S3a.md for missed targets and KiCad DRC differences.
- Next are S3b and S4a, then S3c, X1 and S4b before S5a. Only seat-router is available to R-2.

## 2026-12-12 resumption

- The orchestrator held batch 5 at 09c1a90ac. Before resubmission, rerun Byte0, DDR4_24, Thor and mixer, plus the legacy Jetson eight-net row. The two VME violations are DQ0 at 33.9011 mm (max 30.5) and DQ13 at 35.6725 mm (max 32). Thor lost a connection to the old +3V3 via a416b6d1 at (122.8, 92.8) mm. Both mixer starved thermals are at C2.
- S3b code is isolated at 53ece4943. The earlier optimized binary took 24,513 ms after Stop at 2 s on One-Air-Max (11 kept, 0 new DRC). The two new tests failed before checkpoints (40 and 16 connections, no stop), then 9 focused tests passed. Stop latency, first copper and the verify-time split remain unmeasured on the new code.
- An independent author is preparing S4a labels. No inference on the 18 boards before the label commit freezes. The default review status is unreviewed, so omit percentages from release notes.

- d12f612fe separates the benchmark deadline from Stop and Discard. 54a14faf7 and 5a5d927bc cover board keepouts, border reporting, invalidation reach and index cleanup. 16 focused tests passed. Private KiCad confirmed that an area can lower the board drill minimum. See done/R1-S1c.md.
- a19574c2b verifies writer order and after-refill changes. The perf build and rows use $TMP/r2-a19574c2b on seat-router. Check the log and seat lock before any restart. No resubmission yet.
- The orchestrator froze the samples before labelling. Use ~/kelvin-build/release-exec/intent/reference-sample.py and the matching *-sample-1.json. Disregard provisional local TSVs. The independent fixture history through a504c6461 merged at e5c815fa9. Both 150-name sample lists match the reference JSON. The sampler and scorer at 21aa0d4a3 need seat proof. Coverage is 445 of 883 on Thor (98 unmatched assignments) and 481 of 1,333 on VME. Numbers stay out of release notes.

- Private KiCad mixer at a19574c2b has drc_new 0, errors_added 0, existing_changed 0, open_after 20, completion 0.8843930636, elapsed_ms 68025. The refusal text names the thermal faults. VME designer DRC is running in the same seat call. No inference ran before the freeze.

## 2026-12-12 connection recovery

- Read the R-2 inbox before resuming. The detached PC job ended. The seat was free and held no router worker. The binary built at a19574c2bf653664612a5d5be989ab063b1eb549 is still on seat-router with SHA-256 12220724e8f842acb4fefc023626f58e1ac6afe0672dd34f89abbfa1d758b1ee.
- Recovered vme.byte0/run.jsonl from $TMP/r2-a19574c2b. KiCad 10.0.8 reported drc_new 0, errors_added 0, existing_changed 0 and overclaim 0. Open 9 to 8, 105227 ms. The length check now rejects the invalid copper. Only 1 of 9 connections succeeded. The target stays 6. DDR4_24 had not started.
- S4a implementation 8813f4d4a and X1 counters fdf7f97e8 still need PC proof. New rules and test edits are local. Check seat-router r2-resume-red.log before repeating a mutation. Keep the existing perf executable until DDR4_24, Thor and Jetson run. No Mac builds.

- 358a4b6d2 records the five S4a contract tests. Removing the confidence cutoff, shared-endpoint filter, nearest-cap choice, page cap and override minimum failed all five. Window mutations also failed (zero halo missed a finding on sonde, and removing length from the undecided list returned []). See seat-router r2-resume-red.log.
- 0c2ba4271 adds S4b sizing and detectors. The restored run in r2-resume-clean.log passed 22 tests including the intent cases, the relaxed-width channel and existing review tests. Five ignored. One failure on StickHub in the window test setup after 50/50 on pic and 50/50 on sonde. The setup now looks for an actual clearance between both members of a planted pair. Rerun required. S4b additional tests still need their mutations. With pcb_material true the existing calculator gives 1.5 mm at 230 V. The 3 mm class remained at 3 mm.
- The original a19574c2b executable passed its SHA-256 check before the only outstanding row call started at 21:34 UTC. DDR4_24, Thor and Jetson are sequential. Their checkout identity records the later dirty snapshot, not the executable. See $TMP/r2-a19574c2b on the seat. Check the lock before resuming.
- S5a in progress under pcb_route_auto/planes. The R0c merge needs Plan::set_intent in AutorouteInput::describe and the same prepared board as run. This branch does not yet have R0c's describe.

## 2026-12-12 23:25 UTC recovery

- Picked up the same checkout and inbox after the connection stopped. Seat-router was idle. Mixer and Byte0 survive. Saved DDR4_24 from a19574c2b has drc_new 1, errors_added 1, open 22 to 21, overclaim 0, 373288 ms. Batch 5 stays held. Thor and legacy Jetson have no saved record. No duplicate rows started.
- KiCad's routed.json names DQ13, 35.6725 mm against 32 mm. The stripped board has no DQ13 track. Independent arc and straight lengths in the saved board sum to 35.050488 mm before the two vias. The saved file is under $TMP/r2-a19574c2b/vme.ddr4_24/vme.ddr4_24/0/routed. Keep it for the focused regression.
- ad1d424ac and 99b769576 cover stable drop IDs, reference changes through vias and PlaneSplit reporting. 89dd9cbc8 and b631f28d0 add power edits and metrics. 93ab15cca adds benchmark-only direction and shove options. Production keeps the original factor. 0e425e9e7 checks prediction coverage and reports wrong pair mates separately. Frozen labels unchanged.
- The first combined engine test compile stopped at E0505 in pours_of. Fixed by retaining only the new tracks for the old-copper comparison. Next run r2-b6-saved.log includes a seat-only saved DQ13 measurement against private KiCad, the window comparison, intent, review, width, plane and power cases. No verdict until results. Uncommitted tests still need mutations.

## Saved board and local checks

- r2-b6-saved.log on seat-router passed 38 tests, failed three and ignored five. DQ13 measured 35,672,490 nm with the existing length calculator on the routed board. KiCad printed 35.6725 mm. The error survives tuning when a rip-up replaces several connections in one entry. Check the actual combined board at verification and checkpoint time.
- Window findings matched the full board for 200/200 regions including planted clearance markers. One-Air-Max shared debug p95 was 1038.14 ms. The quiet release timing remains open.
- The new disallow closure caused an obstacle without a blocker identity to stop expansion at the first search window. The detour test failed. The capacitor test also placed signal pads in the path of the capacitor, and the 1.105 mm channel still admitted the preferred width. Adjusted the two fixtures for separate routes and a narrower gap. Red and restored results pending.

- 65e8dfb52 checks measured two-pad windows before accepting combined copper and reports added arc length. The keepout detour is green in r2-b6-restored.log.
- 0e8ee4f7e records the intent, plane, and power regressions. The seat-only mutations failed all 16 cases in r2-b6-red.log. Restoring the code passed 15 of those, including capacitor order and its 2 mm direct route. VBUS used 275193 nm rather than the test's 275000 nm because the 1 A calculator gives 300387 nm. The 250000 nm class and this width average to 275193 nm with integer division. Recheck with a channel below the midpoint and above the class limit.

- r2-b6-restored.log ended with 52 passed, two failed and six ignored. Replay of the saved 54 items on stripped DQ13 returned no breach. r2-b6-chain.log passed 14 including the width ladder, failed one seat-only comparison and ignored one. The stripped board's matched path was 31.500013 mm, a direct walk measured 35.784440 mm, and the routed file measured 35.672490 mm. The direct walk does not reproduce KiCad's length optimisations and was removed. Compare writer read-back with the saved route before the next oracle run.

## 2026-12-12 23:50 UTC

- r2-b6-canon.log showed identical 31.500013 mm with or without writing and re-reading the reconstructed track set. The stripped and routed .kicad_pro and .kicad_dru hashes match. File differences consist only of 32 segments, 20 arcs, two vias and six zone records. Replacing only the zone fills reproduced 35.672490 mm. Commit 1b41fde3a moves the window check after refill. r2-b6-filled.log regenerated the fills and refused DQ13 with that same measurement. 14 passed, none failed, one ignored.
- f402e19b8 counts pairs accepted only after lands confirms both ends of both nets. Separate first-try, accepted and found counts for singles and landed pair counts, plus both placement times. Shove-first now applies to pair placement too. The X1 experiment stays with root.
- Seat-router started the optimized build for f402e19b8 at 23:50. Scratch $TMP/r2-f402e19b8. Its PC snapshot 35a844092 also has an uncompiled test and disconnected DFM sources. Check build.log and sha256 first, then seed samples, three splits, probes, vme.ddr4_24 and thor.bga32 partials and legacy jetson.json. Never restart successful rows. Do not use this binary to claim DFM or STAMP results.

- 4406ec001 and a66ff021c add the geometry and manufacturing passes. R-1 integrated the former into its own checkout. Sent the Plan and Request field changes via the inbox. The new tests are not committed pending mutation and restored runs. No geometry proof yet.
- 0be61604d replaces the two-pad-only checkpoint check with the full measured-rule provider after refill. It includes measured work in violations_s, distinguishes minimum and maximum without parsing rendered messages, and refuses only affected connections and dependencies when time expires. This later change needs its own replay of saved DQ13, open nets and branched examples. The active f402e19b8 run proves only the earlier version.

- f402e19b8 optimized in 6m41s. SHA-256 1756623d2f9d2c899ebc4efaa10158a53a2cba8a17add3dd51ff4f6ea803e505. Archived seven JSONL files (under 175 kB total) after SHA checks at ~/kelvin-build/release-exec/intent/f402e19b8. Two sample lists matched 150/150 each. S4a gate failed on all seven holdout roles with 20+ labels, three false hard RF locks, 190 wrong or missing mates among 298 endpoints. See S4a, S4b, S3c and S5a records. ef03f4a20 fixes an SMA substring match inside SW_PUSH_SMALL. No frozen labels changed.

## 2026-12-13
- Recovered active seat-router job 20807. The VME row reached routed at 00:09 UTC. Thor and Jetson follow automatically. No other build started. Scratch may prune on the next sync. Saved just the 54 DQ13 copper records under ~/kelvin-build/release-exec/intent/f402e19b8/dq13.copper, 10,477 bytes, SHA-256 ff3012ef97e7e42240571a4f8064d0a21e6e05e888f43a679ceb9bb1ec3d9a8d. If the original row is pruned, replay the saved records before the first zone of the new stripped VME board and regenerate fills.
- Read neon-intent.md. d40a55cbf adds diagnostics only. 6e69815e0 implements rule cues and component ratings. ff3b3f9e2 fixes the bend measure and adds margin evidence. See S4a, S4b, S9a, S9b. No builds of these changes yet. Tests staged for a separate PC mutation batch, including a three-pad branch, the SMA substring case, the first placement counts and a silk via. Use dev and synthetic cases for validation before a single new holdout evaluation.
- f402e19b8 VME DDR4_24 finished, record copied byte-for-byte to ~/kelvin-build/release-exec/rows-f402e19b8/vme.ddr4_24.jsonl. DQ13 refused at 35,672,490 nm. No new DRC, errors added, changed existing copper or overclaims. 22 open before and after, 253195 ms. Thor running, legacy Jetson next. Root needs the 2 mm pic.nudge and stickhub.nudge rows from this binary, then sonde.nudge and reroute-part (494e318ed) from the next.
- f402e19b8 Thor BGA32 timed out at 960.011 s including grace. Open before 32. No routed board or after-oracle. Record copied byte-identical to ~/kelvin-build/release-exec/rows-f402e19b8/thor.bga32.jsonl. Last baseline had 939.742 s wall and 832.291 s search, already over the 900 s budget. Jetson started about 00:31 UTC. 19699b09d adds exact entry equality for a previously published checkpoint and includes the original project verification time. Proof pending.
- 20807 ended successfully at 00:37. Legacy Jetson 8 retained 6, two plane-split refusals, private KiCad added only two unconnected items, existing_changed 466. See docs/progress/router-risk-experiments.md. Session 99426 checked the f402e19b8 executable hash, started pic.nudge and stickhub.nudge then the focused mutation build. Pic saved and sent, StickHub pending. A no-routing Jetson refill control is queued with the restored tests.
- 99426 finished StickHub J1 nudge. 323.118 s, 128 to 23 open, drc_new 0, no overclaim. Archived and sent. All 17 mutations failed in r2-dfm-red.log. Restored r2-dfm-green.log 61 passed, 6 ignored, two failed. Full DQ13 provider replay matched the private KiCad refusal at 35.6725 mm. Jetson no-routing control reproduced 466 existing via override changes including two serialized differences. Tests in 1be3e4c3e passed. The initial pair case exercised two singles and the shortcut test used floating tracks. Set intent false on the pair-counter-only case and anchored the source track. All three focused mutations failed as intended at r2-dfm-guards-red.log including the via-in-pad ban. Restored run pending.
- r2-dfm-guards-green.log passed 28/28 in 25.52 s after the three guard mutations failed. b8898d50f3347053553b0ebf6423129501641181 committed the remaining tests. PC session 67686 starts from that clean tree with optimized xtask, dev and synthetic only, followed by sonde.nudge then pic, sonde and StickHub netmove and netrotate, DFM disabled for pre-repair comparison. Directory $TMP/r2-b8898d50f. Keep this binary distinct from f402e19b8. No holdout rerun yet.
- 67686 completed on b8898d50f. Optimized build 6m26s. Seven SHA-verified records and two split logs saved under ~/kelvin-build/release-exec/{rows-b8898d50f,intent/b8898d50f}. Nudge results sent to root. No new DRC or unrelated edits on the six scoped rows. S4a dev no false hard, 30 missing mates, VME first page 1033.719 ms. No holdout retest. Checking planned from-to searches in pcb/connectivity/from_to_cache.rs. Session 72016 mutation r2-planned-red.log.
- 29a06f061 indexes planned from-to targets. Counting aliases as a single wildcard hit failed R2* in r2-planned-red.log. Restored r2-planned-green.log passed 7/7. Session 49155 finished all six T1 comparisons and six stops with the verified b8898d50f executable. SHA-checked records in ~/kelvin-build/release-exec/rows-b8898d50f. See S3b, S9a and S9b for results.
- Acute joints across entries now use incident same-net tracks on the same layer and preserve the fixed shared endpoint. Halving the displacement to 250 µm failed at 100.25 versus 100.5 mm in r2-junction-red.log. Restored r2-junction-green.log passed 12/12. Corpus proof pending.
- ba8e8312cd9b251c2fa3d89cd4ca5b20825ec962 clean perf batch, PC session 85007. Output $TMP/r2-ba8e8312c. Dev and synthetic, private ECC83, Sonde and Pic, three repeats each of Byte0 and StickHub, then StickHub shove-first without DRC. No holdout here. The new local pair tests and suffix guard postdate this build.
- ba8e8312c perf executable SHA-256 0d6f750f8c86422060de9de9ec97aa051bbb7c8c2f1841c7988fd611efafe580. Dev and synthetic evidence under ~/kelvin-build/release-exec/intent/ba8e8312c. VME 224.377 ms. Private T1 records in rows-ba8e8312c. ECC83 0 acute, Sonde 1, Pic 3, all zero new DRC. Sonde and Pic designers have only a GND zone. Their 2 and 5 eligible decap pairs cannot have a rail-plane via, so the specified median ratio is undefined. Keep this open.
- Session 85007 finished three private Byte0 repeats. All 9 first placements accepted, 1 retained, no overclaims or DRC additions. Archive vme.x1.jsonl under rows-ba8e8312c. Router hash stable, file determinism failed before routing on 32 converted field UUIDs. Asked root about this boundary. StickHub started 01:59:38 UTC.
- Session 85007 released at 02:28 UTC. StickHub control preserved 5/13 pair acceptance and lowered singles first to 579/1025. See tracked X1 decision in router-risk-experiments.md. Root and Neon confirmed S7a remains Stage C. An unbuilt exploratory patch is separate at ~/kelvin-build/release-exec/intent/s7a-prototype-7f5f7871e.patch, git apply --check passed on this working tree, no S7a code in the release.
- Session 5199 after checking C 36,983 MiB free. r2-b7-red.log 3 intended failures for bare suffixes, repeated pad numbers and overlap width. r2-loops-red.log pending. Root approved one stripped fixture per row invocation. The first child creates it in its fresh directory and every trial verifies an independent copy including sidecars before opening. The full saved file SHA remains literal.
- PC mutation session 5199 also failed both xtask guards. Without a supply leg the loop fell to 6 from 9 mm. Ignoring file bytes missed an extra space with identical geometry. First restore 96437 stopped on E0618, ends shadowed the new helper. Renamed it path_ends. Session 48824 r2-b7-restored.log 32/32 and r2-loops-green.log 5/5 passed. See 4ffc77cfb, e9aad1637, a27f41b1e, e9cbe4e16 and 8697a6f0a.
- Session 43885 launched 02:39 UTC on clean 8697a6f0a12e7a207d39ba491e83c1bece315bb9, C 21,652 MiB free. PC $TMP/r2-8697a6f0a, dev and synthetic truth only, ECC83 twice and stale input control, Sonde and Pic private, Byte0 timing repeats and forced rebuild, OnAir and CM5 at 120 s Finish three times each without DRC. No new holdout score yet.
- Recovered PC 43885. Dev and synthetic and private T1 saved with SHA checks. Corrected repeat control rejected the stale digest and both Byte0 timing rows produced the same literal file. The third sample changed no copper. Its rebuild environment variable was ignored. The cache is disabled by position-dependent rules. See done/R1-S3a, S4a, S5b, S9a and X1. OnAir and CM5 controls outstanding. Root needs the optimized exe retained for stamp comparison.
- 43885 exited 0. OnAir and CM5 timing records archived. CM5 timed stop kept 32, 32 and 38, failed repeat. Both boards exceeded 15% bisection in two or more trials. 03:05 UTC handed seat-router to root with binary, input directories, checksums and commands in inbox/r2-8697a6f0a.md. Root owns stamp and LENGTH experiments. Waiting on Neon for S3b step 5. Pending local changes include separate attribution timers, a right-angle branch, plated-pad graph links and exact shared endpoints for numbered families. No tests yet for these edits.
