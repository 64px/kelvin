# Editor integration

17 December 2026 · v02 working tree · Based on 12f238116 with earlier edits

## Scope

Keep a part in view while navigating, editing, checking and reviewing a proposed change. See the [implementation plan](../plans/2026-12-14-editor-ux.md) and [editor references](../design-bar.md#editor-decisions).

## Working record

- Captured the installed app on a private copy of the pictured macropad and the pic_programmer demo. The installed build lists 1,278 scenes. Local evidence is under `~/kelvin-build/editor17`, with `before`, `after`, `src-start`, the starting worktree inventory and build logs. Do not write to the original design.
- Integrated the frame, saved Checks state, navigator, bottom tools, selection and agent entry. New Checks state is independent of the other bottom tabs. Inspect the matching native screens and verify the saved layout, keyboard and camera invariants before sign-off.
- Blaze failed in zune-jpeg on the ARM intrinsic `aarch64.neon.sqshrun.v4i16`. The user approved Cargo for this work. The integration build uses `CARGO_TARGET_DIR=$HOME/kelvin-build/target-ui17`, `KELVIN_REF=$HOME/kelvin-ref` and a private temporary directory. Keep `KELVIN_OFFLINE=1` for tests and scenes. The Windows paths in the Cargo config need Mac overrides.
- The first Blaze canvas run had 20 passes and one failure. Its legacy test expected Command-scroll to zoom in a profile with trackpad panning disabled. Exercise both the trackpad binding and the separate mouse binding.

## First integrated pass

The Cargo debug build opened the private macropad. The first Mac run passed all 21 canvas tests and all three enabled integration tests. The main binary passed 1,221 of 1,255 enabled tests. Its 34 failures are in `suite1.log`. The test and integration binaries list 87 ignored cases between them. An explicit run of the previously ignored contrast test found 14 failing colour pairs. The running sweep covers the initial 1,284 registrations. Later captures need to include the two new field and multi-edit previews.

The first screenshots caught the zoom chip leaving the canvas, the narrow agent prompt covering Grid, unnecessary status messages on DRC and a partially clipped inspector row. See `after/macro.png`, `sweep/agent-bar-small-dark.png`, `after/macro-checks.png` and `after/selection.png`. The installed libraries resolve the stock demo without errors. The original Checks tests depended on missing libraries. The updated fixtures remove real power flags and traces in memory. They leave the source designs unchanged.

## Remaining

The native integration and offscreen replay are recorded below. Physical-device checks and release verification remain separate.

## Second integrated pass

The first full sweep rendered 1,575 pictures across 1,284 registered scenes. It reported 32 failures, including identical scenes, wrong comparison regions, a hidden invalid field and overlapping accessibility dialogs. See `sweep1.log`. The 960 × 640 split capture showed only a corner of the sheet after opening Checks. Keeping the focused camera through the split change restores the board. The two image paths are `verified/workspace-split-checks-small.png` and `final/workspace-split-checks-small.png`.

- The 53 passing cases in `target2.log` left two failures. Giving the power-symbol fixture a current sheet and pressing Down from an empty selection fixed both in `target3.log`. The latter run caught a pending fit during a split change.
- Negative controls in `negative-lib.log` and `negative-bin.log` caught altered zoom gain, a missing proposal after closing Ask, a stale engine result, a 20 pt icon target, an incorrect navigator split and an unlinked split reopening linked. A placement test missed a broken bottom limit. The test now checks the exact last allowed row as well.
- The first workspace check completed on all targets. The network guard self-test passed in `offline.log`. The eight checks in `gates3.log` all passed. The full application tests and the new 1,286-scene run are in `suite3.log` and `sweep2.log`. The app binary used for both is in `verified-build/debug`. The private macropad matrix is in `latest`.

## Final integration and retest

All paths in this section are relative to `~/kelvin-build/editor17` unless stated otherwise. The test profiles and the macropad drawings are disposable copies. The installed app and original hardware project stay untouched.

- `suite3.log` recorded 21 library passes, 1,259 binary passes, two binary failures and three integration passes. The Gerber grid is inside its status bar. The Mac key test assumed Windows Redo, a live project and a non-Mac Alt modifier in the saved shortcut. The corrected replay in `key8.log` uses ⌘⇧Z, checks the disabled reason with no project and loads Cmd+Option+9 from a temporary user.hotkeys file.
- `target4.log` caught unwanted motion while opening Checks on a fitted board. `target5.log` passed the three layout cases. At 960 × 640 a board that fits can use spare space when the pointer is outside the canvas. At a point under the pointer, the world position stays within 0.01 point at both tested widths, with both mirror settings. Zoom stays unchanged. Closing restores any temporary shift unless the user navigated.
- `mut-hud/wrong.log` failed at the bottom boundary with the reserved height removed. Both route HUD placement cases passed on the restored source in `mut-hud/restored.log`.
- `sweep2.log` rendered 1,577 pictures for 1,286 scenes. No skips, 20 determinism probes and one failure. The clean stock demo made `checks-drc` identical to `drc`. The former now removes four track segments in its in-memory fixture and must show the selected issue's zoom action. The unmodified board and macropad use `drc`.
- `layout-proof.py` checks selected controls against their viewport or panel and tests pairs for overlap. It found one violation in 8,259 bounds checks and 2,564 overlap checks on the second sweep. Show design rules extended past the right edge. Compare `pass7/checks-problem.png` with `pass8/checks-problem.png`. The latter keeps the complete reason and button visible. The scene contract also rejects a clean verdict after failure or an edit.
- `gates5.log` records zero failures in theme-check, file-size, test-bar, comments, dead-pub, dup-fn, swallow and network-check. The offline guard recorded zero attempts. `workspace2.log` checks all workspace targets. The fresh app tests are in `suite4.log` and the full scene run is in `sweep3.log`.
- `Kelvin Preview.app` uses the debug build and CLI, the installed resource bundle, a separate bundle identifier and an ad hoc signature. Its headless macropad render in `bundle/macropad.png` matches `delivered/macropad-1440x900-light.png` byte for byte. This is a local preview. It has no distribution signature or notarization.

## Native screen review

The installed build at `before/macro.png` and the candidate at `delivered/macropad-1440x900-light.png` show the same project. Rune reports a change from 924 × 822 to 1,196 × 848 points for the canvas. The Select and Route captures put the tool row at x 613.5, y 848, width 457 and height 36. Ask uses the same bottom edge and height. At 960 × 640 the navigator temporarily yields to the 320-point Checks panel. The zoom reads 116% before and after opening it on this macropad.

The following grades describe the pictures judged in `delivered`, using the [screen grades](../screen-grades.md). Each stem has four PNGs with matching Rune trees, formed by adding `-1440x900-light`, `-1440x900-dark`, `-960x640-light` and `-960x640-dark`. All 64 images rendered. The 528 bounds checks and 138 overlap checks passed. No Rune warnings. The grades are for the pictured tasks only.

| PNG stem | Visual grade | What I checked |
| --- | --- | --- |
| macropad | A | Whole board above the fixed tools. No idle column on the right. |
| macropad-selection | A | SW2 visibly selected with reference, value and further properties in the left scroll area. |
| macropad-route | A | A local net and length readout sits beside the route. The layer and width stay visible. |
| macropad-sheet | A | Sheet tree and wire tools replace their board counterparts without moving Select. |
| macropad-checks | A | Whole board visible. Findings, counts and the action to rerun stay together on the right. The counts depend on local libraries. |
| checks-detail | A | The selected schematic issue and its actions remain visible under the list. |
| checks-inspect-violation | A | The clearance measurement on the geometry reads 0.1000 mm against a 0.2500 mm minimum. |
| inspect-error | A | The invalid draft and length constraint appear together in the visible area. |
| macropad-agent | A | One input row replaces the tools. Review authority remains explicit. |
| agent-bar-waiting, agent-ghost | A | Move preview, warning count, preview toggle and separate approval actions. |
| agent-ghost-fields | A | The U1 do-not-populate change shows No to Yes and explicitly says the change is unchecked. |
| agent-ghost-edits | A | The selected edit, rule impact and whole-proposal approval scope stay together. |
| workspace-split, workspace-split-checks | A | Active pane and linked selection are visible. Narrow Checks temporarily pauses the split. |
| 3d-selected-model | A | C2, orientation, display settings and view controls are visible together. |

Additional inspection included `pass8/agent-bar-provider-menu.png`, `pass8/agent-bar-mode-menu.png`, `pass8/agent-bar-mode-menu-read-only.png`, `pass8/checks-stale.png` and the earlier sweep's `first-run-2.png`, `footprint-viewer.png`, `gerber-active.png`, `ds-all.png`, `preferences-mouse.png` and `simulator-cursors.png`. The full automatic sweep checks rendering, the tree, differences, duplicates and determinism. It does not assign visual grades to the remaining screens.

The input checks use Rune events and disposable project files. The wheel and pinch replays, pointer anchoring, toolbar stability, pad routing, keyboard finding navigation, draft retention, late check discard and proposal acceptance with single-step undo all have separate test cases. A local stand-in exercised the agent protocol. No external service was contacted. Physical pointing devices, VoiceOver, live providers, unfamiliar-user timing and desktop sessions on other platforms remain unverified.

## Verification after inspection

- The third full sweep, `sweep3.log`, passed all 1,577 renders across 1,286 scenes with zero skips and 20 repeat probes. It recognized 12 declared alias groups. The installed inventory has 1,278 names. All eight additions cover the agent controls, transcript or edit previews. Nothing was removed. `layout-proof3.log` records 8,292 checks for control containment, 2,585 checks for overlapping pairs and zero errors or Rune warnings.
- The bounds script covers the editor frame, including Checks, and a selection of other controls. It missed a separate problem I found by looking at `sweep3/symbol-fields-table-small-light.png`. On a short window the cross-probe settings painted over the footer and the variant and grouping controls ran off the right. `table-before.log` shows six bad bounds in light and dark. The options now scroll as a column on short windows. The filter and variant rows use their actual available width. The targeted run in `table9.log` passed 21 renders, 15 repeat probes and all 90 bounds checks with zero skips. I also inspected `table9-local/symbol-fields-table-960x640.png`, `table9-local/symbol-fields-table-export-960x640.png` and `table9-local/symbol-fields-table-variants-960x640.png`. The theme scan required an edge fade below 560 points of available table width. This is the only subsequent UI change.
- Extra 960 × 600 inspection included `sweep3/board-footprint-properties-small-dark.png`, `board-setup-layers-small-light.png`, `hotkeys-small-light.png`, `plugin-form-small-dark.png`, `search-pane-symbols-small-dark.png`, `nets-small-light.png`, `symbol-viewer-small-dark.png`, `simulator-dark-small-light.png` and `preferences-small-dark.png`. The extra matrix uses a 600-point height. The focused matrix uses 640.
- `suite4.log` passed 1,261 binary cases with one failure. The writer fixture's immediate retry saw a held settings lock, even though the holder had dropped its handle. Ten isolated replays passed. With a duplicated handle, `lock-case/drop.rs` reproduced WouldBlock and `lock-case/explicit.rs` passed. The fixture now explicitly unlocks, as the settings writer does. The next run was stopped during compilation to include the field table correction. Use `suite6.log` for the final build.
- The latest source scans in `gates7.log` all passed. The KiCad font oracle in `fonts9.log` compared 7,441 board and 4,841 schematic segments. Both maximum coordinate differences and the worst outline boundary distance measured 0 nm.

## Local preview result

The final application run, `suite6.log`, passed 1,286 enabled tests with zero failures. The breakdown is 21 library, 1,262 main binary and three integration cases. Of the 86 ignored cases, 63 carry a release marker. `delivered/ignored-tests.txt` lists each case and its reason. The settings-lock case now passes in the full run.

After the edge fade, `table10.log` passed the 21 table renders, 15 repeat probes and 90 geometry checks. I inspected `bundle/symbol-fields-table-880x600.png` and `bundle/symbol-fields-table-960x640.png` from the final signed preview. At 880 points the rightmost variant action is reachable by scrolling the toolbar. At 960 points it fits on screen. The full sweep preceded this table fix. The final targeted results supersede only its 21 table captures. The other app change after that sweep was in the lock test fixture.

- `evidence.html` compares the installed board with nine views from the native preview in light and dark.
- `delivered/inspection.tsv` links each of 1,641 captures to a PNG and Rune tree. The 16 visually graded groups of four received A for the pictured tasks. The separate 1,577-image sweep has no blanket visual grade.
- `delivered/status.txt`, `delivered/scenes.txt`, `delivered/app-source.sha256` and `bundle10.log` identify the working tree, scene inventory, changed app source and signed binaries. All 204 source hashes were checked against the working tree. No changes were committed or published.

The final workspace check passed all targets with warnings. The network guard reported zero attempts. See `workspace-final.log`. The dedicated Cargo output directory exceeded 10 GiB, so I ran Cargo clean on that directory only. It removed 7,428 files totalling 10.3 GiB. The preview bundle, report and captures remain in the evidence directory.

### Remaining limits

No timing study or physical trackpad and mouse comparison was possible in this headless run. The chosen wheel gain is 1.2× per detent and manual gain is the saved speed divided by five. Pinch follows the event magnification. A user with existing KiCad navigation can keep it. The agent overlay only attributes an individual change when the call and geometry can be matched. Changes with no trustworthy geometry or field comparison keep the summary and explicit review. Checks locates the affected geometry and sheet, but does not automatically switch the active copper layer. A narrow split pauses the second pane. Verification of individual workflows beyond the focused set, including VoiceOver and native dialogs on other platforms, remains open.

## 17 December follow-up · Placement and alignment

The macropad screenshots showed a sheet hugging the right edge, full opacity flashing on hover and a view switch that looked off centre. The proof directory for this pass is `~/kelvin-build/editor17/alignment/`. All project fixtures were private copies.

### Reproduction and changes

- The first three regression tests failed on the preceding build (`red.log`). Opening Place Footprint from the lower palette put its left edge at 608 pt on a 1,440 pt window. The centre was 298 pt too far right. At 960 pt the project title displaced the view switch by 11.42 pt and the middle label sat a further 10 pt to the right. The layers list mounted five default percentages alongside the two mask values.
- Centre the placement chooser in the window. Keep the input still as results arrive and suppress the tool hint and mode chip beneath the sheet. The footprint picker inside a property form stays attached to its field. The bus connection point still comes from the design.
- Reserve the centre before measuring the visible project title. The outer Board and 3D segments share a width. Only nondefault layer opacities mount a label. Columns and Close are named buttons.
- The original wheel test failed on a library below the ninth row (`first.log`). With a real scroll viewport, the next arrow key initially failed to reveal its selection. The key now requests a reveal immediately. The test scrolls 420 pt, checks that row 16 is visible and then follows 18 Down presses. The compact preview hides reference and value placeholders only on the owned display copy of a part with pads.
- The first separate Unfold from Bus check found an empty scroll viewport. Both types of bus gave identical pictures and D7 was missing. See `bus-red.log`. Both chooser layouts now give the rows a fixed-height parent and a filter keeps the height based on the complete set of bus members.

### Pictures and input

I inspected the native light and dark captures in `final/{board,place,select,sheet}-{1440x900,960x640}-{light,dark}.png`. The geometry checks in `measurements.log` measured zero centre error across those 16 captures. The 820 × 524 pt footprint chooser leaves 310 and 188 pt margins at 1440 × 900, and 70 and 58 pt at 960 × 640. The search rectangle matches before and after filtering. The layer eyes stay in their column.

I also inspected `checks/chooser-{columns-small,header,no-results}.png`, `checks/place-footprint-chooser-{3d,browse,recent}.png`, `checks/sheet-chooser-{blocks,empty,footprint,many,none,power,small,tree,units}.png` and `signed/{compact,compact-sheet,compact-place,field,retina}.png`. The chooser scene run rendered 20 images and repeated 17 probes with no failures or skips. The eight source gates passed. The editor and placement screens meet grade A for these headless tasks. The inner preview gets grade B for long descriptions that require scrolling. Tests drove Rune pointer movement, wheel events, filtering and keyboard selection. No physical pointer, trackpad or VoiceOver session ran.

### Final verification

The complete Cargo app run before the bus fix passed 21 library, 1,264 binary and three integration tests with 86 ignored. After the fix the workspace check passed all targets with warnings. All eight source gates passed again. The network guard recorded zero attempts. Ten targeted tests passed and four were ignored. Both bus renders passed their repeat probes. I inspected `bus-after/sheet-unfold-{menu,group}.png` and `signed/{bus,group,select}.png`. All eight D members and all four USB members fit their viewports.

The final ad hoc signed `~/kelvin-build/editor17/Kelvin Preview.app` passed strict verification. Its Board, Place Footprint and filtered R_0603 PNGs matched the measured captures byte for byte. The installed application and source project were untouched. See `suite.log`, `workspace.log`, `delivery-gates.log`, `targeted.log`, `bus-green.log`, `installed.log` and `delivered.sha256` in the proof directory.

## 17 December 2026 · 3D and trackpad follow-up

Evidence lives under `~/kelvin-build/editor17/input/`. I reproduced three failures in `red.log`. Place had 23.86 pt of empty button space before its 16 pt menu. Cancelling a capture posted a toast over the lighting controls. Forty one-point Command-scroll events drove the camera scale from 1 to 0.02209, while a single 40 pt event ended at 0.90909.

The first pass put 3D controls in a single bottom row. View holds camera directions and precise steps. More holds turntable capture and less frequent commands. The Place and Route menus now have 28 pt targets and the text ends 4 pt before the target. The three regressions and two hint tests passed in `green.log`. I inspected the two layouts in `base/{model,board}.png`, then `new/{model,board,small,smallboard,sheet,active,classic,light-small,capture,cancel,split,compact,preview,place,tiny}.png`. These exposed the overlap between the board edge and the new palette and the faint 3D split label in the dark theme. Two-finger double tap failed to recover either camera after a pinch in `redfit.log`.

### Final interaction pass

The second test run caught a relative zoom applied after a reset. The 3D task required a 360 pt pane but the board still spanned 671 pt. The 2D runtime fixture also needed the actual canvas dimensions, supplied by the compositor in a normal render. Once both tests passed I replayed the gestures with animation enabled. The double tap was still in motion at the end of a one-second capture. It now fits immediately. Explicit menu commands retain the camera animation setting.

The five regression cases cover the split targets and fixed button positions, silent cancellation and cleanup, fractional pan and event grouping, and two-finger double tap on Board and 3D. The 3D recovery test now runs with camera animation enabled. The 3D palette retains personal toolbars. The standard row moves the pan and rotation buttons into View. Lighting and display modes move into More in a narrow pane. The selected part and zoom remain in the status bar. I removed the duplicate edit history and save state from 3D.

The Mac replay uses Rune input events, private offline settings and the supplied macropad with a separate TO-92 fixture. The projection and hit checks are in `input/measure.py` and `metrics.log`.

- Place, Route and Wire have 4 pt from the label to the menu target and a 28 × 28 pt hit area. The palette stays in place while routing. Cancelling the footprint picker with Escape leaves 8 pt between the tool hint and the palette. Clicking the label opens the picker. Clicking the arrow opens the menu.
- The 3D palette is 36 pt high and centred to within 0.1 pt in every measured pane. On the 960 × 640 split it occupies 169.34 pt of a 353 pt pane. The Pan submenu names the four directions and shows their keycaps.
- Forty one-point Command-scroll events and one 40 pt event produced a mean absolute channel difference of 0.00185 on a 0 to 255 scale. After zooming in and panning, zooming out, or fitting twice, three 3D captures matched the initial fitted image byte for byte. A pinch and a following double tap in the chooser restored the projected part with a mean absolute channel difference of 0.021.
- I inspected the light and dark captures at 1440 × 900 and 960 × 640, plus the Retina detail. I grade the measured controls A. Real finger pressure, inertial scroll, accidental input and the user's hardware settings remain open. A synthetic event cannot establish how it feels on a particular Mac.

The final pictures are under `input/verified/`. I inspected `{model,model-dark,model-retina,small,light-small,classic,split,compact,tiny,board,board-dark,board-retina,smallboard,smallboard-light,sheet,sheet-dark,sheet-wide,sheet-wide-dark,active}.png`, `{views,pan-commands,more,narrow-menu,lights,primary,place,place-near,place-menu,route-menu,capture,cancel,cancel-done}.png` and `{pinch,pan,orbit,zoom,zoom40,fit,fit-again,fit-wide,boardfit,sheetfit,plain-pan,preview,preview-fit,preview-zoom}.png`. For the stock board I inspected `scenes/3d-{appearance,ortho,zoomed,selected-model,switcher,menu,warm-desk,parts-hidden}.png`.

The ad hoc signature passed strict verification. The preview was swapped in place, preserving the old bundle at `input/preview/Previous.bundle`. The signed `{macropad,place,place-near,preview-fit,model,small,split,orbit,zoom40,fit}.png` match the ten verified frames byte for byte. The Mac application in /Applications was left alone.

### Verification

- `suite.log` records 21 library, 1,267 app binary and three integration passes. No tests failed. The runner ignored 86, including release and desktop tests.
- `render.log` records 41 passing model3d tests, two ignored release sweeps and 76 tests outside the filter.
- `scenes2.log` records 59 selected 3D scenes rendered, 20 probed, no skips and no failures. Both identical groups are declared aliases.
- `endgates.log` records passes for theme-check, file-size, test-bar, comments, dead-pub, dup-fn, swallow and network-check. `delivered.sha256` records the signed executable. `look.html` compares the actual 3D and Board windows and toolbars.
- The final Cargo workspace check passed all targets with warnings in `endcheck.log`. The dedicated `target-ui17` cache exceeded 10 GB. Cargo clean removed 10.5 GiB. I verified the preview signature and checksum again after cleanup.

### 2026-12-17 · Palette menu alignment

Grade A for the inspected split buttons. Evidence lives in ~/kelvin-build/editor17/chevron. In before/place-menu.png the arrow sat 4.15 pt left of centre and the popup cleared the toolbar by 2 pt. In signed/{place,route,zone,wire}-menu.png the largest centre offset measured 0.16 pt. Each menu aligns with the left edge of the whole control and clears the toolbar by 6 pt. The arrow retains its separate 28 pt square target. I inspected the four menus and Place at 1440×900 and 960×640 in both themes at 2× ({1440x900,960x640}-{light,dark}/place-menu.png).

Scripted clicks on Place and Route opened the chooser and started routing respectively. Escape dismissed the Place menu. All six signed replays matched the build byte for byte. Five toolbar tests passed, zero failures. The updated preview passed signature verification. No physical trackpad pass.
