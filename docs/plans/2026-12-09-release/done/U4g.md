# U4g Gerber viewer
Lane: [Kelvin U4g · Gerber viewer](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A3d522d1b-7c5f-4c57-a4e2-e53348759976)   Model: gpt-6.3-astra   Branch: `t3/u4g-gerber-viewer`   Code: `5cbd25b8e` through `14b201ba7`
Files changed: 14 Rust files, +518/−159. Largest by churn are gerbview/reload.rs (148), measure.rs (109), display.rs (107), mod.rs (95) and shell/rail.rs (46). Three records.
Steps done: 2, 3 (all nine code changes), 4 (no upstream read specified), 5, 6. [Finding log](../../../progress/u4g.md).
Anchors moved: shell/scene_table.rs now has the 12 scenes at 1588, 1613, 1633, 1671, 1683, 1688, 1706, 1712, 1728, 1735, 1741 and 1742.
Steps not done: step 1 has only a partial archive across the batch. The [group log](../../../progress/release-U-3.md) identifies the available before pictures.
Ran: cargo check --workspace --all-targets passed on 8193d7672. Atomic reload and marker filtering failed under mutation. Both passed on restoration, as did the Gerber menu check.
Ran: cargo xtask scenes selected 248 and rendered 547 with 20 repeat probes and three initial failures. See the group log for retests and gate counts.
Tests added: `missing_layer_keeps_the_whole_plot_until_its_replacement_loads` pins atomic failure, replacement data, slot order and visibility. Seen failing and passing on restoration.
Scenes rendered and judged: 36 PNGs in D:/kelvin/u3-editor-proof/screens, revised frames in D:/kelvin/u3-editor-proof/recheck. Midpoint measurements and paper sizes are visible. The tool strip previously covered the reload heading.
gerber-measure, gerber-reload, gerber-grid-cursor, gerber-sketch-all, gerber-cleared-undo
gerber-cleared-all-undo, gerber-page-a4, gerber-page-a3, gerber-kicad, gerber-page-kicad
gerber-palette, gerber-page-palette
Deviations: approved shell and renderer hooks. PageInfo::standard gives ANSI A 8.5×11 in and B 11×17 in, correcting the brief's A example.
Unsure about: A real native Locate dialog and files with no D-codes.
Lead's verdict: accepted in batch 3. The 41-scene recheck passed. See [evidence](../../../progress/release-U-3.md).
