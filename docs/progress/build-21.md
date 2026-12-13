# 21 · Offline startup probe

Run xtask bench-app --launch --quick against a Windows perf app for one headless PIC launch on the RTX 4070 Ti. Omitting --quick selects the benchmark board and adapter matrix. This mode writes a separate JSON result and leaves the release scoreboard alone. No paid agents ran.

The first frame must encode the complete board with no cover or pending rebuild. The next frame begins after GPU readback. Its time from Kelvin main is an upper bound for the useful frame. Rune measures its readback duration from a different start. The engine cache is disabled. The operating system cache state is unknown.

The probe queries the real picker once at the first pad of the first unlocked footprint with pads. It reports primary or alternate according to where the footprint or pad appeared. It then previews a rotation of that footprint and checks the orientation, revision and clean state after rollback. Neither an alternate hit nor the preview counts as a user selecting or editing the item.

The first implementation required the footprint to be a primary candidate. It refused the sample. Searching until a primary hit took 20 picks, so that version was discarded. On the single-pick version the pad or its parent was an alternate. The restored run encoded the board at 497.753 ms, entered the next frame at 511.113 ms, returned the candidates at 517.675 ms and completed the preview at 519.640 ms. The first clean run reached the same stages at 459.264, 468.598, 472.493 and 475.679 ms. These shared-PC observations do not measure desktop presentation or qualify a speed claim.

I inspected the restored board picture in ~/kelvin-build/release-exec/studio/launch-joined/launch.png. The board, copper, properties pane and toolbar were visible without a loading cover. See b21-launch.json there and pc-launch-pick.log and pc-launch-mutations.log in the parent directory.

The harness refused missing and duplicated record lines, a missing readback, an unsuccessful process, wrong project, board, run and pick class, missing pick time and impossible edit time. Each refusal left standard output empty. After restoration the file limit check caught one extra import line in shell/mod.rs. I grouped the time import with the other standard library imports.

Still open for the pinned candidate are the larger boards, both adapters, cold and warm desktop measurements, the 50-cycle memory check and comparisons that require a paid run. The latter needs separate permission.

After merging the workflow fixes, c167465ca passed eleven source checks and the workspace check on all targets. See studio/pc-launch-scan.log. This was a compile and source pass. Timing samples above predate the separate dock fixes.
