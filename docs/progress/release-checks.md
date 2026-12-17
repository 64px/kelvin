# 0.2.0 release checks

## 2026-12-14 · Windows agent pilot

The [frozen pilot](paired-1214.md) is a separate Windows development build from the installed Mac bundle. Logs are in `~/kelvin-build/release-exec/paired-1214`. Counts from overlapping runs below must not be added.

- `workspace.log` records a successful Windows check of the locked workspace and all targets in 109 seconds. Compiler warnings remain, including future incompatibilities in nom 3.2.1 and quick-xml 0.22.0.
- `candidate.log` records 44 AX, 50 CLI, 57 plugin and 34 harness tests passed, zero failed, 11 ignored. The engine rule-alias regression passed separately in `engine.log`. The first run found two tests expecting duplicate route rows and a prompt length imbalance. The tests now check for exactly one summary and preserved unresolved counts. Shortening the identical guide notice restored the original length bound.
- `extended.log` records all 24 selected benchmark tests, including independent reference solutions and 20 ngspice cases, six normally ignored CLI workflow tests and ten MCP integration tests passed. The MCP warm-call timing test was skipped. The scratch-board MCP routing contract passed separately. The attached GUI benchmark was outside this pilot.
- `mutate.log` covers six deliberate defects in the disposable PC checkout. Accepting a client-supplied save stamp, demoting errors, dropping a mixed-plan route, repeating a route, accepting an empty pour and accepting a package without drill hits triggered 11 failures. All 15 selected tests passed after restoration.
- `controls.log` records five warnings per guide board before the stock path correction, including LED_SMD. The same two boards reopened with zero errors, warnings and opens in `replay.log`. All 31 checks passed, including name lookups, query correction, a 200037 nm minimum, a conflicting rule refusal, live parity on both export paths, damaged ZIP rejection and recovery after restart. The first executable failed the new name and read-hint checks.
- Both retained design packages tested on scratch copies passed the new copper, hole, placement, BOM and ground checks. The original grades remain unchanged. The report formatter processed 16 historical fixture records separately. A local stand-in process proved that a stale answer key was removed before launch, returned for grading afterwards and the transcript retained. This was not a model trial.
- `preflight.log` records zero findings for comments, test-bar, dead-pub, file-size, dup-fn, swallow and the KiCad invocation check. The first scan caught an attempt to find the reference executable outside the harness. The runner now gets all reference tool paths from xtask. Agent text passed at 4,425 bytes for the tools and 2,473 bytes for instructions. A disposable rehearsal rejected a wrong approval, changed content and a second start. The frozen plan passed 16 dry launches in `freeze.log` and matched all 16 again in `final-verify.log`. The user settings check passed.

## 2026-12-14 · Local Mac candidate

Installed the ad hoc signed ARM64 build at `/Applications/Kelvin.app` on the MacBook. The versioned shortcut in the user's Applications directory points there. The original December 8 bundle remains in `~/kelvin-build/release-exec/studio/mac-ship-1213/previous-install`. The source was the local working tree over `12f238116`. Use the binary hashes below to identify the tested candidate.

| File | SHA-256 on both Macs |
| --- | --- |
| kelvin-app | `00d5a3f855a1708072bc4036f37a2727704c9266ec18c830c4c10d96466d03a8` |
| kelvin | `e37d5490b6c9928f60df0c7bad43c18a4a393355a99a0ef956919b52b8e6a03e` |

Evidence lives under `~/kelvin-build/release-exec/studio/mac-ship-1213/` on the MacBook.

- Native Mac mini, M4 and Metal. First run and direct project launch both drew 63 footprints, reported no errors and exited 0. A separate normal Launch Services start displayed Welcome. The app quit on request and produced no new crash report. Inspected `welcome11.png` plus `wizard.png`, `board.png`, `schematic.png`, `sheet.png`, `solo.png`, `agent.png`, `narrow.png`, `route.png` and `checks.png`. Native logs and both JSON results are in `~/Honey/kelvin-test-ship-1213/` on the mini. No interactive session ran on the MacBook.
- Final package. Strict signature verification, demo and library discovery, bundled ngspice execution and the agent text check passed. See `package-check.log` and `bundle11.log`. All eight source checks in `source11.log` exited 0. The installed CLI printed 0.2.0 and the corrected skill. The package tool resolves LICENSE and NOTICE relative to its original build directory. A temporary link to the actual source directory supplied them for packaging and was removed afterward.
- Final [replay](../audit/2026-12-12/replay.py) with `--agent-workflows` and `--xtask` passed 27 of 27 checks, including synthetic score validation. No paid calls. The earlier guide failed on clipped hole labels and an isolated thermal connection. Both final designs reopened with zero DRC errors, warnings, unconnected pads or ERC errors. Their placement files listed D1, J1 and R1 only. Both fabrication paths detected an unsaved R1 mismatch. A rejected board edit survived restart in memory and a corrected draft reopened cleanly. A separate multi-sheet test recovered both edited symbols without altering the three original files. See `oldguide.log`, `replay11.log` and `sheets11.log`.
- Earlier focused builds. 123 tests passed across the app, AX, CLI and plugins. Another CLI selection passed 29 ordinary tests and all six selected release replays. See `focused9.log`, `cli-extra.log` and `cli-release.log`. These selections predate the final guide edit. They are not a full workspace or cross-platform pass.

Hold publication under the [shipping plan](../plans/2026-12-14-ship.md). Distribution signing, archive checks, optional 3D models, Windows BOM, same-build platform and KiCad comparisons, legacy write paths and human checks remain open. The Windows crash cause remains unknown. No fresh speed or agent-efficiency claim is supported.

## Earlier platform results

The Windows release run started on 13 December 2026 from the clean 97f7f88f0 tree. It is still in progress. Use the commands in the [gate checklist](../plans/2026-12-09-release/L3-release-gate.md#the-gate-in-the-order-to-run-it). The [owner checklist](../plans/2026-12-09-release/L2-human-and-real-machine-checks.md) is separate.

Windows logs are in `~/kelvin-build/release-exec/studio/`. The first batch used `release-start-1213.sh` and wrote `pc-release-start-1213.log`. The build seat snapshot a63da0733 has the same tree 06b79c3d5 as 97f7f88f0. Full logs on Windows are under `C:/kelvin-build/tmp-v02-seat-router/gate1213.GYVpKT/`.

| Gate | Evidence and open work |
| --- | --- |
| G0 | Pass on 97f7f88f0. The clean seat matched the source tree, kelvin --version printed 0.2.0 and this file existed. |
| G1 | Pass on 97f7f88f0. All nine G1 checks exited 0. Font boundary deviation was 0 nm. The separate agent-text check passed with 4,432 bytes of tools and 2,499 bytes of instructions. |
| G2 | Open. The first run had one engine and six other failures. The integration suite passed 100 with three ignored. See the retests below. The optimized dense rerun passed. All 33 renderer release tests passed serially. Frame blocking and the desktop keyboard check remain open. |
| G3 | Pass on 97f7f88f0. Zero attempts after the full suite, guard active. Zero attempts on the scene seat and AX retest logs too. |
| G4 | Open. Board and schematic saves matched. The project key order, six unavailable KiCad DRC reports and a known ERC difference are listed below. The affected fabrication comparisons passed on retest. Of the three original generated differences, two concern preserving Latin-1 text. All 28 large-board boundary checks now agree. The independent comparison finished on the earlier build. See the raw counts and retests below. |
| G5 | The two printer entries now reflect the working picker. Six hardware entries remain for L2 row 27. The parity scan returned zero on the Windows comparison seat. |
| G6 | The Linux archive passed the scripted checks with the documented simulator exception. Windows passed the scripted checks. Both archives predate the zoom fix. The MacBook lacks the required space. Once all three archives exist, use `package-check FOLDER --archives DIR` to verify their SHA-256 values against the notes. |
| G7 | Passed the full Windows rerun on 91bda2770. All 1,279 pictures including the baseline, zero problems. The two earlier access violations and one timeout are still unexplained. |
| G8 | 46 pictures inspected and the affected scenes retested. Human review and keyboard pass pending |
| G9 | Desktop smoke reports on three platforms |
| G10 | Stopped at the owner’s request after 31 scored jobs. Eight matched design pairs cost $7.67 for Kelvin and $5.40 for KiCad with its skill. [Transcript review](agent-efficiency-2026-12-13.md). No public conclusion. |
| G11 | Owner checklist and first-run study |
| G12 | Open. The Windows probe counted 4 default tools and 679 with `--full-tools`. The release notes now match. The README and site distinguish both modes. Corrections to the 30 November figures use the saved scoreboard. The quiet run and package sizes are pending. |
| G13 | 13 Dec, draft 1f7c900ec covers 23 of 23 limits. Review again after the final fixes. |

## Windows retests on 13 December

The logs below are in the same studio folder as the first run. Each log starts with the seat scratch directory and source snapshot. The first run of the remaining workspace tests passed 1,864, failed six and ignored 143. Three app integration tests also ran in the integration suite.

- Engine. The plane bridge case was missing from the test of blocked routes. With that case and 11 tests moved into the ordinary suite, 2,823 passed and 130 were ignored in `pc-g2-test-inventory.log`. Both newly scheduled release tests passed separately. The literal ignore count is back to 267, with 220 reserved for release and 47 others, as at 270597329. Six more Windows ODBC cases come from a macro.
- Plugins. All 180 tests passed, one ignored in `pc-retest1213.log`. The field classification, script reference check and blocked route fixture were stale. The board now has a barrier the router cannot go around.
- App. All 1,209 ordinary binary tests passed, 92 ignored in `pc-verify-print-g2.log`. Saved replies include persistence and replay fields. Moving a routed part far enough to need repair shows a single Repair prompt. The small move remains silent.
- The initial release-only app run had 51 passes and ten failures in the binary, plus the cached picture integration failure. Five measure time on Jetson. The Windows keyboard test requires a desktop session. Both focus checks, drag and first picture passed. The second small move displayed 8 connection lines before the final 10, and Undo displayed 10 before the final 8. This debug run exceeded the 50 ms wait. The optimized run matched the rebuilt lines on all three moves at 37, 22 and 20 ms.
- AX. The 1,200-byte search limit includes the three bytes of the ellipsis. The search regression passed after the fix. The separate Unicode test expected 1,202 bytes. The revised cases check truncation on either side of a two-byte letter and preserve an exact 1,200-byte string. All 111 AX tests passed with one ignored in `pc-claims1213.log`. The workspace check and tool text checks passed on the same snapshot.

The cached board test expected a picture under both docks. The corrected test passed on 214b0f1ee. It checks the actual 924 × 822 canvas in a 1440 × 900 window, a second open with the same bytes and stable frames, the 584 × 622 canvas after resizing and a fresh picture after a board edit.

The first complete release-only command reported 53/64 app, 1/1 AX, 8/8 CLI, 116/118 engine and 0/33 render. The renderer exited with code 2173 before it wrote a final count. Its log shows 24 passes and a zoom-dependent board mismatch. Eight cases had no verdict. In pc-render1213.log eight individually passed and the mismatch reproduced at six times the starting zoom. The pad label halo depends on the zoom level. Marking those paint entries for repaint on a scale change made all five board rebuild tests pass in scenes-contract.JOpOjl. On tree 4cc49fe30 all 86 ordinary renderer tests and the workspace check passed. The same renderer binary then passed all 33 release tests serially in 391.20 seconds. See pc-r33.log. The original process exit under concurrency is unexplained.

- The 40 dense router boards completed 611 of 622 connections, repeated the same copper and met the DRC, connectivity and pad checks. Seed 3 took 190.37 seconds in debug against the 60-second bound. The other engine failure sent a 1 nm endpoint through a guard that refuses sub-micrometre coordinates. Both passed on optimized snapshot 1f167b5f6 with an explicit 1 mm endpoint. Seed 3 finished in 2.143 seconds. The same 611 connections passed in 160.20 seconds overall. See dense1213.qSyY8f/dense.log.
- Five of six optimized Jetson cases passed in `pc-jetson-perf.log`. The frame blocking probe exceeded its 0.1 ms target. Selecting all footprints took 184.329 ms and clearing them took 145.368 ms under load. The frame budget remains open.

In merged-engine.p16iPc, 2,826 engine tests passed, 130 were ignored and all seven selected release checks passed. The workspace check passed for all targets. The active guard recorded no network attempts. This run used 1681a516c with the pending scene changes, before the glyph fixes in 24f1694e6.

## Windows file comparisons on 13 December

Use `pc-g4-corpus-1213.log` and `C:/kelvin-build/tmp-v02-seat-app2/corpus1213.6ewX3y`. The full corpus ran with no path filter and no custom corpus root.

- The syntax check initially failed on the 29-byte placeholder in `qa/data/pcbnew/plugins/fakeboard.kicad_pcb`. The rerun in `pc-retest1213.log` counted 767 byte matches, 351 legacy files and that one required rejection. The same bytes under a custom root still failed at byte zero.
- Board saves had 602 identical files including four with pointer ordering, 47 matches to KiCad resaves and three refusals by both programs. Schematic saves had 689 matches and two newer files refused. Neither had differences or errors.
- Project saves had 323 exact matches, 126 older files and one known ordering difference in `keepout_disallow.kicad_pro`. Kelvin sorts the severity keys. The input already contains keepout_disallow at line 121 between unresolved_variable and zones_intersect in board.design_settings.rule_severities. The earlier S-1 note attributed the difference to inserting a default. The key moves to line 86 and its value stays warning. The project gate remains red.
- DRC matched all 301 available reports. KiCad returned 3 on issue24201, issue24201_label and the fake board. It returned −1 on issue24543, issue24544 and legacy_power4. The [earlier run](finish-gates-board.md) lists the same six. They remain outside comparison coverage.
- ERC matched 360 exactly and 61 apart from pointer order. The two differences in `erc_test_dynamic_power_symbol_subsheet.kicad_sch` are on the existing ledger. KiCad refused two newer files as expected. No new differences or Kelvin failures.
- Fabrication. The first comparison had 580 drill matches and one usage text difference, 73 GenCAD matches and 17 differences, 269 position matches, 46 IPC-D-356 matches, 91 statistics matches, 133 IPC-2581 matches and 132 ODB++ matches. The oracle reported zero unexpected failures. Three IPC-2581 and three ODB++ cases have no KiCad result.
- Retest in `pc-fab-g4.log` at 175d383ea. All 22 affected drill cases and all 90 GenCAD comparisons matched. The CLI again prints KiCad’s “Output directory” in usage errors. For Windows line endings the comparator now recognizes the GenCAD header. It masks only KiCad’s address-dependent PART and PACKAGE choices in the devices section. The CRLF probe kept the DEVICE name and an outside PART intact.
- Schematic SVG comparison. Across 192 roots, 433 outputs matched. KiCad exited 3 for issue24543 and issue24544. Kelvin had no failures.

KNOWN-36 remains a stated limit under L3 G4. The [earlier comparison](v02-ax.md#6-the-last-gate-of-v02-the-heavy-boards-on-i20) covered one seed each on Jetson, QA VME-Wren and VCU118. It compared 113 scenes across 120 edits with no differences. The brief refers to two boards, but the recorded run names three. The release notes cover all three. This is prior evidence, not a five-seed result on the release build.

## Window checks on 13 December

In `pc-focus-g2.log` eight tests passed and one failed on 214b0f1ee. The real-board drag test passed. The failed connection-line check is under G2 above. All eleven source checks and the print scene comparison passed. Inspected 14 screenshots in `studio/focus` at 960 × 640 and 1440 × 900. Board Print, its printer chooser and its custom scale showed the expected controls. The chooser showed the system default plus Office laser, Label printer and Microsoft Print to PDF. Image Converter had no active export without an image. Annotate, Update PCB and Delete Items showed disabled actions. The no-project renders gave a generic missing-fields explanation. On PIC all three actions showed “Nothing would change.” The test passed in 117.53 s. Inspected annotate.png, update-pcb.png and delete-items.png in studio/focus-project.

### Scene comparison on 13 December

The original L3 command opened every scene without a project. That contradicts the project and seed requirements of the scene contracts. The baseline and project-free scenes still run empty. Other scenes now use the same projects and isolated settings as the regular scene runner. The comparison checks every declared alias, including transitive pairs, and still fails when a declared pair diverges. The separate twins file retains its single entry.

The first pass with fixtures in scenes-contract.mL8I8D rendered all 1,278 scenes and the baseline. Cancel Open still matched the empty window and the bare Welcome scene. It differed from first run with installed demos. The other two pairs had identical handlers. Both focus commands hide the docks. Both console commands open the Python dock. The contract now names these aliases. Inspected bare, window-focus, console-open and python-console in scenes-final.lP9J1h. Each pair matched byte for byte. The console showed the instructions for a build without Python scripting.

The cancellation scene now uses an autosave seeded in a disposable copy, starts with no open project and supplies the demo cards only after cancelling returns to Welcome. The first attempt retained the fixture engine and failed. The corrected picture in scenes-return.UPzIiy matched welcome-first-run byte for byte. Inspected both, including the two demo previews. Removing the three file operations lowered the autosave file access budget from eight to five. The first theme scan rejected the stale budget. After lowering it the scan reported zero problems, four scene tests passed and the active network guard recorded zero attempts in scene-budget.JIfYFV.

The 17:25 UTC run in scenes-return.UPzIiy used the app from snapshot 0d41d2990. The output had no unexpected duplicate pairs among the pictures produced. On the RTX 4070 Ti with DX12, parts-imported-footprint timed out after 180 seconds. checks-power-flag-added and board-setup-error exited with Windows access violation 0xC0000005 before writing a PNG. The active network guard recorded zero attempts. All three scenes rendered with the baseline in three isolated runs each in g7-repro.QAHHB9, using the same executable (SHA-256 starts f31b8f3c). These repeats cannot establish a clean full pass. The old xtask binary embeds the old file budget. Both scene-budget.JIfYFV and ore-export.zzBTtX passed the rebuilt theme check.

The repeat in g7-merged.0Sz7AO ran from 18:45 to 19:54 UTC. Snapshot b7d80dd0e has the same source as 91bda2770. On the same GPU and backend, scene-honesty returned 0 with 1,279 pictures including the baseline and no problems. The allowance file did not change. The local log stopped mid-run. The Windows exits file, full.log, clean checkout and app hash 091a1a9029bc confirm the result. The network check in the original scratch directory found zero attempts with the guard active.

A diagnostic build in crash-watch.OYXeH3 ran 180 fresh processes each for the three scenes above, draw-via-nets and preferences. All 900 wrote both outputs and exited successfully. Each scene produced one PNG hash across all runs. The exception handler was confined to the test build. No faulting stack was captured. This result covers automated rendering on one Windows PC. Desktop stability remains unverified.

A separate debugger run (native-watch.Mjl5fE) used the unchanged app from the full pass. It completed 36 launches across seven scenes without an access violation. Debugging raised individual times from about three seconds to as much as 55 seconds. I stopped the run early and excluded both interrupted launches. Its network check ran against the new empty scratch folder and failed for lack of a self-test. The gate result above uses the original folder. In capture-control.1PK2B3 a separate test process raised 0xC0000005 deliberately. The debugger recorded its module and offset and wrote a valid thread dump in a separate dump test.

The serial repeat in serial-watch.URLLsM reused the diagnostic executable. All 140 launches passed, 20 per scene. Across the 900 parallel, 36 debugger and 140 serial launches, each scene had one PNG hash. No application code was changed on this evidence.

## First-run and agent views on 13 December

Reviewed the 46 Windows images from pc-r33.log under studio/g8. The filters covered first-run-, welcome, open-, preferences-agents, preferences-first-run and agent-bar-. The dark and narrow layouts kept Continue and the demo choices visible. The import report identified missing libraries. The slow-open views exposed Cancel at 12 s. The two Preferences pages exposed the setup report and agent config changes.

- Two first-run scenes showed a PIC receipt above a tab labelled New tab. The approved opened view has the project name and layer dock. Both project switcher assertions failed on the old app.
- The no-project agent scene opened PIC by default. Removing its project-free fixture reproduced the missing prompt. The proposal card and the agent bar both had dialog roles even when all the actions were in the bar. The stale view raced between checking the board and showing one update.
- On 28452e69d the first-run scenes open the real demo and the agent bar owns the only dialog. The stale proposal waits for the board result. Inspected first-run-opened, first-run-opened-no-ai, first-run-opened-receipt, agent-bar-no-project, agent-bar-waiting, agent-bar-waiting-stale, agent-ghost-stale, agent-run-stale and agent-run-stale-small in studio/g8/fixed and the unplaced view in studio/g8/unplaced.png. Three pairs of the unplaced view gave the same image hash, 6e4c4e46c8ed. The four focused scene checks and seven source checks passed in pc-g8-unplaced.log.
- G8 still requires a human review and keyboard pass. Automated scene checks do not count toward either.

## Generated inputs on 13 December

The optimized Windows suite in weird1213.SAymWH matched 891 jobs and differed on three. Kelvin recorded zero crashes, timeouts or refusals. KiCad failed to return a report on 46 jobs. Two differences on pcb_latin1 preserve the original text under the documented encoding rule. The 3,000 mm spans_everything board has divergent connectivity and isolated copper reports. Both ends of the 4,240 mm diagonal miss the pads. KiCad and Kelvin wrote the same fill geometry. A separate boundary probe in span-probe.WloLdv ran 14 boards and 28 comparisons, with 21 equal and seven differing. The postprocessor tried to open an equal report that the harness had already removed. The saved result.tsv files and the differing report pairs were read directly.

- At ±1,073 mm both programs agree with and without a pour. At ±1,074 mm only the isolated copper report differs, with a pour.
- At ±1,075 mm and above, Kelvin reports one extra open B connection and a dangling track, even without a pour. The track spans 2,148 mm on each axis, above the signed 32-bit range in nm. The track ends miss the pads, but its body crosses both B pads. The track bounding box capped the width at i32::MAX and excluded the far pad. The regression returned two unconnected items on the previous code, versus one with the existing KiCad edge clamp. All 21 unusual-input tests passed twice. Removing the local helper exposed an unused float conversion with the same name. Removed that conversion and the stale dead-pub exception. The four source checks passed.
- Retesting all 14 scratch boards in span-verify.IsI7pF gave 24 equal comparisons out of 28. The four differences are KiCad isolated copper warnings on pours over 2,147.48 mm wide. The fill geometry matched. After restoring the far pad to the search, both tools also stopped reporting a dangling track above the track span threshold. This disagrees with the earlier prediction that the endpoint warning would remain. We changed no DRC rule or comparison.

The next run used tree 52007a406 in g4-final.zVgR4o. The zone connectivity index now takes the main outline with KiCad’s signed 32-bit box calculation. All 14 design rule reports and all 14 filled boards matched, including the four isolated copper warnings. The renderer and geometric fill code did not change. On the earlier track change, ECC83, Sonde and PIC completed 14/14, 48/48 and 86/86 twice with identical file and result hashes, no existing copper changed and no new KiCad violations (pc-span-clean.log).

## Independent projects on 13 December

The 1,221-case comparison ran from 16:10 to 18:37 UTC using the Windows binaries from cf00b6fa2 in D:/kelvin/weird-work/g4-1213.KFiqwF. The command exited 1. Of 9,346 jobs, 9,104 matched and 122 differed. The harness classified one Kelvin result as a crash and one as a timeout. It counted 117 KiCad failures and one KiCad refusal. Both network checks reported zero attempts with the guard active. The counts precede the fixes below.

| Comparison | Differences on cf00b6fa2 |
| --- | ---: |
| PDF | 31 |
| Upgrade | 25 |
| Board checks | 18 |
| Saved refill | 18 |
| Schematic checks | 13 |
| SVG | 9 |
| Gerbers | 4 |
| Position files | 2 |
| Netlist and netlist XML | 2 |

The reported crash was a return of −1 on the 34-byte wiggler.sch stub. Both programs rejected it. Kelvin reported a missing EELAYER END. On the Condenser Soundcard panel, KiCad reached its 180-second limit and Kelvin reached its 300-second limit. KiCad refused the OreSat GPS SVG export on Windows. The raw job list is net/findings.tsv.

Thirteen KiTherm boards retained a legacy SHA-256 checksum when KiCad wrote MMH3. Kelvin now converts only a verified legacy checksum. Disabling the conversion failed both new tests. Restoring it passed 146 focused tests with 12 ignored, all 21 unusual-input tests and seven source checks. In pc-g4-final.log all 39 KiTherm comparisons matched (13 upgrades, 13 fills, 13 DRC reports). In g4-replay.BTfMgP the original spans_everything case passed all three checks (upgrade, DRC and fill). A separate buck converter still missed two violations involving an unassigned copper line and pad. The MHz inverter had equal DRC reports but different fill geometry, 32 polygons in KiCad and 28 in Kelvin. Both differences also occur before the large-board changes. That targeted replay lacked the offline guard self-test and could not certify the network check. The buck retest included the self-test.

- e139e34b5. A board copper graphic without a net is orphaned in KiCad. A pad without a net belongs to the board’s net zero. Treating these as the same skipped a short and a 0.1494 mm clearance violation. The first regression test disabled the clearance provider by isolating the short check. With normal checks the test failed on the old code and all 19 focused cases passed on the fix. On buck_dcdc both DRC and fill matched. Six source checks passed and the network guard recorded zero attempts. The separate top overlay glyph difference remains. See pc-buck-pair.log.
- e6193c6c0. KiCad keeps the rule area lookup from the first fill pass until the fill ends. Preserving it across refill passes changed the inverter from 28 polygons to the KiCad output. Both the saved refill and DRC matched in pc-inverter.log. The focused run passed 18 tests with two ignored. Five source checks passed and the network guard recorded zero attempts.
- On the preceding 52007a406 tree the complete model rerun in compat1213.r7QNmD passed 602 board matches, 47 KiCad resaves and three common refusals. The schematic rerun passed 689 with two newer inputs rejected. All 36 demos loaded with the expected sheet counts. All 301 available DRC reports matched. That rerun lacked the network self-test in its temporary folder. The combined rerun in drc-final.7w4cOt on e6193c6c0 matched 301 DRC reports, with six missing KiCad results and no Kelvin errors. All 6,769 zones on 159 boards matched the cached KiCad fills. Network checks before and after showed an active guard and zero attempts.
- Independent controls on e6193c6c0. Two passes in independent.z69sgp each matched five of ten comparisons. All 100 PS2 nets had the same pin groups in four exports when compared by position. The pin functions on 13 named nets varied between KiCad XML exports. On OpenHT-RF, KiCad reported the 0.0970 mm neck once in three runs. Kelvin consistently reported it. Keep the warning.
- Sofle. The Choc board matched twice. On the v1 plate, eight fresh KiCad runs in sofle-check.SV0aO0 all returned 129 violations. The second crossing named different segments and the gap ranged from 18.6736 to 19.6121 mm. Starting the outline chain in file order produced 31 contours, while starting at segment 3 produced 32. No KiCad run reproduced Kelvin’s 128 count. That count difference stays open. On RGB, ten vertices in the filled polygons differed by one nanometre. No comparison tolerance changed.
- 184a453f6. USB-Termination omitted the warning on J1 because a reference image prevented rotation of the temporary library footprint. The comparison now keeps only the drawings that KiCad compares. The original run in usb-proof.n5P7zt missed the warning. All ten jobs matched after the fix, including the footprint with a 0.55 mm pad in the design and 0.7 mm in the library. Three engine tests including the network control passed. Six source checks passed.
- 25fd2c399. The text hull now uses the same simplified polygons and knockout subtraction as KiCad. The Sofle RGB DRC and saved fill both matched in text-hull.8knK3Y. Two engine tests including the network control passed and five source checks passed.
- After both the footprint and text hull fixes, drc-hull.enkf1v matched 301 available DRC reports and 6,769 zones on 159 boards. Six KiCad results were missing as before. The network guard recorded zero attempts.
- 3a952291c. The Xbox-PMS mask used a fractional 358.25 pixels per em after the Gabriola font disabled hinting. FreeType honors the font’s integer size flag. Drawing at 358 restored all six affected comparisons in font-mask.HPD13E, including the mask Gerber, PDF, SVG, upgraded board and fill. The font oracle measured zero boundary distance. Six source checks passed. The unit test filter selected only the network control. All three runs recorded zero network attempts.
- Oracle repeatability. The Lily58 top plate had the same 3,943 lines after excluding generated identifiers, in different order. On panel-c1f62b11 in cap-control.yWnGGK, KiCad and Kelvin each reported 499 missing connections. Three fresh KiCad runs changed between 84 and 282 entries per side. The universal board returned four or six hole clearances in KiCad, against six in Kelvin. The pad pairs still differ. Neither comparison is counted as an exact match.
- 24f1694e6. KiTherm buck text boxes now reuse matching stored glyphs. The font renderer keeps explicit on-curve points when it applies synthetic styles. Restoring midpoint inference moved x from 3,659 to 3,658 and failed the italic regression. The restored run passed the regression and the network control. In overlay-fix.vyTcYS all 18 comparisons matched across buck_dcdc, IDEFlex and Xbox-PMS (upgrade, DRC, fill, Gerber, SVG and PDF). The font oracle measured 0 nm worst boundary distance. Six source checks passed and the active guard recorded no network attempts.
- pdf-url.5r2bQE. Restoring the extra trailing space tokens failed the ESP32-PoE spacing assertion. The corrected run passed 11 tests with one ignored. Across M, M1 and M2 all decoded page streams matched, including the URL at x = 12892.509843. The raw PDF gate still flags the font object order. Matching by resource name confirmed identical base fonts, widths, character maps and embedded bytes for all 12 subsets. KiCad itself varied the order over four runs on each revision.
- The Neotron-Pico IO Expander reordered items because Kelvin sized a cross-reference before the hierarchy was available. The corrected SVG and PDF matched across the project in pdf-url.5r2bQE. In plot-recheck.Iy9tQT all 433 available SVG outputs matched across 192 roots. KiCad failed on issue24543 and issue24544. Kelvin failed on none. The guard recorded no network attempts.
- pdf-link.0YrgNx. The earlier comparison in pdf-font.zuZeC3 showed 778.809 instead of 777.832 for the ascent. Reading the version 3 OS/2 selection bit corrected the font descriptor. Two out of 463 link rectangles still differed in pdf-typo.5m3wuW. Applying the same metrics to glyph layout made the whole KiTherm schematic PDF match. The font oracle measured 0 nm worst boundary distance.
- All 30 board PDF checks matched in pdf-link.0YrgNx. The legacy mask now saturates at the Windows signed long maximum. Local settings upgrade old visibility offsets to KiCad 10 names. Removing saturation and bypassing migration failed the two corresponding regressions in bookmark-tests.HRrkYS. Both passed on restoration, along with 19 other tests. The all-target workspace check passed. The same tree passed 11 export controls on four projects, 11 focused PDF and font tests with one ignored and six source scans. The guard recorded zero network attempts. The Zynq image order and OreSat link width still differ. See [independent project details](v02-weird.md#release-retests-on-13-december).
- In outline-control.B8WfQi the original Microduino ADC V2 report had 19 invalid outline warnings against Kelvin’s 18. On eight further runs KiCad returned 21, 20, 21, 18, 18, 18, 18 and 21. The four reports with 18 matched Kelvin by warning description and item position. This evidence applies only to Microduino.
- In var-zynq.vgJ2TX the Zynq root sheet and Neotron-Pico matched in SVG and PDF. Resolving the project name and empty variant while loading the sheet corrected the image order. All 433 available schematic SVGs matched across 192 roots. KiCad refused issue24543 and issue24544.
- In stackup-proof.mdDfZ5 all nine Gerber cases matched. The version 4 switcherOrig board has no setup block. Kelvin had invented five thicknesses in the job file. It now initializes the default stack only when the setup block is present. The engine suite passed 2,829 tests with 130 ignored. Board round trips matched 602 files including three with ordering differences, 47 KiCad resaves and three common refusals. Six source scans passed. The active guard recorded no network attempts.
- Position files. A degree sign in the package name shifted the column by one character. Using KiCad’s UTF-8 byte count corrected Microduino BF DE in ore-export.zzBTtX and both Digitale DE boards in stima.dq2Moq. The coordinates did not change.
- OreSat. Both programs capped net conflicts at 199, with six different entries on each side. Three KiCad runs in ore-control.IE5CnM repeated the original order. Skipping legacy page renumbering when loading for schematic parity restored that order. On the ADCS schematic KiCad sizes the MAG_SCL reference box before final page numbering. Keeping that initial box fixed its PDF link without changing the text. In ore-export.zzBTtX both controller checks, all eight ADCS jobs and three additional PDFs matched. Two focused tests and nine source checks passed. The font boundary error was 0 nm. The active guard recorded no network attempts.
- Stima V4. Before the fix, both outer projects differed in SVG and PDF while both nested projects matched. KiCad uses page 1 of 1 and the placeholder filename when it first sizes text. Using the same initial values restored the drawing order. All eight Stima comparisons passed in stima-fix.zC6o60. Neotron-Pico and OreSat passed both comparisons. Zynq passed SVG, but the raw PDF comparison flagged two resource references. KiCad switched its Timmana font objects from 3932 and 3941 to 3941 and 3932 between var-zynq.vgJ2TX and this run. All 16 decoded page streams matched across both KiCad runs and Kelvin (combined SHA-256 starts 6ebbdc2154aa4a3fca). The two Timmana font files matched by resource name. The comparator still flags the object order.
- Independent save diagnostics. After masking generated UUIDs and sorting complete top-level items, Lily58, ButterStick, Glasgow and Marzipan agreed. Lily58’s saved refill had the same 4,296 lines after masking and sorting. LuxDMX, iCE40, both Djinn revisions and Ghoul still differed within 59, 1, 21, 6 and 1 items respectively. Each item contained the same lines after masking, including duplicates. The raw comparisons retain those differences.
- In the five Launch schematics and the two MFB simulation schematics, decoded pages, streams and URI objects matched after replacing only the two separate working directory names. The links point to local documentation or a simulation library. See realdiag2.py in the Windows run scripts folder.

In ore-oracles.9UQPEy the unfiltered rerun matched 301 DRC reports, 269 placement files and 147 schematic PDFs. Six DRC references were unavailable. This tree predates only the Stima text adjustment among the engine changes in this batch. In stima-full.Hg31o8 all 433 available SVG files matched over 192 roots with that adjustment. KiCad refused the same two inputs. Kelvin had zero failures.

### Independent electrical reports

For eight of the 13 differing schematic checks, erc-control.UD95oF ran KiCad three more times on fresh private copies. All eight reports varied across the four reference runs. The pin order or description differed in the other five reports (three Oasis and two OreSat), but each had the same sheet, issue type, severity and unordered set of affected items.

The repeats explain only part of the variation. Comparing the counts by issue type, severity and message, six of the eight fell within the reference ranges. The PS2 block diagram produced 91 entries in every run but 15 Kelvin messages outside the observed ranges. The LPDDR4 warning named 1V1_VIN instead of 1V2_VIN. Both chose VCC5V0_INT. PolarFire reported 1,348 entries against KiCad’s 1,349 to 1,352. No single missing message appeared across all four KiCad runs. Keep these discrepancies visible.

In stima-full.Hg31o8 the universal board had six hole clearance warnings against four or six in KiCad. The exact six item pairs did not recur in the five reference runs. The switcher_close board reported three missing connections in each run but the selected endpoints varied. One Kelvin pair did not appear in any KiCad report. These controls do not establish exact parity.

On 91bda2770, recheck.MbZxf6 repeated all 18 board and 13 schematic cases selected for earlier report differences. All 18 saved fills matched. Four board reports and one schematic report matched. The comparison exited 1 for the other 14 board and 12 schematic reports. These cases were selected for differences and do not measure a failure rate. Eight differing board reports agreed on the number of missing connections by net but picked different endpoints.

In contact.Eq4mD8, both programs varied in which track and via pairs they reported. For example, Kelvin first omitted a 0.2490 mm gap from /PC4 to a ground via on 1bitsy-rr against a 0.2500 mm minimum. In contact-proof.H5VFf2, three fresh runs per tool with `pcb drc --all-track-errors --severity-all --schematic-parity --refill-zones` agreed on all 259 violations on 1bitsy-rr and all 115 on FreeDeck SMD. This compares type, severity, description, affected items and positions without generated IDs or report order. Both reported the gap each time. This check excludes the separate unconnected and schematic parity sections.

On PS2_79004_Rev_0_4, Kelvin reported two bus membership warnings on each of four runs. KiCad reported four, three, three and three, with different nets affected. Both implementations check the first bus entry in a subgraph. KiCad can select a different entry between runs. The reports still differ. Check bus names and members in the design itself.

In outline-trials.2smM3B, three runs per tool with all track errors enabled gave the following counts. Each row counts one type of marker. The KiCad reference varied on three boards. The scripts used private copies and the settings check passed after every KiCad run. The local summary initially stopped while printing the Japanese filename. The UTF-8 rerun read all 24 reports.

| Board and marker | Kelvin | KiCad |
| --- | --- | --- |
| Microduino ADC V2, malformed outline | 18 each | 18, 19, 18 |
| Sofle v1 top plate, malformed outline | 120 each | 120, 121, 121 |
| Universal board, hole clearance | 6 each | 6, 4, 4 |
| OpenESC 4in1-mini, solder mask bridge | 37 each | 39 each |

All OpenESC bridge markers identified the same ESC text on B.Mask at (72.27, 41.77) mm. Both report writers list only the first two items of a three-item marker. A diagnostic build in mask-trace.RJRAkS exposed the third item without changing the checks. It showed ten copper items on five nets, including Q19-G in nine markers. Of 39 possible cross-net pairs in this opening, Kelvin recorded 37. The absent pairs were the ground zone against the 1.1315 mm MotorA track and against pad 1 of C83 on MotorA. KiCad checks apertures in parallel and varies which items it names. The trace does not prove the identities of its hidden third items. The original CLI hash 1ec23db34340 and source were restored.

## Attached saves and release limits

The earlier audit listed six conditional risks. The Windows gate1213.GYVpKT logs show that the save checks refused a later edit, a changed disk file, a missing baseline and an unverified project switch. See the checked-save and missing-file tests in te.log and attack3_the_save_of_a_do_does_not_write_a_project_it_never_checked in to.log. These cover the refusal paths in KNOWN-21 and 22. For KNOWN-132, core/rule_state.rs includes the stackup and, with custom rules, layer and pour names. The earlier critic follow-up is in [perf-pf-ax](perf-pf-ax.md). That is source evidence for the name checks. The limits of comparisons by item ID, shared sheet coverage, parity warnings and repository and library access remain relevant to KNOWN-21, 40, 131 and 133.

## Windows archive on 13 December

Seat-app2 packaged cf00b6fa2. Both demos passed, PIC opened, ngspice ran and the bundled Python wrote a 14-line BOM. Version 0.2.0. The unpacked folder was 756,171,537 bytes. Kelvin-windows-x64.exe was 94,442,678 bytes with SHA-256 0cbf34bea5ced873725822c3a78a3c61670dff545939dcd08d7c524ae1282713. See pc-windows-g6.log. Inspected win-wizard.png, win-intro.png and win-board.png. This is a rehearsal archive. G9 requires an interactive window.

## Linux archive on 13 December

The WSL Ubuntu 22.04 build of tree 4db3e8809 took 445 seconds. The extracted CLI returned 0.2.0. All libraries resolved, with GLIBC_2.35 the newest required symbol. The package passed library, intro film and demo checks. The simulator did not run because neither the archive nor WSL supplied ngspice. This is the documented Linux exception. The archive at `C:/kelvin-build/linux-1213-c572acc557/Kelvin-linux-x86_64.tar.xz` is 95,937,776 bytes. The Windows and Linux SHA-256 readings agreed on `d10a69c41d312f9eba16fb425ef1b38de07dfe57a8cd51ebf47c4e95981b8ac6`. Inspected `studio/linux-wizard.png` and `studio/linux-board.png`. The setup page showed the import choices and Continue, and the editor drew the PIC board between its docks. G9 still needs a real window.

## Benchmark rehearsal on 13 December

The Windows suite expanded 336 primary runs, 12 additional family runs and 12 previous-text slots in pc-plan-dry.log. This checked the counts and first command of each plan only. The last plan used a placeholder current binary. For a live comparison, use the old build and match the first three current seeds per family. The three frozen jobs and one pilot bring the proposed count to 364. No provider started, no live result exists and no spend is approved.

The second rehearsal built the specified old CLI from fbc72a129. Its MCP server returned 3,954 bytes of instructions. The verified copy is C:/kelvin-build/bench-v02/previous-fbc72a129/kelvin.exe, SHA-256 27952cfb60444a7edbc7fc42a399fcd32768cd332263641c0af9eb50048118c7. The paired rehearsal in pc-old-text.log expanded 12 jobs from the first three seeds of each main family. Use studio/pair-previous.py on the actual main lock file and old plan before the live comparison. It checks that the no-instructions jobs use the same seeds and the change jobs match their source designs. This dry run produced no run records.

The estimate is about $452 of usage at the planning rates. The five comparison arms account for 320 × $1.25, app for 16 × $1.50, setup, library, simulation and fabrication for 3 × $2.50 together, and the previous text for 12 × $1.25. The three frozen jobs previously cost $4.45 together. The pilot allows $1.25 in the estimate. No claim can use this projection. Recheck live host prerequisites, budgets, matching seeds and the previous binary before requesting approval.

## Owner results

There are 27 checks. G11 needs 21 results including the five-person study. G9 requires a working window on all three platforms. G12 needs the quiet-machine measurements in row 23. G5 uses row 27 to account for hardware exceptions.

Use the [L2 checklist](../plans/2026-12-09-release/L2-human-and-real-machine-checks.md#work-in-order) for the steps. Record the date, machine and build hash from `kelvin --version` for each run. A blank result means the check is pending.

Record **pass** with evidence, **fail** with the symptom and finding ID, or **cannot run** with a reason for the release notes. G11 requires a pass or a documented failure in the notes for rows 1 through 14 and 16 through 21. Row 22 must pass. G9 also requires rows 1, 16 and 21 to pass.

| L2 | Check | Date | Machine | Build | Result | Evidence or finding |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Clean Mac account without KiCad | | | | | |
| 2 | Import a real KiCad profile | | | | | |
| 3 | File access prompt | | | | | |
| 4 | Claude Code in the Agent Bar | | | | | |
| 5 | Codex in the Agent Bar | | | | | |
| 6 | Droid in the Agent Bar | | | | | |
| 7 | Attach MCP to the open window | | | | | |
| 8 | Open from Finder, Dock and drag and drop | | | | | |
| 9 | Zone fills after autorouting | | | | | |
| 10 | Continue after fixing a differential pair | | | | | |
| 11 | Keyboard focus, overlays and units | | | | | |
| 12 | DRC count on the untouched Jetson demo | | | | | |
| 13 | Large board frame times | | | | | |
| 14 | Cancel fill and plugin jobs | | | | | |
| 15 | Manual interaction checks | | | | | |
| 16 | Clean Windows account | | | | | |
| 17 | Interactive Windows tests | | | | | |
| 18 | Codex and Droid on Windows | | | | | |
| 19 | Studio 3D on Intel UHD 770 | | | | | |
| 20 | Unsigned Windows installer | | | | | |
| 21 | Linux package on a physical GPU | | | | | |
| 22 | First run with five KiCad users | | | | | |
| 23 | Benchmarks and memory on an idle PC | | | | | |
| 24 | Older macOS guest | | | | | |
| 25 | Manufacturer acceptance of a real order | | | | | |
| 26 | Mixed StickHub panel DRC on an idle PC | | | | | |
| 27 | Hardware limits and missing devices | | | | | |
