# W1A The title bar and the frame function of the approved window
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Aa18e7428-7288-4b69-a754-184766951023   Model: Sonnet 5.5   Branch: int/W   Commits: 33de5d96b..46919640f
Files changed: 56; titlebar.rs (+226), project_menu.rs (+130), hud.rs (+42 -54), layout_tests.rs (+65), mod.rs (+28 -33); tab_strip.rs deleted
Steps done: 1, 2, 3, 4, 5, 6, 7, 8, 9   Steps not done: none (see Deviations)
Anchors that had moved or were gone: none
Ran: `cargo test -p kelvin-app --no-run` on seat-app1: "Finished `test` profile [unoptimized] target(s) in 3m 01s"
Ran: `cargo test -p kelvin-app -- <20 affected modules>`: "107 passed; 3 failed" (tests that expected the old layout, fixed in 46919640f), then those 3 and the new ones: "6 passed; 0 failed"
Ran: the four new tests against four broken lines (light y 13; canvas at y 0; switch without the slide; menu drops inactive projects): "0 passed; 4 failed", then restored
Tests added: the_traffic_lights_share_the_centre_line_of_the_bar (pins SHELL-02; seen failing: yes); no_chrome_lies_over_the_canvas (layout contract; yes); the_editor_switch_never_overlaps_the_title_or_the_right_cluster (yes); the_project_menu_lists_every_open_project (yes)
Scenes rendered and judged: see below
Deviations: `crowds_right_column` kept (the floating right column still shares a row with the strip until W3A's docks); the inspector toggle shows ink only when on, no fill; the macOS menu button is gone before the native menu bar exists, so until W1B the menus open by Alt tap or F10 only; the split-view button left the bar (W5B brings it back, the action keeps its key and palette entry); the Windows "Menu" button has no text label (W1B step 5)
Unsure about: modal scrims may stop window dragging over the bar; the 960-wide strip overlaps the layers card by a few points until W3A; not run: `scripts/mac-ax-probe.sh` and the by-hand project menu (no window may open on a Mac)
Lead's verdict: accepted in batch 1
