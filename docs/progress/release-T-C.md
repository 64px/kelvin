# Release 0.2.0, group T-C (tools, keys, convenience)

Previous lead: `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A0ccfb9ed-2821-41ca-b222-cfb3d4d264c4` (Claude Sonnet 5.5, MacBook). Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
[Kelvin T-C · board setup and KiCad controls](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ad75528e7-1125-48fd-aa1f-ca9006189ded) resumed on Astra High, 2026-12-12. Work on `t-c/batch` at `~/Honey/kelvin-wt/int-T-C` using only `seat-app1`. The orchestrator takes the verified SHA.
Build: `PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-T-C 'export KELVIN_REF=D:/kelvin/ref; <cmd>'`; exit 76 = busy, retry. The repo is not rustfmt-formatted: never run rustfmt.

## Packages

| Id | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- |
| T1a | handed to the orchestrator in batch 1 (done/T1a.md) | lead | `int/T-C` | 1 |
| T1b | done, batch 2 | `...tc-lane-t1b-1` | `t3/tc-T1b` | 2 |
| T1c | done, batch 2 | `...tc-lane-t1c-1` | `t3/tc-T1c` | 2 |
| T3a, T3b, T3c | done, batch 2 | `...tc-lane-t3-1` | `t3/tc-T3` | 2 |
| T2a | done, batch 3 (T2b joins the lane later) | `...tc-lane-t2a-1` | `t3/tc-T2a` | 3 |
| T2c | done, batch 3 | `...tc-lane-t2c-1` | `t3/tc-T2c` | 3 |
| C1 | done, batch 4 | `...tc-lane-c1-1` | `t3/tc-C1` | 4 |
| T4b | done, batch 6 | `thread:delegated-task:command%3Amcp%3Ae241c5f0-92d1-4b08-8036-888aca275e3f%3Adelegate-task%3Atc-lane-t4b-1` | `t3/tc-T4b` | 6 |
| C3 | done, batch 8 | `thread:delegated-task:command%3Amcp%3A1cc5e1c7-f365-4a4b-8f04-7d6555e5f2a3%3Adelegate-task%3Atc-lane-c3-1` | `t3/tc-C3` | 8 |
| C2 | verified, batch 10 | `thread:delegated-task:command%3Amcp%3A8691df8e-7c80-42ab-a53a-8ba433861151%3Adelegate-task%3Atc-lane-c2-1` | `t3/tc-C2` | 10 |
| C6 | done, batch 9 | `thread:delegated-task:command%3Amcp%3A8691df8e-7c80-42ab-a53a-8ba433861151%3Adelegate-task%3Atc-lane-c6-1` | `t3/tc-C6` | 9 |
| T2b | done, batch 8 | `thread:delegated-task:command%3Amcp%3Aab13b48e-740d-4505-b8ab-33c95f235f7b%3Adelegate-task%3Atc-lane-t2b-1` | `t3/tc-T2b` | 8 |
| T3d | done, batch 7 | `thread:delegated-task:command%3Amcp%3Aab13b48e-740d-4505-b8ab-33c95f235f7b%3Adelegate-task%3Atc-lane-t3d-1` | `t3/tc-T3d` | 7 |
| C4 | batch 11 in review | tc-C4 | `t3/tc-C4` | 11 |
| T4a | separate T4a worker, integrate after O2a | | | |
| C5 | batch 11 in review | tc-C4 | `t3/tc-C4` | 11 |

Lane ids are `thread:delegated-task:command%3Amcp%3Aad877be2-3b05-4573-b391-6500097279ee%3Adelegate-task%3A<id>`.

## Decisions

- T1a: a Move cancels on a cancelled release only when it saw the button down (`button_down`), which covers drag-started moves and an M-key move with the button held; a stray release from an older press leaves it.
- T1a: `selection_tool` drops a running dialog pick without restoring the dialog (as before); a tool start restores it through `pick::cancel`.
- T1a: Delete, zoom area, drill and grid origin, reference and sheet placement starts also switch tools, beyond the files the package lists.
- `file-size` lets no listed file grow (`shell/mod.rs` is at its 3716). New code goes into new files (T1a: `tools/lifecycle.rs`, `selection_prune.rs`); batch 2 must keep `shell/mod.rs` at or under 3716 after the T1b and T3 `mod` lines.

## Batches

- Batch 1: T1a at 2d496c1ae.
- Batch 2: T1b, T1c, T3a-c. Assembled on `t-c/batch`; `int/T-C` moves only to verified commits (batch 1's merge picked up unverified lane merges from the branch tip).

- Batch 3: T2a, T2c with lead cleanup. Mac build seats closed by the orchestrator (disk floor): build on the PC seats only.
- Left for later: the macOS-only pan arm of `a_precise_scroll_zooms_when_the_pan_switch_is_off` has not been seen failing.

- Batch 4: C1. After it, all nine other packages wait on groups W (W1B, W3A, W3B, W3C) and O-L (O2a, O3a): T2b (O3a, W1B), T3d (O3a), T4a (O2a, O3a, T2b), T4b (W3A), C3 (W3C, W3B), C2 and C6 (C3), C4 (W3C, C2), C5 (C4).
- Batch 5: two app tests the orchestrator's full run found failing on v02. Neither was a code fault: `view_control_tests` expected the pointer warp without W1A's title bar (window y is canvas y + `frame::BAR_H`), `symbol_text_tests` clicked on a never-sized canvas, 6.4 m out, which S4a's 2.1 m length limit now refuses. Both tests changed and seen failing. W3C is in v02; C3 still waits on W3B.
- Batch 6: T4b. The five app tests failing on it also fail on v02 without it (W3A; the orchestrator routed them to W).
- Paused by the owner 2026-12-10 15:3x, resumed 2026-12-12: C3, T2b, T3d resumed in their threads; int/T-C merged v02 7374df6b6; the seven finished lanes' worktrees removed (branches kept). Order: C3, T2b, T3d, then C2, C6, C4, C5; T4a after O2a is fully merged.
- Batch 7: T3d with three lead fixes (highlight offsets, KiCad key note on menu hits, menu hits only where the command is listed).
- Batch 8: C3 and T2b with lead fixes (cancelled DRC, simulator key routing, per-platform differences list, key names off the Mac).
- The PC seat lock failed once on 2026-12-12: compare `git rev-parse HEAD` at the start and end of a run, and treat exit 77 as no result.
- Batch 9: C6 (advice rows) with copper shapes counted. Step 4 (via aspect ratio) skipped: no house page gives a plain figure.

## Seen in batch 3

- Ember lanes pack several statements or match arms onto one line to get under `file-size`. Reject it in review: move code to a new file.

## Seen in batch 2

- Lanes that build nothing sent tests that did not compile or did not hold on the real board. A batch needs a green run, then the fail-first runs.
- A lane that touches a full file (`shell/mod.rs`, `keymap.rs`, `tools/mod.rs`, `tools/draw.rs`, `sheet_draw.rs`) must put new code and tests in new files.

## Batch 10 recovery

- At `080fc0bbc` the previous run passed 1,120 app tests and 64 engine fab tests. All five deliberate breaks in untracked `tc-red.py` failed their intended tests. Leave the script untracked. File size failed on 1,001 lines in core/mod.rs. Theme check reported two problems. The 960×640 captures clipped both menus and hid Create on a long template.
- `c81b6f7c1` keeps the prior fixes. `d0a152ef9` brings in W4B and migrates the creation notice. The next run also checks the saved preset on copy, the file permission on the source and the template layout. T4a waits for the rest of O2a in `v02`.
- PC snapshot `42c83b56e`, same SHA at exit. Both new negative checks failed as intended. After saving the copied preset and restoring the missing filename, 8 engine and 5 app tests passed. File size reported 0. Theme check flagged the two synchronous apply calls in new.rs. `92716918a` moves the work to form_export::off_the_frame and records the one remaining worker call in the frame budget.
- Judged the seven PNGs under `C:/kelvin-build/tmp-v02-seat-app1/tc-b10-42c83b56e` (local `target/tc-b10-42c83b56e`). Both sizes show complete fields and Create, the template hint and the named preset in the preview. The copper-to-edge warning wraps its unit. The constraints match JLCPCB. The blank app-created board cannot export an image because it has no geometry. Next proof uses a scratch copy with an outline.
- Resumed after the 19:51 disconnect. PC HEAD still matched `316df29986e899bde5a973f787e38d8e57d52af3` at 21:24 with a clean crates tree and no active T-C lock. Logs under the same scratch directory report 0 theme and test-bar problems, agent-text ok, 2/2 plugin policy and 8/8 engine cases. The interruption came before worker-red.log. Resume from the worker mutation and CLI, skipping the completed steps.
- C4 and C5 arrived together on `t3/tc-C4` at `27e3e2f65`. Integrate after C2. The code predates W4B, introduces a command that contacts the symbol library and needs a policy entry, and splits a core helper already moved in C2. Small recovery scripts are local under ignored `target/tc-proof`. Always check seat-app1 before reusing a script. Use ~/kelvin-build/release-exec/inbox/show T-C for coordination.
- Snapshot `e8034a2506ba`, unchanged at exit 0. Turning off the worker failed the queued-job assertion. Restored, 5 app tests passed. MCP showed Power and Default with AUTHOR=Ada. Preview of 10 fab rows changed nothing, apply changed 4 items, and preview again showed all eight numeric rows set. The empty board refused to draw. Its copy with just an outline exported 12 files with 0 errors and warnings. pic_programmer roundtrip was 10 identical, 0 legacy, 0 failed. The direct Apply reply puts a nested stackup object before the rows. Remove it and check the first result in batch 11.

## Batch 11

- C2 batch 10 handed to root at `816be54e0710716c190843a16b4fd9f362cf389b`. The C2 follow-up in fab_apply.rs drops the stackup helper’s output so direct Apply returns only the row list. This change stays separate from the C4/C5 merge commit.
- Merging `27e3e2f65` on `t-c/batch`. Kept the C2 Named split, retired the duplicate describe split, kept W4B feedback and lowered file-size entries. The inspector now feeds the scene. The placement test checks actual symbol fields. Added the power library operation to the plugin gate. The new T4a worker owns implementation. Integrate that handoff only after O2a lands.
- Seat order after C2 is O-L, A-3, then T-C. Proof scripts in local ignored `target/tc-proof` concatenate appmut.sh, appmanual.sh, c2followproof.sh, checks.sh, scenes.sh and gates.sh under the seat wrapper. Logs go to `C:/kelvin-build/tmp-v02-seat-app1/tc-b11-27e3e2f65`. The manual probe edits the seat copy only and restores the source before building the scenes.
- On resuming at 23:21, the interrupted job had never acquired app1. A-3 finished first. The next T-C run started at 23:39 with PC snapshot `6bce5b67ac57`. The rule guard mutation failed with “copied: rules file” instead of “kept: target already has rules”. Dropping take_output made three cases return 2 results instead of 1. Restored engine run passed 17/17.
- App mutations failed on PinNotDriven, a duplicate offer and an empty Device:R footprint. All three restored tests passed. The markers probe added VPP at angle 0. The temporary C5 probe moved C10 alone, then compared Undo to the board before DRC. The log shows zone.merge_filled between those two points. Repeat with refill off and compare the board after DRC before judging Undo. Use target/tc-proof/silk-retry.sh after O-L and A-3. T4a handoff is `7efce8fc7` after O2a. Keep the O-L handler, apply docs/progress/release-T4a.md then the inbox T4a-shell.patch, reconcile file lengths and verify the four deliberate breaks.
- PC snapshot `6bce5b67ac57` unchanged through exit. Six app and one policy check passed. ERC matched 2/2 and model roundtrips matched 3 schematic and 38 board files. Comments passed. Seven direct xtask calls stopped before scanning because KELVIN_KICAD_CONFIG was missing. The retry exports it. The outside-project MCP copy was correctly refused. Retry inside pp.
- Inspected all nine scene PNGs. C13 clears pad 1, and the inspector offer names the right part. The first flag labels overlapped R22 or clipped. Commit `eb3af1ec7` uses collision-aware field placement and lowers the scene zoom. Released app1 to O-L then A-3. The single retry queue uses target/tc-proof/queue-retry.zsh and retry.log. At root integration keep W7 keymap/import.rs and remove duplicate hotkeys.rs per inbox/R0c-TC.
- PC `c209a8028bdc` passed both flag engine tests, C2 in-project MCP and the saved C5 probe. One-Air-Max went from 16 to 12 silk_over_copper and 21 to 12 silk_overlap. All other codes held. See done/C5.md for all three boards. Inspected tc-b11-final, R22 now clear in all four views. Moved the sample away from the sheet border in 2955d9e53. The C4 save probe hit Windows access denied overwriting an old scratch copy. Use a unique directory each run.
- Comments, test-bar, file-size, dead-pub, agent-text, dup-fn and swallow passed. theme-check flagged frame work in checks.rs, checks/edit.rs and footprint_offer.rs. Routed the menu fixes and default acceptance through engine_send_checked, kept offers while the engine is away and moved scene commands through engine_call. No budget change. PC `98ed875f315a` caught a missing comma, fixed in `87891aee2`. Root acquired app1 at 00:45, O-L has G6 next. Only queue-fresh.zsh is active, writing fresh2.log after both. It runs temporary worker probes on the PC, restores the source, then checks four app cases, nine scenes and source gates.
- At `f9d47debfffd`, checked worker probes passed 2/2 for the VPP flag and single C10 move, including Undo. New conflict tests both reproduced worksheet replacement with the guards disabled. Restored engine passed. Restored app passed 7/8 including both byte checks, with a mixed Windows separator mismatch in the diagnostic assertion. Commit f4cf99577 contains the shared copy plan and app approval check.
- At `3008694bfa4e`, disabling the new same-file guard left a partial project. Restored engine passed both cases. Commit 51b612360 includes the guard and platform path assertion. PC scratch tc-b11-copy-6612, local target/tc-proof/last.log. O2a landed on v02 2f49e8b69. Root cleared T4a after the combined C2/C4/C5 submission.
- Batch 11 app passed 8/8, engine 2/2, seven source checks green and no changes to the PC snapshot at exit. Judged all ten tc-b11-copy-6612 PNGs. The menu and result scenes need recapture after clearing the setup deletion toast. Use target/tc-proof/t4a.sh with root-approved base 0869b0b0c including O2b. Check disk before the next run.

## Batch 12

- Batch 11 submitted at `a479d0e82`. Merged root's `0869b0b0c` as `cfe00c3f9`, retained the shared W7 import module, C2 fab controls with the path picker and checkbox, palette commands and board scenes. Merged `7efce8fc7` in `c990bb268`. Kept the O2b demo copy callback in receipt.rs and changed the imported tuple, including the no-keys fixture. Preserved the hints switch and applied the habits after first-run reload. The shell patch needed selective application because keymap/platform.rs and stage.rs already owned parts of the split. Lowered the file-size limits to measured lengths.
- Root reserved app1 at 01:58:50. Do not acquire until expressly released. No active T-C job. New C2 hard-link guard and test are uncommitted pending proof. The global identity helper stays unchanged. The copy plan indexes existing destinations using same-file 1.0.6 from Cargo.lock and checks every source before writing. The deliberate break bypasses this index. Local target/tc-proof/hardlink.sh then t4a.sh are ready for one PC job after the hold, with KELVIN_REF, HEAD guards and a disk check. Preserve tc-red.py. Verify the mutation logs, five PNGs, focused app tests and source gates on the merged tree. Send the hard-link commit separately for root to cherry-pick.
- Root transferred the batch to seat-app2. The first run started with 38,340 MiB free. Snapshot `270991d8ba8b584b487ae5a6526668340524d618` reproduced cross-source worksheet damage with the identity guard bypassed. Restored 20/20 engine tests passed. Commit `b6ea9cd2460189564fccf1650f58357a7a526d88` is separately cherry-pickable after batch 11. Fixed the missing scene qualifier and Spring conversion in `f9677606c`.
- The app-only run started with 21,153 MiB free at snapshot `ce56cf39a99e5627588fc82561e697f7b19b6f4e`, unchanged at exit. Four deliberately broken cases failed, 22/22 restored passed. Judged manager-new-fab, manager-new-fab-user, checks-power-flag-menu, checks-power-flag-added, palette-work-like, preferences-mouse and preferences-invalid in C:/kelvin-build/tmp-v02-seat-app2/tc-b12-app. Both project controls and the path picker are visible. Setup no longer hides the flag action. See done/C2.md, done/C4.md and done/T4a.md. The PC retains logs and U-3 evidence. Local summaries are target/tc-proof/run12.log and app12.log.
- Comments, file-size, test-bar, dead-pub, dup-fn and swallow passed. Theme flagged only the two receipt.rs decimal formats already assigned to root. Keep root's words and format_ms fixes. No further T-C jobs. App2 released to root at 02:22:04 UTC. The Windows run leaves the macOS wheel branch untested. The template preflight cannot exclude a concurrent external path swap.
