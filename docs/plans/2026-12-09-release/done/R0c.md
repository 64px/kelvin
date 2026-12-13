# R0c Autoroute setup, progress and review
Lane: [Kelvin R-1 · autoroute panel, results and repair](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A076b063d-5b76-4761-98ed-cc7fd88d1624). Model: Ember 1.1, then Astra 6.3. Branch: int/R-1. Commits: acd0edff0..d16b4a818.
Files changed: 29. Largest by lines changed: autoroute_panel.rs, autoroute_review.rs, route/autoroute.rs, route/scenes.rs, autoroute_options.rs.
Steps done: 1 to 10. Steps not done: none.
Anchors that moved: W3A owns the bottom dock. R0e put the lock in plugin_runner.rs. The palette chooses the active shortcut. R0b left Routed.entries and Routed.shoved to this package.
Ran: seat-app2 at aaca32789, `cargo test -p kelvin-app -- autoroute plugin keymap` main binary "91 passed, 0 failed, 9 ignored".
Ran: on the disposable PC snapshot, two engine tests failed with the net filter bypassed and five app tests failed with lock, selection, via cost, revision and close mutations. Restored the sources.
Ran: `cargo test -p kelvin-engine --lib -- core::route_ core::pcb_autoroute router:: core::pcb_route_report pcb_route_spec merge` "266 passed, 0 failed, 21 ignored".
Ran: `cargo build --bin kelvin-app` finished in 3m 03s. `cargo test -p kelvin-app --bin kelvin-app -- autoroute` "17 passed, 0 failed, 5 ignored".
Ran: `cargo xtask comments` "0 forbidden in 0 files". `cargo xtask agent-text` "ok", tools/list 4487 B, instructions 2499 B, no denied names.
Ran: `cargo xtask scenes --only route-autoroute` "13 rendered, 0 skipped, 13 probed, 0 failures, 0 identical groups". Found overlap in setup.
Ran: rebuilt d16b4a818 in 2m 30s. `cargo xtask scenes --only route-autoroute-setup` "5 rendered, 0 skipped, 5 probed, 0 failures, 0 identical groups".
Tests added, each seen failing: yes
- merging_with_a_list_of_nets_keeps_only_those_nets_as_one_commit checks two of three nets and byte-identical undo.
- a_run_that_moved_tracks_is_not_kept_in_part checks the refusal and unchanged board.
- the_options_become_the_arguments_they_name checks exact JSON, via costs and time limits.
- the_board_is_locked_while_a_review_is_open checks edit refusal until Discard.
- keeping_ticked_nets_puts_only_those_on_the_board_in_one_undo_step checks selective Keep and undo.
- reopening_after_a_board_edit_reads_the_board_again checks the count after a board edit.
- leaving_the_project_with_a_review_open_unlocks_the_board checks that the next project can be edited.
Scenes rendered and judged: corpus/cache/r1b4/route-autoroute-*.png, light, 1440 × 900. See docs/progress/release-R-1.md for individual verdicts.
- setup, setup-pairs, setup-nothing-selected, setup-nets, setup-reading: counts and settings fit, including wrapped pair and check labels.
- running, checking, stopping: counts only during routing. Discard follows Stop.
- review, review-open, review-stopped, review-shoved: normal, selective, interrupted and all-or-nothing Keep states. The mixed run shows the skip, narrowing and warning.
- open: the failed VCC connection offers Route again and the interactive router.
Deviations from the package: R1-S11b supplies the net table and Effort. Filtering changes only the visible list. Time limits use compact segments. The Shorter tooltip gives the full track preference.
Unsure about: enabling shove requires keeping the whole run even if it moved no copper. The engine tests predate d16b4a818. See the progress log for S4a integration checks.
Lead's verdict: fixed by the lead in batch 4. Discard drops a late result, Keep honours the chosen start, and the scenes use real route outcomes.

Integration, 13 December. The split keeps the focused board. A hidden autoroute dock no longer takes Enter. Removing that guard reproduced the failure. Swap Sides now matches the palette in each view. On Windows snapshot `7dcad70a3`, 55 app tests passed with five ignored, 266 engine tests passed with 21 ignored, and six release runner tests passed. All 13 scenes listed above rendered and passed a repeat probe. The release runner tests cover discovery and exit handling only.

The first review showed an escaped slash in a net name. The panel now decodes names for display and search and retains the raw value for commands. The shove notice describes the permission and the whole-run choice. It makes no claim that a track moved. On Windows snapshot `39ec0e80e`, all four review, five setup and one open scene rendered and passed their repeat probes. I inspected the images under `~/kelvin-build/release-snaps/R0c-split/final/` and saw `/VPP/MCLR` in the route list and both endpoint labels. The stopped run keeps one route, and the shove run disables individual checkboxes.
