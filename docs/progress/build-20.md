# 20 · Daily workflows on Windows

On 13 December the offline run on ab3d57621 passed all 40 steps. Windows receipts are in D:/kelvin/b20-workflows/20261213-084042-_gr43uce. The snapshot tree was ff4c02073907b2d470f3af88776846a21417867a. All 28 copied pictures matched their receipts. The project copies were disposable. The originals and source tree were unchanged. No network attempts.

The run matched the names of all 29 app, 18 engine and 5 plugin tests. The PIC project had 44 ERC findings on two sheets, 63 components, 111 nets and 236 nodes. DRC listed 41 violations, zero unconnected items and no schematic mismatch. Readback found 12 ZIP entries, 36 BOM groups, 56 placements and 251 holes. The archive SHA-256 was 8d67a199eb3c1eca16a239fffa08de8fc40208aad3931aa22f0b9de7936f91ab. These are demo results. They do not qualify a board for manufacture.

## Visual checks

Pictures under ~/kelvin-build/release-exec/studio/workflow-20261213-084042-_gr43uce/scenes, 1440 × 900. Each name below identifies its snap.png.

- first-run-3-no-board, first-run-3, welcome, palette-key-search. The empty state has no preview. Selecting a recent project shows the board and project name. The shortcut finds Import Graphics.
- annotate, footprint-associations, board-setup-rules, checks-inspect-clearance, update-pcb-report, route-tool, tune-pair-preview. Annotation and board update report no changes. Update also shows two warnings. The single route highlights the net. The tuning preview shows path length and skew. The clearance answer was hidden.
- vcs-changes, vcs-history-selected, agent-run-stale. Both history scenes lacked a Git seed. The stale agent run warns of later changes and says how far Undo will go.
- checks-refill, produce-pcb, drill-files, placement-files, bom-dialog-unannotated. Refill marks the earlier check out of date. The output dialogs expose format, units and origin. The unannotated schematic has a visible refusal.
- 3d, 3d-bottom, 3d-parts-hidden, simulator-run, simulator-missing, draw-import-error, plugin-consent-js, plugin-failed, ai-off-main. The bottom view differs from the top. The hidden-parts checkbox is set. Simulation plots gain and phase or offers a path to the missing library. Import and plugin errors retain context. The palette offers to reenable AI. The trust button was outside the panel.

## Follow-up

Under studio/workflow-red.WVJ1m3 the Git-seeded scenes show modified files and a selected snapshot. The dark view also shows the files. At 960 × 640 the empty inspector displaced the changes panel.

In that run both new layout tests failed. Trust and run started at x 1448 on a 1440-wide window. The clearance answer started at y 918 in a panel ending at 874. After the fixes both tests passed at 960 × 640 and 1440 × 900, with 53 focused passes overall. I inspected checks-inspect-clearance, checks-inspect-constraints, plugin-consent-js and plugin-consent-python under studio/workflow-green.cfVGHP. The first shows 0.28 mm and Close. Both permission prompts show Show files and Trust and run.

The initial automated result alone missed these issues. This focused pass does not replace L2, cross-platform accessibility checks, the full scene sweep or independent fab comparisons in L3.

With the old dock priority the requested left panel got zero width. The new test failed with 0/720/240 pixels for the sidebar, canvas and inspector. Restoring 7942a8a36 gave 360/600/0 at 960 pixels and 360/808/272 at 1440. All 29 layout tests passed. I inspected the three Git-backed vcs-changes images under studio/side-panel.Z8aeTR. Changes and the two modified files are visible in the narrow view. Both panels remain in light and dark at 1440.

The first follow-up network check stopped because no guard self-test had run in its temp folder. The final batch ran that test, then reported zero attempts with the guard active. Eight checks and the all-target workspace check passed. See studio/pc-workflow-red.log, pc-workflow-green.log and pc-side-panel.log. The workspace still reports future Rust incompatibilities in nom 3.2.1 and quick-xml 0.22.0.
