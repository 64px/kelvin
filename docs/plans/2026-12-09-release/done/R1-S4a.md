# R1-S4a Net intent and frozen truth
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: e5c815fa9, 21aa0d4a3, 8813f4d4a, 358a4b6d2, 0e425e9e7
Files changed: scorer in xtask/src/router_bench/intent_truth.rs and engine in pcb_route_intent.rs, evidence.rs, reply.rs and pcb_route_plan.rs.
Steps done: 1 to 6. Step 7 width retry is in S4b and S5b. Step 8 needs the PC scorer and the paired routing rows.
Anchors: independent labels through a504c6461 merged before inference. No changes to the eighteen TOMLs. Labels unreviewed.
Ran: compared both frozen 150-net samples with the reference JSON. Thor covers 445 of 883 eligible names and VME covers 481 of 1333. Unsampled names outside the explicit or additional labels stay outside the score.
Ran: seat-router r2-resume-red.log. Removing the confidence floor, shared endpoints, nearest capacitor, page limit and override minimum failed the corresponding cases.
Ran: r2-resume-clean.log, 22 passed including all five intent tests and review cases, five ignored, one unrelated window setup failure.
Tests added: name confidence, closest capacitor, pair endpoints, paging, override precedence. Seen failing: yes.
Scenes: none.
Deviations: report pair endpoint disagreements separately from role precision and recall. No release percentages.
Unsure about: frozen split results, inference latency and impact on completion.
Lead's verdict: open.
Optimized f402e19b8. Both seed-1 samples matched 150/150 with the frozen TOMLs. The gate failed. Raw SHA-checked JSONL remains under ~/kelvin-build/release-exec/intent/f402e19b8. No external review or release percentages.
Coverage dev 848, holdout 937, synthetic 47. VME 481 of 1333 eligible and 1800 nonempty, Thor 445 of 883 and 1387 nonempty. Stale class keys 98 on Thor and 2 on RoyalBlue. VME's separate author inventory stays in label-work.
Holdout counts below are correct / predicted / labelled. Every role with 20 or more labels missed precision or recall.
- analog_sensitive 13/15/101, clock 6/10/40, diff_pair 108/108/298, high_speed_bus 29/130/44.
- power 27/48/43, reset_strap 14/15/50, signal 236/600/337.
- Under 20 labels, ground 6/6/7, rf_protected 0/4/2, switch_node 1/1/15.
Wrong or missing mates dev 78/170, holdout 190/298. False hard classifications dev 0, holdout 3 on kit_dev, synthetic 0. First page VME 70.7761 ms and Thor 44.3446 ms on shared PC.

d40a55cbf reports per-source counts, wrong hard roles, no-connect and single-pad counts, and separates missing, incorrect and asymmetric pair mates. Omitted covered signals have source implicit_signal. Gate and denominator unchanged.
6e69815e0 adds pad-evaluated DRU pair and timing cues, class geometry, distinct crystal pins and one-hop series paths. Skew wins over the interface estimate. No re-score yet. Name-only clocks still score 0.55, below the written 0.60 floor. No label changes.
1be3e4c3e and b8898d50f. DRU skew of 0.125 mm, series endpoints, a power-good signal and a power_out switch node failed under mutations and passed restored. The restored 28/28 includes the VME paging test. No new split result yet.
b8898d50f dev 848 covered, 0 false hard, 0 wrong hard roles. Pairs 140/142/170 correct/predicted/labelled, 30 missing, 0 mismatched, 2 spurious. Bus 166/177/284. VME latency 1033.719 ms fails 250, One-Air-Max 7.338 ms. Synthetic 47 covered, 0 false hard or wrong hard. No holdout rerun. Raw files in ~/kelvin-build/release-exec/intent/b8898d50f.
ba8e8312c includes 29a06f061. Treating aliases of one pad as one wildcard hit incorrectly matched R2* in r2-planned-red.log. Restored 7/7 in r2-planned-green.log. Dev and synthetic role totals unchanged. VME first page 224.377 ms and One-Air-Max 7.469 ms, single observations on shared PC. No holdout rerun.
4ffc77cfb. Separate SRP and SRN sense traces were treated as a pair. Repeated numbers on a capacitor also joined independent nets. Both controls failed with their guards removed. Restored r2-b7-restored.log passed 32/32 including series paths and explicit DRU skew. Dev and synthetic rerun pending.
8697a6f0a dev and synthetic, unchanged frozen labels. Dev pairs 140/140/170, zero spurious, 30 missing. Bus 166/177/284. VME first page 149.6438 ms. Neither split had a false hard or incorrect hard role. Synthetic bus 0/8/0. No holdout rerun.
70034dbb4. Require the same two footprint IDs across at least three lines and the specified alphabetic or underscore prefix. Two shared lines made A0 a false bus in r2-tee-red.log. Restored test passed. Count only under 20 labels, print asymmetric mates and use strict latency comparisons.
4aa182d6f optimized frozen rerun on seat-router. Raw SHA-verified split logs in ~/kelvin-build/release-exec/intent/4aa182d6f. Unreviewed, no release claims. All 18 boards false_hard 0. One wrong hard role on mixer, vbias labelled analog_sensitive predicted power. VME 178.9767 ms, One-Air-Max 4.1626 ms. Indicative.
Holdout 937 covered. Correct / predicted / labelled. Pairs 288/288/298 pass, 10 absent ends, 0 wrong or asymmetric. Analog 13/15/101, clock 10/12/40, bus 30/131/44, power 27/44/43, reset 14/15/50 and signal 240/424/337 miss. Ground 6/6/7, RF 0/0/2, switch 2/2/15 are under 20. Holdout fails.
Dev bus dropped to 67/71/284 with the specified literal prefix and common footprint pair. Pairs 140/140/170. No holdout tuning or label edits.
2da4d6cc8. Resolve a local power symbol on its actual sheet instance. Removing the lookup misclassified /child/L_PWR as signal. Restored, /child/L_PWR is power from sch_power_symbol and /L_PWR remains signal. Windows c01e7d67c passed 21 focused tests and six scans. No labels or thresholds changed. No new split or timing claim.

Root at 422983c4a. The synthetic split passed. Development and holdout failed accuracy, with zero false hard classifications across 848, 937 and 47 covered nets in development, holdout and synthetic. Holdout correct/predicted/labelled included pairs 288/288/298, analog 13/15/101, buses 30/131/44 and power 27/44/43. Labels remain unreviewed. Keep this package open. See studio/route/intent-422983c4a/.

13 Dec. Resolve variable-valued global power symbols against the connected net. The unmodified classifier returned signal for AUXILIARY. After the fix the expanded rail is power and /child/AUXILIARY stays signal. All 24 intent tests and six source checks passed.
studio/route/intentvar and studio/pc-intentvar.log. All 531 development and 61 synthetic output rows matched the prior run excluding latency. The synthetic gate passed. Development accuracy still failed, with zero false hard classifications. No holdout run.
13 Dec, 168322f33. Complementary pin functions on a shared footprint support a soft pair. Four deliberate breaks failed. All 25 tests passed after restoration. On development data 168/170 pair ends now match, up from 140, with no newly wrong roles or false hard constraints. Development accuracy still fails. Synthetic results unchanged. See studio/route/pinfunc/. No holdout run. At b1ad67e0d, scoping vector names to sheets and checking for parallel numbered nets reduced development mismatches from 358 to 188 with zero new misses. Two deliberate breaks failed. Restored 27/27. Accuracy and independent review remain open. See studio/route/bus4/.
f7df15aa3. A strap bank needs a pull, a setting contact and a reader. Imported pins with unspecified direction gave three false straps on OnAir. The three new tests failed before each fix. Restored 32/32 and six source checks passed. Development mismatches fell from 188 to 172 with no new misses or false hard constraints. Synthetic results unchanged. Development accuracy still fails. No holdout access. See studio/route/{bus4,strap,unread}.
