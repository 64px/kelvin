# U4d progress

No before pictures were in ~/kelvin-build/u4d-before/u4d/ when this lane ran
(checked 2026-12-10); the lead renders them later today. Every line below is
code-verified only, not seen. Batch-built; lane ran nothing.

- UI-b0-16 (S1) 26ca024b4 — seen: no picture. 1pt translucent outlines, reference pill at each body box top-left.
- UI-b3-56 (S1) dd12b00c6 — KiCad sch_painter.cpp:2843 (symbol) and :3354/:3438 (sheet) draw the same grey outline and circled cross; default rgb(194,194,194) matches builtin_color_themes.rs:19. KiCad parity kept. Hover text now names the exclusion; panel toggle already existed (engine sch_symbol/sch_sheet tables); scene already staged at the symbols (sheets.rs sim_exclusion_scene).
- UI-b4-10 (S1) 30ad99dff — seen: no picture. Disconnection connector thin dashed; pill words at first marker.
- UI-b4-08 (S1) 66ea1b2c7 — seen: no picture. Chooser opens empty instead of toast; panel saves gated on a library; one button set.
- UI-b2-15 (S2) c24224398 — seen: no picture. Hairline dividers for the whole table, opaque raised fill on selected cells, accent border + pill on the active cell.
- UI-b3-16 (S2) c24224398 — seen: no picture. No dialog exists for Select Connection in code; the U1a shell already renders Ready dark and Blocked pale with the reason inline. The action now puts "Select at least one pin" on the rail when it cannot expand.
- UI-b4-13 (S2) 1cad1667a — seen: no picture. Rail keeps "Unfold <bus> · place the <member> label"; chooser gained Cancel; inspector collapses on start_unfold.
- UI-b4-21 (S2) 172dc5869 — seen: no picture. One table; pin side resolved from SheetPin.side in load().
- UI-b1-28 (S3) 4a80172a6 — seen: no picture. Outcome chips; counted primary in form_footer; probe_to zoom around the driver.
- UI-b2-128 (S3) ac6b50f34 — seen: no picture. "Unit A (1) (placed)"; Place rows share the name. Inspector Unit stays numeric (engine Int property).
- UI-b2-30 (S3) 595790e0c — seen: no picture. Two-column paper list; preview 540x300.

Deviations (files outside Owns, smallest edits): shell/palette/form.rs paper list
(U4c1), shell/palette/form_footer.rs counted migrate label, shell/chooser.rs
empty state and Cancel footer, shell/tools/select.rs cells overlay,
shell/tools/sheet.rs hover text, shell/tools/net_collision.rs words,
shell/tools/mod.rs unfold status line, shell/design_blocks.rs (panel beside
tools/block.rs), dialogs/page_settings.rs preview size.
