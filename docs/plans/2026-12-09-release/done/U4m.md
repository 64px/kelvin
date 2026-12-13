# U4m Import, export, plot, print, BOM and jobs
Lane: [Kelvin U4m · import, export, print and jobs](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A11085f04-5ce5-4ae9-a7e6-2ded1789e0d5)   Model: gpt-6.3-astra   Branch: t3/u4m-import-export-outputs   Commits: f46a6a04e..c11f49350
Files changed: 23 Rust files and 3 records. Largest by churn under crates/app/src are job_settings/view.rs (92), shell/palette/form_export.rs (88), bom_dialog/view.rs (82), image_converter/view.rs (70) and bom_dialog/mod.rs (70).
Steps done: 2 inspected dependencies, 3 implemented all ten decisions, 4 checked Kelvin format and job handling. No decision required a KiCad source read.
Anchors that had moved or were gone: produce-pcb was a literal scene. Other controls live in image_converter, job_settings, render_job, check_job, shell/fab_board and shell/palette/form*. See docs/progress/u4m/progress.md.
Steps not done: step 1 has only a partial archive across the batch. The [group log](../../../progress/release-U-3.md) identifies the available before pictures.
Ran: cargo check --workspace --all-targets passed on 8193d7672. Four BOM tests, five release checks across setup and output, and the empty job Browse test passed. Scratch checks preserved the old netlist on Cancel and rejected empty job selection and blank output.
Ran: cargo xtask scenes selected 248 and rendered 547 with 20 repeat probes and three initial failures. See the group log for retests and gate counts.
Tests added: an_archive_picker_can_only_change_the_destination_that_opened_it. Seen failing with old.zip/ in a different folder field. Passed after restoration, including a closed dialog and a valid answer.
Scenes rendered and judged: 66 PNGs in D:/kelvin/u3-editor-proof/screens, revised frames in D:/kelvin/u3-editor-proof/recheck. Produce, BOM errors, previews, path choices and export footers fit.
produce-pcb, bom-dialog, bom-dialog-run, bom-dialog-missing, image-converter
image-converter-loaded, image-converter-footprint, image-converter-greyscale, destination-folder, destination-archive
destination-relative, job-copy-files, job-execute, job-execute-complete, check-job-drc
check-job-erc, check-job-stats, check-job-nothing, render-job, render-job-invalid
plot-board, print-board, plot-board-pdf, plot-board-dxf, plot-board-none
plot-board-drc, plot-board-mask, print-board-scale, drill-files, drill-files-gerber
placement-files, export-ipc2581, export-odb, export-gencad, export-idf
export-vrml, export-3d-model, export-netlist, export-netlist-spice, export-netlist-plugin
Deviations from the package: U2a provides chrome::scrolled and U3c provides explain and form_names::choice.
Unsure about: System printing needs an interactive session. KiCad serializes custom job quality as basic.
Lead's verdict: accepted in batch 3. The 41-scene recheck passed. See [evidence](../../../progress/release-U-3.md).
