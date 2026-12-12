# U4m output dialogs

Board designers check files, layers and units before sending a revision to fabrication. Job authors need the same settings when they repeat a run.

The checkout started at v02 9ece6c740. The two code commits now follow v02 29b93192e. The intervening changes only updated the release log. U-3 owns all runs and image review. The observations below come from the source.

## Findings

- UI-b0-11 f46a6a04e. Produce PCB names Kelvin. Only Generate opens Plot. Cancel leaves the board alone. Inspection pending.
- UI-b5-52 f46a6a04e. BOM wraps commands and explains %I and %O. The Messages pane shows generator errors with the filename, cause and raw details. Cancelling the duplicate-sheet prompt no longer reports a failed write. Inspection pending.
- UI-b6-46 f46a6a04e. Plot selects the fabrication layers, warns when Edge.Cuts is off and explains the auxiliary order. Both footer actions close Plot first. Inspection pending.
- UI-b6-47 f46a6a04e. Print shows the scale controls first and converts the ratio to a percentage inside the field. Inspection pending.
- UI-b6-56 f46a6a04e. Drill and placement show relevant fields and an Export action. The preview identifies output files and units. Inspection pending.
- UI-b5-58 c11f49350. The converter disables controls until load, puts Layer above history, fits the scroll area to whole row heights and shows the threshold and Negative state. Inspection pending.
- UI-b5-60 c11f49350. New folders and archives include all jobs. Save validates the path and job selection. Browse previews the relative path. Existing selections survive edits. Inspection pending.
- UI-b5-61 c11f49350. Six job kinds use their dedicated dialogs. The list retains Description. Variable chips and paths use the same table. Checks retain units, severity flags and the refill save option. Inspection pending.
- UI-b5-62 c11f49350. Render labels axes, zoom and light range. Empty jobs get a project-relative output. Blank edits cannot save. Existing paths survive format changes except the two default names. Inspection pending.
- UI-b6-57 c11f49350. Export selects use the field labels and values. The footer includes units and extensions. A suffix change clears overwrite approval. Inspection pending.

## Batch integration

Read U2a 47e0434d3 and U3c 5bf2becb1 with git show. Neither branch was merged here. U2a supplies chrome::scrolled. U3c supplies shell::explain and form_names::choice.
Keep U2a Browse, scrolling and action names. Clear stale relative previews and validation errors on path changes. Keep the U4m submit guard and omit the Zip row.
Keep U3c engine errors and job labels with U4m Generated::Failed, the wrapped command, Messages and the dedicated editor filter. Preserve the incoming option_row signature.
The incoming Browse code at 47e0434d3 indexes an empty files array for jobs and swaps extension and field for queries. U-3 routed this to U-2. Check both before running file operations.
The engine serializes RenderQuality::JobSettings as basic. The dialog selects Custom on manual overrides. Verify both an immediate run and a saved job reopened from disk.

## Evidence and remaining work

The diff passed whitespace checks and rustfmt parsed all 23 Rust files. The scene table contains each of the 40 names once. The first 12 match the review subset.
No builds, mutations, tests, renders or inspections ran here. See the [batch checklist](../../plans/2026-12-09-release/done/U4m.md) for the exact scenes and checks. U-3 should add seen results and record any missed grades in below-a.md.
