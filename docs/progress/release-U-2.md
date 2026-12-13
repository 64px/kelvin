# Group U-2: Screens, shared parts, copy, themes

Lead: Astra 6.3 Low on the MacBook Pro, branch `int/U-2`, symlink `~/Honey/kelvin-wt/int-U-2`. Seat `seat-app2` only. Orchestrator thread `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Resume from: this file, `docs/plans/2026-12-09-release/LEAD-BRIEF.md`, `EXECUTION.md`, the packages, `done/U1a.md`.

## Packages

| Package | After | State | Lane task id suffix | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| U2a | nothing | in batch 2 | `u2-lead-U2a-1` | `t3/U2a` | 2 |
| U2b | nothing | merged in `v02` | `u2-lead-U2b-1` | `t3/U2b` | 1 |
| U2e | nothing | merged in `v02`, 5b in batch 2 | `u2-lead-U2e-1` | `t3/U2e` | 1 |
| U3a | U1a | 135 rows in `v02`, 56 in batch 2 | `u2-lead-U3a-1` | `t3/U3a` | 1 |
| U2c, U2d | U2b | in batch 2 | `u2-lead-U2cd-1` | `t3/U2cd` | 2 |
| U2g | U2b | in batch 2 | `u2-lead-U2g-1` | `t3/U2g` | 2 |
| U2h | U2b | in batch 2 (U1d waits on it) | `u2-lead-U2h-1` | `t3/U2h` | 2 |
| U2j | U2b | in batch 2, frame record in 2345ebf1b | `u2-lead-U2j-1` | `t3/U2j` | 2 |
| U2f | U2a | integrated at `5bfa6c7a9`, reviewed below | `u2-lead-U2f-1` | `t3/u2f-numbers-units-names` | 3 |
| U5 | U2b, U2d | integrated at `231096a0f`, reviewed below | `u2-lead-U5-1` | `t3/U5` | 3 |
| U2i | U2a | 217 sites at `d95cb8e7d`, reviewed below | | `int/U-2` | 3 |
| U3c | W4A, W4B, U3a | integrated at `4b14c478d`, reviewed below | | `t3/kelvin-0-2-u3c-u3d-u3b` | 3 |
| U3d | T2b (T-C) | integrated at `4b14c478d`, reviewed below | | `t3/kelvin-0-2-u3c-u3d-u3b` | 3 |
| U3e | U3a | merged in `v02`; its two red engine tests are fixed on `int/U-2-fix` | `u2-lead-U3e-1` | `t3/U3e` | 1 |
| U3b | U3a, U3d | integrated at `4b14c478d`, reviewed below | | `t3/kelvin-0-2-u3c-u3d-u3b` | 3 |

Group U-3 waits on U2b, U2d, U2e, U2f, U2g: those come first.

## Decisions

- U3a starts now and leaves out the rows in files that U1b and U1c own and in `shell/confirm.rs` (U2e); a second pass does them once those are in `v02`.
- U2e leaves out step 5(b) (the detail card in `shell/checks.rs`): W3B rewrites that file. The lead does it once W3B is in `v02`.
- `disabled_with` is for hand-built controls only; kit buttons dim themselves, so U2e's kit-button sites keep `.disabled(true)` + `.help(reason)`.

## Earlier findings

- Batch 1 sent: merged with v02 `1abee5de3`; build ok, app tests 184, engine 39, plugins 1, cli 1; gates 0 except dead-pub 1 (`set_panic_in_undo_for_test`, v02's).
- On v02 itself: the two `lifecycle_tests::esc_during_a_held_*` drags fail (at `8a1074eed`); `appearance-dark-dialog` renders a clock time and differs between runs.
- MacBook disk is under `lane-cargo`'s 12 GB floor since 13:00: no Mac builds.
- Checked U2b, U2e and not fixed: checked radios and switches are still accent orange (taste call, the app's own toggle does the same); `draw-menu` status rail text ran into the Selection Filter (resolved on the merged build, inspected at native size); a dialog with an empty page's own primary beside OK has two filled buttons (`schematic-setup-textvars`, as U2b step 4 asks).
- Calculator error rows put a full sentence into a narrow output field (`calculator/panels/*`, strings the table mandates): not seen on screen; for the audit at the end.

## 2026-12-12

- Paused 2026-12-10 15:30 by the owner, resumed 2026-12-12; then a network outage 12:07-12:11.
- `int/U-2-fix` (from `v02`): the two engine tests red after U3e; a refused batch step keeps its reason in the app's toast (`words::clean` dropped the clause that named the command); theme-check 37/34 muted values back to 34.
- `int/U-2`: merged `v02` `0d77eda7e` onto U1a-U1c's one dialog shell (16 conflicts); U2d's fades, U2a's path field, U2g's busy rows and U2h's pin-side placement kept (`dialog_shell::dialog_at`).
- Finished lane worktrees removed (the MacBook has about 28 GB free); branches kept.
- Seen on `v02`, not from this group: the Checks tab prints a wall-clock run time, `board-setup-import` prints a temp path, three 3D scenes and `remote-symbols-signing-in` differ between two renders.

## Batch 2 integration, 2026-12-12 evening

- Preserved the frame notes from `b1281c413` in `2345ebf1b`. The previous run's `batch3.log` covers batch 2 before the U1c and W4B merges. The build passed, 344 binary tests and 2 library tests passed, 22 ignored. The two bare simulator shortcuts that failed theme-check were fixed in `b1281c413` (199/199). The symbol-checker-clean process exited with -1073741819 once, then all 12 renders in six paired scene runs passed.
- Merged `v02` at `58487a06a` into `dd4c969de`. Resolved 25 conflicts, keeping U1c's frame and modeless controls, U2h's anchor placement, U2a path fields, U2d scroll fades and W4B feedback. The merged dialog code has 175 bare truncations. U1f fixes the date in the statistics report.
- Compare eight valid workspace-sync-split pairs per curve on the same `b1281c413` source. Read `$TMP/u2-ease-b1281-143006` on seat-app2. The first four panel pairs differed twice. Attempt 5 exited with -1073741819 before the first frame.
- Next, verify the merged build and scene fixes. U2e step 5b and the remaining U3a rows are unblocked. The parent owns the handoff from U2f, U5, U3b, U3c and U3d.
- Applied the 56 deferred U3a rows to the new dialogs and confirmations. Updated the duplicate COPY-0249 in setup. Pending the pooled seat build and snapshots.
- U2e 5b is in the working tree for mutation testing. Delete has danger text, a 24 pt gap and a one-marker undo tied to the toast and the current revision. The Checks summary replaces the detail footer when nothing is selected. List filters now use the same Enter guard as the dialog.
- U5 arrived at `801d40d68`. Merge it after batch 2. Keep U1c's dialog frames for remote symbols and symbol viewer, and keep the dimension fallback with U5's fully opaque ink. Three conflicts in the trial merge.
- Seat-app2 held by int-U-3, int-R-1 and u3-batch2 in succession. The A/B continuation retries exit 76 once per minute. The parent has the seat request.
- Rechecked the saved batch renders under `pc/b3/shots`. In grid-menu-small the popup covered the current grid value. Anchored it to the actual rail control in `14501dde4`. Include grid-menu at both sizes in the rerun.
- The parent routed U2f and U3c, U3d and U3b for batch 3. Preserve the current field controls, convert the workspace and zone fill exceptions to say, and keep the display layer names on the kit checkboxes. Then apply U2i, recalculate its 175-site inventory after the merges, and run the pooled tests, mutations and U5 matrix.

## Recovery after the connection failure

- At 21:24 no U-2 process was running. `47e0434d3` contains the Checks and confirmation fixes. The two extended tests remain uncommitted until their mutations run. The earlier 57 scene filters wrote 142 PNGs, skipped 0, probed 133 and reported 6 failures. Reviewed all 142 saved frames in `pc/b3/shots`. The failures were the two Checks timers, two statistics dates, a split-view difference and a missing symbol-checker-clean PNG.
- The PC retained four valid panel pairs, with hashes `92e7d5ffae5d8877` and `4b7cfc813ca70d52` on attempts 1 and 3. Both frames matched the first hash on attempts 2 and 4. No spring run or merged check had started. The seat request now checks for a free slot before syncing.

- Completed the easing comparison at `b1281c413`, seat-app2, `$TMP/u2-ease-b1281-143006`. The app used the checked-in panel curve for eight pairs and `DRAWER.sample` in dock.rs for eight pairs. Only the latter expression changed. Inspected all 16 primary frames and the different crops. Panel had 2/8 mismatched pairs (1 and 3), spring had 0/8. Excluded the panel process that produced no PNG. Across the 16 panel images, SHA-256 prefixes were 92e7d5ffae5d (10), 4b7cfc813ca7 (4), f2dc6cc3ba81 (2). All 16 spring images had 4b7cfc813ca7. The first hash has a soft board, the third a soft schematic. All three match outside the drawing areas. These sequential runs do not isolate GPU load. Restore check passed before the merged run at `$TMP/u2-b2-160968`.

## Batch 2 proof on seat-app2

- The source of 8f708ffa1 ran under PC snapshot 577e96abb at `$TMP/u2-b2-160968`. The debug app built. Breaking Escape, reduced motion and marker restoration failed all four targeted tests. After restoration 96 tests passed, 0 failed and 2 were ignored (release VRML and desktop plugin directory). The theme scan reported 175/175 bare truncations, 4/4 path fields and 0 problems. File size and comment checks passed.
- Twenty scene runs produced 37 primary renders, 35 probes, no skips and no failures. I checked grid-menu and grid-menu-small, checks-drc and its selected variant, checks-detail, checks-excluded, both board-statistics screens, confirm-*, symbol-libraries-migrate, both sheet-sync and edit-advanced-config views, destination-relative, rule-editor-unsaved, check-job-drc and eight workspace-sync-split pairs. The Checks time and statistics date now agree. The grid popup clears the value. The eight split pairs gave one SHA-256 prefix across all 16 images, 4b7cfc813ca70d52. Kept panel easing. See done/U2j.md.
- Reviewed 32 direct renders under shots/. The trees had 0 warnings and no offscreen footer actions. Menus and rail modes covered context-zoom, context-footprint-editor-zoom, symbol-actions-flyout, wire-tool-menu, draw-menu, via-menu, tune-menu, draw-zone, draw-zone-settings, context-select, draw-via-nets, checks-menu, schematic-tools-flyout, gerber-high-contrast, gerber-dcode and board-zone-triangulated. Checked fields, controls and footers in board-setup, sheet-chooser, symbol-libraries, embedded-files, render-job-invalid, symbol-pin-table, preferences-mouse, bom-dialog, gerber-print, footprint-3d-models, select-3d-model, pcm-repositories, job-copy-files, symbol-library-fields, symbol-library-references and dark control-states. The Gerber card repeated the file name. In 32c4ec706 the footer shows the fallback only when the input is empty.
- U-3 reported a Browse panic. f618967f3 chooses by job type, uses the query extension and handles empty file lists. Running a regression test against the original Browse handler before committing the test.

## Batch 3 integration

- Batch 2 ends at `1d778ec2e`. Its picker test remains unstaged until the PC has reproduced the indexing panic. The Gerber Print footer also needs its final screenshot. Use one PC run with batch 3 for both.
- Merged v02 at `e60042545`, U5 at `231096a0f`, U2f at `5bfa6c7a9` and U3c/d/b at `4b14c478d`. Kept the shared dialog frames and footer, dimension preview fallback, kit layer checkboxes, 96 pt thickness and 52 pt lock columns, unit suffixes and the two say calls. Counted 47 decimal and 95 glossary entries.
- `680fa9f67` grouped the two paste scenes in scene_table/stage.rs and kept the unit parsers in model.rs. The file-size list shrank in four places. U2i inventory and controls start at `35b3a2e4b`. The old scan missed 42 labels after test attributes, next to other labels or in chrome.rs. The 217-site sweep ends at `d95cb8e7d`. The new scan requires help on the same element. Rustfmt parsed all edited Rust files, and git diff --check passed.
- Recovered after interruption at 23:21. Seat-app2 order is U-1, U-2, U-3. No U-2 job or new batch logs were present. The saved 96-test results and 32 direct screenshots remain on the PC. Next run the combined picker and batch proofs in the package records. Check for unexpected changes to names, unit precision, saved offsets, dialog fit and the 40-scene matrix.
- At d16c820ee removed two duplicate tooltip assignments and separated the 3D layer description from its cut label. U-1 held the seat for several runs from 23:21. A short gap at 23:59 ended in exit 76 before the build started. No U-2 run to duplicate.
- Merged v02 27f9ec1ac in 87ba32d53. Preserved W5B focus and flash visibility, U5 inspection dimming and U2h active tool labels, counting their space in the toolbar layout. Retained the shared panel motion and exported MIN_CANVAS_W. Include split layout tests, the split toolbar shots and workspace-sync-split in the pooled proof.
- When R0c lands, use the shared net_name::display_net for card endpoints and panel and review labels and filtering, retaining stored IDs. The parent left a reference in inbox/R0c-U2. Do not substitute an earlier stage.rs over the current flash logic.
- PC snapshot 11feb7174 stopped at a borrowed substitution value passed twice by reference. Fixed in 9b6ea81c9. Snapshot d1b2a377f in seat-app2 scratch u2-u5-16705 built in 73 s. The seven deliberate app mutations each failed their named test, including the empty job picker indexing panic. Restore tests, probes, scans and scenes follow in the same job.
- Integrated c4cb50797 at 3a3b685f1 and 4771f8b3d at d44b46fd0 while the PC ran. Kept decoded router labels and endpoints, shared progress, split and flash helpers, anchored chooser placement, column popovers, inline settings and unit fields. f3a46f39c makes Stop visible and checks Discard while stopping. Rerun merged app, focused scenes, gates and tests after the first job. Current U-2 seat goes to U-3 next.
- Batch 2 ready through 1d778ec2e. PC d1b2a377f restored 54 app checks and 1 renderer check, all passed. Picker regression committed as a519173fb. Seven scripted paths and nine screenshots confirmed Browse, the Gerber footer and the empty agent message. Both glossary mutations failed and both restored tests passed. Gate probes caught all four violations. Restored words 95 allowed, comments and file-size clean. Theme scan found four new hand-formatted dimensions in footprint_viewer/mod.rs, 51 against 47. Fix before batch 3.
- Inspected 92 direct PNGs and 35 seeded pictures, including native detail crops. No warnings or escaped net names in their trees. Of 22 seeded probes, 3d-capture-progress differed on the board and vcs-error expected obsolete raw Git text. Rerun both. Fixes through 489b315d6 cover the VCS check, 960×600 plot label collisions and inspector and plugin widths. Matrix review underway. Builds run only on seat-app2.
- Small matrix review found cropped Passive labels in Symbol Library Browser and a unit ending at x966 on a 960 pt window. 4c28957e3 uses the canvas viewport and the rendered symbol bounds. b283b4c42 shares inspector width. 489b315d6 also fixes two oversize actions and the Fab Bundle link. Next verify all three on the merged branch.
- Matrix complete on d1b2a377f, 240/240, no skips or failures. All reviewed. PC b439e6e4a from f6804f1d2 in u2-u5-23705 started the targeted merged checks. Release the seat to U-3 and signal root once the repairs are verified.

- Merged b439e6e4a passed 52 app tests, 0 failed, 1 ignored release-only real router run. That includes the import, board lock and picker regressions. Inspected 28 direct and 44 seeded renders. The console, symbol preview, coordinate suffixes and VCS check are fixed. Four captures share the same progress strip, SHA1 prefix 300058bc84. Both 3D repeats differed only inside the board preview. Root has the report. No Mac run.
- Final source 78933dfc9 on PC snapshot 73dea5eb1 in u2-u5-26582. After R0c and U1d, fixed four missing fades, used the engine formatter for R0c precision and removed two stale glossary exceptions. Theme-check passed with 47 decimals, 4 path exceptions, 0 raw net names and 0 bare truncations. Words passed with 93 allowed, file-size 0 problems, comments 0 forbidden. All six direct pictures and ten via renders reviewed. Four via probes passed.
- Final via, hint, board lock and inspector tests passed 8/8. Released seat-app2 to U-3. The six batch 3 packages are ready. Root owns the 3D renderer issue. PC evidence under C:/kelvin-build/tmp-v02-seat-app2 has u2-u5-16705/3d-capture.log and u2-u5-23705/3d-capture-progress.log. Under each run, pairs/<log stem>/ and its probe/ contain 3d-capture-progress.png, .json and .err.
