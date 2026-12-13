# U4m Import, export, plot, print, BOM and jobs
Lane: [Kelvin U4m · import, export, print and jobs](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A11085f04-5ce5-4ae9-a7e6-2ded1789e0d5)   Model: gpt-6.3-astra   Branch: t3/u4m-import-export-outputs   Commits: f46a6a04e..c11f49350
Files changed: 23 Rust files and 3 records. Largest by churn under crates/app/src are job_settings/view.rs (92), shell/palette/form_export.rs (88), bom_dialog/view.rs (82), image_converter/view.rs (70) and bom_dialog/mod.rs (70).
Steps done: 2 inspected dependencies, 3 implemented all ten decisions, 4 checked Kelvin format and job handling. No decision required a KiCad source read.
Steps not done: 1 before pictures, 2 integrated dependency checks, 3 renders and review. U-3 owns the batch.
Anchors that had moved or were gone: produce-pcb was a literal scene. Other controls live in image_converter, job_settings, render_job, check_job, shell/fab_board and shell/palette/form*. See docs/progress/u4m/progress.md.
Ran: git merge-base --is-ancestor 29b93192e HEAD returned 0 after updating to that v02 revision.
Ran: git show 47e0434d3 and 5bf2becb1 on shared files, then compared changed hunks. Neither branch was merged.
Ran: git diff --check 29b93192e HEAD returned 0.
Ran: rustfmt --edition 2024 --config skip_children=true --emit stdout on changed Rust files parsed 23/23. No type check.
Ran: Python compared the proof list with shell/scene_table.rs. 40/40 registered once, first 12 match, 10/10 findings recorded.
Tests added: none under the package rule.
Scenes rendered and judged: none here. U-3 to compare before and after for all 40 in order.
produce-pcb, bom-dialog, bom-dialog-run, bom-dialog-missing
image-converter, image-converter-loaded, image-converter-footprint, image-converter-greyscale
destination-folder, destination-archive, destination-relative, job-copy-files
job-execute, job-execute-complete, check-job-drc, check-job-erc, check-job-stats, check-job-nothing
render-job, render-job-invalid, plot-board, print-board, plot-board-pdf, plot-board-dxf
plot-board-none, plot-board-drc, plot-board-mask, print-board-scale, drill-files, drill-files-gerber
placement-files, export-ipc2581, export-odb, export-gencad, export-idf, export-vrml
export-3d-model, export-netlist, export-netlist-spice, export-netlist-plugin
Review the first 12 at 1440×900 light, 960×640 and dark against section 8. Grade produce-pcb first. Record misses in docs/progress/u4m/below-a.md.
Pending batch checks: cargo check --workspace --all-targets, cargo xtask theme-check, cargo xtask scenes, app build and --snap. All counts pending.
Pending kelvin-app tests: bom_dialog, destination_dialog, job_settings, render_job, image_converter, shell::plot_board_tests, shell::netlist_tests and shell::dialog_tests for IDF, 3D, fab and jobset. Run the ignored VRML export test separately.
Pending mutations and file checks: cancel Produce, BOM duplicates, Browse and overwrite. Check no writes. Force a generator failure, clear output, clear jobs and untick Edge.Cuts. Exercise DRC and Drill from Plot.
Check IDF pairs, format suffix changes, overwrite consent, scale output, relative paths, variable insertion and job persistence on scratch copies.
Deviations from the package: static lane only by assignment. U2a provides chrome::scrolled and U3c provides explain and form_names::choice.
Unsure about: small-window clipping, select overlays and BOM failure details. Keep U2a path controls with U4m validation. Keep U3c engine errors and option_row with U4m Messages and job filtering.
Verify U-2 fixed Browse on empty job file lists and query extension order. Check Custom after reload because the engine writes JobSettings as basic.
Lead's verdict: pending renders and final gates. The old BOM assertion failed on its trailing newline. Four BOM tests passed with the shared patch, including generator failure and clearing the error. Release-only exports remain open. [Proof](../../../progress/release-U-3.md).
