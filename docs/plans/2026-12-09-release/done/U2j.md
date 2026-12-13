# U2j Motion tokens
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ad2597adf-2600-496d-8374-349f93b661ff (record written by the lead)   Model: Ember 1.1   Branch: t3/U2j   Commits: e2a1fb4bb
Files changed: theme/motion.rs, xtask/src/theme_scan.rs, shell/dock.rs, shell/chrome.rs, canvas/mod.rs
Steps done: 1, 2 (dock slide and refit), 3 (pressable helper), 4, 5 (TIP_DELAY), 6 (ring), 7 (motion_literals 0)   Steps not done: none
Anchors that had moved or were gone: DRAWER, used by the first run (v02), was removed by the lane; the lead restored it at the panel duration and made the first run drawer honour reduced motion
Ran: batch 2, cargo test -p kelvin-app, 299 passed, 0 failed
Tests added: reduced_motion_keeps_opacity_and_drops_travel
Scenes rendered and judged: frame record on checks-drc, 1440x900, times from the start of the run; a scripted click acts on release, about 80 ms after its time.
- Panel close by pointer: motion starts at 180 ms; panel edge moved 22, 53, 78, 88, 93, 96 % at +20 to +120 ms, board refit 22, 53, 78, 88, 93, 96 %; settled 240 ms after the start. Open: the same curve from 780 ms, settled by 1020 ms. The first record showed the panel squeezing over the canvas and the title bar crossing the Menu button (both old v02 code); fixed by the lead, frames recorded again.
- Panel by keyboard: not recorded (ToggleLeftDock has no default key); the test a_keyboard_toggle_does_not_animate_and_a_pointer_toggle_does covers it.
- Tooltip: pointer at 50 ms, first painted at 550 ms (450 ms delay, then an 80 ms fade), whole at 600 ms.
- Press: the pressed fill shows on the first frame after the press; the 0.97 scale is 0.4 px a side on a 28 px button and is not visible in a picture.
- Ring: one ring from 220 to 440 ms, scale 1.7 to 1, at the landing point while the camera flies; the target meets it by 360 ms.
- Segmented thumb: pressed from 120 ms, moves from 180 ms, in place by 340 ms.
- List hover (checks list): the one highlight glides to the next row over 60 to 80 ms.
Deviations: the hand-built buttons use the PRESS_SCALE token directly and not all go through pressable; panel_curve was removed (the dock already skips the slide under reduced motion)
Unsure about: nothing further
Lead's verdict: accepted in batch 2, fixed by the lead (DRAWER, reduced motion for the first run drawer, dead panel_curve and two silenced parameters)
Batch 2 visual review. I reviewed the saved checks-drc panel, refit, press, ring, tooltip, segmented thumb and list hover frames. The slide suite passed six tests. Breaking dock travel and title placement separately gave 5 passed and 1 failed each time.
Easing comparison on b1281c413, workspace-sync-split. Two of eight panel pairs differed on the board. All eight spring pairs matched. One additional run crashed before rendering. The three distinct frames differ in canvas sharpness. See docs/progress/release-U-2.md for hashes and the merged rerun.
Breaking reduced motion failed reduced_motion_keeps_opacity_and_drops_travel. Restoring it passed. With full canvas draws in snapshots and the checked-in panel curve, all eight merged workspace-sync-split pairs matched. The 16 hashes start with 4b7cfc813ca70d52. The comparison isolates the earlier differences to the canvases and gives no reason to change the easing.
