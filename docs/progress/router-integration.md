# Router integration, 13 December

The first integrated batch landed in v02 at fb9e7544e. The package records give the individual measurements. The Windows logs below live under ~/kelvin-build/release-exec/studio/. A shared machine can establish correctness. Its speed measurements are provisional.

## Evidence

- The joined engine ran 109 tests, the app 23 and xtask 26. All passed, with 16 engine and five app tests ignored. Nine source checks passed. Suppressing the request for a frame after a preview broke the scene. Restoring it made the preview visible. See pc-router-join.log and done/R1-S11b.md.
- dc9330e9f passed 18 focused tests and all three repair and Undo checks. The 0.5 mm PIC and Sonde moves retained 95.745% and 95.261% of copper. The 2 mm PIC move routed cleanly but retained 94.149%, below the 95% target. The 2 mm Sonde move refused to replace the removed copper. See pc-proof-joined.log and route/combined-dc9330e9f.jsonl.
- c41dd483b produced matching result hashes and byte-identical saved boards on two runs each. Independent KiCad checks recorded no new DRC errors, no edits to original copper and no false claims of completion in any of the six runs. See pc-router-safety.log and route/determinism-c41dd483b.jsonl.

| Board | Connections made | Result hash |
| --- | ---: | --- |
| ECC83 | 14/14 | d076d19a3c2f3a38 |
| Sonde | 48/48 | e3ffad54f9fbeba2 |
| PIC programmer | 85/86 | 719e25cb645cc127 |

The saved PIC board has one open connection on /VPP/MCLR. A candidate cut the ground zone. KiCad identified the two remaining bottom-layer components. The rejected candidate is absent from the saved board. The evidence does not establish which part of it caused the cut.

## Joined local repairs

The Windows run on 7dea4cb04 includes 99b48da4e. Eight engine tests passed, including exact Undo. The harness moved U5 on PIC and U1 on Sonde with manufacturing cleanup off. Both saved files and result hashes matched on each pair of runs. Independent KiCad reported zero errors and zero remaining opens in all eight runs. No protected copper changed. None of the four repairs introduced an acute junction.

| Case | Edits / original items | Score | Shared debug time, seconds |
| --- | ---: | ---: | --- |
| PIC 0.5 mm | 16/376 | 95.74% | 3.87, 5.32 |
| PIC 2 mm | 22/376 | 94.15% | 3.59, 5.13 |
| Sonde 0.5 mm | 10/211 | 95.26% | 1.62, 2.32 |
| Sonde 2 mm | 75/211 | 64.45% | 2.12, 2.66 |

S10b counts removals, modifications and additions. The Sonde 2 mm case removed 28, changed one and added 46. Both 2 mm moves missed 95%. See pc-repair-authority.log and route/repair-7dea4cb04.jsonl. The local move tests and the whole-board PIC routing test start from different copper.

## Repair changes after the first comparison

374e8c606 preserves a straight approach to a pad, tries a direct segment only when the router finds room for it and simplifies bends between aligned track ends. The 2 mm PIC test first measured 22 edits on 376 items. Retaining the approach and changing the bends left 21. The saved board showed a 0.05 mm sideways jog between two aligned points. The direct connection reduced the total to 18. Undo restored the pre-repair board byte for byte.

The tested tree 6cf094fe7 exactly matches 374e8c606. Nine tests passed. Each row ran twice with matching file and result hashes, no opens or KiCad errors, zero protected changes and zero acute junctions. See pc-pic-straight.log and route/repair-straight.jsonl.

| Case | Edits / original items | Score | Shared debug time, seconds |
| --- | ---: | ---: | --- |
| PIC 0.5 mm | 16/376 | 95.74% | 4.10, 5.53 |
| PIC 2 mm | 18/376 | 95.21% | 3.66, 5.08 |
| Sonde 0.5 mm | 10/211 | 95.26% | 1.55, 2.09 |
| Sonde 2 mm | 68/211 | 67.77% | 1.88, 2.41 |

The 2 mm Sonde move still exceeds its budget. A timing claim requires an idle machine.

## Integration decisions

The Byte0 stage A target is exactly six of nine. A decimal threshold of 0.667 requires seven. I approved the change to 0.6666666666666666 to match the package. No previous passing result was reset.

The 049d6d447 power changes are newer than the repeat runs. Keep their results separate. The S5b check found ten of ten StickHub supply paths, one comparable loop, ten opens and one width pass in four. The full stage measurements and quiet timing checks remain open. No approval to publish or to run the paid agent campaign follows from these measurements.


## Final checks before the local merge

- The 374e8c606 whole-board rerun reproduced all six c41dd483b input, result and saved-file hashes. No added KiCad DRC errors, changed existing items or overclaims. See route/determinism-374e8c606.jsonl.
- The first joined run on 7dea4cb04 had 110 passes, 16 ignored and two failures. A fallback changed the selected width within a narrow route. A rejected layer change lacked a plane-split diagnostic. After 422983c4a, 112 engine, 23 app and 26 harness tests passed. The engine ignored 16 and the app ignored five. The offline guard recorded zero attempts.
- The first AX filter selected zero tests. The corrected filter found three failures on a board the improved router could finish. See done/R0e.md for the revised fixture and byte check. The four CLI and five job tests passed. The separate contract harness ran the ignored MCP case on three scratch boards.
- All 18 intent fixtures had zero false hard classifications. Accuracy failed on the development and holdout sets. The independent labels lack engineering review. Do not claim that inference meets the release target.
- The ledger comparison flagged the exact six-of-nine correction described above. No other target was relaxed. The separate contract report passed every size limit and returned all failed pages. No release timing or full stage result is claimed here.
- At 4b4c4e4a3 all six optimized reruns matched the saved file hashes from the repair and power runs. Full repair times were 804 and 755 ms on PIC and 326 and 367 ms on Sonde (near then far). Routing alone took 220 to 538 ms. These shared-machine times do not establish the quiet gate. Sonde far retained 67.77%. StickHub closed 35 of 45 and OnAir 49 of 72, with one acute junction each. See route/rails-374e8c606.jsonl.

## Sonde repair after a 2 mm move

The 95% target allows ten edits among 211 original items. On this input a valid track and via repair requires at least 15 edits with the footprint position, nets and zones fixed. The best possible retention is at most 92.89%. Both repeats changed 68 items. The lower bound leaves 53 edits to investigate. It does not establish that a 15-edit route exists.

The moved board has SHA-256 `46e4b09e32d2b23cd31cf097161d8a4231a08a3898dee675c60db289242ac6fa`. U1 sits at (129, 82.55) mm. Each point below lies inside an original track and a different net’s through pad, outside its drill. Check the squared distance to the track segment against its squared half-width. Check the pad against a horizontal segment extending 0.4 mm either side of its centre, with radius 0.8 mm and drill radius 0.4 mm. All nine tracks must change.

| Track UUID prefix | Pad | x (nm) | y (nm) |
| --- | --- | ---: | ---: |
| 4982a716 | U1.8 | 137485000 | 97409000 |
| e7ed3fb3 | U1.8 | 137551100 | 97193100 |
| 0740703e | U1.10 | 136525000 | 93345000 |
| 6a5c6b5f | U1.7 | 129943800 | 97205800 |
| e91ed180 | U1.10 | 136525000 | 91948000 |
| 3385afc4 | U1.12 | 136022000 | 88392000 |
| c455cd91 | U1.12 | 136525000 | 88265000 |
| 6619e9d0 | U1.13 | 136683750 | 84423250 |
| 74dcb082 | U1.10 | 137485000 | 93281500 |

U1 pins 1, 3, 5, 8, 12 and 14 each have a remote peer and no contact with any same-net pad, track, via or zone. Each belongs to a different net from the other five and from the nine shorted tracks. Each needs at least one more edit. The sole zone is GND.

Run `python3 ~/kelvin-build/release-exec/inbox/sonde-bound.py` against the pinned board and both records in `studio/route/repair-straight.jsonl`. The script checks the hash and uses exact rational distances. The original target still fails.

## Two vias across the ground plane

At 621ab787c, when a track cuts a pour between plated pads and both one-via directions fail, the router can leave the affected layer near one end and return near the other. The retry requires the original track width, one via in each end region and a successful plane check. Local move repairs do not use it.

The two-barrier fixture failed without the retry. The first implementation also failed. A 1.6 mm search tile straddling an end region was discarded in full, leaving no cell where both layers allowed a via. Letting the search consider those boundary tiles fixed the test. The final track and via checks still use the exact regions. All 11 active safety tests passed, with four ignored.

Windows snapshot 856163ab9, optimized binary ce919c46c. Two runs each on Pic and Sonde reproduced identical output files per board. KiCad reported no opens and no new DRC errors. Neither board had overclaims, changed existing copper or acute junctions.

- Pic went from 85/86 to 86/86. All 32 MCLR segments are 0.5 mm wide. The added vias are at (217.049, 69.870) and (213.299, 110.920) mm. Saved SHA-256 7314e2c4c3fa18f73941385458cfec00203faf6d15715d21f3135b147c8ff11a.
- Sonde stayed at 48/48, with the prior SHA-256 2f1b5eea120066a0ace41e2e494737c259d831515c3a5316c6e97f5fcac1776d.

The runs still detected four cuts before repair on Pic and three on Sonde. This evidence covers recovery. The separate prevention measurement remains open. See pc-pic-bridge.log, pc-bridge-debug.log, pc-bridge2.log and route/bridge/boards-v2.jsonl.

The all-target workspace check and 11 source checks passed on the same code. See pc-bridge-merge.log. The original implementation failed the two-barrier test and both synthetic side cases passed with the fix.

## 13 December, power junctions and experiments

- 0add0706f removes the last acute junction in both power-only samples. The two clean StickHub repeats produced 4a08e2dd7f193b85. One-Air-Max produced 6f27dc6ba5582629 twice. The board files matched within each pair. See route/acute-clean.jsonl and the R1-S9a record.
- The second bus candidate corrected 171 development mismatches and added 23. Nine more predictions changed between wrong roles. Synthetic mismatches stayed at ten. No false hard constraints on either set. The development accuracy gate failed. The candidate remains outside v02. See route/intent2/.
- VME Byte0 remained at 5/9 with the experimental retry and depth cost. DQ6 reached 29.900 mm. DQ7 was still 31.709 mm against a 30.500 mm maximum. See route/depth-check-239a0f5e5/. The release still uses its original order.
- A single matched StickHub search-cache trial reduced search from 202.098 to 196.751 s and elapsed time from 369.224 to 356.138 s. Same board hash, 173,995,291 expansions, 103/128 connections and identical KiCad and quality results. Shared machine, no speed verdict or release change. See route/bias-profile.jsonl.

## 13 December, identifying differential pairs

- At 168322f33, two single-pad module nets can be a soft differential pair when both their names and their pin functions identify partners. Repeated pin functions on different nets are ambiguous. A name alone cannot trigger this change. The confidence stays at 0.75.
- In route/pinfunc/, removing the pin check, making this evidence hard and allowing unmarked complements each broke the regression. The initial test missed a repeated function that retained its first net. Putting the possible mate first exposed the fault. All 25 tests then passed with the guards restored.
- Compared with route/intentvar/, 28 CM5 pair ends now match, zero new development mismatches and no changes on synthetic boards. Development mismatches fell from 386 to 358. Across six boards in each split, false hard constraints remained zero. Development still failed its accuracy gate. No holdout data was used for this change.
- The power-order trial failed to improve width. See done/R1-S5b.md. The first repair-turn candidate failed three of ten tests, including both 2 mm moves. The logs are in route/turn-test/. Neither candidate entered the release.

## Retained turns and grouped bus names, 13 December

- A retained track can now turn to its moved pad on a new segment of the same width and layer. The segment must fit the repair area and pass placement checks. Ignoring clearance, dropping the turn and skipping the new segment each failed a test. The last test now accepts either endpoint order and catches the router substituting 0.2 mm for 0.4 mm. Ten restored tests passed.
- In studio/route/turn-candidate/all.jsonl, all four rows repeated with identical files and result hashes. No new KiCad errors, open connections, acute junctions, protected edits or false claims. Both 0.5 mm moves reproduced the controls byte for byte. For the 2 mm moves PIC changed 16 of 376 original items instead of 18, Sonde 66 of 211 instead of 68. The two retained Sonde tracks kept their 0.635 mm and 1.016 mm widths. The 95% floor allows ten edits on Sonde. At least 15 are necessary. Keep this row open.
- At b1ad67e0d the bus detector respects sheet scope, gives reset evidence priority and requires three numbered lines sharing endpoints for a grouped name. Removing the evidence check or the reset precedence failed the regression. All 27 restored tests passed. From studio/route/pinfunc/ to bus4/, correct bus labels rose from 67 of 71 predictions to 237 of 249, out of 284 expected. The change fixed 170 development labels and broke no previously correct labels. Eight geographic address straps changed from one wrong role to another. Development still fails with 188 mismatches. The synthetic split still passes with ten mismatches. No false hard constraints on either split. No holdout tuning or independent signoff.
- See the S5a, S5b and S9b records for the ground scorer, power ordering and silkscreen trials. None of those experiments entered the release.


## Routing and clearance checks on 13 December

The optimized runs below used a shared Windows PC. The timings cannot establish the quiet-machine gates. Raw records are under `~/kelvin-build/release-exec/studio/route`.

| Board and change | Before | After | Remaining limit |
| --- | --- | --- | --- |
| Byte0 with a length bound on reverse retries | 4 of 9 | 6 of 9 twice | DQ2, DM0 and DQ0 need more space. |
| Mixed analog board with an explicit role | 35 mm close parallel | 0 mm in both trials | Name-only evidence stays below 0.65. The default still has 35 mm. |
| PIC diagonal trace across courtyards | 561.83 mm | 462.11 mm | 2.60 times designer length, target 1.25. |
| Sonde diagonal trace across courtyards | 143.26 mm | 111.02 mm | 1.48 times designer length, target 1.25. |
| Classifier mismatches on development boards | 188 | 134 | No new incorrect labels. Accuracy and independent review remain open. |

The PIC bevel change split 328 segments into 338. The median margin per segment fell from 2.820 to 2.006 times required clearance. Reopening both files with the release scorer showed an unchanged length-weighted median of 1.480, weighted lower tenth of 1.079 and minimum of 1.000. No segment was under the limit. The official score still counts each segment equally. See `studio/pc-margin-source.log`.

After sliding clearance adjustments along adjacent legs, the PIC median recovered to 2.500. The lower tenth improved from 1.130 to 1.160 on PIC and 1.107 to 1.112 on Sonde relative to the initial geometry controls. The power samples moved the other way. StickHub fell from 1.058 to 1.023 and OnAir from 1.347 to 1.326. The gate stays open.

The three whole boards and two partial power rows at 342c96889 had identical inputs, saved file hashes and result hashes to e19c22634. No new KiCad violations or changed existing tracks. The combined run passed 75 focused tests with five ignored, the workspace check and all 11 source checks. The classifier still misses 134 development labels. These checks do not grade the holdout or replace the stage measurements.

### Thor timeout

With the same project digest 591ece2f81 and the 900 s limit, fdc4fb32e produced no result within the 60 s grace period. At 1398de87e the runner requested Finish at the deadline. It returned four connections in 902.672 s. KiCad counted 28 still open and no added errors. No existing copper changed. The older 10/32 result remains out of reach on this run.

An extra check of retained copper before a late retry at 599ffbd32 yielded the same file hash 42fd15c7263b in 903.567 s. Excluded that experiment. See `cap-release/thor.jsonl`, `thor-finish.jsonl` and `thor-retain.jsonl`. All three runs count as timeouts.

### Checked results before the deadline

At e51180bb0 the router compares the duration of the previous pass with the time left. If another pass is unlikely to fit, it rejects the offending connections and checks the remaining copper again. Unbounded jobs still retry. The comparison depends on machine load.

On the same Thor project and arguments as 1398de87e, the optimized Windows run finished in 771.292 s under the 900 s limit. KiCad found 21 open connections out of 32, down from 28, and the same three pre-existing courtyard overlaps. No new DRC codes or errors, changes to existing copper or false completion claims. The saved file hash starts with c32261f97855. This is one run. See `studio/route/cap-release/thor-budget.jsonl` and `studio/pc-thor-budget.log`.

The matching source tree 1c4c2a5ca052 passed 26 focused tests with two ignored, the workspace check and eleven source checks. See `studio/pc-pass-budget.log`. S1c meets its connection and design-rule criteria across the recorded builds. The speed targets and full stage gates remain separate.

### Scope for 0.2.0

On 13 December the owner prioritized finishing the release over further speed tuning. Keep the original measurements and thresholds for comparison. Defer speed optimization and quiet speed comparisons on S3a, S3b, S3c and X1. G12 still needs substantiated public figures. No claim of Stage A or B sign-off. Keep checks for loss of copper, rule regressions, incorrect completion, false hard constraints, inconsistent reruns and broken Undo. Keep the remaining routing limitations visible in the release notes and guide.
