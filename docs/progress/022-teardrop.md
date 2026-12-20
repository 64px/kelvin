# 022 teardrops

A board designer can enable T-junction fillets once in Board Setup or add and remove them across the board in Set Teardrops. Keep the board-wide scope clear beside the control. KiCad removes these fillets on refill.

The parked branch includes the planned main baseline 620a30841 via ea104ba46. The two later main commits at pickup only update orchestration notes. The previous lane left an unbuilt UI at 869d41286. PC seat-eng2 was still running its teardrop tests at pickup. Evidence goes to ~/kelvin-build/022/teardrop/.

Open checks include setup on and off, reopening mixed copper, KiCad DRC and forced saves on five QA boards, before and after scenes, focused tests and 0.2.2 gates. The parked notes claim UUIDs survive a save, but format_zone omits them on all teardrops. The commit hook also checks for a Project picker before the engine creates that picker.

The first baseline build failed with seven errors after f5bd84214 dropped imports of ChangedOnDisk, ProjectError and LoadError. Restored them in c0da37086. Board Setup now puts the board-wide checkbox first and warns about KiCad refill. Set Teardrops hides the target for specified values and Remove all. The settings page sends only changed targets.

Engine changes in verification track pending project edits through a fill and mark T zones in memory. On open, a project with the target enabled and track-end zones rebuilds a copy and matches exact layer, net and outlines. Unmatched zones stay intact. No new board tokens. An external change to the rules or geometry can prevent a match until the next full regeneration.

PC runs in progress. red.log is the pre-fix behavior after restoring the imports. proof.sh records the two independent one-line mutations, engine tests, baseline and final screenshots, DRC, app tests and gates. See proof.log for the current stage. Raw logs and PNGs are in C:/kelvin-build/tmp-v02-seat-eng2/td022 until copied.

Both regressions reproduced on the PC before the fixes (red.log, 0 passed, 2 failed). Enabling the T target in Board Setup left 1 ordinary zone instead of 3 total. Reopening a saved T and adding a Dwgs.User line produced 4 fillets instead of 2. The PC took 5m19s to compile these two tests.

PC snapshot be8675e07. The two one-line break checks ran together in mutants.log. Setting teardrop_settings_changed to false in edit_project left 1 zone on enable. Disabling the outline match in identify_t_fillets duplicated the saved T on the unrelated drawing edit. Both tests failed at the intended assertion. Restored both lines and verified an empty git diff before running the broader engine filters.

After restoring the two lines, `cargo te -- core:: pcb:: kiid:: offline::` passed 1,620, failed 0 and ignored 66 in 215.12 s (green.log). This includes the two new tests, the two loaded-byte cases, the priority tiebreak, sparse project settings, curve counts, undo and all 1,280 steps of the full-rebuild property test. The Mac line checker found 0 over. App, CLI and xtask verification is still running on seat-eng2.
