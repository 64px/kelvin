# U2j Motion tokens
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ad2597adf-2600-496d-8374-349f93b661ff (record written by the lead)   Model: Ember 1.1   Branch: t3/U2j   Commits: e2a1fb4bb
Files changed: theme/motion.rs, xtask/src/theme_scan.rs, shell/dock.rs, shell/chrome.rs, canvas/mod.rs
Steps done: 1, 2 (dock slide and refit), 3 (pressable helper), 4, 5 (TIP_DELAY), 6 (ring), 7 (motion_literals 0)   Steps not done: none
Anchors that had moved or were gone: DRAWER, used by the first run (v02), was removed by the lane; the lead restored it at the panel duration and made the first run drawer honour reduced motion
Ran: batch 2, cargo test -p kelvin-app, 299 passed, 0 failed
Tests added: reduced_motion_keeps_opacity_and_drops_travel
Scenes rendered and judged: frame record, see the batch 2 message
Deviations: the hand-built buttons use the PRESS_SCALE token directly and not all go through pressable; panel_curve was removed (the dock already skips the slide under reduced motion)
Unsure about: nothing further
Lead's verdict: accepted in batch 2, fixed by the lead (DRAWER, reduced motion for the first run drawer, dead panel_curve and two silenced parameters)
