# Release 0.2.0: group W (the window)

Batch 7 lead and builder: [Kelvin W · split view, keys and project memory](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A15c8c770-0454-411e-ab5b-eb5e627fe950) (Astra 6.3 High).
Previous lead: Sonnet 5.5, thread `thread:delegated-task:...a18e7428-7288-4b69-a754-184766951023`. Orchestrator `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Branch `int/W` in this worktree (`~/Honey/kelvin-wt/int-W`). Seat `seat-app1` (shared with T-C and O-L). Brief: `docs/plans/2026-12-09-release/LEAD-BRIEF.md`.
Resume from this file.

## Packages

| Package | Builder | State | Lane thread | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| W1A | lead (Sonnet) | done; batch 1 (follow-ups in batch 2: search field, spacing tokens, file-size) | this thread | int/W | 1 |
| W3C | Ember | done; lead fixes | `...W-lane-W3C` | t3/W3C | 2 |
| W1D | Ember | done; lead fixes | `...W-lane-W1D-1` | t3/W1D | 2 |
| W1B | Ember | done; lead fixes; macOS code compiled on the Mac by the orchestrator | `...W-lane-W1B-1` | t3/w1b-native-menu-bar | 2 |
| W3A | Ember | done; lead fixes; batch 3 sent (61e3af5b9) | `...W-lane-W3A-1` | t3/W3A | 3 |
| W1C | Ember | done; lead fixes; merged into int/W, tested; its macOS code not compiled | `...W-lane-W1C-1` | t3/W1C | 3 |
| W3B | Ember | done; lead fixes; batch 4 | `...W-lane-W3B-1` | t3/w3b-checks-panel | 4 |
| W3D | Ember | done; lead fix; batch 4 | `...W-lane-W3D-1` | t3/W3D | 4 |
| W5A | lead (Sonnet) | done; batch 5 sent | this thread | t3/w5a-split | 5 |
| W4A | Ember | done; lead fixes; batch 5 sent | `...W4A lane` (delegate 9883a76f) | t3/W4A | 5 |
| W4B | Ember | done; lead fixes (47eb10cb5, 1a1df2f2f); batch 6 | `...delegate-task:W-lane-W4B-1` | t3/W4B | 6 |
| W5B | Astra 6.3 High, continuing Ember | accepted, 796337814 fixes dock resize and navigator clearance | batch 7 lead | t3/W5B | 7 |
| W5C | Astra 6.3 High | accepted, f5d6e2d05, live Mac proof with L2 | batch 7 lead | t3/W5B | 7 |
| W5D | not in this release | | | | |

## Decisions

- W3C takes seat-app1 under cases 1 and 3 of EXECUTION section 4.
- `pc-sh <lane>` always snapshots `~/Honey/kelvin-wt/<lane>`, whatever the current folder is.
- The seat is Windows, and the title bar has macOS geometry only on macOS. macOS-layout pictures come from a scratch worktree (lane `int-W-mac`) with an uncommitted patch that turns the `cfg!(target_os = "macos")` checks on in `titlebar.rs`, `main.rs` and Rune's `headless_chrome`.
- W3A fills `Frame::{sidebar, inspector, dock}`, removes `crowds_right_column`, and takes over the bar's sidebar toggle (it calls `Action::ToggleLayers` today). `canvas_origin` and the gerbview warp fallback assume the canvas starts at x = 0.

## Open
- 2026-12-12: resumed after the owner's pause. Helper scripts live in ~/kelvin-build/group-w (the session scratch folder is cleared on restart). Finished lane worktrees removed; branches kept.
- Batch 3 sent: int/W 61e3af5b9, 245 app tests and 9 canvas tests passed, every gate 0.
- Batch 4 sent: W3B, W3D and the five suite failures. State is 28,848 B of 28,864: W5A must box its split state or shrink it.
- Proofs that need a Mac window (W1B menu bar, W1D frame and edited dot) go to L2.
- Run `cargo xtask file-size` and `theme-check` in every batch.
- Batch 2 merged by the orchestrator from 6d73f45bf (v02 a897e743e). The later `53a728a74` recheck passed (77 app tests, every gate 0); it was not merged.
- Before each batch: merge v02 into int/W and check `git diff v02 int/W -- README.md` is empty (README waits for the release pass).
- W1C in batch 3: macOS `application:openURLs:` code needs a Mac compile and the by-hand proofs (SHELL-04, -06, -07). Its tests: 20 passed on seat-app2, three new ones seen failing when broken.

Batch 5 sent 2026-12-12: W5A, W4A, rail text under Selection Filter fixed. Tests on int/W 82dae45a3: lib 9 passed, bin 1104 passed, 0 failed, 92 ignored; all gates 0 after docs/feedback-allow.txt took the two new v02 counts (palette/form_export.rs 3 to 6, shell/plugin_runner.rs 19 to 20). Batch 6 (W4B) must move those new calls to say().

Batch 6, 2026-12-12: W4B with lead fixes, v02 b471445f1 merged, two faults from the orchestrator fixed (tool hint under the context menu, one-step history timeline; both tests seen failing). Tests on int/W ffaa14a71: lib 9 passed, bin 1106 passed, 0 failed, 92 ignored; all gates 0, feedback 0 calls. W5B resumed in its thread; W5C after it.
Batch 6 sent after merging v02 (U-1 batch 7): lib 9 passed, bin 1108 passed, 0 failed, 92 ignored; all gates 0.

Batch 7, 2026-12-12. Engineers compare a component across editors repeatedly while placing parts. One shortcut moves focus without moving either canvas. Opening the project again should recover the same pair and divider.

The split belongs to the project tab. The seventh dock layout belongs to the window. Kelvin writes the pair and share to kelvin.json and keeps write order in split_order so it can drop the oldest of 50 projects. The project files stay untouched. After int-O-L took seat-app1 at 19:25, the controller cleared both seat-app1 and seat-eng for this batch, one at a time. No Mac window or local build.

The first seat-eng run used the f5d6e2d05 tree. Logs in C:/kelvin-build/tmp-v02-seat-eng/w7 show 12 failures under deliberate regressions, then 53 passed, 0 failed, 0 ignored and 1159 filtered out. The app built and rendered 31 pictures. The first 960×640 tree showed a 333 pt board strip crossing onto the schematic. The left pane stayed 458 pt wide because only canvas viewports reflected --size. The corrected frame and initialization are in bac55984f, merged as 147bc87af. Windows rerenders omit --chrome because Rune draws simulated Mac traffic lights on top of Menu.

PC proof is in C:/kelvin-build/tmp-v02-seat-eng/. Every call used PC_SEAT=seat-eng ~/kelvin-build/pc-sh int-W with KELVIN_REF=D:/kelvin/ref, KICAD_CLI from the wrapper, a private pic_programmer copy, and no GUI. The integration tree includes v02 0fbda8bb9. Later release-exec updates changed only the controller log. README is unchanged.

- w7final. All 28 two-pane trees have a 9 pt divider, at most 1 pt width difference, a 2 pt focus line and no Rune warnings. In the 960×640 board view both widths exceed 320 pt and the toolbar fits. Of 14 scene renders the only mismatch on replay was the DRC timer, 0.94 versus 1.07 s. The fixture now fixes that readout just as the ERC scene does. The inspector and sidebar followed focus in light and dark. One toolbar covered the navigator at 960 and 1280. At 640 pt the ERC counts overlapped the editor switch.
- w7fix. Three independent regressions failed as expected. The fallback overwrote Autoroute, a missing sheet reopened an invalid split and the switch ran into the split control. The isolated DRC scene passed its repeat. Theme, file-size and test-bar passed. The restored run was 52/53 as an old dock animation still put the sidebar at 244 pt in a 640 pt viewport. The 3D look bar also needed the actual pane height before GPU initialization. The fixes cancel a stale dock slide and compute clearance from the focused pane.
- Reproduce the tests with cargo test -p kelvin-app --bin kelvin-app -- layout_tests cross_probing_tests each_open_project_keeps the_remembered_split stack_tests keymap::tests native_menu::tests a_press_in_the_3d_half a_split_needs_two choosing_an_editor_in_a_split the_full_width_half the_split_pauses the_halves_fill tab_state_tests
- Reproduce the pictures with cargo build --bin kelvin-app, then cargo xtask scenes --only split --jobs 1 --out "$TMP/w7model/gate". The design-bar variants used --scene NAME --size WIDTHxHEIGHT --theme light or dark --scale 1 --at 1 --snap NAME.png --tree NAME.json on the same copied project.

Batch 7 integrated source is 51bd3593d9f1045edad269c328a4448c57ac176b. Its tree ff701c2d32bdd2925f06f55476f8949ac94e3dc1 matches the e97e3df19 PC snapshot exactly. In w7model the build passed and 53 tests passed, 0 failed, 0 ignored, 1159 filtered out. Theme-check and file-size both reported 0 problems. The final 640 pt title bar has an 8 pt gap before the split control. At 960 and 1280 the Studio controls leave the axis navigator free. The two repeated DRC pictures in w7fix matched. The final cargo xtask scenes --only split --jobs 1 in w7model rendered 14, skipped 0, probed 13, with 0 failures and 2 alias groups in 185 s. All 14 hashes matched the pictures reviewed. Records and detailed screen judgments are in docs/plans/2026-12-09-release/done/W5B.md and W5C.md.

W batch 7 is ready. L2 still needs a real Mac window for Cmd+Option+Left and Right, the swapped backslash chord, the Mac title bar, and quitting and reopening Board | 3D at 0.3 beside a second single-view project. No desktop was opened. Home zoom in an actual 3D view stays at KiCad's default. The fixture sets 50% before selection to show the whole board. W released seat-eng to A-1.
