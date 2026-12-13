# U2g One way to show work in progress and a mode that is on
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ad2597adf-2600-496d-8374-349f93b661ff (record written by the lead)   Model: Ember 1.1   Branch: t3/U2g   Commits: 798e51457..d81f3cf30
Files changed: shell/progress.rs, shell/mode_chip.rs, checks, autoplace, autoroute card, background jobs, remote panel and remote symbols
Steps done: all of the package's "Work, in order"   Steps not done: none
Anchors that had moved or were gone: the status rail is now shell/rail.rs (W3D) and the checks panel shell/checks/panel.rs (W3B); the lead ported the chips and the progress row there
Ran: the lane had no seat; the lead ran it in batch 2: cargo test -p kelvin-app, 299 passed, 0 failed
Tests added: active_modes_names_the_highlighted_net_and_the_gerber_ghost_and_escape_drops_the_highlight
Scenes rendered and judged: see the batch 2 message
Deviations: chips sit at the right of the rail and never drop when it is narrow; the footprint rule-area chip reads the footprint's zones (the lane read the board's, so it never showed)
Unsure about: the Checks tab's progress row has no Cancel of its own, because the tab's header button is the cancel
Lead's verdict: accepted in batch 2, fixed by the lead (rail and checks port, rule-area chip, off-grid gaps, a second lock in autoplace)
Batch 2 visual review. I checked autoplace-progress, route-autoroute-running, remote-panel-preparing, remote-symbols, sheet-net-highlight, gerber-highlight, gerber-ghost and footprint-rule-area. The busy rows fit and the active modes appear in the rail.
Breaking the Escape path failed active_modes. The restored test passed in the 96-test run. I checked gerber-high-contrast, gerber-dcode, board-zone-triangulated and the draw-menu and tune-menu rail at native size. The tool description cuts before Saved and Selection Filter.
