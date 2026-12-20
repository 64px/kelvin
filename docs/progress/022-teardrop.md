# 022 teardrops

A board designer can enable T-junction fillets once in Board Setup or add and remove them across the board in Set Teardrops. Keep the board-wide scope clear beside the control. KiCad removes these fillets on refill.

The parked branch includes the planned main baseline 620a30841 via ea104ba46. The two later main commits at pickup only update orchestration notes. The previous lane left an unbuilt UI at 869d41286. PC seat-eng2 was still running its teardrop tests at pickup. Evidence goes to ~/kelvin-build/022/teardrop/.

Open checks include setup on and off, reopening mixed copper, KiCad DRC and forced saves on five QA boards, before and after scenes, focused tests and 0.2.2 gates. The parked notes claim UUIDs survive a save, but format_zone omits them on all teardrops. The commit hook also checks for a Project picker before the engine creates that picker.

The first baseline build failed with seven errors after f5bd84214 dropped imports of ChangedOnDisk, ProjectError and LoadError. Restored them in c0da37086. Board Setup now puts the board-wide checkbox first and warns about KiCad refill. Set Teardrops hides the target for specified values and Remove all. The settings page sends only changed targets.

Engine changes in verification track pending project edits through a fill and mark T zones in memory. On open, a project with the target enabled and track-end zones rebuilds a copy and matches exact layer, net and outlines. Unmatched zones stay intact. No new board tokens. An external change to the rules or geometry can prevent a match until the next full regeneration.

PC runs in progress. red.log is the pre-fix behavior after restoring the imports. proof.sh records the two independent one-line mutations, engine tests, baseline and final screenshots, DRC, app tests and gates. See proof.log for the current stage. Raw logs and PNGs are in C:/kelvin-build/tmp-v02-seat-eng2/td022 until copied.
