# U4h 3D viewer and its dialogs
Lane: [U4h](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab6fb3422-0e41-4e57-bb10-1a57ca0c737e)   Model: Astra 6.3 High   Branch: t3/kelvin-u4h-viewer-3d   Commits: de6bcd25e..de6bcd25e (+ this record)
Files changed: 8 Rust files plus 2 records. Largest by changed lines: viewer3d/export_dialog.rs (204), viewer3d/appearance.rs (82), viewer3d/export.rs (59), viewer3d/switcher.rs (31), shell/palette.rs (30).
Steps done: 1 (10 archived pictures opened), 2 (U0c, U0f and U1a present, U2c inspected on int/U-2 e49dc4b53), 3 (UI-b4-26, UI-b4-29, UI-b4-35 implemented), 4 (no KiCad read specified).
Anchors that had moved or were gone: shell/scene_table.rs:1471–1605, export at 1518 and palette at 1582. The viewport rows were at shell/keymap.rs:1254–1255. Gerber menu and palette already use chrome::ellipsis.
Steps not done: step 1 has only a partial archive across the batch. The [group log](../../../progress/release-U-3.md) identifies the available before pictures.
Ran: cargo check --workspace --all-targets passed on 8193d7672. The aspect warning mutation failed. Restoration passed with pixel units, real PNG and JPEG saves, failed writes and model layer refresh.
Ran: cargo xtask scenes selected 248 and rendered 547 with 20 repeat probes and three initial failures. See the group log for retests and gate counts.
Tests added: none named. Extended the_lock_keeps_the_aspect_ratio_and_a_change_of_units_keeps_the_size for the scale warning and integer DPI round trip. Seen failing with the warning suppressed and passing on restoration.
Scenes rendered and judged: 36 PNGs in D:/kelvin/u3-editor-proof/screens, revised frames in D:/kelvin/u3-editor-proof/recheck. Studio, CAD and diffuse scenes show a loaded board. PNG dimensions and the lock remain visible.
3d-appearance-presets, 3d-viewports, 3d-switcher, 3d-dark-lab, 3d-warm-desk
3d-cad, 3d-diffuse, 3d-export, 3d-export-dialog, 3d-palette
3d-menu, gerber-menu
Deviations from the package: minimal shared hooks in shell/keymap.rs and shell/palette.rs for the two shortcuts and the grid check. viewer3d/mod.rs exposes the grid mapping to the shell. No change to the separate STEP export.
Unsure about: Root retains the separate 3D capture and progress repeat discrepancies.
Lead's verdict: accepted in batch 3. The 41-scene recheck passed. See [evidence](../../../progress/release-U-3.md).

Integration, Windows Intel UHD 770 on DX12. 05278514e passes the coverage mask into the Studio fragment stage. Repeating 3d-capture-progress changed 6,707 pixels before. All 16 production images now match, SHA-256 c96b64e526ebc05f21ce30cb945fe23b4e40621f3af921b7b9c6090a8f883209. Model tests passed 41 with two ignored.
Inspected proofs-editor/{production-1,3d-selected-model,3d-while-moving,3d-aa-off} under ~/kelvin-build/release-exec/studio. The progress controls, selected model and close-up geometry are readable. Movement and AA off match as declared in scene-contract.tsv. The L2 live StickHub check remains open.
