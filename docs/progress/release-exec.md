# Release 0.2.0: execution log

## 2026-12-14 · Package creation and manufacturing setup

The [implementation and evidence](agent-parts-1214.md) cover checked project registration, package pin mapping, preset and impedance setup, class preservation and context accounting. This is local work on `v02`. The paid pilots remain closed.

## 2026-12-14 · Library, setup and routing follow-up

The [paired record](paired-1214.md#follow-up-after-the-four-pairs) distinguishes Windows MCP evidence from paid model results. Local changes remain in the shared `v02` checkout. No paid run, publication or Mac installation in this pass.

## 2026-12-14 · Agent workflow integration

[Integration and evidence](agent-workflows-1214.md) covers the local v02 changes. The Windows CLI passed 105 workflow checks, 36 installed-guide checks, 31 replays and the locked workspace check. The record lists remaining app, recovery and review evidence. The installed Mac bundle predates these changes. Keep the earlier pilot sealed. No paid comparison or publication.

## 2026-12-14 · Agent workflow design

[The proposed work](../plans/2026-12-14-agent-workflows.md) combines Fable 5.2 and Gemini 4 Neon findings with a new analysis of the old eight pairs. Start retrieval, edit safety, verification and routing baselines together. No product code or pilot inputs changed in this planning step. No paid run started.

## 2026-12-14 · Agent guide and paired pilot

See the [operator instructions and hashes](paired-1214.md). Sonnet 5.5 High workers changed rule aliases, error ordering, router reports, mixed plans, standalone legacy saves, fabrication grading and key handling. The orchestrator integrated those changes, corrected stock library lookup on Windows, fixed property and query lookup, revised the guide and built the matched runner. The [checks](release-checks.md) apply to this local Windows CLI and harness. No paid session, GitHub push or publication. Wait for paid approval. The attached app and public release still require the platform and safety checks in the [shipping plan](../plans/2026-12-14-ship.md).

## 2026-12-14 · Local Mac candidate

Work remains local on `v02` over `12f238116`. See the [current test record](release-checks.md) and [six release requirements](../plans/2026-12-14-ship.md). Five Sonnet 5.5 High workers contributed agent changes. Neon traced the launch exception. The recovery worker failed Claude authentication, so the orchestrator implemented recovery directly. The owner approved Cargo for the Mac build and replacement of the old app. The previous installation is preserved at `~/kelvin-build/release-exec/studio/mac-ship-1213/previous-install`.

Next, check the legacy tools and attached approval path against the refused-save and restart cases. Run the affected KiCad comparisons, Windows crash diagnostics and platform gates on one identified candidate. Test clean and upgrade installations and collect real-user results. Preserve the stopped benchmark and use separate, matched guided and unguided trials only after approval. Leave speed and agent claims unchanged until measured.

## 2026-12-13 22:39 UTC · Local Mac build and agent findings

The [agent workflow report](../plans/2026-12-13-agent-workflows.md) supersedes the earlier explanation of skill availability. All 16 design sessions listed the Kelvin skill, none invoked it. Neon and Opus 5.5 High reviewed independently. No product source change or paid benchmark. Keep the comparison and speed runs stopped.

On the MacBook at `12f238116`, Blaze failed in zune-jpeg. The owner approved Cargo for this build. Installed `~/Applications/Kelvin 0.2.0.app` separately. Local package checks passed after remapping the fixture path and stripping debug paths. No public archive or notarization. The 17 offline replays passed. Inspected nine images and repeated the board capture after removing build artifacts. Interactive checks still open.

Private evidence in `~/kelvin-build/release-exec/studio/mac-12f238116` includes build-local.log, app-rebuild.log, package-check.log, replay.log, probe.py, probe.log, reopen2.log, checks/ and the PNGs. See also `~/kelvin-build/release-exec/inbox/{neon,opus}-agent-review-1213.md`. On copies only, an unchecked save after a rejected U1 move reopened with 404 quick DRC errors. A PIC edit changed exported R1 while preflight reported zero mismatches. Address both before unattended use. Preserve complete evidence in offline tests.

[Kelvin 0.2.0 Release Execution Orchestration](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/7251b570-c231-4f37-b982-72f0ccc27bd5) started on the MacBook on 2026-12-09 at 22:48.

## 2026-12-13 22:09 UTC · Campaign stopped and transcripts reviewed

The owner stopped the campaign at 21:57 UTC. Keep paid jobs and speed checks stopped. There were 31 scored jobs, three interrupted sessions and one separate pilot. The [offline review](agent-efficiency-2026-12-13.md) covers all 30 retained streams and five summaries. The private call index is in `~/kelvin-build/release-exec/studio/trace-review/trace-ledger.md`. Keep it out of Git.

Eight design pairs cost $7.6697 for Kelvin and $5.4043 for KiCad with the skill. Two nested projects explain the difference in matched passes. Both passed when regraded from copies at their actual roots. Keep the original grades. Neither StickHub timeout has a KiCad counterpart. The sample cannot support a public comparison.

## 2026-12-13 21:41 UTC · Earlier scope of 24 per side

The owner chose the shorter option. Count the first 16 design runs (eight tasks twice), the first four routing runs and the first four reviews per side. No other paid jobs. The original pilot remains outside the comparison. This sample cannot meet the public comparison threshold. Do not compare wall times because some jobs overlapped on the PC.

Use main/kelvin for the 16 designs and four routes, vreview for the four Kelvin reviews, and kdesign, kreview and kroute for KiCad. The original runner stops before the fifth routing job by design. Reserved paths prevent further launches. The paired 48-run plan was only prepared and must stay idle. The KiCad side runs on seat-app2 through kicad24.sh. The revised idle-speed.sh starts the four Kelvin reviews, waits for kicad24.finished and runs the separate speed checks. Verify the records before using them. Keep private work directories and scores outside Git.

## 2026-12-13 21:05 UTC · Reduced comparison supersedes the full campaign

The owner chose 48 Kelvin and 48 KiCad runs, with the completed pilot separate. No further arms, extra families or frozen jobs. Each side gets eight designs, eight routing jobs and eight reviews, twice each. The older KiCad 10.0.8 comparison used a different task set and Claude Code version. No saved seed matched.

The private Windows folder is D:/kelvin/bench-runs/sonnet-b59a32e3c. Keep the main lock intact. Only its first 48 slots count. The four reserved arm paths deliberately stop the original suite before another paid arm starts. Exclude those setup messages. The paired lock uses the exact 48 corresponding kicad-skill entries from the original plan. Its dry run passed. The checkout snapshot d275ddac7 has the b59a32e3c tree. Read the original grades and report copies checked under diagnostics/nested separately.

The existing after-campaign.zsh process waits for seat-router. On the expected stop, it runs idle-speed.sh on seat-app1. That file now runs kicad48-live.sh first, followed by quiet-b59.sh. Check the logs before starting anything. Never relaunch live-suite.sh or frozen-live.sh.

## 2026-12-13 20:26 UTC · Benchmark checks

- G10. One design saved the requested files and fab folder in a single project subfolder. The pinned grader expects them at the root and marked the run incomplete. Grading a private copy from the project folder passed with zero DRC errors, unconnected items or ERC errors. Preserve the strict score. Check this case across arms with nested-designs.sh and report it separately. No additional model call is needed.
- G12. The Windows readme-claims check found no remaining tool-count or speed discrepancies against the November data. It exited 1 on the pending Windows release archive measurement. Package sizes and checksums still require the final builds.

## 2026-12-13 20:24 UTC · GitHub main and the Sonnet 5.5 campaign

- GitHub main advanced from eb522931a to b59a32e3c by fast-forward. The owner approved one Sonnet 5.5 campaign. No release was published.
- G10. The route pilot passed in 32.7 seconds with 9 Kelvin calls, no shell calls and no tool errors. The private Windows run under D:/kelvin/bench-runs/sonnet-b59a32e3c has 336 main slots, 12 additional jobs and 12 paired jobs with the earlier binary. All three release jobs passed their dry runs. Use the existing locks and check each transcript before resuming an incomplete job. Keep the original grades intact.
- G12. The Windows optimized build took 6 min 46 s. The server returned open, do, render and search by default and 679 tools with `--full-tools`. The November scoreboard has 106 whole jobs and 32 phase timings. Two export rows lacked comparable times. The median whole-job ratio was 0.132912, equivalent to 7.52×. The site built with the corrected historical numbers.
- The local scripts and logs are in ~/kelvin-build/release-exec/studio. The sequence is live-suite.sh, frozen-live.sh, then idle-speed.sh on seat-app1. after-campaign.zsh waits for the campaign seat and copies the speed scoreboards to result-b59a32e3c. The speed run checks for competing processes without rebooting the PC. L2 still needs a clean-machine run.

## 2026-12-13 20:09 UTC · Windows crash investigation and KiCad differences

- L3 G7 passed on 91bda2770. All 1,279 captures completed on the RTX 4070 Ti. The two earlier access violations and timeout did not recur in 1,076 additional completed launches. No crash fix is claimed. Keep the [test conditions and limits](release-checks.md#scene-comparison-on-13-december) with the result.
- L3 G4 remains open. All 18 saved fills matched on the independent retest. Of the selected problem reports, 14 board checks and 12 schematic checks still differed. The [electrical comparisons](release-checks.md#independent-electrical-reports) separate track reporting, solder mask pairs, outline errors and bus membership warnings.
- For a recurrence, use `~/kelvin-build/release-exec/studio/native-replay.sh` through pc-sh on seat-app1 with the pinned executable. The debugger control is in capture-control.1PK2B3. The separate diagnostic executable lives under seat-app2 scratch in crash-watch.OYXeH3. Use serial-replay.sh there. Keep dumps private. Rebuild before any other app2 gate.
- L3 G13 still covers 23 of 23 required limits. No change to the 150 merged packages, 12 partial router packages, L2, L3 or conditional A9b. The paid run awaits approval.

## 2026-12-13 18:42 UTC · Independent projects and scene checks

- L3 G4, 0f9bef2d2. Fixed the missing setup block case, UTF-8 placement columns, OreSat parity and links, Zynq and Stima plots. Both workspace checks passed. The reruns matched 301 available design rule reports, 269 placement files, 147 schematic PDFs and 433 available schematic SVGs. The PDF corpus predates the last Stima change. All eight Stima checks passed on that change. The full 1,221-case independent suite on cf00b6fa2 reported 9,104 matches and 122 differences. See the [remaining differences and controls](release-checks.md#independent-projects-on-13-december).
- L3 G7, f51d87504. The comparison now opens the specified fixtures and tests declared aliases. One timeout and two Windows access violations interrupted three of 1,279 captures. All nine targeted repeats passed. The rebuilt theme check passed. The unfiltered run remains open. See [scene evidence](release-checks.md#scene-comparison-on-13-december). No crash handler was added.
- The ledger still has 150 verified packages, 12 partial router packages, L2, L3 and conditional A9b. No paid campaign has run. Preserve the working README and progress changes.

## 2026-12-13 18:12 UTC · Board and schematic exports

- L3 G4. 24f1694e6 fixed text-box caches and italic outlines. 54c87a91c fixed the KiTherm PDF, Neotron-Pico draw order and ESP32-PoE URL positions. 2a9dc7ca6 restored visibility for older board bookmarks. All 30 board PDFs and 11 export controls matched. The earlier load-time change matched all 433 available corpus SVGs. See the [evidence and remaining differences](release-checks.md#independent-projects-on-13-december).
- G4 and G7 continue on earlier snapshots. Zynq image order and OreSat link width still differ on the new build. The release notes disclose the partial regional DRC comparison under KNOWN-36. No paid benchmark has started.

## 2026-12-13 17:35 UTC · Footprints, text cutouts and mask export

- L3 G4. 184a453f6 fixed the missed J1 warning. 25fd2c399 fixed the rotated Sofle RGB cutout. Retests matched ten USB jobs and both RGB comparisons. All 301 available DRC reports and all 6,769 zones matched on the combined run. 3a952291c fixed the mask artwork. All six affected jobs matched, with zero boundary distance in the separate font check.
- G7. Source and alias checks passed on the staged changes. The full Windows comparison started at 17:25 UTC. The independent projects are running from the earlier binaries. Check [the gate log](release-checks.md) for focused retests and remaining discrepancies. No paid campaign.

## 2026-12-13 17:18 UTC · Board checks and zone fills

- L3 G4. e139e34b5 restored two unassigned copper violations. e6193c6c0 restored the inverter refill. The combined run matched all 301 available reports and 6,769 zones. The [gate log](release-checks.md) separates KiCad variability from remaining mismatches.
- G7. With the specified projects all 1,279 renders finished. Five image comparisons failed. Running the cancellation and duplicate scene controls on app1. The independent project sweep continues on app2. No paid run.

## 2026-12-13 16:55 UTC · File compatibility and setup views

- L3 G4. f51d2dfeb restored the far pad to connectivity searches. 81ca9dda9 matched the zone box to KiCad. All 28 boundary checks and three original span checks passed. 4287e78b6 converted verified legacy checksums. All 39 KiTherm comparisons on the affected boards matched. The original project-order report was wrong about the cause. The input already contains the key at line 121. See [release checks](release-checks.md).
- L3 G8. 28452e69d opens the demo in the first-run scenes and shows the agent proposal in one dialog. Inspected 46 pictures and the corrected views. Keyboard and human checks remain open.
- L3 G13. Clarified shared sheet, repository and large selection limits. All 23 required phrases passed studio/notes-limits.py.
- In progress. Full scene comparison on app1, real projects on app2, corpus retests on eng and the unassigned copper regression on router. The independent MHz inverter fill mismatch remains open. The old-text slots match 12 main suite jobs in the dry rehearsal. Build fbc72a129 before the campaign. No paid run.

## 2026-12-13 16:27 UTC · Release checks resumed

- G2. fbd9892de covers the real PIC explanations for three disabled actions and the 1 mm pad probe. The optimized dense test passed with 611 of 622 connections. 236b61f87 repaints pad label halos after zoom and edit. Five rebuild tests, 86 ordinary renderer tests and the workspace check passed. Inspected studio/zoom/board.png and route-drag-footprint.png. C2 and the highlighted Net-(D1-K) appeared in the drag view. Seat-eng passed all 33 release renderer cases serially. It is saving the G8 pictures.
- G4. The generated run found three differences without a Kelvin crash or timeout. The span probe isolated a false open connection on a very large track. Seat-router is testing a fix to the bounding box in span-fix.psJUDL. Seat-app2 is comparing 1,221 real cases in D:/kelvin/weird-work/g4-1213.KFiqwF. See [the evidence](release-checks.md).
- G6. Windows and Linux rehearsal packages passed their scripted checks. Both predate the renderer fix. The MacBook is below the 30 GB threshold. No publication.
- G7. The two project-dependent filters passed, as did all nine source checks on seat-app1. The full sweep started at 16:16:48. Source changes to the scene runner are pending its verdict.
- G10. Rehearsed the counts only. Keep A9b conditional and wait for approval after integration.

## 2026-12-13 14:55 UTC · Windows retests

G3 passed after the release-only suite. The optimized Jetson tests passed five of six, including the ratsnest and VRML checks. Frame blocking still exceeds the target. The 40 dense router cases were deterministic and added no violations, with a timeout on seed 3 in debug. See [the gate record](release-checks.md).

- Seat-router has the optimized dense rerun and pad anchor test. Seat-eng is isolating nine render cases after exit 2173. The first failure reproduced at six times the initial zoom. Seat-app1 checks the three disabled buttons on a real project. Seat-app2 is packaging Windows.
- G7 failed because the raw invocation uses no project even when scene-contract.tsv requires one. Reuse the scene runner for project copies, simulator setup, seed data and explicit aliases. Preserve the project-free baseline and strict comparison for other pairs. The rerun uses `studio/g7-contract.sh`.
- After the tests, finish the unusual-input comparison, package checks and release notes. Leave A9b conditional and wait for owner approval before any live agent benchmark.

## 2026-12-13 14:45 UTC · Release checks

Integration commits ec2d8f9b6, 84b913185 and 16c573cbb fix search truncation, restore release test coverage, connect printer selection, repair dialog focus and correct the Windows fabrication comparisons. The four affected suites passed separately. See [release checks](release-checks.md) for the remaining failures. No paid run or publication.

- G2. Check `pc-jetson-perf.log` for the optimized live edits and five timed tests. The full release run continues on seat-router. The real-board drag, cached image and keyboard retests passed.
- G4. All 90 GenCAD comparisons and the affected 22 drill cases passed. The remaining generated and real unusual-input suites use `studio/weird1213.sh`.
- G5. The parity tables now have only six hardware exceptions. Verify the revised entries with parity-without-oracle.
- G6. The Linux build and two snapshots passed with the documented simulator exception. The Windows build uses `pc-windows-g6.log`. The MacBook has less than 1 GB free. The minimum for seat-mac is 30 GB.
- G7. See `pc-scene-g7.log` on seat-eng. G12 still needs measured archives and an idle machine. Preserve the working README.

## 2026-12-13 14:24 UTC · Release tests and file comparisons

Windows release checks on 97f7f88f0 found seven ordinary test failures. The affected engine, app, AX and plugin suites now pass separately. The retests and outstanding release-only cases are in [release checks](release-checks.md). Do not call G2 green yet. Use the per-seat working directories printed at the top of each log under `~/kelvin-build/release-exec/studio`.

- The board image integration test passed with the current dock widths on snapshot 214b0f1ee. The focus, drag and displayed ratsnest checks use the same snapshot.
- G4 board and schematic saves passed. The known project ordering difference remains. DRC matched the 301 available reports. Six KiCad reports were unavailable. ERC has one known difference. Windows GenCAD outputs use CRLF. The comparator now recognizes that header and limits the existing exception to the devices section.
- G12 counted 4 default and 679 full tools. Corrected the release notes. Preserve the owner's working README and progress changes. The November speed results and December rehearsal archive sizes cannot establish release claims.
- The release-only suite, corpus and scene checks are still running. Keep the paid campaign on hold until the code is integrated and the owner approves usage. No upload or publication.

## 2026-12-13 13:52 UTC · Release candidate checks

150 of 165 packages have passed their package checks. Twelve more have router code integrated with limits recorded in [router integration](router-integration.md). L2, L3 and conditional A9b remain. Cards 01 to 13 and the retained launch fixes are integrated. The owner prioritized release checks over more speed tuning. No threshold changed. No paid run has started.

- S1c at e51180bb0 returned 11/32 on Thor after the control timed out with 4/32. KiCad found no new errors. The 21 remaining connections are reported open. The matching workspace and 11 source checks passed, with 26 focused tests passing and two ignored.
- S3b first verified copper came within 352 ms on the recorded PIC and StickHub runs. These were shared Windows trials.
- R0d documents preview, return-path and repair limits. Stage A and B sign-off is outstanding. Use [release checks](release-checks.md) for the release verdict.

## 2026-12-13 13:30 UTC · Router integration

Local release code through 342c96889. The package count stays at 149 verified, 13 partial router packages, L2, L3 and conditional A9b. No paid campaign. Consult [the router record](router-integration.md) and [release gates](release-checks.md). Raw logs live under ~/kelvin-build/release-exec/studio.

- S1c reached 6/9 twice on Byte0. Jetson 6/8 and the wider DDR4 group 7/22 had no new KiCad violations or existing edits. Thor remains below its earlier result.
- S2a now requests the last verified result at the deadline. Thor returned 4/32 after previously returning nothing. KiCad found no added violations. The discarded 599ffbd32 trial saved identical copper. Keep the 900 s limit and investigate the retry loop before calling this a pass.
- S4a corrected 54 of 188 development mismatches without introducing new ones. The independent review remains open. S4b still needs better evidence for the default mixed board. S9a and S9b improved whole-board geometry and retain open quality targets.
- pc-pin-merge.log on the final code has 75 passes and five ignored. The workspace check and all 11 source checks passed. All five board pairs in route/pin-boards reproduced their result and saved file hashes. No full release verdict.

## 2026-12-13 12:14 UTC · Router verification

v02 remains at dcec758de. The candidate through e19c22634 is on experiment/router-pins-1213. Byte0 reached 6/9 once on 0b2090de9. The second run and the Jetson controls are in pc-cap-release.log and pc-jetson-control.log. See pc-unread.log for S4a and pc-margin-boards.log for the S9a and S9b follow-up. The 13 router records remain partial.

## 2026-12-13 11:45 UTC · Verification in progress

Local v02 is dcec758de. The branch experiment/router-pins-1213 holds the length, analog and courtyard candidates. See the S1c, S4b, S9a and L3 records. Windows logs under release-exec/studio/ are pc-cap-release.log, pc-guard-boards.log, pc-court-boards.log and pc-rule-trial.log. The rule cache is a separate experiment. Preserve the measurement controls. Keep 149 verified until the targets pass. No paid benchmark or release signoff.

## 2026-12-13 11:32 UTC · Repairs and bus detection

149 of 165 verified. Thirteen router packages are partial. L2, L3 and the conditional A9b decision remain. On b1ad67e0d the combined run passed 32 tests with five ignored. The workspace check and all eleven source checks passed. See [board results and limits](router-integration.md). The separate length experiment at 6c27bf63d reached 6/9 on VME Byte0 once. Verify a clean production port before counting that. The first analog spacing proposals still fail on the final approach to the pad. No paid run.

## 2026-12-13 11:06 UTC · Module pin evidence

149/165 verified. The new S4a evidence fixed 28 missed CM5 pair ends. Development accuracy still fails. The power ordering and first repair-turn proposals failed actual board comparisons. Keep them out. See [router evidence](router-integration.md). Continue with the separate bus, silk, length and analog candidates. No paid run.

## 2026-12-13 10:54 UTC · Power junctions

149/165 verified. All 13 partial router packages are in v02. L2, L3 and conditional A9b remain separate. Cards 01 to 13 and the retained launch fixes are integrated. The single paid benchmark still needs explicit approval after integration.

0add0706f removed both power sample retraces without losing a connection. The 1.8 V rail width test is separate. See [router evidence](router-integration.md) for the clean repeats and three experiments kept out of the release. Opus 5.5 Medium with Fast off now handles implementation. Work continues through the local release-exec inbox. Keep the PC seats for verification only.

## 2026-12-13 10:34 UTC · PIC closes all 86 connections

149/165 verified. The 13 partial router packages still have open targets. L2, L3 and conditional A9b are separate. All retained additional work through cards 20 and 21 is integrated. Card 22 uses L2 and L3.

[Router evidence](router-integration.md) covers 621ab787c. Two repeats each closed Pic 86/86 and Sonde 48/48 with identical files, no new KiCad violations and no existing edits. This fixes recovery. Measure prevention separately. Keep the original 95% retention rule visible. Sonde's 2 mm move needs at least 15 edits against a budget of ten and currently takes 68. No threshold was lowered.

The next tests cover bus member inference, preferred power widths, diagonal junctions and VME Byte0. The first bus candidate fixed 171 classification errors and introduced 29 on development boards. Keep it out. The reverse retry still reaches only 5/9 versus 4/9 by default. No production switch. Work in kelvin-wt/base, with VME experiments in kelvin-wt/bench-base. Logs and scripts are under ~/kelvin-build/release-exec/studio.

## 2026-12-13 10:09 UTC · Router code in v02

149/165 original packages meet their package checks. The branch also includes the current code of 13 partial router packages. See [router integration](router-integration.md) for the saved-board hashes, corrections and open targets. The engine and app tree tested at 374e8c606 is unchanged by the CLI fixture and backup check at c1913c871. The latter passed the workspace check and seven source checks. The remaining three packages are L2, L3 and conditional A9b. No release sign-off.

Next work includes the single PIC ground cut, VME Byte0, the large Sonde move, power and intent accuracy. Keep alternative routes and placement strategies behind their experiment boundaries. Preserve the owner checklist, quiet tests and the single paid campaign decision. Do not publish.

## 2026-12-13 09:48 UTC · Router integration

The original count remains 145/165 on v02. The router candidate in kelvin-wt/base is 374e8c606. See [the joined checks](router-integration.md). Corrected an unclassified plane detour and power cleanup widening a relaxed route. Both tests failed on 7dea4cb04 and passed on 422983c4a with 112 passes overall. The subsequent repair changes passed all nine repair tests and eight KiCad comparisons. All four moves now connect. The Sonde 2 mm move still changes too much copper.

Windows runs under ~/kelvin-build/release-exec/studio/ include pc-router-integrated.log for contract, intent and source checks, pc-router-whole-final.log for the final workspace and repeat runs and pc-dfm-boards.log for a separate manufacturing experiment. The candidate needs the remaining checks before integration. No release approval or paid campaign.

## 2026-12-13 09:14 UTC · Offline startup measurement

145/165 original packages merged. Card 21 instrumentation 76eb97ad0 joins the daily workflow fixes in c167465ca. It separates the board frame, a single pick and a reversible edit. The first pad appeared as an alternate pick twice. Ten fault injections were refused. All eleven scans and the all-target check passed on the combined code. See build-21.md. No timing claim, desktop result or paid benchmark.

Next in kelvin-wt/base are the router determinism checks, fresh-window comparison and local repair and power results. Retain the L2 owner checks, L3 and the conditional A9b campaign separately. No launch decision yet.

## 2026-12-13 09:08 UTC · Daily workflows

145/165 original packages merged. Card 20 exposed three layout bugs. Change 38a495b5c keeps rule results and both plugin consent actions in view. Change 7942a8a36 keeps the requested version control panel visible at 960 pixels. All three tests failed on the old behavior. Windows passed the two focused groups of 53 and 29 tests, eight final checks and the workspace check. I inspected the repaired screens. See build-20.md for the exact scope and receipts. L2 and L3 remain open.

Card 21 identified an alternate pick at the first pad. Validate the distinction in the launch records before merging. The c41dd483b router candidate has reproduced 48/48 on Sonde. The 2 mm repair and stage sign-off are separate and still open.

## 2026-12-13 08:55 UTC · Recovery, retries and agent approval

145/165 original packages merged. Follow-up cards 01 through 13 and the launch safety changes from 14 and 15 are on v02. See build-14.md and build-15.md. Windows passed all eleven source checks and the all-target workspace check on the code of ab3d57621. The changed-checkpoint mutation accepted an invalid retry and the restored guard refused it.

The first card 20 run passed all 40 automated steps, including 52 named tests and 28 scene captures. Visual inspection caught an off-screen Trust and run button, clearance details below the summary and both history scenes missing their Git seed. Fix and rerender before accepting the workflow evidence. The card 21 probe produced a board picture but refused the first measurement. Keep the router branch separate until the safety and determinism checks pass. No paid jobs ran.

## 2026-12-13 08:23 UTC · Independent cards 01 to 13

145/165 original packages merged. The additional 13 cards are in c142074fd on top of 5016ae3c2. See build-1212.md for each verdict. The combined Windows batch passed 221 focused tests, then 9 reruns after removing test output, nine source checks and the all-target workspace check. Card 08 uses the owner's 5.220 ms no-op allowance. No idle measurement ran during this shared build. The original goal remains below 5 ms.

Continue with the safety portions of 14 and 15 in bench-base, workflows and offline checks from 20 and 21, and L2/L3 under 22. Hold the other follow-up features for 0.2.1. Router experiments stay in base until verified against the original gates. The paid benchmark still requires permission.

## 2026-12-13 07:56 UTC · Via chooser

145/165 merged. W4B follow-up 747f5c678 hides the placement hint while selecting a net. The scene contract failed against the old app and passed on the new one. Both app tests and seven scans passed. See done/W4B.md. A Windows perf build is measuring the first displayed copper under the Rune runtime. The Card 08 idle check stopped before timing because another seat opened.

## 2026-12-13 07:51 UTC · Scene failures and field speed

145/165 merged. U0a follow-up 2ca095606 rejects late renderer failures and stale output. Windows reproduced three false passes, rejected them after the change, then passed the genuine pair, three scene tests and six scans. Five separate repetitions per scene passed for Preferences and draw-via-nets. See done/U0a.md. The original Windows faults remain unexplained.

Candidate b524dd43b in kelvin-wt/base includes the detour and field changes. Before combining, ae789042e passed 40 checks, nine ignored and six clean scans. On the same frozen inputs, 2576fd207 vs 618a7a19b retained all fields checked, file hashes and copper. VME Byte0 took 224.550 vs 739.376 s and held 4/9. StickHub took 235.690 vs 391.023 s and held 103/128. Both had zero new KiCad errors or overclaims. Shared timing only. See studio/route/{vme,stick}-{resolver,optimized}.jsonl. No stage approval.

## 2026-12-13 07:37 UTC · Controlled comparisons

145/165 merged. R1-S2a follow-up b0ac483d7 rejects mismatched hashes in the comparison report and labels older input records. Windows passed 14 tests and six scans. The report excluded the fresh VME import, retained both frozen runs and preserved the original baseline self-comparison. RoyalBlue had four differing hidden field UUIDs. Treat its two measurements separately.

Keep the remaining router work off v02. 618a7a19b corrected stale clearance and retained identical VME Byte0 copper, four of nine, no new DRC or overclaims. The optimized shared run slowed from 137.158 to 739.376 s. StickHub retained 103/128 and took 391.023 s. Experimental branch experiment/per-query-1213 at 2576fd207 adds reuse within one fixed via query and a rule-area name index. Both mutations of the index failed as intended. The restored filters passed 17 tests, two ignored. Await frozen comparisons in studio/route/pc-optimized-field.log. R-2 owns seat-router and its separate plane controls.

Card 08 on 87a310f38 failed idle p95 at 5.220 ms for a no-op. U1 passed at 5.694 ms. Trial 247a779fd on t3/integrate-independent-cards passed eight sandbox, 13 CLI and eight MCP cases plus 14 exact reply comparisons. Recheck idle p95 using studio/card08-script-idle.sh. Keep the cards separate.

## 2026-12-13 07:10 UTC · Clearance and hierarchical nets

145 of 165 merged. The local candidate in kelvin-wt/base now includes b73ebcc47. Preserve experiment/field-geometry-1213 at 30fbaf178 for an isolated comparison. The measured VME input is still the 54bcee63… project, with the experimental reverse retry off.

S3a. 618a7a19b fixes a stale 0.4 mm clearance at a position requiring 0.9 mm. Windows reproduced the bug, then passed both query orders and 27 focused tests. e3c46c9fa reuses endpoint polygons during one search. All 12,136 hit tests matched. 30fbaf178 computes polygon crossings per row. Two deliberate changes failed, then all 400 cases agreed with the direct calculation. See studio/pc-resolver-{red,green}.log, pc-pad-probe.log and pc-stamp-shape.log. Whole-board parity and speed still open.

S4a. Local power on a child sheet was treated as a signal. 2da4d6cc8 fixes the child and keeps the identically named root net separate. The regression failed without the change. All 21 focused tests and six checks passed. This does not close the frozen intent gate.

## 2026-12-13 06:50 UTC · Repair consistency and first verified copper

145/165 merged. Candidate 44e466a84 in kelvin-wt/base stays separate. No new stage approval. Retain the PC control binaries and keep app2 idle for card 08 once the other seats clear.

S10b. 34fbe713e invalidates pours after removing tracks. Previously Pic could accept a 2 mm move in memory and refuse it after refill. The old code failed the comparison. The fix passed 15 focused tests and six source checks. Pic and Sonde retained 95.74% and 95.26% on the 0.5 mm moves, with identical hashes and zero new DRC, acute junctions, protected edits or overclaims. Both 2 mm moves remain blocked. See studio/route/repair-refill.jsonl.

S3b and S11b. 96221bb9f checks the first connection before waiting for a group. The original failed the Stop test. The first trial double-counted an island on a single connection. Restored after correcting that case, 40 focused tests passed. Shared Windows debug first verified copper fell from 374 to 79 ms on ECC83, 624 to 200 on Sonde and 2,964 to 450 on Pic. Rendered frame and quiet timing remain open.

S1c. Experiment 879a15f1d preserved 4/9 without the retry and reached 5/9 with DQ6 in 158.421 s on the frozen input. No added DRC, existing edits or overclaims. Keep this off the candidate. Diagnostics on experiment/measure-1213, see studio/route/sixth.sh.

## 2026-12-13 06:17 UTC · Original Byte0 input and Pic junction

145/165 merged. No new router stage sign-off. The following results are on the integration candidate through 4904fa338. Preserve this head if the later bridge trial fails. Follow-up cards remain on t3/integrate-independent-cards. Keep seat-app2 warm for the card 08 idle run after R-2 hands back.

S1c. A fresh import changed 32 hidden field UUIDs, so the initial four-connection run did not qualify as a comparison. On e00e73835 the optimized Windows rerun used the frozen 54bcee63… project with identical inputs and arguments to 311c9f63b. DQ5 now closes. Byte0 reached 4/9 in 137.158 s on a shared PC with five remaining opens, no new KiCad errors, no existing copper changes and no overclaim. See studio/route/vme-pinned.jsonl. The 6/9 and 10 s targets remain open.

S10b. e7ef15960 fixes the 45° Pic power junction even without manufacturing cleanup. The regression failed without the change. All six repair tests and six scans then passed. The 0.5 mm Pic and Sonde results have zero acute junctions on affected nets. Both 2 mm moves refused, one ground zone cut on Pic and three failures on Sonde. See studio/pc-via-raw.log and studio/route/repair-ends.jsonl. The trial in kelvin-wt/bench-base on experiment/measure-1213 is for measurements only. Never merge its timing probes or the environment switch.

## 2026-12-13 05:59 UTC · Repair and ledger evidence

145 of 165 merged. Work below is in the local routing candidate at kelvin-wt/base, separate from v02. Keep release sign-off open. The follow-up cards remain separate.

S10b on e00e73835. Disabling the straight approach reproduced 12 edits in 211 on the 0.5 mm Sonde move. Restored, 10 edits, 95.26% retained. Exact Undo passed for both Sonde and Pic. Two optimized runs per board gave identical results with zero new KiCad errors, open nets, overclaims or protected edits. Pic retains 95.74% but adds one acute corner on VCC_PIC. Both 2 mm moves remain open. Trial 290985936 preserves the R-2 plane preparation error path. Evidence in studio/pc-repair-{contract,anchor}.log and studio/route/repair-anchor.jsonl under ~/kelvin-build/release-exec.

S1c and S10c. The old two-segment tuning case failed six of six. Stable track order in 60d3667ca passed six of six, plus 34 focused tests and two release tests covering Pic and 54 DRC windows. Keep the VME rerun separate from these results. S2a correction 2ee49b9ee has orchestrator approval under R1-gate step 6. The value 0.667 rejected six of nine Byte0 connections in the Windows regression. The exact fraction passed. Stage B still requires all nine. All 11 ledger and gate tests passed and six scans were clear. This does not make the measured board green.

## 2026-12-13 05:36 UTC · Integrated routing checks

145 of 165 merged. U0a filter guard 4a2fcbfc4 and W3A dock cap 5eb2694df are on v02. No router stage approval. The owner, paid campaign and final release checks stay open. Keep follow-up cards 01 to 13 separate. Card 08 needs quiet timing. Do not run the paid campaign without the owner's approval.

The combined candidate is in kelvin-wt/base. 8c90cbde1 includes the short labels, read-only fixtures and editor checks. The combined workspace check and twelve scans passed on bb1d61907, with 26 app passes and six ignored. Inspected all nine panels. On bb980a6cc intent and repair passed 24 with one ignored. See the six inspected setup views in studio/proofs-editor/dock-short-3eeacba44/setup. Both small views now show the panel and the four larger views are unchanged. Real preview latency still misses.

Windows optimized 311c9f63b, shared machine. See ~/kelvin-build/release-exec/studio/route/vme-current.run.jsonl and vme-current.check.log. VME byte zero closed 3/9, including DQ3 and DQ4. The DDR row named ddr4_24 covers 22 nets and closed 6/22. Both fell short. No new KiCad errors, changed existing copper, overclaims or timeouts. The separate native OnAir Stop kept the board in 186.144 ms. This does not establish the MCP latency. The three-board quiet MCP run uses candidate 762ea9f50 and logs to studio/pc-contract-perf.log. Hold other PC seats until that run exits.

R-2 through cc60ba7d9. Cut counts fell from 69 to 34 on StickHub and stayed at two on Sonde. Both miss 95%. No new DRC or thermal errors. R-1 through db57baa97 reconnected two Sonde gaps in two identical 0.5 mm moves. Four removals plus nine additions leave 93.84% by the package rule. The two 2 mm moves still refuse. The follow-up at 267f5568a in base combines e90835352 with the verified fill cache. Test it with the pending tuning-order and length-report regressions in studio/routing-join.sh after MCP timing. Do not count the proposed tuning fix until it reproduces the real 29.4286 mm miss.

## 2026-12-13 05:29 UTC · Scene check correction

U0a follow-up on v02. The scene runner accepted an empty matrix selection. It now rejects missing and unmatched filters. Four negative cases and a six-image control passed on Windows. The control revealed that the expanded routing panel disappeared at 960 × 600. The W3A follow-up now caps expansion to leave 240 points of canvas. The old limit reproduced zero panel height. All 26 restored tests passed. Both small renders regained the controls. The four larger renders matched byte for byte. Still 145 of 165 merged. No routing stage signed off.

## 2026-12-13 04:51 UTC · Routing integration

145 of 165 release packages have merged records on v02. The separate candidate in kelvin-wt/base is at 248c9f8d5 with R-1 through 5f1901666 and R-2 through 7d053cb88. No stage sign-off. Keep both the release branch and the 13 follow-up cards separate from these experiments.

The combined engine run passed 256 tests and failed the run ID comparison. It created two boards with distinct IDs. On a single saved board both paths now match. Changing the background revision broke the ID comparison. Restoring it passed 35 tests with one ignored. See ~/kelvin-build/release-exec/studio/pc-id-proof.log. The original combined check passed 19 harness tests, four CLI checks and the offline guard. One source file exceeded 1,000 lines. The argument table now lives with its parser. Repeat the size scan.

S11a lost a dry route between two scripts. The candidate preserves it on a successful script with no board edits. The real MCP results in studio/contract/debug.jsonl cover Pic, VME and One-Air-Max. All failure counts and reply sizes passed. Stop took 284.064 ms against 200 ms. The harness launched a debug CLI even from an optimized benchmark. Root is fixing profile and load recording. No timing clearance. S11b passed 22 app tests in isolation with five ignored. Integration retained the shared progress row, added the checkpoint label, preserved net display names and kept the existing theme. Rerun the app checks and inspect the combined renders.

7d053cb88 traced the two Jetson In5.Cu differences to stripping. Neither route changed any of the 3,225 retained vias. These are controls without KiCad verification. The earlier 466 changes still need reconciliation. R-1 is working on the refused Sonde repair.

The experimental pitch cache at adc80552b matched VME Byte0 result and file hashes, 1/9 complete, zero new KiCad errors. Stamping took 14.155 s against 13.670 s. The StickHub comparison uses the same pinned input as the control. The lattice patch in inbox is a separate experiment. No clearance to replace the grid or share tiles between nets.

## 2026-12-13 04:29 UTC · VME length measurement

The router candidate through e253007ec includes the R-2 spacing check through 93369bb5d. The job keeps the strict apply path from R-1. See studio/pc-stale-proof.log for both stale fill mutations, 11 restored tests and the workspace check. The new combined run is in studio/pc-join-hv.log. The branch v02 remains at 145 merged packages.

174e625d9. Reconstructed the recorded path on each net using the actual stripped PCB, project and rules verified by SHA-256, with nominal 80 µm width and 600 µm vias. Before the fix both paths skipped their entire inner run. A separate bent path with a dead end also failed. The net-only graph now excludes foreign fills. DQ3 measured 26.617326 mm with all 21 inner pieces. DQ4 measured 19.440154 mm. The first replay expected six inner pieces and got five. The follow-up identified the exact omission from x=163.269139 to 163.274238 mm, inside the radius of the via at the first point. Eight tests passed with two ignored. See studio/pc-dq-replay.log and studio/pc-dq-inner.log. Neither path meets the 29.5 mm minimum. A fresh VME route, Stop, whole-project refill and KiCad checks are still needed.

## 2026-12-13 04:18 UTC · Router measurements and holds

145 of 165 on v02. The detached base at cf3228c2b includes R-2 through 508eb6ece and R-1 through 028449d12. The integrated job retains force_rebuild and applies the requested clearance rules and preset. Six repair checks are red. R-1 is trying a narrower repair. The Jetson 466 changed items remain a blocker. A refill-only control found the same count including two possible saved via changes, but the original routed UUID evidence is missing. See int/R-2 4478608ca.

Thor retained 10 of 32 connections with no new KiCad errors before timing out. The synthetic spacing case and six eligible holdout roles still miss. Holdouts have no engineering sign-off. The optimized shared Windows area probe passed 200 comparisons. One-Air-Max 10 mm p95 was 124.607 ms. Quiet speed proof is still outstanding. See done/R1-S3c.md.

Isolated trace 0c66883ff on the saved VME input measured 25.419 and 18.004 mm of new track for DQ3 and DQ4. The rule selected 2.298 and 2.099 mm. The trace used no KiCad oracle. Keep it off v02. Evidence is in ~/kelvin-build/release-exec/studio/route/dq34. The pitch experiment at adc80552b is separate. The seat-app1 stale-fill proof runs the new test with refill disabled and with in-memory rules ignored before restoration.

## 2026-12-13 04:00 UTC · Router gate

The Windows reproduction caught six ways a failed run could change the stored targets. All six now fail both commands without changing the target copy. A clean control still records improvements. All 19 router harness tests and 11 scans passed. No ledger target loosened. See done/R1-gate.md. The 145 merged records still exclude outstanding routing work.

## 2026-12-13 03:57 UTC · Combined router tests

145 of 165 on v02 at ac20ca6fb. Keep the router work in base through fad90a7f7 separate until the remaining checks pass. R-1 is measuring repairs and implementing S11b. R-2 is working on the spacing failure. Consult their inbox records before taking a seat.

The combined Windows engine run passed 250 tests with 24 ignored. A separate window test matched all 200 full-board comparisons. Fifty additional OnAir checks took 468.05 ms at p95 including setup. The 100 ms goal remains open. This was a debug build with two other seats active. The window command refused to overwrite existing evidence. The harness passed 18 tests. See studio/pc-window-live.log and studio/pc-window-proof.log.

Both diagnostic tests passed on Windows snapshot 9493d28c5. All 14 open connections on three boards had explanations and the synthetic width fix worked. See studio/pc-partial-check.log. Workspace check passed and the offline guard recorded zero attempts. Keep the isolated stamp and length experiments out of the release.

## 2026-12-13 03:39 UTC · Router integration held

145 of 165 merged on v02 at ac20ca6fb. The combined router candidate is in the detached base checkout. It includes int/R-1 through 39b7dc96c and int/R-2 through f909eb658. Preserve the newer work on both branches. Read ~/kelvin-build/release-exec/inbox with its show script. Builders use Astra 6.3 Low at standard speed.

The first combined Windows suite passed 244 engine tests and failed three, with 24 ignored. All 15 harness tests and four AX tests passed. See ~/kelvin-build/release-exec/studio/join-red.log for the layer widths, zone preparation and retry phases. The first scans caught a 1,001-line file and three tests printing measurements. The next workspace check and all 11 source checks passed. The later changes to local DRC, progress phases and measurement collection still need their own proof.

Commit 83e853b76 keeps the endpoint radius and pad identities in the tile key. Omitting the radius produced −300,000 nm against a fresh 60,000 nm. Skipping preparation reported an extra ground connection. Both mutations failed on seat-app1, then all five focused tests passed on the restored tree. The zone test checks a saved board after refill. See studio/pc-cache-repro.log and PC scratch cache-repro-5bf447f75.

On seat-app2, the VME Byte0 control and exact-stamp variant used the same input and produced the same copper and board bytes, one of nine complete and no new KiCad errors. This paired diagnostic does not close stage A or B. See studio/route/pc-parity.log. Do not take shared-seat times as release evidence.

## 2026-12-13 03:14 UTC · Release evidence

145 of 165 merged. L3 is still open. The draft used the December 8 rehearsal hashes and the Windows size check missed the wording in the notes. The package checks now distinguish MB and MiB, require the archive byte counts and compare the notes, checksum list and actual files. Windows now reports the extracted file bytes. Three mutations failed, all three restored tests passed and the archive fixture rejected size, content and checksum-list changes. See done/L3.md and pc-archive-fixed.log.

G12 still fails on the committed README and pending release figures. Its existing scoreboard is from November 30. The server lists 4 tools by default and 676 with the full option. Leave the working README and progress files intact. Use the final release measurements when they exist.

Router measurements are in progress. The earlier rebuild environment switch had no reader. Do not count vme.rebuild as an independent forced rebuild. See int/R-2 at 132d4bb35. The stamp regression failed with 13 hits instead of 9 and passed on restoration alongside the arc test. Compare 8697a6f0a and 22ec7d70c on the same input before adopting the change. Keep test runs on a shared PC separate from speed sign-off.

## 2026-12-13 03:04 UTC · Editors and project tools

145 of 165 packages merged. U-3 batches 2 and 3 cover 16 editor packages. T-C batches 11 and 12 cover project creation, schematic and board edits, and interaction presets. The launch checks, agent campaign and 17 routing packages remain open.

Integration combined 9c1d0a2d7 and bdb841694. After the checked command API changed to accept a batch, three callers still sent a single edit. Commit 81f77a69d fixed all three. The combined workspace check and app, CLI and xtask builds passed on seat-app1 at e13097e92, tree 74a1bb806. Two dialogs still build their own frames. The theme check detected the old allowance of three and 4a6e6af32 tightened it.

The app run had 1,198 passes, one failure and 92 ignored. Moving the palette tests to a new file dropped the setup for “Turn AI on”. Commit 75f6fc8cb restores that test setup from v02. The app still hides the action while AI is on. The focused Windows rerun at 2fa42e791 passed six palette and AI tests, including the failing case, with one ignored. Theme and test-bar checks were clean.

The project manager used to report Saved for an edited jobset and could drop it on quit. Commit f7b4646b8 keeps edits in the owning tab. Breaking the rail check and changing the project save condition each failed its regression at workspace/tests.rs lines 907 and 942. Both passed after restoration. I checked the project templates, reset choices, preset palette, net list, derived symbol, layer setup at both sizes and scales, Gerber undo, power flag menu, Agents, first-run report and demo receipt. The receipt formats a fixed 380 ms as 0.38 s. This is a display fixture, not a speed measurement. All 45 packaged file digests matched after opening the demo.

The earlier Windows heap failure and the access violation on the 2560 × 1440 light Preferences scene have no confirmed cause. Keep them open through the release checks.

Intel UHD 770, DX12. Before 05278514e two identical Studio captures differed at 6,707 pixels, including 37 black pixels. The resolved colors agreed. The depth readback differed at 148,552 pixels. Passing coverage to the fragment stage kept the same adapter, shadows and ambient occlusion. Eight production pairs of 3d-capture-progress now give one SHA-256, c96b64e526ebc05f21ce30cb945fe23b4e40621f3af921b7b9c6090a8f883209. The board crop matches the diagnostic coverage shader exactly. I inspected progress, selection, movement and AA off. The last two are declared Studio aliases. Model tests passed 41 with two ignored. This headless result leaves the L2 live Studio check open.

Evidence is under ~/kelvin-build/release-exec/studio in pc-editor2.log, pc-editor-budget.log, records/editor-e13097e92, proofs-editor and variants-7a2b1e59d.

Together the runs rendered 41 scenes including repeats and performed 35 repeat probes, with zero skips or failures. I inspected the four 3D capture states and six jobset views. The unchanged jobset says Saved. Plot edits and the replacement prompt show Edited in the title and rail. Both offline logs report zero attempts.

## 2026-12-13 02:40 UTC · Controls, language, themes and first run

125 of 165 packages merged. U-2 batches 2 and 3 and O-L batch 4 add 16. L3 tooling is present. Its release run and L2 owner checks remain open.

The Windows workspace run on 43bf3a980 completed 37 targets with 4,565 passing, three failing and 275 ignored. Only the app binary failed. Its pitch test entered mils in a field labelled mm. Its Tab test compared the editor wrapper with the cell. The corrected tests passed with the existing production code. A malformed jobset produced advice about file permissions. Worse, creating an empty jobset could remove the existing file on a failed write or empty the file under a dirty editor. All three jobset cases failed on 687f931b3. The fix distinguishes malformed data from read failures, checks for unsaved edits and commits the replacement after the write succeeds.

On 22a1bf8e9 the replacement app run passed 1,168, failed zero and ignored 92. Together with the unchanged target results this gives 4,570 passes and 275 ignored across runs. The separate atomic file check passed 2, including an extra Windows probe that confirmed Save follows a link and New replaces the link. Source checks required lowering the jobset file budget from six to five. The corrected scanner passed. No network attempts. Logs under `~/kelvin-build/release-exec/studio/records`.

Code `aecc00e50`, PC snapshot `43bf3a980`, tree `e015dbc26a4dbfc409528f093803047fe538ed56`. The production build and source checks ran on `ea6858760` with two subsequent test-only corrections. The wording and theme checks passed after fixing four raw errors and switching the receipt to the shared formatter. No extra exceptions. The test bar and error-handling scans passed on the corrected tests. All three deliberate demo failures reached their intended assertions. All six restored tests passed. I inspected the first-run, Welcome, Preferences and run history pictures, including 18 ordinary frames and four with the packaged demos. The installed examples kept all 45 hashes. Proof under `~/kelvin-build/release-exec/studio/records` and screenshots under `studio/proofs-ol`.

Keep the Intel 3D issue open. With identical inputs, the ordinary shader changed 6,707 pixels, 68 by over ten levels. Flat model colours and removal of shadows or normal variance left 68 large differences. Explicit fragment depth produced six matching pictures but changed 2,999 pixels by over ten levels compared with the clean original. No shader experiment or adapter change is in the release. The next experiment is `studio/gpu2.sh`. U-3 has 141 passing retests and a preserved Windows access violation on a wider Preferences view. T-C must keep the board, footprint and symbol grid indices distinct. No stage approval, signed package, paid campaign or owner result is implied by these changes.

Neon advised a conditional pair-only alternative in stage C. StickHub accepted five paths out of 13, with 105 of 128 connections retained overall and no new DRC errors. The cost stayed under 0.81% of elapsed time. Singles, bypass and stage sign-off remain on hold pending the remaining controls. Keep S7a outside 0.2.0.

Next integrate U-3 at 9c1d0a2d7 and t-c/batch at bdb841694. Refresh both dry merges first. The editor verification script is `studio/editor.sh`. The T-C receipt must keep both the shared formatter and the preset follow-up action.

The fixed release code is at 3ec2519ce. Source checks used the identical tree on 7a2b1e59d after restoring the diagnostic files. I inspected manager-jobset, drill, log, plot, pos and unsaved, then three diagnostic scenes for the new prompt, malformed file and replacement refusal in `studio/proofs-ol/{new,bad,dirty}`. The guard and error messages are visible. The rail still says Saved for the project while the jobset header says Unsaved changes. Protect jobset edits on project close and quit, and check the rail, before the release gate. The earlier Windows heap failure remains unexplained.

## 2026-12-13 02:33 UTC · App regressions

109 of 165 merged. The 16 pending U-2 and O-L packages are still in the detached base. The full PC run on 43bf3a980 finished 37 targets with 4,565 passes, three failures and 275 ignored. The pitch and Tab fixes passed with production code unchanged. The new file-loss, dirty-editor and parse-error regressions failed on 687f931b3. The combined fix is under test on app1 at 22a1bf8e9. Read `~/kelvin-build/release-exec/studio/pc-jobset-fix.log`. The frame-thread budget must drop to five for jobsets. Rebuild xtask with `studio/jobset-budget.sh` before accepting. Keep the earlier Windows heap failure and Intel 3D repeat issue open.

U-3 at 9c1d0a2d7 and T-C at bdb841694 are ready for a combined integration. Rehearse with `studio/dry-both.sh`, then refresh the merge trees directly before each real merge. The receipt must retain the preset action, canonical demo location and shared formatter. R-1 owns eng and R-2 owns router. R1-X1 has three identical StickHub outputs with five of 13 pair paths accepted, 105 of 128 connections kept and no new DRC errors. Neon supports investigating pairs in stage C after the release. No routing defaults change here.

## 2026-12-13 02:04 UTC · Combined verification

109 of 165 merged. Detached base `0869b0b0c` integrates 12 U-2 and four O-L packages plus L3 tooling. PC snapshot `676389ce5` has the same Git tree. Its diagnostic build succeeded. I opened the simulated import failure and the run comparison failure in regular, narrow and split views. Details hides the internal string and the import notice offers Retry. The wording check found two further raw errors. `cf90a56ef` addresses the setup report. O-L is fixing demo copy errors and the distinction between a real installed example, a link to one and a path with a parent component. Repeat the checks on the restored build before merging.

The root job on app1 logs to `~/kelvin-build/release-exec/studio/pc-ol.log`. Keep the two Intel 3D results separate pending the shader comparison. Verify the restored suite on the next corrected tree with the O-L filesystem cases. T-C has app1 after root for the hard-link and preset cases. Its dry merge must keep the fab preset and copy controls, existing keymap import, Gerber empty scene and both footprint wizard scenes. U-3 on app2 owns the wide Preferences crash and the via and layer pictures. Preserve the setting for vias only, with unchanged file and print output.

R-1 holds eng. Its S10a/c branch includes unverified R-2 changes. R-2 owns the router seat. All three Byte0 repeats accepted nine initial single paths and retained only one of nine with no added DRC. The board import regenerated 32 hidden field IDs. Reuse a frozen stripped input per scenario across repetitions, first repetition included. Keep raw input and output hashes, verify each scratch copy and report import variance separately. No change to the port, thresholds or prior results.

## 2026-12-13 01:29 UTC · Controls and router measurements

109 of 165 merged on `v02`. The detached base at `74dad63e5` carries U-2 batches 2 and 3 and the S5b measurement clarification. Keep the 12 additional U-2 packages out of the count until the combined checks pass. The integration removes the unused MONO_STRONG style. Restore it with the U-3 consumers in the simulator and probe. The PC run script is `~/kelvin-build/release-exec/studio/all.sh`. Run on seat-eng after R-1, then return the seat for the three router repairs. The first build is diagnostic. Use the restored build for verification.

U-3 at `0ec6e914d` has the same first-run and agent merge as base. Its Windows checks continue. For O-L, regenerate the dry merge in `release-exec/studio/ol` from the latest tips before applying any resolutions. Keep both the benchmark host and the scene list, one proposal card in the focused pane, the AI visibility checks, error details and toast lifetime. O-L then T-C share app1.

Router development and synthetic records at `b8898d50f` and `ba8e8312c` match in all 494 rows after excluding only latency. VME took 224.377 ms against 1,033.719 ms before indexing. This does not close the holdout. Sonde and PIC each have one GND zone and no supply plane. S5b must report the missing legs, with matched rail lengths separate from the unmeasurable two-plane ratio. No change to the release threshold.

## 2026-12-13 01:18 UTC · First run and agent checks

109 of 165 packages merged. O2a, A9d and A7d include the repeatable import and the corrected review screenshot. The app and CLI reruns plus the other completed binaries give 4,527 passes, zero failures and 275 ignored. This count combines completed targets and the targeted table retest without counting repetitions. Windows stopped the original app test process with heap corruption. The 32 tests nearest the crash passed twice on that executable. The complete app rerun finished with one obsolete test expectation. The table test now opens the Syntax Help pane after typing, dismisses it with Escape and commits the draft. A deliberate break failed before the restored test passed. No cause is established. Keep the crash open for the next full suite and release gate.

Next, integrate the verified U-2 and U-3 work. Root has seat-eng after R-1. O-L has app1, then T-C. U-3 has app2. R-2 has the router seat. All active workers use Astra 6.3 Low at standard speed. Use the shared inbox. Keep the 3D comparison open on Intel. Never count a GPU switch as a fix. The six net-scoped move and rotation measurements permit S10b implementation only.

## 2026-12-13 01:12 UTC · Windows integration hold

106 of 165 packages merged. The detached base at `d9c20b894` has O2a, A9d and A7d under test on seat-app1. Preserve this checkout. The shared inbox lives at `~/kelvin-build/release-exec/inbox`. For the latest messages run its `show root` command.

- Windows tree `edbfc1a8d` compiled with all targets. The import replay went from 4,910 changed pixels to zero, all eight sheet paths matched, and two ordinary imports still differed. All eight import scenes passed. A failed simulator exit with a complete output file was refused. All 20 real seeds and both attached jobs passed.
- The workspace run reached 3,392 passes, 183 ignored and one CLI assertion failure across completed binaries. The app process also stopped with Windows heap corruption before reporting its totals. All 32 tests around that failure passed twice on the same executable. The cause remains open. The network guard recorded zero attempts. Preserve the original logs in `~/kelvin-build/release-exec/o2a-1213/root-65821dd18`.
- Candidate `d9c20b894` updates the obsolete CLI assertion and describes save approvals. It settles the actual board comparison before the stale run screenshot. The first attempt captured the checking message instead of one board update. The frame scan counts the headless benchmark file read and the join after the worker has finished. Check `o2a-1213/retry.log` and `root-retry-ac94a0e12` for the new results.
- U-2 handed off `25eef41c2` with 240 matrix renders. The two failed 3D progress comparisons each differ at the same 6,707 pixels on Intel UHD 770. Evidence is in `release-exec/studio`. Keep `e334f1bcd` out of the release. It switches adapters. U-3 batch 2 at `5fb6232af` passed ten retests. U-3 is integrating the remaining editor screens on app2.
- Resume O-L for G6 and sample file safety after the app1 handoff. T-C follows with the overwrite, setup and editing checks. Eng goes to root after R-1. Sonde, pic and StickHub have six scoped movement and rotation baselines. These allow the S10b comparison only. X1 and stage sign-off remain open.
- Follow-up work on `t3/integrate-independent-cards` reached `87a310f38`. Twelve independent cards passed. Card 08 needs an idle timing run. Loaded no-op p95 was 5.295 ms against 5 ms. Keep the follow-up work separate from v02.

## 2026-12-13 00:23 UTC · Integration checks pending

106 of 165 packages merged on `v02`. The detached base checkout at `cacee8e5b` combines O2a, the import replay correction, A9d and A7d. Keep these out of the count until the combined checks pass. Run `~/kelvin-build/release-exec/o2a-1213/proof.sh` through pc-sh on base once the next reserved seat opens. Preserve its printed scratch path. Recheck the resulting import pair and the review cards by eye. The script needs Windows, the standalone simulator, the stock reference projects and the private KiCad settings.

The standalone simulator produced byte-identical 601-row sweeps on exit 0 and exit 7. The candidate now checks the exit before reading the file. It also shares the same brief between the app and offline benchmark host. The Mac source checks passed except for the prebuilt theme scanner using the old U1d grid budget. Its computed table matches the source. Run the rebuilt scanner as part of the Windows checks.

O-L has the demo labels and package checks. T-C has the next board proofs. U-2 hands app2 to U-3. BATCH hands eng to R-1 for S10a and S10c. Resume U-3 and R-1 on their handoffs. Root takes the first free seat after these turns or after O-L on app1. Keep the router accuracy gate open. On VME DDR4_24 the private run at `f402e19b8` had zero new DRC errors and zero newly completed connections out of 22. The net-scoped nudge and rotation baseline belongs before S10b.

Separate follow-up cards 01 to 13 passed 14 of 14 focused replays on the candidate against 14 failures on the baseline. Other verification is still running. Empty, throwing and invalid previews still create files on both trees. Carry these cases into card 14 after the release. No paid campaign ran.

## 2026-12-13 00:14 UTC · Dialog integration

106 of 165 packages merged. U1d covers 11 flows. All 129 final images and 37 scripted trees had at most one named dialog. The previous gate read a nested tree shape that the app no longer emits. It now counts labelled dialogs in the flat element list, including inert ones. I reviewed the 43 main screenshots, the small schematic table and the dark simulator. The grid scanner on the Mac uses an older compiled budget. Its computed table matches the tighter checked-in budget byte for byte. The Windows batch passed the current scan.

The separate import completion replay still needs proof on top of U1d. The original pair differed by 4,910 pixels. Test the scene-only ID change at `54b9a86bd` in the workspace run. S4 accuracy, X1, the stage B measurements and live checks remain open.

## 2026-12-13 00:12 UTC · R-1 batches 4 and 5

105 of 165 packages merged. R0c landed with the split focus and menu fixes. The affected scenes were rendered again after correcting escaped names and the shove message. See done/R0c.md. R0d has baseline evidence and still needs the release measurements.

## 2026-12-13 · 00:02 UTC · Release gate corrections and pending R0c proof

104 of 165 packages merged. R0c remains in the base checkout. All 13 autoroute scenes rendered and passed their probes. The review showed `/VPP{slash}MCLR` on screen. The staged fix decodes labels and search text while keeping the raw names for commands. It also explains when a run allowed shoving instead of claiming tracks moved. Rerender the affected scenes on seat-eng after A-1, then pass the seat to BATCH. R-1 has started R1-S10a using `4406ec001` on its own branch.

The Linux release script used to accept a crash with the expected simulator warning, an unconfirmed missing simulator, unresolved libraries, glibc newer than 2.35 and failed symbol inspection. It now rejects all five. All ten shell controls passed, including the documented Linux simulator exception. See `~/kelvin-build/release-exec/linux-proof/`. This is script evidence. G6 still needs actual packages. G2 accounts for six additional ignored SQL Server tests from two macro expansions, reconciling 272 ignored tests on Windows.

The workspace suite at `9252ab8a6` finished with 4,505 passed, one failure and 272 ignored. On all three board views, the split menu offered “Swap the two sides of the split” and the palette expected “Swap Sides”. The focused rerun on the corrected candidate passed. The fixed G2 inventory matches the Windows log for this tree by exact Rust test name, 222 of 222 including multiplicity. This checks discovery. G2 still has to execute those tests.

The PC ran the combined R0c and W7 sources at snapshot `7dcad70a3`, tree `af4998b98`. Removing the hidden-dock guard let Enter start routing from a hidden panel. The new split regression caught that change. Restored runs passed 55 app and 266 engine tests with 5 and 21 ignored. Evidence is under `~/kelvin-build/release-exec/r0c-split/`. R0d covers baseline measurements only. Keep its release table open until stage B.

R-2 batch 5 stays on hold. On the saved DDR4_24 case, 54 identical copper items measured 31.500013 mm with stripped zone fills and 35.672490 mm with the routed fills. KiCad measured 35.6725 mm against a 32 mm maximum. With regenerated fills the same test rejected the illegal route. Check the affected oracle rows before sign-off. Neon supplied guidance in `inbox/neon-router.md`. Count pair acceptance only after both conductors land. Compare the isolated stamp change at `6c1d269cd` with the existing geometry and result hashes before retaining it. No X1 decision yet.

The initial intent gate failed on the unreviewed holdout labels at `f402e19b8`. The router identified 108 of 298 labelled pair conductors and 29 of 44 labelled bus signals with 130 bus predictions. Three false RF locks on kit_dev need correction. Keep the original results and thresholds. A hardware engineer still needs to check the labels.

T-C corrected the custom-rule overwrite and duplicate stackup replies in `a1b747fd8`. Reintroducing each defect failed its tests. All 17 engine checks passed with the fixes. Complete the C4 and C5 evidence before group integration. See `inbox/R0c-TC/` for the three merge conflicts, including the duplicate of W7's keymap/import.rs under hotkeys.rs.

The new build order has 13 independent implementations or measurement probes at `int/independent-1212` (`5bc1d5074`). They remain outside v02. The batch branch `t3/integrate-independent-cards` owns fixes, replay, route observations and measured parity. Use the BATCH inbox and the build-1212 alias on seat-eng after A-1. The 13 card records are in docs/progress/build-01.md through build-13.md on that branch. Keep cards 14 through 26 in their documented order after 0.2.0. No paid campaign, publish or external push.

U-3 has combined the ten remaining editor packages locally at `5c2b51eb5`. Resume its pending implementation after U-2 releases seat-app2. U-2 has a parsed reference for the autoroute card and stage scenes in `inbox/R0c-U2/`. O-L has `inbox/O2b-release-intro.patch` for macOS and Windows. The script probe against its registry at `d434d0833` went from two missing intro scenes to zero. O-L applied it at `f767befe8`. Check the integrated package.

## 2026-12-12 · 23:32 UTC release-test discovery and G4

At `f54a433ae`, L3 G2 requires the release runner, G4 requires both model comparisons, and G10 uses the one owner-approved campaign. The original G2 grep matched 282 lines on `270597329`, including fixture strings. Anchoring to Rust attributes gives 267, including 220 reserved for release. On W7 there are 266, including 222 reserved for release. Track interactive outcomes separately.

The original release runner silently skipped 13 tests behind Rust path attributes. The saved command arguments listed 209 names. With the fix they cover all 222 declarations, including 3D models, drawings, routing, impedance and worker failures. A regression using the real design test module failed before the fix and passed afterwards. All six runner tests passed in isolation and test-bar reported zero problems. A controlled empty workspace and a failing subprocess that printed a passing summary both returned success before the fix and failure afterwards. The inventory check substituted a command recorder. The 222 release tests themselves remain for G2. Evidence is under `~/kelvin-build/release-exec/g2-1212-proof/`.

The W7 workspace suite on seat-eng is running at `9252ab8a6`, PC snapshot `4f2d7e5c5` with the same tree. It reported a menu parity failure. The next integration candidate in the base checkout combines W7 with R0c at `40fbabe8f`. Verify split dock visibility, whole-board routing with no selection and palette parity before landing. R0d at `6f53d2dae` has baseline proof. Stage B still owes the release figures.

## 2026-12-12 · 23:22 UTC W batch 7 and recovery

104 of 165 packages merged. The W7 merge triggers the next full workspace suite. W5B and W5C have PC evidence. L2 still needs live Mac shortcut delivery and a quit and reopen with the divider at 0.3.

T3 confirmed ten interrupted jobs. All ten resumed in the original sessions after setting Astra 6.3 Low and the default service tier again. Readback after launch matched on all ten. Use Low with Fast off on every restart. Check the shared inbox for handoffs. U4l has since finished its implementation.

T-C has T4a at `7efce8fc7` and the integration patch `inbox/T4a-shell.patch` for the relocated Agents type and file sizes. Keep O-L's First run and both sets of actions. U-3 has U4k2, U4n and U4l. Verify optional rule dimensions, Panelizer's project boundary and Preferences after integration. U-2 has U2i including 42 labels missed by the old check. R-2 has started X1 counters and S5a experiments. X1 has no approval.

The handoff correction at `eb522931a` distinguishes syntax reprinting from model saves. The previous syntax result cannot stand in for board and schematic model comparisons. The orchestrator is checking L3 coverage.

## 2026-12-12 · 21:50 UTC C2 held for two corrections

T-C batch 10 at `816be54e0` passed 5 app, 8 engine and 2 policy tests on the PC. All 10 pic_programmer files roundtripped unchanged. The empty board produced no files. A copy with an outline exported 12 files with no errors or warnings. I reviewed all seven pictures in `~/Honey/kelvin-wt/int-T-C/target/tc-b10-42c83b56e/`. Both selectors and Create fit at 960 and 1440. Board Setup showed 0.1 mm track and clearance. The copper-to-edge warning wraps its unit to a separate line.

T-C has two items in the inbox before merging. Apply and setup copy should return only the requested list when they set a stackup. The palette reads the first response and the current assertion reads the last. Setup copy should preserve custom target rules even if a caller sets `replace_rules`. Only the rules generated during creation may be replaced. The next accepted batch still triggers the workspace suite.

U-3 has U4m at `5539cb7fa`. Its diff passed whitespace checks. The old BOM test expects a trailing newline and a plain error. The new dialog keeps the explanation and raw details separately. In `~/kelvin-build/release-exec/inbox/`, `U4m-bom-with-U3c.patch` matches U3c and `U4m-bom.patch` matches the older test. Each applied and reversed cleanly in scratch and both files parsed. U-3 owns the failing and restored test, the combined build and 40 scene comparisons. U4n may pass the chosen folder to Panelizer through its manifest and script within the existing project boundary.

R-1 and R-2 have a merge reference under `inbox/R0c-S4a/` for `588a09a8d` and `54b361f45`. Both Rust files parsed at 982 and 169 lines. Check intent, plane preparation, partial Keep and Undo on the integrated tree. No router result or batch is accepted on that evidence alone.

Mac space rose to 1.4 GiB after APFS shared another 8,453 identical files in already merged trees. All seven checkouts remained clean. Keep builds and large proof files on the PC.

## 2026-12-12 · 21:43 UTC rule editor and presets

U-3 received U4k1 at `59d94f661`. Its diff passed the whitespace check. Combining it with U1d at `7cec15bab` touched two conflicting sections in `setup/mod.rs`. The orchestrator sent U-3 a parsed reference at `~/kelvin-build/release-exec/inbox/setup-U1d-U4k1.rs`. Preserve the single field prompt, inline import, syntax pane, search and full-window fallback. The reference needs type checking and visual proof in the combined batch.

The two new Astra 6.3 High assignments are [Kelvin U4k2 · rule editor and syntax help](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab5052c34-d196-4700-aed6-e4656068abc6) on `t3/u4k2-rule-editor` and [Kelvin T4a · KiCad and Kelvin interaction presets](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A0c327772-a199-4052-8e1e-fa94b8de60db) on `t3/work-like-kicad-t4a`. U-3 handles the former. T-C integrates the latter after O2a. O-L has O3c and O3d in progress. R-2 has S4b and S3c in progress. U-2 owns the remaining U2i sweep after combining the shared controls.

## 2026-12-12 · 21:41 UTC editor assignments

U4c2 and U4c3 finished their lane work. The two slots went to [Kelvin U4n · plugins, console and remote libraries](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab864fcd1-9947-48b9-adc2-7df419d14a26) on `t3/implement-u4n-plugins-console-remote` and [Kelvin U4l · Preferences pages](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A42938d94-56a3-46bb-adfd-87bec139ab4e) on `t3/u4l-preferences`. Both run on Astra 6.3 High. O-L owns the First run settings. U4k2 follows U4k1.

U-3 received U4g at `a7070a46b`. The diff passed whitespace checks. At integration, keep both Gerber restoration checks and replace the identical-image rule with a check for the restored file count. Single-layer Undo highlights the row. Clear-all Undo shows the count for three seconds. U-3 has the integration notes in the shared inbox.

Mac storage remains tight. The orchestrator removed 83 old replay and budget test copies from the idle build seat and shared identical file blocks in 16 clean, merged S worktrees using APFS. All 16 stayed clean. Keep builds and large evidence on the PC.

## 2026-12-12 · 21:37 UTC A-1 batch 6 held

A9d at `4e6fc4a8f` passed eight focused Windows tests in 442.07 s, including 20 ngspice seeds. All five families ran in dry mode. The app arm still writes `kelvin mcp <project>` to its server configuration. Its test expects that standalone server. A9d and A7a require the app's attached session. The app already starts its listener headlessly when `KELVIN_ATTACH_PORT` is set in `shell/mod.rs::setup`. A-1 resumed in place to connect both app job kinds and prove the transport on isolated fixtures. A9b remains conditional. No paid run started.

U-3 received U4c2 at `461c73ed4` and U4c3 at `d262c4e87`. Both diffs passed whitespace checks. The records cover 26 and 31 scene anchors respectively. The combined tests and screenshots still belong to U-3.

## 2026-12-12 · 21:30 UTC simulator handoff

U-3 received U4i at `38ce68a1e` through the inbox. Whitespace checks passed and the lane parsed 14 Rust files. U-3 still needs to integrate U2d, verify both ngspice tests and their deliberate failures, run the app regressions and inspect the 20 scenes. Mac and Linux library loading remains unverified.

The open slot went to [Kelvin U4m · import, export, print and jobs](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A11085f04-5ce5-4ae9-a7e6-2ded1789e0d5) on `t3/u4m-import-export-outputs`, Astra 6.3 High. U-3 owns integration. U4l and U4n are unassigned. U4k2 follows U4k1.

## 2026-12-12 · 21:24 UTC recovery and shared inbox

T3 restarted all thirteen failed Astra 6.3 High assignments in their original sessions and checkouts. The ten group leads and U4c2, U4c3 and U4i resumed their own work. Before the outage, U4h finished at `2a981695e` and C4 and C5 finished at `27e3e2f65`. U-3 and T-C have those handoffs for verification. Neither batch has landed. The two open slots went to [Kelvin U4k1 · board and schematic setup](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A0c3b875e-e7b5-465d-8266-ae90cd7b97a4) on `t3/kelvin-0-2-u4k1-setup-dialogs` and [Kelvin U4g · Gerber viewer](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A3d522d1b-7c5f-4c57-a4e2-e53348759976) on `t3/u4g-gerber-viewer`. U-3 integrates both.

Routine coordination now uses `~/kelvin-build/release-exec/inbox/` on the MacBook. Run `./show root` there for the orchestrator's inbox or `./show` for the complete log. At each handoff, read the relevant entries and record the disposition with `./post root GROUP landed 'package and SHA'` or `./post root GROUP answer 'decision'`. Each sender appends to its own TSV. The other message kinds are `note`, `need`, `ready` and `blocked`. Reserve direct messages for urgent blockers. T3 delivers completion and failure notices automatically. A separate test with 15 concurrent writers retained all 45 messages and routed recipients and broadcasts correctly.

The scorer has the label freeze in its branch. R-2 has the raw exclusions in `~/kelvin-build/release-exec/intent/label-work/{thor,vme}-explicit.txt`. The 293 and 330 names match the label author's lists in order. The two film checks still refer to the old scene on v02. Apply `~/kelvin-build/release-exec/O2b-intro.patch` with O2b. With the patch, `python3 ~/kelvin-build/release-exec/check-package-scenes.py 64aab5da0 --intro` went from two errors to zero. No package build ran.

## 2026-12-12 · Editor lanes and release screenshots

All four new assignments run on Astra 6.3 High. U-3 owns the combined build and screenshots. The remaining ten implementation leads and C4 continue on the same model.

| Assignment | Branch |
| --- | --- |
| [Kelvin U4c2 · routing and tuning controls](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ae964e5e3-6683-4741-a034-14d8984b892a) | `t3/u4c2-board-routing-tuning` |
| [Kelvin U4c3 · board inspector and selection](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A9c4511bb-0baf-4a55-80f3-aa1c9724075a) | `t3/u4c3-board-inspector-selection` |
| [Kelvin U4h · 3D viewer](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab6fb3422-0e41-4e57-bb10-1a57ca0c737e) | `t3/kelvin-u4h-viewer-3d` |
| [Kelvin U4i · simulator controls and plots](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab0c9e282-a0e8-41ed-b338-872dbc0b07c2) | `t3/kelvin-u4i-simulator` |

O-L has O2b at `66b4f0188`. U-2 has U2f at `f1ce6bbee` and U3c, U3d and U3b at `5bf2becb1`. The integration leads own the tests, deliberate breaks and pictures. These handoffs do not count as merges.

The orchestrator inspected the 20 O2a screenshots from `774d411f0` in `~/Honey/kelvin-wt/int-O-L/target/ol-proof/batch3`. The report shows the failed key import and separate library repairs. The old-format disclosure runs into the scroll edge. O-L has the footer issue, six obsolete toast calls and size conflicts to fix on the current branch. The board demos and open receipt depend on O2b.

The three release scripts now send the demo root to the app and request `first-run-1`, retaining the existing PNG names. The setup checks in `~/kelvin-build/release-exec/check-package-scenes.py` found seven errors against `774d411f0` before the fixes and zero after. All three scripts pass bash syntax checks. Packaging has not run. O2a retires `intro`. When O2b registers `first-run-intro`, update the macOS and Windows film checks and run the script with `--intro` against the integrated head.

## 2026-12-12 · Router evidence and UI handoffs

U5 handed off code at `9b4b6cb7a` and a record at `801d40d68` to U-2. The current tests, mutations, 18 scene pairs and 240 matrix images still need verification. T-C needs O2a on `v02` for T4a. Notify R-1 when R1-S4a lands for R1-S10a.

The U5 slot went to [Kelvin · independent router fixture labels](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A34d0ce61-941a-4771-bb70-45d766b499f8) on `t3/router-intent-label-fixtures`, Astra 6.3 High. The 109 source files for the twelve boards match the Windows references after LF normalization. See `~/kelvin-build/release-exec/intent/` for the hashes. The author and R-2 have the same schema. The label author used the orchestrator's seed-1 samples in `~/kelvin-build/release-exec/intent/`. R-2 has the frozen fixtures at `a504c6461` for the scorer. All 18 TOMLs passed source and structure checks. They contain 1,449 records and 234 reciprocal pairs. The Thor sample covers 445 of 883 nets and VME covers 481 of 1,333. Under R1-S4a decision 2, use `reviewed_by = "unreviewed"`, run the gate and leave percentages out of the release notes.

The six synthetic fixtures at `e1d2672aa` cover all 47 net names. The spec counts unconnected nets in its inventory despite its heading. Excluding them leaves 883 nets on Thor and 1,333 on VME. Of Thor's 391 project assignments, 293 match board nets. The 98 missing names are in `~/kelvin-build/release-exec/intent/thor-unmatched.json`. Both agents know the difference. Score only actual labelled nets and the documented sample.

R-2 reproduced a 24,513 ms delay after Stop on `onair.cancel2000`, with 11 connections kept and no new DRC findings. R-2 owns the checkpoint fix. The orchestrator decides R1-X1 from the measured first-try acceptance and placement cost. Use the package's 90% and 25% thresholds.

Mac free space fell to 11,897 MiB. The orchestrator cleared the idle Kelvin build caches under the Mac seat lock and kept the CLI and xtask binaries. The seat target fell to 461 MiB. The release builds on the four shared PC seats. The next Mac build would be cold.

## 2026-12-12 · R-2 batch 5 held

R1-S1c and R1-S3a remain on `int/R-2` at `09c1a90ac`. [Router gate rule 2](../plans/2026-12-09-release/R1-gate.md#what-blocks-a-merge) blocks a merge when KiCad finds a new violation against the stripped board. Each VME row added one length error. Thor timed out with one new dangling-via warning. Mixer still adds the same two thermal errors as the prior run. All eight rows had zero overclaims. The original JSON and checksums are in `~/kelvin-build/release-exec/rows-39f0a8939/`.

R-2 is correcting the violations and checking keepouts, minimum sizes and cache invalidation. Byte0 reached 2 of 9 connections against a target of 6. Jetson has no result yet. The StickHub cache hit rate rose from 19% to 52%. Stamping fell from 244 s to 201 s against a 3 s target on a busy PC. Only a quiet run can decide the speed gate. The next accepted batch still triggers the workspace suite.

## 2026-12-12 · Astra 6.3 High takes over

The owner switched all release subagents to GPT-6.3 Astra High. This supersedes the staffing in the earlier briefs for now. The ten Sonnet leads and seven Ember workers stopped. T3 accepted 15 distinct implementation tasks on `codex`, all with `gpt-6.3-astra` and `reasoningEffort=high`. The orchestrator assigns all work directly. Resume from these assignments and each group's `docs/progress/release-<group>.md`. Keep the build and proof rules in `EXECUTION.md`.

| Assignment | Branch | Work at handoff |
| --- | --- | --- |
| [Kelvin R-2 · autorouter core and stage gates](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A0661a2a5-117c-47ce-98b3-70567cb10aac) | `int/R-2` | R1-S1c and R1-S3a, then the remaining router core |
| [Kelvin R-1 · autoroute panel, results and repair](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A076b063d-5b76-4761-98ed-cc7fd88d1624) | `int/R-1` | R0c and R0d, then repair, diagnostics and agent commands |
| [Kelvin W · split view, keys and project memory](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A15c8c770-0454-411e-ab5b-eb5e627fe950) | `t3/W5B → int/W` | W5B and W5C |
| [Kelvin T-C · board setup and KiCad controls](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ad75528e7-1125-48fd-aa1f-ca9006189ded) | `t-c/batch → int/T-C` | C2 and T4a, then integrate C4 and C5 |
| [Kelvin U-1 · dialog workflow and focus](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ae0ba1051-47af-4942-80f4-ab0a994fa6ef) | `t3/U1d → int/U-1` | U1d |
| [Kelvin U-2 · shared controls and motion](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A9e0f787e-f2fd-4bd8-915f-449dc3ee8962) | `int/U-2` | Finish batch 2 and integrate U2f, U5 and U3 |
| [Kelvin U-3 · editor screens and canvas](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A6ff1c134-bc30-4cb4-95eb-f2924606bcd9) | `u3-batch2 → int/U-3` | Finish batch 2 and the remaining editor screens |
| [Kelvin O-L · first run and launch checks](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Accc12bc0-326a-45af-b40e-f85a55fab48d) | `int/O-L` | O2a, remaining first-run work and L3 |
| [Kelvin A-1 · offline benchmark families](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A5617ab9d-5c97-4a49-b824-a91d4b0bc103) | `int/A-1` | A9d offline checks |
| [Kelvin A-3 · in-app agent runs and undo](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A314cb228-52e3-4771-99ff-e316e87f5f28) | `t3/a7d → int/A-3` | A7d |
| [Kelvin O2b · first minute on a real board](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A8d51f2f7-4f6a-419a-8eb4-c291f21f750c) | `t3/o2b-the-first-minute` | O2b for O-L |
| [Kelvin C4–C5 · schematic chores and silkscreen placement](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Aa9acbf0d-ef8d-4bcd-8bb1-ab70a252e33b) | `t3/tc-C4` | C4 and C5 for T-C |
| [Kelvin U2f · numbers, units and net names](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A8fb4f2ab-8457-41f2-a929-d26e3118cd77) | `t3/u2f-numbers-units-names` | U2f for U-2 |
| [Kelvin U5 · dark theme and window sizes](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Aa1fd003d-302d-4084-8b07-d8e92afc333a) | `t3/U5` | U5 for U-2 |
| [Kelvin U3 · platform keys, errors and glossary](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A46d6f9cb-dcf5-4c0c-bd60-5a16542223f6) | `t3/kelvin-0-2-u3c-u3d-u3b` | U3c, U3d and U3b for U-2 |

At `58487a06a`, 102 of the 165 planned packages were marked merged. O3a still needs its ledger call and Suggested entry after O2b. O2a landed in part. The next batch triggers a full suite. L2 needs the owner. A9b waits for evidence from the campaign, which still requires the owner's approval.

Four PC seats handle builds. The cancelled R0c worker left a stalled scene command on `seat-eng`. Cargo (PID 247060) had no child processes. Stopping it released the lock. The scene files predated that run. R-1 will use fresh renders. Clearing six unused Kelvin executables and the incremental cache under the Mac seat lock brought free space from 15,259 to 16,953 MiB.

The orchestrator recovered the three L3 prompts, `run.sh` and `analyze.py` from the audit history and saved them in `~/kelvin-build/audit/ax-runs/`. Shell syntax and Python parsing passed. The original transcripts and work products remain missing. No paid runs started.

## RESUMED 2026-12-12 17:4x by the owner ("ok work on everything now")

All 10 leads with work messaged in their threads; liveness cron recreated (hourly at :23). Before resuming, the PC seats' incremental caches (25.7 GB) and seat scratch older than 3 h were cleared (drive C 20 GB to 70 GB free), and the Mac seat's incremental cache (3.1 GB; MacBook 16 to 19 GB free).

## PAUSED again 2026-12-12 17:1x by the owner ("can you stop all work again. immediate stop")

- Every lead task cancelled (W, U-1, U-2, U-3, R-2 interrupted; the others' runs had ended); no thread runs on the MacBook, mini or MMHV except the orchestrator (and the owner's own unrelated "Orchestra" thread). Liveness cron 0a6c5dc1 deleted. On the PC the four seat jobs (u3-batch2, int-T-C, base, int-R-2) and two orphaned seat builds (cargo + rustc in target-v02-seat-app2 and -seat-eng) were stopped and the seat locks removed. No Mac seat build ran.
- v02 at the pause: d00f0d5b6 + A-3 5 record (2d964a04d is in; see the batch table). 101 of 165 packages merged. Last full suite (a88102c63): 0 failed.
- Was pending (merged 17:4x after its app tests passed): U-1 batch 7; rerun `seatrun.sh "cargo test -p kelvin-app --no-fail-fast ..."` on the merge before landing. Leads' in-flight work: U-2 batch 2 verification, U-3 batch 2, W batch 6 (and the draw-menu hint and history-row faults), T-C batch 10 (C2), O-L batch 3 (State fix, import report compile fix), R-1 R0c (14 faults sent to its lane), R-2 S1c rows, A-1 A9d lane, A-3 A7d lane, U-1 U1d lane.
- To resume: message each lead in its own thread (resume, never restart), re-create the liveness cron.

## RESUMED 2026-12-12 11:2x by the owner

The owner's words: "ok resume everything go implement everything we need to rip." All 11 leads with work were messaged in their own threads (thread ids take the form `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A<task>`); the liveness cron is 0a6c5dc1 (hourly at :17). A-2 reports its group complete (15 of 15). Disk at resume: MacBook 26 GB free (the owner works on it), PC C 56 GB, D 119 GB.

Owner's decision 2026-12-12 11:4x: no de-slop review pass before the release gate; the owner's own agent does the final pass ("if minute things, super minute things like small stuff can probably just be fixed there. this doesnt mean let bugs through"). Bugs are still found and fixed before merge. A tiny nit (wording, naming, a style detail with no effect on behaviour) does not send a batch back: it goes in the list below for that final pass.

### Nits for the owner's final pass

- `xtask` depends on `kelvin-render` (R1-S2d); AGENTS.md's layout table does not list it.

## PAUSED 2026-12-10 15:3x by the owner (history)

The owner's words: "can you just pause all the subagents? like literally just stop them ... i need to save my claude usage since i need to do work on a hackathon project."

- Every lead task was cancelled (or had finished its turn); the hourly liveness cron (da14d87b) is deleted. At 15:3x no thread ran on the MacBook, the mini or MMHV except the orchestrator. Ember lanes stopped with their leads or had ended; their branches and worktrees are kept.
- To resume: send each lead a message in its own thread (resume, never restart); each lead re-reads its progress file and its lanes' branches. Re-create the liveness cron.
- v02 at the pause: 64948ca0b. 88 of 165 packages merged (O2a part 1 also in).
- Open first tasks when work resumes (from the 14:51 full suite, which tested about 83e81a60a):
  - U-2: U3e broke two engine tests: drawing_sheet out-of-range text ("The property 'Line width': ..." against "property \"Line width\": ...") and pcb_footprint_fields "Fields must have a name." comes back empty (a real fault). Run the whole engine lib suite. Also U-2's theme rule flags 5 lines (theme-check 1).
  - U-3: fit test fixed (ec454cc6c), preview fit reversal and dimension labels (fa40a70db) not yet sent; the open, rebuild, dock.rs and first_run paths to use fit_margin_px (one margin); box sheet_draw staged_bounds (State).
  - O-L: box the keymap's by_chord index (State 29,008 B on Windows against 28,864); O2a part 2; O2b.
  - A-3: batch 3 (A6b, A6c, A6d) plus `kelvin jobset run` special_execute below level `all` (security follow-up).
  - R-1: R0e (file-size growth fixed by moving the lock message into plugin_runner.rs), then R0c, R0d.
  - T-C: lanes C3, T2b, T3d were running. A-1: lane A9a was running. U-1: U1e, U1f were running. U-2: U2f, U5 lanes and its batch 2 were running. W: W1/W5 packages, W4A. R-2: R1-S1c and later.
  - Correction: the 13:23 full-suite row ran on fd5e88eb4, not 0208eb89f (pc-sh snapshots base HEAD at call time). Rule since: do not move base while fullsuite.sh waits for a seat.

## Machines and seats

| What | State |
| --- | --- |
| `pc-sh` | seat version installed 2026-12-09 22:49 with the owner's yes ("Yes, replace it"); old script at `~/kelvin-build/pc-sh.bak-1209-preseat` |
| PC disk | C 126 GB, D 119 GB free (22:49) |
| MacBook disk | 71 GB free (22:48): `seat-mac` open |
| Mac mini | repo cloned to `~/Honey/kelvin` from `pcv02` (22:50), hooks and identity set, `~/kelvin-build/pc-sh` copied, T3 project `mcp:9ae54e07-e2b9-417b-a022-1054fa4f9fb0`; 68 GB free, 16 GB memory; builds nothing |
| Seats | warming from worktree `~/Honey/kelvin-wt/base` (detached `v02`), log `~/kelvin-build/release-exec/warm.log` |

## Surprises

- 2026-12-12 18:4x: R-1's R0c lane opened a fifth PC seat `seat-r0c` (4.0 GB target) while drive C sat at 20 GB. Told R-1: four shared seats only, delete the r0c folders once its lock is gone. Same round: Mac incremental cleared (14 to 17 GB), PC scratch older than 3 h cleared (20.1 to 21.7 GB; all four seats busy, so no cache clear).

- **PC seat lock did not hold, 2026-12-12 13:28-13:42 (found by lead U-1).** seat-app1's reflog shows W5B (13:30:06) and u3-batch2 (13:30:14) checked out during one int-U-1 run (13:28:02 to 13:41:58); seat-app2 shows int-O-L at 13:41 inside T-C's 13:34 run and int-T-C at 13:48 inside O-L's run. Cause not found: the liveness test (tasklist and kill -0) works across ssh sessions when tested, and none of the runs detached. pc-sh now (backup pc-sh.bak-1212-lockcheck) logs every stale-lock takeover in C:/kelvin-build/pc-sh-run/lock-steals.log and checks at the end of each run that the seat's lock still holds its own pid, exiting 77 "CONTAMINATED" if not (tested on a scratch seat: normal run 0, lock removed mid-run 77). fullsuite.sh retries on 77. Later at 13:5x (lead U-3's report): the real gap is a PC script killed by process id (or hard-killed) while its build or render keeps running: the lock is left with a dead owner, the next call takes it, and the orphan keeps writing in the seat. A stopped pc-sh on the Mac does not cause it (tested: the PC script lives on and holds the lock until its command ends). pc-sh now (backup pc-sh.bak-1212-pretree) stops, on taking a seat, every process whose executable lies in that seat's target dir or whose command line names it, and logs it (tested with a stray exe: stopped and logged); the command runs in a child subshell whose Windows tree is killed on HUP/TERM/INT. Edit pc-sh only by writing a new file and renaming it over the old one: an in-place rewrite at 13:54 gave a running call a parse error. The 12:55 full suite (seat-app2 13:14:02 to 13:24:50) had no foreign checkout. T-C 7's lead run is suspect, so the full suite re-runs on 70ef805e4; O-L reruns its State-size verification.
- MacBook disk, 2026-12-10 12:4x: target-seat-mac regrows about 5 GB in 20 minutes (incremental plus stale deps of other build configurations), and about 90 finished T3 lane worktrees hold 10 to 12 GB. mac-seat clears its incremental cache over 6 GB and its whole debug folder over 14 GB (one cold build), under the seat lock. Leads may remove their own finished lanes' worktrees.
- My error, 2026-12-10 12:2x: during the S-2 5 merge a `&&` chain stopped at an empty check output, and the following `git stash pop` ran in the base worktree and applied the owner's old stash ("unverified: restored KiCad-parity/logic tests") there. Nothing reached v02. The base worktree was reset to its own commit, and the stash is still in the list, unchanged. Since then v02 is landed only through ~/kelvin-build/release-exec/land.sh (set -e, explicit paths, no stash: the README is restored from /tmp/owner-README-backup.md).
- tmp-v02-seat-eng held 16 GB on 2026-12-10 10:4x: crates/plugins/src/testing.rs scratch() never removes its folders (2,262 kelvin-bad-call, 91 kelvin-trust-said-large of 66 MB each, more). Sent to S-2. pc-sh now removes scratch entries older than three hours once a seat's scratch passes 2 GB.
- PC drive C fell to 2 GB free at 10:31 on 2026-12-10 (four warm seat targets, 12 to 22 GB each, mostly incremental; pc-sh's under-floor clean-up skips seats used in the last hour). The orchestrator cleared the idle seats' incremental caches under their locks (48 GB free) and pc-sh now clears a seat's own incremental cache over 15 GB (backup pc-sh.bak-1210-inccap). mac-seat does the same over 20 GB, and clears its scratch over 1 GB.
- Ruling 2026-12-10 07:5x (U4b, UI-b7-08): the symbol editor keeps KiCad's default show_hidden_lib_fields = true, hidden fields drawn dimmed. Hiding them by default would change symbol_editor.json, which a deviation may not do (AGENTS.md). UI-b7-08 stays open as KiCad parity.
- Engine tests failing on v02 (found by lead A-3, 2026-12-10 07:1x): the effects site list (S1d added 2 legitimate writes in design/libraries.rs: fixed 1eca4b54c); cleanup_tracks with refill returned three outputs, two from zone_fill since A3f (fixed by the orchestrator, the fill's result kept as `zones`); three core::checks_tests fail on the MacBook only and pass on the PC (Mac environment, not a fault).
- project-roundtrip (S-1's run): qa/data/pcbnew/keepout_disallow/keepout_disallow.kicad_pro re-saves different at line 86: a save adds the default keepout_disallow param. Cause 69ce4dbd8 of 2026-11-23 (apply_defaults adds every missing param on project save), before this release. For the L3 roundtrip gate: KiCad does not add it, so it is a port fault.
- Toasts raised while a dialog is open are hidden behind the dialog (S-1). Sent to U-1 for U1a's dialog frame.
- My error, 2026-12-10 06:0x: `git commit -a` swept the owner's uncommitted README into e546b81be (pushed to pcv02 only); reverted in 83aed5685; W's int/W picked it up and was told. Stage files by name.
- Found by the R-2 baseline (today's router, bc401fa48): on the `video` board the autoroute runs, then `board.merge_autorouted` fails with "no item has id ..." and the whole result is lost. Sent to R-1 (R0b, one result).
- `xtask` now depends on `kelvin-render` (R1-S2d); AGENTS.md's layout table does not list it. Not edited (owner: no AGENTS.md edits for this plan); for the final quality pass.

- **The Windows PC dropped off the network 02:30 to 02:33 on 2026-12-10** (no reboot; runs in flight over ssh may have been cut). The Mac overflow seats (seat-mac-app, seat-mac-eng) were closed at 03:10: three Mac seats took 46 GB and the MacBook fell to 11 GB free; only `seat-mac` stays (A groups, R-1 logic). Fallback until it returns: MacBook seats through `MAC_SEAT=<seat-mac|seat-mac-app|seat-mac-eng> ~/kelvin-build/mac-seat`; scene renders, router timings and Freerouting wait for the PC; v02 pushes to `pcv02` wait. `target-seat-mac` (33 GB of stale copies) wiped, `target-orch` deleted (MacBook was at 14 GB free).

- Freerouting 2.6.0 jar at `~/kelvin-build/freerouting/` and `C:/kelvin-build/freerouting/` (sha256 a2929fe3...); it needs Java 25: portable Temurin 25.0.5.1 at `~/kelvin-build/jdk25/Contents/Home/bin/java` and `C:/kelvin-build/jdk25/bin/java` (no system change). Run Freerouting only on the PC, headless: it is a GUI program.

- For the final benchmark campaign (lead A-1): bench-agent reads its arm skills from the build checkout at run time, so run it from a private build, not the shared mac-seat copy; gates cannot run inside mac-seat's copy (no .git), run the built xtask from the worktree.

- **Merge rule since 2026-12-10 00:40:** merge the exact sha a BATCH message names, never the branch tip. The T-C 1 merge took tip 8ef7a8a4b instead of 2d496c1ae, so v02 got T1b, T1c, T3a-c lane merges before their batch build; T-C batch 2 verifies and fixes them (lead T-C, not reverted).

- `~/kelvin-build/kicad-install/bin/kicad-cli` on the MacBook was a 0-byte file (since 2026-11-23). Replaced 2026-12-09 23:2x by a link to `/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli` (10.0.7); the empty file is kept as `kicad-cli.empty-1123`.

- A child task on a linked machine cannot get its own worktree ("isolation worktree is not supported there"), so every lead runs on the MacBook. The mini stays ready (repo, project) for groups started with `t3_thread_launch` if the MacBook runs short.

- `~/kelvin-build/audit/ui/` (snapshots, `snap-scene.sh`), `bench-runs/`, `ax-runs/`, `build/` and `~/kelvin-build/target-install/` were gone on 2026-12-09 22:48. `build/` restored from `plan-backup-20261209-1855.tgz`. The 163 benchmark transcripts are not on any machine; A9b decides from `docs/audit/2026-12-09/ax-transcripts.md` or waits for the campaign.

## Original groups before the Astra handoff

| Group | Machine | Seat | Lead thread | State |
| --- | --- | --- | --- | --- |
| S-1 | MacBook | `seat-eng` | [S-1](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Aef65f59f-468d-4410-a384-145077d11fed) task `ef65f59f-468d-4410-a384-145077d11fed` | started 2026-12-09 22:5x |
| S-2 | MacBook | `seat-eng` | [S-2](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A1eba2ca9-6fb1-4994-9de3-4c2bdc1577da) task `1eba2ca9-6fb1-4994-9de3-4c2bdc1577da` | started 2026-12-09 22:5x |
| W | MacBook | `seat-app1` | [W](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Aa18e7428-7288-4b69-a754-184766951023) task `a18e7428-7288-4b69-a754-184766951023` | started 2026-12-09 22:5x |
| T-C | MacBook | `seat-app1` | [T-C](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A0ccfb9ed-2821-41ca-b222-cfb3d4d264c4) task `0ccfb9ed-2821-41ca-b222-cfb3d4d264c4` | started 2026-12-09 22:5x |
| U-1 | MacBook | `seat-app2` | [U-1](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A4cd26e71-a6b8-48b9-8a79-b8f51ef3cd29) task `4cd26e71-a6b8-48b9-8a79-b8f51ef3cd29` | started 2026-12-09 22:5x |
| U-2 | MacBook | `seat-app2` | running since 2026-12-10 09:1x (U2b, U2a, U2e) | d2597adf-2600-496d-8374-349f93b661ff |
| U-3 | MacBook | `seat-app2` | running since 2026-12-10 06:3x (U4a, U4b) | de517a96-ccb9-4798-8c15-f42b807ab425 |
| O-L | MacBook | `seat-app1` | [O-L](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A15c85449-3296-4689-9513-2741283cd42e) task `15c85449-3296-4689-9513-2741283cd42e` | started 2026-12-09 22:5x |
| A-1 | MacBook | `seat-mac` | [A-1](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ac6066488-9a96-44de-a2cb-f189dd3b3a2b) task `c6066488-9a96-44de-a2cb-f189dd3b3a2b` | started 2026-12-09 22:5x |
| A-2 | MacBook | `seat-mac` (via `~/kelvin-build/mac-seat`) | [A-2](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A7e8be061-a575-4f16-ac1d-224b0770659c) task `7e8be061-a575-4f16-ac1d-224b0770659c` | started 2026-12-09 22:5x |
| A-3 | MacBook | `seat-mac` | [A-3](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ab1c55ec4-988d-4f69-9ade-72cf29d16c1d) task `b1c55ec4-988d-4f69-9ade-72cf29d16c1d` | started 2026-12-10 03:4x |
| R-1 | MacBook | `seat-router` | [R-1](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A65f4dcd5-18b0-4429-b0cf-d60f0d6041b4) task `65f4dcd5-18b0-4429-b0cf-d60f0d6041b4` | started 2026-12-10 00:32 |
| R-2 | MacBook | `seat-router` | [R-2](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A1f03433f-a5d8-420e-8952-5dd04631f349) task `1f03433f-a5d8-420e-8952-5dd04631f349` | started 2026-12-09 22:5x |

## Earlier wakeups

| Lead | Wake when in v02 |
| --- | --- |
| O-L | woken 2026-12-10 10:2x for O2a (W3A in) |
| A-1 | woken 2026-12-10 13:2x for A9a (A8c in); A7b (A9b); A7b (A9b); A6b, A6c, A6f, A7a (A9d) |
| R-1 | woken 2026-12-10 11:1x for R0e (S3d in) |
| T-C | woken 2026-12-10 14:0x for T2b, T3d (O3a in), T4a after O2a is done; W3A: T4b; W3B and W3C: C3, then C2, C4, C5, C6 |

## Batches merged into v02

| Date | Batch | Head | Packages |
| --- | --- | --- | --- |
| 2026-12-13 10:34 | Router corrections | 621ab787c | S5a two-via recovery, S4a variable symbols, S3b Stop results and S10b edit bound. See router-integration.md. |
| 2026-12-13 10:09 | Router 13 Dec | c1913c871 | S10a, S10c, S11a and S11b verified. Thirteen partial router records remain open. See router-integration.md. |
| 2026-12-09 23:2x | U-1 1 | int/U-1 eb5cec75c | U0f (sampled by the orchestrator: diff and record match the package) |
| 2026-12-09 23:2x | A-2 1 | int/A-2 b984fac7f | A2b (sampled: record complete, sent back once by the lead, each new test seen failing) |
| 2026-12-09 23:3x | A-1 1 | int/A-1 68a03319a | A1a (sampled: record complete; no paid run) |
| 2026-12-10 00:0x | T-C 1 | int/T-C 2d496c1ae | T1a (sampled: record complete, 13 new tests seen failing) |
| 2026-12-10 00:4x | A-1 2 | 71a6f94a6 | A1b |
| 2026-12-10 01:0x | A-2 2 | dcb22b535 | A2a, A3e, gate fix for A2b |
| 2026-12-10 01:5x | O-L 1 | ab714526a | O1, L1 (README change left out) |
| 2026-12-10 02:0x | U-1 2 | c1e482fb7 | U0a |
| 2026-12-10 02:1x | R-2 1 | e764dcc7c | R1-S2a, R1-S2b, R1-S2c, R1-S1d; baseline on bc401fa48 (medium, large, xl still running) |
| 2026-12-10 02:2x | T-C 2 | 7eb945184 | T1b, T1c, T3a, T3b, T3c (verified after the early merge); gate leftovers fixed by the orchestrator in e9694396c |
| 2026-12-10 02:5x | W 1 | 078932b5a | W1A. Orchestrator's review of the renders: a blue rectangle around the traffic lights in every render; the search hint reads Ctrl K in the macOS layout (mockup: Cmd K); the search field's width changes with the project name (cut to "Search or run a com..." on ecc83-pp). Sent to lead W |
| 2026-12-10 03:2x | S-1 1 | 754a98061 | S1a, S1d (roundtrip: 767 identical, 351 legacy, 1 failure on a 29-byte qa placeholder) |
| 2026-12-10 03:4x | A-2 3 | 1235f9ca1 | A3f, A3a, attach test fix |
| 2026-12-10 03:5x | A-1 3 | e8e2e898a | A9c (new merge gate `cargo xtask agent-text`) |
| 2026-12-10 04:0x | R-1 1 | 822977f4e | R0a (pic_programmer from nothing 80/86 to 83/86; the R-2 baseline runs from its own copied binary of bc401fa48 and is not affected) |
| 2026-12-10 04:1x | T-C 3 | 16c16fa03 | T2a, T2c (macOS pan arm of one test not seen failing: Mac seats closed) |
| 2026-12-10 04:2x | R-2 2 | 477ae7282 | R1-S2d (Freerouting table not run yet: after the baseline), R1-gate (step 5, a router run per merge wired into AGENTS.md, not done: EXECUTION.md section 6 runs the suite three times and AGENTS.md is not edited for this plan); kicad-cli-check fixed |
| 2026-12-10 05:0x | A-2 4 | 2fcee0535 | A8a (new gate `empty-hint`), A3d, text trim (ten-tool list 5 B under 6900, always-on text 32 B under its ceiling). Rulings: A3c step 6 (schema examples, +600 B) not built, an arm of the final campaign; A8b step 3 (opt-in deterministic ids) dropped, A8b starts now with steps 1 and 2 |
| 2026-12-10 05:1x | S-1 2 | 1fbe53d9c | S1b, the attack3 test fix |
| 2026-12-10 05:4x | S-2 1 | bac5e8e65 (merge b35e09bdc) | S3a, S4a, S5a, S5b. Orchestrator resolved conflicts with A8a in plugins invoke.rs, python.rs, trust.rs (S3a's structure, A8a's hints). S-2's README line (32-bit length limit) left out until 0.2.0. Open: DLG-12 not delivered; S3a Python cold start 572 ms against 300 ms, no pool; S4a 10,000-place array slow (quadratic reannotate_duplicates); theme budget raised in 4 files (embedded_files/mod.rs, engine_away.rs, form_apply.rs, plugins/scenes.rs), accepted for now, to lower in U1a and U2; Footprint Properties footer cut at 1440x900, to U1a; consent render shows the pre-W1A top bar (render base older than W1A) |
| 2026-12-10 05:5x | R-1 2 | 83d7f5330 | R0b (the `video` merge fix: 1209 of 1345 connections merged, nothing skipped; default full check +1.4 s on CM5; scene_table.rs +1 line on top of W's open file-size failure) |
| 2026-12-10 05:5x | T-C 4 | 2c2aa49b7 | C1 (46 fab tests, 8 new or extended tests seen failing; pos and Gerber oracles not run, no code there changed) |
| 2026-12-10 06:1x | W 2 | 6d73f45bf (merge a897e743e) | W3C, W1D, W1B. file-size.txt conflict: lower number per line. Mac `cargo check` compiled W1B's native_menu/macos.rs for the first time: ok. Not merged: 53a728a74 (carried the owner's README through e546b81be). Renders judged: blue box gone, Cmd K, fixed search width; nit, an incomplete DRC shows 0 0 0 counters. W1B and W1D by-hand Mac proofs left for L2 |
| 2026-12-10 06:2x | U-1 3 | fff95b3f3 (merge 71c62a6e2) | U0b, U0c, U0d, U0e. Conflicts: checks.rs scene (both arms kept), file-size.txt (palette.rs off the list). Open: studio 3D speckles on the PC's Intel GPU (3d alias lines and determinism probe flaky); kicad-cli-check 3 places in xtask/src/scenes/env.rs (U0c), to U-1 |
| 2026-12-10 06:2x | S-1 3 | a179da6b4 (merge 49e2c9d75) | S1c, S2a, S1e, S2b; S-1's packages all merged. Conflicts: support.rs (U-1's welcome::scene, S-1's helper_launch), file-size.txt (scene_table.rs 2219). theme-check fails on S1e's one kelvin.json writer (kelvin_json.rs 5 file and 1 wait places, others) and U-1's staging moves: to S-1 (batch 4) and U-1; four stale budget lines removed by the orchestrator (874e8dec0). S1b oracles on 6 boards: drc 6 equal, erc 34 equal and 19 equal apart from KiCad's pointer order, netlist 7/7 in 9 formats |
| 2026-12-10 06:4x | A-2 5 | 95e7a6202 (merge 779c5b04f) | A8d, A8b (step 3 dropped); kicad-cli-check fix in ax/measure.rs (KiCad's printed values 0.1335 and 0.1021 mm); ten-tool list back under 6900 B (plugin tool's one-value scope property removed; the cli test failed on v02 before and passes after, seen by the orchestrator); agent-text pin 1b6940d7 (tools/list 4464 B). Deviation approved: place_footprint refuses a numbered reference the board already has |
| 2026-12-10 06:5x | R-2 3 | 586b829a8 | R1-S1a: same input writes the same file (sonde, ecc83, pic twice with 1 and 4 threads identical); pair breaches end; tuned pair copper passes the gate or is taken back; roundtrip on routed outputs 40 identical. Package difference accepted by the orchestrator without Neon: no id-renaming pass, new ids from their copper through unused_id (checks board, written, pending and generator ids, so no collision) |
| 2026-12-10 07:0x | S-1 4 | e850763bc | S1e follow-up: the kelvin.json lock waited on the frame thread; now try_lock, fails at once with a message (test seen failing with a waiting lock). The small read and atomic write stay on the frame thread, as before S1e (accepted). theme-check now fails only on U-1's 4 staging files; file-size 0; kicad-cli-check 3 (scenes/env.rs, U-1) |
| 2026-12-10 07:1x | S-2 2 | f6568e131 | S3b, S3c, S3e. Deviations approved: API commits per connection; 256 MiB message cap with one answer. Test API servers bind their own socket path (replaces the orchestrator's one-server lock). Follow-ups to S-2: sch.rs `expect`s a schematic in two handlers; InjectDrcError maps a bad id to a random one; on Windows a second Kelvin's API server stays off silently. Open: S3e Unix process-group kill not exercised; Stop Plugin row and toasts not rendered. Gates: theme-check only U-1's 4 staging files, kicad-cli-check only scenes/env.rs (U-1), the rest 0, agent-text ok |
| 2026-12-10 07:5x | A-2 6 | 61c255bc2 | A3c (step 6 not built, by ruling); agent-text pin 9542688a (4464 / 3850 B), ok on the merged tree. Lead fixes: pick hint printed a literal `{kind}`, kelvin.rules() invented a 0.2 mm board clearance, card byte cap dropped items without a count. Open: ranked() recomputes word frequencies per search |
| 2026-12-10 08:0x | S-2 3 | 4412ec6d3 | S3f, S4c (partial: zone_fill and autoroute verification still read the saved .kicad_dru; back with the lane), batch-2 rulings (schematic handlers and InjectDrcError refuse; Windows second instance: log line and an "API server is off" notice, as KiCad gives no second pipe; Stop Plugin row and toasts judged; Unix group kill tested on seat-mac). Theme budget shell/attach.rs wait 6 to 9 accepted: short locks on the cancelled set, never across I/O. Next for S-2: sch.rs maps a bad container or delete id to a random one |
| 2026-12-10 08:1x | A-1 4 | 2ed612562 | Fix from the full suite: KiCad's stock .kicad_sym files on the PC use CRLF and A1a's symbol check matched a bare LF, so every design job failed to generate on Windows; test fails against the old check on the Mac too. `cargo test -p xtask` 111 passed |
| 2026-12-10 08:2x | T-C 5 | 4dbfa9c5d | Two stale app tests from the full suite: view_control zoom (W1A's 52 pt title bar: warp is canvas middle + BAR_H), symbol_text (unsized canvas clicked 6.4 m away, refused by S4a's length limit). kelvin-app 1023 passed, 1 failed (sch_highlight, U-1). Note to W: the no-pointer warp fallback ignores the sidebar width |
| 2026-12-10 08:3x | A-2 7 | 4185f8388 | A3b kelvin.build (lead fixes: a second build moved hand-placed footprints back; a no-connect under a wired GND pin; large symbols could lose pins). Follow-up to A-2: rail pins get a local label and a power symbol, 3 ERC same_local_global_label warnings from build itself, against the package's KiCad-clean goal. Flaky plugins test a_stepped_run_blocks_nothing_and_can_be_cancelled (2 of 8), to S-2 |
| 2026-12-10 09:1x | U-1 4 | be840acc4 | U1a, the one dialog shell. Also: sch_highlight click-on-nothing (S4a's coordinate limit refused the far point and the app dropped the error; the app clamps), kicad-cli-check 0, theme-check 0 on the merged tree, full kelvin-app 1033 passed 0 failed. New shrink-only list xtask/checks/scene-two-dialogs.txt. Orchestrator judged board-footprint-properties (1440x900, 960x640) and plot-board-drc: three nits to U1b (dialog overlaps the title bar search field, Jumper groups heading off style, no scrim). Lead U-2 started; U-3 told U4j is ready |
| 2026-12-10 09:5x | A-3 1 | 97fc8132a | A6e, A7b, A7c, A6f, A6a, A7a. Level table reviewed and accepted (default project; network, programs, Git writes, Python plugins at all; the project pin only lowers; an unlisted command needs design). Lead fixes: attached sessions refuse file-rewriting Git commands and the project imports; a reconnecting --attach session kept no level after S3f; A7a's text claimed reads in mm. agent-text pin a2a58f32 (4470 / 3851 B). All cheap gates 0 on the merged tree |
| 2026-12-10 10:1x | W 3 | 61e3af5b9 | W3A docks (lead fixes: board cut at first open, status line over the docks, 3D offset, empty search and net-inspector rows, blank Gerber column, zoom warp beside the sidebar), W1C open from the system and drag and drop. Mac `cargo check` compiled W1C's macOS openURLs code: ok. Deviation approved: quit with a settings dialog open. Renders judged: dock layout good; the renders are Windows layout with the stand-in Mac chrome (Ctrl K; traffic lights drawn over the Menu button, cyan box back), so W owes Mac-layout renders. Checks and Autoroute tab bodies old until W3B. By-hand Mac proofs SHELL-04/06/07 for L2 |
| 2026-12-10 10:3x | A-2 8 | a49cd691a | A4a (a client's cancel reaches the router; progress, titles, annotations; lead fixes: the router job lived as long as the engine, so max_seconds counted from open and one time-out stopped every later run; a cancel missed a design opened by the same call); A3b follow-up (one name per rail net, no ERC warning from build; duplicate PWR_FLAG and overlapping parts on a second build fixed). agent-text pin e8bd65da (4431 / 3851 B), ok on the merged tree |
| 2026-12-10 10:5x | R-2 4 | b6a9c0446 | R1-S1b: the search keeps off its own net's copper (StickHub D19-1/D20-1/D21-1 6 of 6, 0 self-crossings; cm5 completion 0.8125 to 0.8029, others equal; existing_changed 0); steps 2 and 5 dropped on measurement (step 5 cost StickHub 3 of 6). R1-S2d step 7: Freerouting 2.6.0 head to head on five boards (docs/progress/release-R-2-router-vs-freerouting.md): Freerouting completes more on every board, Kelvin adds far fewer DRC errors and vias |
| 2026-12-10 11:0x | A-2 9 | 500732101 | A4b (lead-built): a long `do` returns a job to poll, wait for or stop; a stopped route says what is left; `kelvin mcp` keeps a recovery copy of unsaved work that the next session offers, and creates .history/ in a project it changes, as the app does. agent-text pin d530846f (4388 B), ok on the merged tree. Router fault to R-1: on jetson with copper removed the autorouter's preparation has no stop point and no count (a stop at 20 s landed 40 s later, phase: working) |
| 2026-12-10 11:1x | S-2 4 | 201c1d1cf | S3d (lead fixes: a failed fab run could delete files it did not write; batches and nested calls cut by the 5 s limit; a stopped DRC kept as the result; single-threaded DRC under plugins), S4c follow-up (S4c complete), schematic bad container or delete id refused, flaky stepped-run test fixed (race in the test, 0 of 20), route_report no_layer test fixed, plugins scratch removed at exit. Orchestrator after the merge: two empty hints in plugins run.rs filled, autosave.rs file budget 10 to 8; all cheap gates 0, agent-text ok. Open: zone.fill, plot and bundle jobs and the router have no Cancel from a plugin; engine and app test_ref scratch not cleaned |
| 2026-12-10 12:1x | T-C 6 | aac388f8d | T4b: the Selection Filter is a panel at the foot of the right dock, open state per editor, the canvas overlay gone (lead fixes: Alt+F on a hidden dock collapsed the panel; the collapsed line disagreed with All items). Adds 16 B to State (28,944, over the 28,864 limit with W3A's growth; W boxes in batch 4) |
| 2026-12-10 12:2x | S-2 5 | 28099006a | S4d: stale autoplace refused, placement list validated, net classes follow the project, fab preflight zones, graphics and silk, thickness tolerance. Lead fix: the autoplace result skipped the app's edit path (no redraw, no auto-fill, no plugin lock), now through engine_apply. Ruling: preflight silk rows keep skipping footprint silkscreen graphics (package text; KiCad stock footprints use 0.12 mm lines, under JLCPCB's 0.15, so adding them would fail most boards). Fab bundle gate not run (EXECUTION section 4: the release gate) |
| 2026-12-10 13:0x | W 4 | 3833201b1 | W3B (Checks tab in the dock; lead fixes: the panel read the dock height and then a stale window width as its width; the list message painted over coordinates), W3D (readout rail), the five full-suite failures (dock layouts boxed, State 28,848 B with T4b; the first picture now covers the canvas between the docks, a real fault since W3A; drag tests sized). Whole kelvin-app target 1059 passed 0 failed. Mac-layout renders judged (W-batch4): Cmd K, no Menu button, no stand-in box, Checks once, list beside a detail pane. Note: at 960 px the empty properties dock takes over a quarter of the width. Orchestrator after the merge: panic_in_undo cfg aligned (dead-pub 0, perf tests build) |
| 2026-12-10 13:1x | S-2 6 | 3c78ae214 | S4b (lead fix: a zero-area sum overflowed on far corners, now i128). S-2's 12 packages all merged. Open items ruled: ENGE-12 keeps KiCad parity (no deviation); DLG-12 (a modeless dialog's scrim blocks the canvas click) to U-1's dialog shell; plugin Cancel for zone.fill and plot or bundle jobs on the release list, the router part with R-1; S4a's 10,000-place array (quadratic reannotate) to a later version; README coordinate-limit line for the release pass; engine and app test scratch held by pc-sh's 2 GB cap |
| 2026-12-10 13:1x | U-2 1 | 719aecf09 | U2b state ladder (one send-back), U2e confirm family, U3a app copy (135 rows, 56 left to U1b/U1c), U3e engine and agent copy. Deviation confirmed: a destructive reply is never the Enter default. file-size conflict: lower numbers. On the merged tree U-2's new theme rule (values in full ink) flags 5 lines that are the same in its own tree (for example a hint sentence built with format!): sent back. Rulings: checked checks, radios and switches become an ink mark in U2c (plan: colour is for data only); the clock time in appearance-dark-dialog to U-1; the rail text under the Selection Filter to W (W3D) |
| 2026-12-10 13:2x | A-2 10 | 799eec125 | A8c (find, check and search take `from` and return `next_from`; a cut script result up to 24,000 B is kept and paged with `do {job, from}`; byte budget table), A4b fixes: a command still running at the sandbox wall hands its result back (batch 9 could discard a routed result); the cli stop test waits for the third routed connection, 900 s limit (10 clean runs). agent-text pin f24521a0 (4440 B, instructions 3876 B), ok on the merged tree; all cheap gates 0 except U-2's theme rule (1). A-2's dead-pub red was stale: 0 on v02 |
| 2026-12-10 14:0x | O-L 2 | 8e245904c | O3a steps 1 to 4 (lead fixes; step 5 and the ledger call wait for O2b), O2a part one (lead-built): the new first run replaces the old setup wizard at launch, three roomy steps with opening motion. O2a stays open for batch 3: no-KiCad, unreadable and too-new states, "Bring in KiCad settings again", wizard removal. Screens judged (O-L/batch2 r1, r2): ledger, AI question, board list match the approved look. Ruling: the sample agent talk keeps pic_programmer's parts (illustration, the package's text). Gates on the merged tree as v02 (theme-check 1, U-2's five lines); agent-text f24521a0 |
| 2026-12-10 14:3x | A-2 11 | 803e2ea2b | A5: shorter always-on agent text (instructions 2499 of 2500 B, tools/list 4370 of 4500, legacy ten-tool surface 6889 of 6900). Lead fixes: undo all and to:NAME and checkpoint named again; the name-exists test fails on a made-up board.* name; legacy size test green. Step 6 (measurement) waits for the campaign. agent-text pin 73beb384. All 15 A-2 packages merged. Follow-up sent as batch 12: a retried `{create: true}` with a key answers "already exists" before the key is checked (A8b safe retry broken) |
| 2026-12-10 14:3x | U-3 1 | 9d7af5307 | U4a previews, ghosts and point editor (Edit Corners and the group section inside W3A's docked inspector), U4b canvas text and fit. Checked together with A-2 11 (one Mac check). Judged: edit-vertices good; footprint-viewer shows the F.Fab value of R_0603 cut at the bottom edge, from the orchestrator's earlier ruling. Ruling reversed: the preview fit covers every text it draws plus pads, graphics and courtyard; U-3's first task, with the viewer's dimension labels over the pads. Gates as v02 (theme-check 1, U-2's lines) |
| 2026-12-10 15:0x | A-2 12 | fc66b490f | A8b follow-up: a retried keyed `do {create: true}` returns the first result with `repeated: true` instead of "already exists"; a keyed create whose script failed runs the script again on retry without creating again (same key and path). New test seen failing on the old order. A-2 complete; only the live-agent measurements remain, after the full merge |
| 2026-12-10 15:1x | A-3 2 | f155434eb | SECURITY (A-3 found, A7c): at the default level `project` an agent could run any shell command through SPICE text (`sim.run` with a .control block, or a measurement with `; shell`), reproduced with a harmless touch. Fix: all 15 RunsSimulator rows need `all`; `kelvin sch sim` refuses below `all` under KELVIN_LEVEL; test over every RunsSimulator operation, both new tests seen failing. Other ngspice paths: JS plugins refuse RunsSimulator at any level, agent-started Python plugins need `all`, IPC API has no simulator. No SPICE filtering (ruling). Simulation at `project` (netlist check or sandboxed ngspice) goes to a later version. Follow-up asked: `kelvin jobset run` runs special_execute programs under any KELVIN_LEVEL |
| 2026-12-10 15:3x | U-1 5 | b7e2721c7 | U1b: 22 simple dialogs on the shell (lead fixes: it did not compile, Export to File default, Cancel on sheet pin, footer reasons, symbol checker overflow); U1a fixes: modal between title and status bar, one section heading, report pinned above footer, Preview changes no longer toasts "Nothing changed". Adds nothing to State (29,008 B as plain v02). Gates as v02 (theme-check 1); agent-text 73beb384. Open with U-1: U1e, U1f (modeless canvas input, chooser at 960x640, fixed scene time) |
| 2026-12-12 12:3x | U-1 6 | d60a82a2a | U1e (inspector locked with "Editing in <dialog>" while a properties dialog edits its object; hidden-field hints in pad and track/via dialogs; greyscale is a switch). Lead ran app tests: only the two known v02 failures; gates 0 except theme-check 1 (known); 26 renders judged by the lead. Orchestrator read the diff; check passed on 25fc03886 |
| 2026-12-12 12:4x | U-2 fix | e2a624e0e | U3e test expectations (drawing_sheet wording; pcb_footprint_fields helper cut the message at "): ", engine text was intact); product fix: a refused agent batch showed the generic "cannot do this yet" because words::clean dropped the "Step N (cmd) failed:" clause, now kept (assert seen failing); three counts in full ink. Lead: engine lib 2647 passed 0 failed. Orchestrator: diff read, check passed on e0cabcc98, theme-check 0, comments/dead-pub/test-bar/file-size 0 |
| 2026-12-12 13:0x | U-3 1b | 7b1e84478 | U4b follow-ups: stale-fit test expects the 6 % margin; preview fit covers every drawn text; footprint viewer dimension lines outside the footprint; one fit margin (fit_margin_px) on every path, FIT_MARGIN deleted (W and O-L told). staged_bounds box changes nothing (to be dropped in U-3 2); the State overage is O-L's (fix pending). Lead: app tests only the State failure; 5 renders judged. Orchestrator: diff read, check passed on 0ef1ed32f, theme-check/dead-pub/dup-fn/file-size 0 |
| 2026-12-12 13:4x | A-1 5 | d00e16e15 | A9a (review: finding ids, evidence, rubric, kelvin.review(), render {finding}; lead fixes: no false "not applicable", paste-pad crystals seen); A9b not built, waits for the campaign (done/A9b.md). Orchestrator: diff read; found 16-bit finding ids can collide (render picks the first): fixed in 52ec69239 with -2/-3 suffixes, test seen failing; check passed, all gates 0, agent-text cbda7ff9 (4398 / 2499 B) |
| 2026-12-12 14:0x | T-C 7 | c53cabd57 | T3d (palette and menu bar use one name per command: KiCad names and menu labels find the command, menu hits keep the "KiCad: <key>" note, only commands listed in the view). Lead: app bin 1078/1, lib 8/1, both v02's own then (fit test since fixed by U-3 1b; State size with O-L); gates 0. Orchestrator: diff read, file-size allow list shrinks, check passed on fe9290e6c, gates 0 |
| 2026-12-12 14:4x | T-C 8 | 5e1a13625 | C3 (checks before export: produced-file checks, mask web against the house minimum, export toast offers Run DRC when the DRC is stale; a cancelled DRC no longer counts as current), T2b (key differences list follows the running platform, KiCad key names stay off the Mac, simulator keys R / Cmd-O / Cmd-N / Cmd-S reach the simulator). Lead: app 1088/1 (State only), engine fab 51/0, seat HEAD unchanged; gates 0. Orchestrator: merge diff read, file-size allow list shrinks, check passed on 63fbd3e82, gates 0 |
| 2026-12-12 14:3x | R-1 3 sent back | c9ef519bc | not merged: kelvin-plugins run_stop_tests::a_command_that_ignores_the_wall_and_outlasts_the_grace_still_hands_back_its_result fails on c9ef519bc alone and passes on v02: host.rs `stoppable` cancels the job on the wall clock, breaking A-2's late-command contract. Fix: cancel only on the explicit interrupt |
| 2026-12-12 15:0x | R-1 3 | 40fbf08bd | R0e (what an autoroute left open reaches the agent reply, `kelvin pcb autoroute` (new CLI command) and the app; preparation and plugin stop points; Stop or max_seconds no longer skips the zone refill; a stopped zone.fill changes nothing; a plugin stop no longer cancels later fills and routes; the plugin Stop cancels the running job only on the user's Stop (Clock::stopped), not at the wall limit). Lead: plugins 161/0, engine route set 238/0, ax 8/0, app autoroute+plugin 60/0; gates 0. Orchestrator: fix diff read, check passed on d6ebe3f1f, kelvin-plugins lib 161/0 on the merge, gates 0, agent-text cbda7ff9. Open: ConnectivityData::build runs 3 times per autoroute |
| 2026-12-12 15:3x | T-C 9 | 429c162a8 | C6 (advice rows in the fab report: reference text off the silkscreen, vias in pads, copper balance; info or warn, never fail; copper drawn as shapes counts in the coverage). Via aspect ratio skipped (no house gives a figure). Lead: engine fab 56/0 on seat-eng, HEAD unchanged; gates 0. Orchestrator: merge diff read, check passed on 774981acb, gates 0 |
| 2026-12-12 16:2x | W 5 | 4168d9323 | W5A (split view model, lead-built, 6 tests each seen failing), W4A (one feedback system: KiCad's save-failed box restored, history popover closes on Esc and outside click, hover pauses a toast, toasts keep arrival order, rail labels truncate; Ui.inspect boxed: State under its limit). New gate `xtask feedback` (allow list docs/feedback-allow.txt, may only shrink). Lead: app 1104 passed 0 failed on seat-app1 (int/W 82dae45a3, v02 9199152b3 merged); gates 0. Orchestrator: judged default, default-960, draw-menu, workspace-split, history-open; two faults to W's next batch (draw-menu hint pill under the context menu; unlabeled one-step history row); check passed on 8ca28e9e6, all gates 0 incl. feedback, agent-text cbda7ff9 |
| 2026-12-12 16:1x | U-1 7 sent back | 276dcee77 | not merged: conflict with T-C 8 (T2b) in simulator/view.rs; my resolution (key handler on the dialog content) failed simulator_tests::the_simulator_keys_work_in_the_full_view_and_in_a_clicked_dock (click on the shell header). Back to U-1 to resolve through the shell |
| 2026-12-12 16:4x | A-3 3 | 088095341 | A6b (kelvin.sim.run for agents, level all), A6c (render views 3D, layers, footprint, symbol; fab.check reads a house package's gerbers/ folder: no false no_fab_files on jlcpcb or outline_differs on CM5), A6d (datasheet pages and outline); SECURITY: `kelvin jobset run` refuses a jobset with special_execute below level all, no agent operation runs a jobset. Outside the group: footprint previews hide the drawing sheet and page lines (app chooser and viewer too), picture-only minimum line width in gerber/raster.rs, render refuses finding with a non-board view, tool text trimmed (tools/list 4487 of 4500 B, pin 8eeb1d08). Lead: PC ax 106, cli 77 + mcp 6, engine 2659, plugins 177, render 85, app 1090/1 (State). Orchestrator: diff read, check passed on 3708f354b, plugins lib 179/0, gates 0 except kicad-cli-check 1 (plugins/src/sim.rs test read KICAD_CLI): fixed in edc6ac7e0 through env_vars::install_bin_dir, check 0. Ruling: kelvin plugin run / plugin test refuse below level all (small A-3 batch to follow) |
| 2026-12-12 16:4x | A-3 4 | 6fa474f1b | SECURITY: `kelvin plugin run` and `kelvin plugin test` refuse a Python plugin under KELVIN_LEVEL below all before any of its code runs (JS plugins sandboxed, unchanged; unset behaves as before); mcp test fails without the gate. Lead: ax 106, cli 77 + mcp 7. Orchestrator: diff read, check passed on the merge, gates 0. Ruling: `kelvin plugin trust` below level all is refused too (A-3 follow-up) |
| 2026-12-12 17:0x | A-3 5 | 83d565d69 | SECURITY: `kelvin plugin trust` refuses a Python plugin under KELVIN_LEVEL below all and records nothing (app Trust button unchanged; no agent tool records trust); test fails without the gate. Lead: mcp a_shell_under 3/0 on the Mac seat; gates 0. Orchestrator: diff read, check passed on the merge, gates 0 |
| 2026-12-12 17:4x | U-1 7 | 1e2dc01a7 | U1f (chooser height cap, modeless dialog, fixed scene time), U1c (21 wide dialogs on the dialog shell, hand-built frames 23 to 4; lead fixes: migration answers and Undo/Redo no longer hidden in More, live close button on package progress, library path column, package details, stale scene lines; simulator keys on the shell container). Lead: app 1092/1 (State, since fixed by W 5), 156 renders judged. Orchestrator: merge with v02 clean, check passed, all gates 0 (theme-check after rebuilding xtask), app tests on the merged tree (seat-eng, 4f363b61d): bin 1106 passed 0 failed, lib 9, plugin_watch 3 |
| 2026-12-12 18:0x | W 6 | 32425f9e0 | W4B (every toast goes through the feedback router, toast() removed, `xtask feedback` now strict 0 with its allow list deleted; lead restored the "Update board from schematic" message with the unlinked-footprint count). Orchestrator's screen faults fixed: tool hint hidden under an open context menu, one-step history shown as a plain row; each with a test seen failing. Lead: app on the merged tree 1108/0, gates 0. Orchestrator: merge clean, check passed, all gates 0, agent-text 8eeb1d08; judged draw-menu, history-open, toast-long-title, update-footprints-report |
| 2026-12-12 23:22 | W 7 | e23aca1a4 | W5B and W5C at a1f50f30e. Split controls, focus, swap, memory and cross-probing. 53 passed, 12 deliberate regressions caught, 14 rendered, 13 probed, 0 failures. Inspected the split views, menu, checks, narrow windows, 3D and dark scenes against the window mockups in ~/kelvin-build/release-snaps/W-batch7. |
| 2026-12-13 00:12 | R-1 4 | 69911dec2 | R0c, setup, progress, selective Keep, split focus and the W7 palette fix. 55 app, 266 engine and 6 release runner tests passed. 13 scenes rendered and probed. |
| 2026-12-13 00:12 | R-1 5 | d95a73489 | R0d baseline and scope only. 39 rows, 36 measured, zero overclaim. Independent pic DRC matched six open connections, no errors and 63 warnings. |
| 2026-12-13 00:14 | U-1 8 | dfdafbe58 | U1d. Four deliberate breaks caught, 14 app tests and one xtask test passed. The final table filter rendered 15 scenes and probed five, with zero failures. |
| 2026-12-13 01:18 | O-L 3 | cf5550245 | O2a. First run and report, with the packaged intro scene. The import replay at a76d0b3fa matched eight paths and every pixel. |
| 2026-12-13 01:18 | A-1 6 | 7a5f7533e | A9d. Offline benchmark families and attached jobs. All 20 simulator seeds passed. A nonzero exit with a complete sweep was refused. |
| 2026-12-13 01:18 | A-3 6 | afb440af1 | A7d. Review and undo a run. d9c20b894 settles the stale screen and corrects CLI approval checks. Three renders and the repeat passed. |
| 2026-12-13 02:40 | U-2 2 | 39a76177c | U2a, U2c, U2d, U2g, U2h, U2j. See the combined proof above and the group record. |
| 2026-12-13 02:40 | U-2 3 | 39a76177c | U2f, U2i, U3b, U3c, U3d, U5. See the combined proof above and the group record. |
| 2026-12-13 02:40 | O-L 4 | 0869b0b0c | O2b, O3b, O3c, O3d. See the combined proof above and the group record. |
| 2026-12-13 03:04 | U-3 2 | 8b2bb2b59 | U4j, U4c1, U4d, U4e, U4f, U4o. See the editor integration results above. |
| 2026-12-13 03:04 | U-3 3 | 8b2bb2b59 | U4c2, U4c3, U4h, U4i, U4k1, U4l, U4k2, U4g, U4m, U4n. See the editor integration results above. |
| 2026-12-13 03:04 | T-C 11 | 011ce300c | C2, C4, C5. See the editor integration results above. |
| 2026-12-13 03:04 | T-C 12 | 011ce300c | T4a. See the editor integration results above. |

## Router suite runs (three only: baseline, stage A sign-off, stage B sign-off)

| Run | Router | Result (completion % / median s / vias router:designer) |
| --- | --- | --- |
| Baseline, done 2026-12-10 06:5x (seat-router, PC shared, seconds indicative; records docs/release/router-bench-baseline.jsonl on int/R-2) | bc401fa48 | small: ecc83 100/0.3/0:0, sonde 95.8/5.2/1:3, pic 93.0/26.6/0:6. medium: mixer 90.8/57.8/0:29 (3 DRC errors added), interf 77.4/356/0:84, stickhub 78.9/178/27:87, cm5 74.5/563/58:444. large: onair 69.9/586/13:410, tinytapeout 59.1/901 (timeout)/8:405, kit_dev 72.6/92/26:253, royalblue 51.4/532/12:183, video failed at merge (fixed in R0b). xl: thor, vme no result in 3600 s. Partial: vme.byte0 11.1/59, vme.ddr4_24 0/90, thor.bga32 15.6/908 (timeout). Cancel: onair 13.0-23.6 s, cm5 3.4-5.4 s. Nudge: pic, stickhub change 100 % of unrelated copper. 0 overclaim, 0 existing copper changed, 0 new DRC errors except mixer; repeated runs not byte-identical (fixed by R1-S1a) |

## Daily gate passes

Since 2026-12-10 07:5x the orchestrator also runs `cargo test --workspace --no-fail-fast` on a PC seat after every three merged batches (leads run only the tests their packages name, by the plan's rule). A failure goes to its group as the first task before new packages.

| Date | v02 head | check | cheap gates |
| --- | --- | --- | --- |
| 2026-12-13 03:04 on seat-app1 | e13097e92 and follow-up 2fa42e791 | App 1,198 passed, one failed, 92 ignored. Restored palette and AI 6 passed, one ignored. Model 41 passed, two ignored. Both jobset mutations caught. | Workspace and build passed. Theme fixed and rechecked. Other source checks clean. 41 renders, 35 probes, zero failures. No network attempts. |
| 2026-12-13 02:39 on seat-app1 | 43bf3a980 and restored app 22a1bf8e9 | 4,565 passed, three failed, 275 ignored. Restored app 1,168 passed, zero failed and 92 ignored. | Jobset budget reduced by one. Source checks passed after correction. Network attempts 0. |
| 2026-12-13 01:18 on seat-app1 | 3aed2ba8a, app and CLI retested on d9c20b894 plus the table test correction | 4,527 passed, 0 failed, 275 ignored across the completed targets. Original app crash remains under investigation. | Workspace compiled. Nine checks passed after the frame scan update and offline guard test. |
| 2026-12-12 23:38 full suite (seat-eng, exit 101) | 9252ab8a6 after W 7 | 4,505 passed, 1 failed, 272 ignored | Swap Sides failed menu parity on three views. Corrected and verified in the R0c candidate. |
| 2026-12-12 16:49 full suite (seat-router, exit 0, no 77; the 16:23 try lost its ssh at 16:46 and was rerun) | a88102c63 (after W 5, A-3 3, A-3 4) | engine 2664, app 1104 + lib 9, ax 106, cli 77 + mcp 7, plugins 177, xtask 112, render 85, all other crates passed; 0 failed | first fully green suite of the release: the State size test passes since W 5 boxed Ui.inspect |
| 2026-12-12 15:37 full suite (seat-router, exit 0, no 77) | 48a9bb13d (after T-C 8, R-1 3, T-C 9) | engine 2664, app 1090 passed 1 failed, ax 103, cli 76 + mcp 5, plugins 159, xtask 112, render 85, all other crates passed | app: stack_tests State size only (O-L's batch 3 pending) |
| 2026-12-12 14:03 full suite (seat-app1, pc-sh with seat checks, exit 0, no 77) | 2f364c856 (after A-1 5, T-C 7) | engine 2653, app 1079 passed 1 failed, ax 99, cli 76 + mcp 5, plugins 157, xtask 112, render 85, all other crates passed | app: stack_tests State size only (O-L's fix being verified). A-1 5 and T-C 7 clean |
| 2026-12-12 12:55 full suite (seat-app2) | 0ef1ed32f (after U-1 6, U-2 fix, U-3 1b) | engine 2647, app 1073 passed 1 failed, ax 98, cli 76 + mcp 5, plugins 156, xtask 112, render 85, all other crates passed | app: stack_tests State size only (O-L's fix pending). The two engine failures and the fit test of the 14:51 run are fixed |
| 2026-12-10 13:23 full suite (seat-eng) | 0208eb89f (after U-2 1) | engine 2645, app 1059, ax 93, cli 73, plugins 152, xtask 112, render 84, all other crates passed; 0 failed | clean: the W3A and cli failures of 12:07 fixed (W 4; the cli stop test passed before A-2 10) |
| 2026-12-10 12:07 full suite (seat-app1) | 4c9f37838 (after S-2 4) | engine 2631 passed 0 failed, app 1041 passed 5 failed, cli 72 passed 1 failed, plugins 151, xtask 112, all other crates passed | app: the five W3A failures, fixes pending in W batch 4. cli: jobs stop_on_a_job (A4b) depends on a 3 s wait, nothing routed on a loaded PC; to A-2. Engine clean (route_report fixed by S-2 4) |
| 2026-12-10 10:31 full suite (seat-eng) | ae8861ead (after W 3) | engine 2620 passed 1 failed, app 1040 passed 5 failed, plugins 146, xtask 112, all other crates passed | app, from W3A (docks): State size over 28,864 B, first_picture canvas slot, two Esc-during-drag lifecycle tests, point_edit polygon drag; to W for batch 4. engine: route_report no_layer, fixed in S-2's pending batch 4. sch_highlight fixed (U-1 4) |
| 2026-12-10 08:57 full suite (seat-app2) | 1ee04a82c | engine 2608 passed 1 failed, app 1026 passed 1 failed, xtask 111 passed, plugins 141 passed, all other crates passed | engine: route_report_tests no_layer (S4c reads the open design's rules; the test writes .kicad_dru after open), to S-2; app: sch_highlight click-on-nothing, still with U-1. Four failures of the 07:52 run fixed (T-C 5, A-1 4) |
| 2026-12-10 07:52 full suite (seat-eng) | about ce1b50ef3 | engine 2594 passed, app 1021 passed 3 failed, xtask 108 passed 2 failed, all other crates passed | app: sch_highlight click-on-nothing (U-1, U0d), view_control center-on-zoom (T-C, T3a), symbol_text second click (T-C, T1a); xtask: bench_agent design arm 'kelvin' and stock parts (A-1, A1a/A1b). All sent |
| 2026-12-10 06:27 (seat-mac) | 49e2c9d75 (= 874e8dec0 less the budget lines) | ok | file-size 0, empty-hint 0, comments 0, dead-pub 0, dup-fn 0, swallow 0, test-bar 0, agent-text ok; theme-check: S1e and U-1 staging files (sent); kicad-cli-check 4 (scenes/env.rs to U-1, ax/measure.rs to A-2) |
| 2026-12-10 05:55 (seat-mac, xtask run from kelvin-wt/base) | b1c84bfc7 | ok | comments 0, dead-pub 0, dup-fn 0, swallow 0, test-bar 0, empty-hint 0, agent-text ok (tools/list 4440 B, instructions 3850 B); file-size 3 (shell/mod.rs 3678/3676 from S1b, to S-1; palette/menu.rs and scene_table.rs, to W); theme-check 1 (hud.rs, titlebar.rs off the grid, to W; three budgets to lower); kicad-cli-check 1 (engine/ax/measure.rs:940 from A3d, to A-2); network-check not run |
| 2026-12-10 00:48 (MacBook, target-orch) | c60e8acd9 | FAILED: kelvin-app tests, select_hold_tests.rs:194 E0502 and :211 E0308 (T1b lane, merged early); fixed on v02 27b76bf23, app tests compile | comments 0, dead-pub 0, dup-fn 0, swallow 0, theme-check 0, kicad-cli-check 0; file-size 5 (shell/mod.rs 3721/3716, tools/draw.rs 1577/1524, keymap.rs, to T-C; core/pcb_tests.rs 2326/2318, plugins/tests.rs 1087/1037, to A-2); test-bar 1 (cli replay.rs prints, to A-2); network-check not run (needs `cargo te` first) |

## Additional work

[U1f](../plans/2026-12-09-release/done/U1f.md) landed in U-1 batch 7. It covers modeless dialogs, chooser height and scene timing. Earlier counts included it even though the [release plan](../plans/2026-12-09-release/README.md) lists 165 other packages.

## Packages (165)

The table distinguishes work still to start (`todo`), work under verification (`lane`), an accepted batch (`batch`), code integrated with open package checks (`partial`) and verified packages on v02 (`merged`).

| Package | Group | Original builder | Size | Level | State | Batch | Record |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1a | S-1 | Sonnet | L | 1 | merged | S-1 1 | done/S1a.md (two deviations approved by the orchestrator) |
| S1d | S-1 | Ember | M | 1 | merged | S-1 1 | done/S1d.md |
| S1b | S-1 | Ember | L | 2 | merged | S-1 2 | done/S1b.md (zip deviation approved; the oracle kinds that read project files run in S-1 batch 3 on the files S1b touches) |
| S1c | S-1 | Ember | M | 3 | merged | S-1 3 | done/S1c.md |
| S2a | S-1 | Ember | M | 3 | merged | S-1 3 | done/S2a.md |
| S1e | S-1 | Ember | L | 4 | merged | S-1 3 | done/S1e.md |
| S2b | S-1 | Ember | M | 5 | merged | S-1 3 | done/S2b.md |
| S3a | S-2 | Sonnet | L | 1 | merged | S-2 1 | done/S3a.md |
| S3b | S-2 | Ember | L | 1 | merged | S-2 2 | done/S3b.md |
| S3e | S-2 | Ember | M | 1 | merged | S-2 2 | done/S3e.md |
| S3f | S-2 | Ember | M | 1 | merged | S-2 3 | done/S3f.md |
| S4a | S-2 | Ember | L | 1 | merged | S-2 1 | done/S4a.md |
| S4c | S-2 | Ember | M | 1 | merged | S-2 3, 4 | done/S4c.md |
| S5a | S-2 | Ember | L | 1 | merged | S-2 1 | done/S5a.md |
| S5b | S-2 | Ember | L | 1 | merged | S-2 1 | done/S5b.md |
| S3c | S-2 | Ember | M | 2 | merged | S-2 2 | done/S3c.md |
| S3d | S-2 | Ember | L | 2 | merged | S-2 4 | done/S3d.md |
| S4b | S-2 | Ember | L | 2 | merged | S-2 6 | done/S4b.md |
| S4d | S-2 | Ember | M | 2 | merged | S-2 5 | done/S4d.md |
| W1A | W | Sonnet | L | 1 | merged | W 1 | done/W1A.md (orchestrator judged 15 mac renders: scope met; three faults sent back, see batch row) |
| W3C | W | Ember | M | 1 | merged | W 2 | done/W3C.md |
| W1B | W | Ember | L | 2 | merged | W 2 | done/W1B.md |
| W1D | W | Ember | M | 2 | merged | W 2 | done/W1D.md |
| W3A | W | Ember | L | 2 | merged | W 3 | done/W3A.md |
| W1C | W | Ember | M | 3 | merged | W 3 | done/W1C.md |
| W3B | W | Ember | L | 3 | merged | W 4 | done/W3B.md |
| W3D | W | Ember | M | 3 | merged | W 4 | done/W3D.md |
| W5A | W | Sonnet | L | 3 | merged | W 5 | done/W5A.md |
| W4A | W | Ember | L | 4 | merged | W 5 | done/W4A.md |
| W5B | W | Ember | M | 4 | merged | W 7 | done/W5B.md |
| W4B | W | Ember | L | 5 | merged | W 6 | done/W4B.md |
| W5C | W | Ember | M | 5 | merged | W 7 | done/W5C.md |
| T1a | T-C | Sonnet | M | 1 | merged | T-C 1 | done/T1a.md |
| T1b | T-C | Ember | S | 1 | merged | T-C 2 | done/T1b.md |
| T1c | T-C | Ember | S | 1 | merged | T-C 2 | done/T1c.md |
| T3a | T-C | Ember | S | 1 | merged | T-C 2 | done/T3a.md |
| T2a | T-C | Ember | S | 2 | merged | T-C 3 | done/T2a.md |
| T2c | T-C | Ember | M | 2 | merged | T-C 3 | done/T2c.md |
| T3b | T-C | Ember | S | 2 | merged | T-C 2 | done/T3b.md |
| C1 | T-C | Ember | M | 3 | merged | T-C 4 | done/C1.md |
| T3c | T-C | Ember | S | 3 | merged | T-C 2 | done/T3c.md |
| T4b | T-C | Ember | S | 3 | merged | T-C 6 | done/T4b.md |
| C3 | T-C | Ember | M | 4 | merged | T-C 8 | done/C3.md |
| C2 | T-C | Ember | L | 5 | merged | T-C 11 | done/C2.md |
| C6 | T-C | Ember | M | 5 | merged | T-C 9 | done/C6.md |
| C4 | T-C | Ember | M | 6 | merged | T-C 11 | done/C4.md |
| T2b | T-C | Ember | M | 6 | merged | T-C 8 | done/T2b.md |
| T3d | T-C | Ember | M | 6 | merged | T-C 7 | done/T3d.md |
| C5 | T-C | Ember | M | 7 | merged | T-C 11 | done/C5.md |
| T4a | T-C | Ember | S | 7 | merged | T-C 12 | done/T4a.md |
| U0f | U-1 | Sonnet | S | 1 | merged | U-1 1 | done/U0f.md |
| U0a | U-1 | Ember | M | 2 | merged | U-1 2 | done/U0a.md (no exit-0 full sweep: draw-characteristics tint flake, noted in docs/screen-grades.md) |
| U0b | U-1 | Ember | M | 3 | merged | U-1 3 | done/U0b.md |
| U0c | U-1 | Ember | M | 3 | merged | U-1 3 | done/U0c.md |
| U0d | U-1 | Ember | L | 3 | merged | U-1 3 | done/U0d.md |
| U0e | U-1 | Ember | L | 3 | merged | U-1 3 | done/U0e.md |
| U1a | U-1 | Sonnet | L | 3 | merged | U-1 4 | done/U1a.md |
| U1b | U-1 | Ember | L | 4 | merged | U-1 5 | done/U1b.md |
| U1e | U-1 | Ember | M | 4 | merged | U-1 6 | done/U1e.md |
| U1c | U-1 | Ember | L | 5 | merged | U-1 7 | done/U1c.md |
| U1d | U-1 | Ember | L | 6 | merged | U-1 8 | done/U1d.md |
| U2a | U-2 | Ember | M | 4 | merged | U-2 2 | done/U2a.md |
| U2b | U-2 | Ember | M | 4 | merged | U-2 1 | done/U2b.md |
| U2e | U-2 | Ember | M | 4 | merged | U-2 1 | done/U2e.md |
| U2c | U-2 | Ember | S | 5 | merged | U-2 2 | done/U2c.md |
| U2d | U-2 | Ember | M | 5 | merged | U-2 2 | done/U2d.md |
| U2f | U-2 | Ember | M | 5 | merged | U-2 3 | done/U2f.md |
| U2g | U-2 | Ember | M | 5 | merged | U-2 2 | done/U2g.md |
| U2h | U-2 | Ember | M | 5 | merged | U-2 2 | done/U2h.md |
| U2i | U-2 | Ember | M | 5 | merged | U-2 3 | done/U2i.md |
| U2j | U-2 | Ember | M | 5 | merged | U-2 2 | done/U2j.md |
| U3a | U-2 | Ember | L | 6 | merged | U-2 1 | done/U3a.md |
| U5 | U-2 | Ember | M | 6 | merged | U-2 3 | done/U5.md |
| U3c | U-2 | Ember | M | 7 | merged | U-2 3 | done/U3c.md |
| U3d | U-2 | Ember | S | 7 | merged | U-2 3 | done/U3d.md |
| U3e | U-2 | Ember | M | 7 | merged | U-2 1 | done/U3e.md |
| U3b | U-2 | Ember | M | 8 | merged | U-2 3 | done/U3b.md |
| U4a | U-3 | Ember | L | 4 | merged | U-3 1 | done/U4a.md |
| U4b | U-3 | Ember | M | 4 | merged | U-3 1 | done/U4b.md (fit fix pending) |
| U4j | U-3 | Ember | S | 4 | merged | U-3 2 | done/U4j.md |
| U4c1 | U-3 | Ember | L | 5 | merged | U-3 2 | done/U4c1.md |
| U4d | U-3 | Ember | M | 5 | merged | U-3 2 | done/U4d.md |
| U4e | U-3 | Ember | M | 5 | merged | U-3 2 | done/U4e.md |
| U4f | U-3 | Ember | M | 5 | merged | U-3 2 | done/U4f.md |
| U4o | U-3 | Ember | M | 5 | merged | U-3 2 | done/U4o.md |
| U4c2 | U-3 | Ember | M | 6 | merged | U-3 3 | done/U4c2.md |
| U4c3 | U-3 | Ember | M | 6 | merged | U-3 3 | done/U4c3.md |
| U4h | U-3 | Ember | S | 6 | merged | U-3 3 | done/U4h.md |
| U4i | U-3 | Ember | M | 6 | merged | U-3 3 | done/U4i.md |
| U4k1 | U-3 | Ember | L | 6 | merged | U-3 3 | done/U4k1.md |
| U4l | U-3 | Ember | L | 6 | merged | U-3 3 | done/U4l.md |
| U4k2 | U-3 | Ember | M | 7 | merged | U-3 3 | done/U4k2.md |
| U4g | U-3 | Ember | M | 8 | merged | U-3 3 | done/U4g.md |
| U4m | U-3 | Ember | M | 8 | merged | U-3 3 | done/U4m.md |
| U4n | U-3 | Ember | M | 8 | merged | U-3 3 | done/U4n.md |
| L1 | O-L | Ember | M | 1 | merged | O-L 1 | done/L1.md (its README edit left out: public text waits for 0.2.0) |
| O1 | O-L | Sonnet | L | 1 | merged | O-L 1 | done/O1.md (deviation user.hotkeys copied: approved by the orchestrator, package default) |
| O2a | O-L | Ember | L | 3 | merged | O-L 3 | done/O2a.md |
| O2b | O-L | Ember | L | 4 | merged | O-L 4 | done/O2b.md |
| L3 | O-L | Ember | L | 5 | lane |  | done/L3.md at 389b9fb0c |
| O3a | O-L | Ember | M | 5 | merged | O-L 2 | done/O3a.md |
| O3b | O-L | Ember | M | 5 | merged | O-L 4 | done/O3b.md |
| O3c | O-L | Ember | M | 6 | merged | O-L 4 | done/O3c.md |
| O3d | O-L | Ember | M | 6 | merged | O-L 4 | done/O3d.md |
| L2 | O-L | owner | S | 7 | todo | | |
| A1a | A-1 | Sonnet | L | 1 | merged | A-1 1 | done/A1a.md |
| A1b | A-1 | Ember | L | 2 | merged | A-1 2 | done/A1b.md |
| A9c | A-1 | Ember | M | 3 | merged | A-1 3 | done/A9c.md |
| A9a | A-1 | Ember | M | 9 | merged | A-1 5 | done/A9a.md |
| A9b | A-1 | Ember | M | 10 | waits: campaign | | |
| A9d | A-1 | Ember | M | 10 | merged | A-1 6 | done/A9d.md |
| A2b | A-2 | Ember | M | 1 | merged | A-2 1 | done/A2b.md |
| A2a | A-2 | Sonnet | M | 2 | merged | A-2 2 | done/A2a.md (orchestrator-reviewed: 7b skipped on measurement, fix moved to A5's text) |
| A3e | A-2 | Ember | M | 2 | merged | A-2 2 | done/A3e.md |
| A3a | A-2 | Ember | M | 3 | merged | A-2 3 | done/A3a.md |
| A3d | A-2 | Ember | M | 3 | merged | A-2 4 | done/A3d.md |
| A3f | A-2 | Ember | M | 3 | merged | A-2 3 | done/A3f.md |
| A8a | A-2 | Ember | M | 3 | merged | A-2 4 | done/A8a.md |
| A3c | A-2 | Ember | L | 4 | merged | A-2 6 | done/A3c.md |
| A8b | A-2 | Ember | M | 4 | merged | A-2 5 | done/A8b.md |
| A8d | A-2 | Ember | S | 4 | merged | A-2 5 | done/A8d.md |
| A3b | A-2 | Ember | L | 5 | merged | A-2 7 | done/A3b.md |
| A4a | A-2 | Ember | M | 6 | merged | A-2 8 | done/A4a.md |
| A4b | A-2 | Sonnet | L | 7 | merged | A-2 9 | done/A4b.md |
| A5 | A-2 | Ember | M | 8 | merged | A-2 11 | done/A5.md |
| A8c | A-2 | Ember | M | 8 | merged | A-2 10 | done/A8c.md |
| A7c | A-3 | Sonnet | M | 2 | merged | A-3 1 | done/A7c.md |
| A6a | A-3 | Ember | L | 4 | merged | A-3 1 | done/A6a.md |
| A6e | A-3 | Ember | M | 4 | merged | A-3 1 | done/A6e.md |
| A7a | A-3 | Ember | M | 4 | merged | A-3 1 | done/A7a.md |
| A7b | A-3 | Sonnet | L | 4 | merged | A-3 1 | done/A7b.md |
| A6f | A-3 | Ember | S | 5 | merged | A-3 1 | done/A6f.md |
| A7d | A-3 | Ember | L | 5 | merged | A-3 6 | done/A7d.md |
| A6b | A-3 | Ember | M | 9 | merged | A-3 3 | done/A6b.md |
| A6c | A-3 | Ember | M | 9 | merged | A-3 3 | done/A6c.md |
| A6d | A-3 | Ember | M | 9 | merged | A-3 3 | done/A6d.md |
| R0a | R-1 | Sonnet | M | 2 | merged | R-1 1 | done/R0a.md |
| R0b | R-1 | Sonnet | L | 3 | merged | R-1 2 | done/R0b.md |
| R0d | R-1 | Ember | S | 4 | partial | Router 13 Dec | done/R0d.md. Baseline and limitations recorded. Final stage figures pending. |
| R0e | R-1 | Ember | M | 4 | merged | R-1 3 | done/R0e.md |
| R0c | R-1 | Ember | L | 5 | merged | R-1 4 | done/R0c.md |
| R1-S10a | R-1 | Sonnet | M | 8 | merged | Router 13 Dec | done/R1-S10a.md. Keep and protection verified on Sonde and One-Air-Max. |
| R1-S10b | R-1 | Sonnet | M | 11 | partial | Router 13 Dec | done/R1-S10b.md. Sonde 2 mm needs at least 15 edits, budget 10, actual 66. PIC 16 of 376. |
| R1-S10c | R-1 | Ember | M | 11 | merged | Router 13 Dec | done/R1-S10c.md. Open connections report a blocker and a fix or explain missing evidence. |
| R1-S11a | R-1 | Ember | M | 12 | merged | Router 13 Dec | done/R1-S11a.md. Agent contract and paging verified. Quiet repeat timing remains with stage sign-off. |
| R1-S11b | R-1 | Astra | L | 13 | merged | Router 13 Dec | done/R1-S11b.md. Setup and review integrated. Live preview and focus checks passed. |
| R1-S2a | R-2 | Sonnet | L | 1 | merged | R-2 1 | done/R1-S2a.md |
| R1-S1d | R-2 | Ember | S | 2 | merged | R-2 1 | done/R1-S1d.md |
| R1-S2b | R-2 | Sonnet | M | 2 | merged | R-2 1 | done/R1-S2b.md |
| R1-S2c | R-2 | Ember | M | 2 | merged | R-2 1 | done/R1-S2c.md |
| R1-S2d | R-2 | Ember | M | 3 | merged | R-2 2 | done/R1-S2d.md |
| R1-S1a | R-2 | Sonnet | M | 4 | merged | R-2 3 | done/R1-S1a.md |
| R1-gate | R-2 | Ember | S | 4 | merged | R-2 2 | done/R1-gate.md |
| R1-S1b | R-2 | Sonnet | M | 5 | merged | R-2 4 | done/R1-S1b.md |
| R1-S1c | R-2 | Sonnet | L | 6 | merged | Router 13 Dec | done/R1-S1c.md. Byte0 6/9 twice, Jetson 6/8, VME DDR4 7/22 and Thor 11/32. No new KiCad errors. |
| R1-S3a | R-2 | Sonnet | M | 7 | partial | Router 13 Dec | done/R1-S3a.md. Stamp cache and area invalidation. Full comparison and speed pending. |
| R1-S4a | R-2 | Sonnet | L | 7 | partial | Router 13 Dec | done/R1-S4a.md. 134 development mismatches. Accuracy and independent review pending. |
| R1-S3b | R-2 | Sonnet | M | 8 | partial | Router 13 Dec | done/R1-S3b.md. Six stops in 69 to 120 ms with clean DRC. First verified copper on PIC in 59 to 87 ms and StickHub in 352 ms. Shared PC. |
| R1-S4b | R-2 | Ember | M | 8 | partial | Router 13 Dec | done/R1-S4b.md. Overrides and clearance checks. Real-board classification gates open. |
| R1-S3c | R-2 | Sonnet | M | 9 | partial | Router 13 Dec | done/R1-S3c.md. Local checks matched 200 of 200 comparisons. Area and refill trials remain. |
| R1-X1 | R-2 | Sonnet | S | 9 | partial | Router 13 Dec | done/R1-X1.md. Keep production placement. Pair-only trial deferred to stage C. Quiet controls pending. |
| R1-S5a | R-2 | Sonnet | L | 10 | partial | Router 13 Dec | done/R1-S5a.md. Sonde 48/48 and PIC 86/86 twice. Prevention rate pending. |
| R1-S5b | R-2 | Ember | M | 11 | partial | Router 13 Dec | done/R1-S5b.md. Ten StickHub supply paths. Width and comparable loop targets remain. |
| R1-S9a | R-2 | Sonnet | L | 11 | partial | Router 13 Dec | done/R1-S9a.md. Five repeated pairs with zero acute junctions. PIC and Sonde miss the courtyard limit. |
| R1-S9b | R-2 | Ember | M | 12 | partial | Router 13 Dec | done/R1-S9b.md. Clearance and via checks. Measured silk conflicts remain. |
