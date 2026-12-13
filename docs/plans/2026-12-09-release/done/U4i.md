# U4i Simulator, probe, tuner and measurements
Lane: [U4i](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab0c9e282-a0e8-41ed-b338-872dbc0b07c2)   Model: Astra 6.3 High   Branch: t3/kelvin-u4i-simulator   Commits: 147a8547fbf624ea18108231dadd4989f981347c
Files changed: 15 implementation files. Largest by churn are simulator/view.rs (396), sim_model_dialog/view.rs (160), shell/tools/probe.rs (114), sim/simulator/ngspice.rs (92) and simulator/plot.rs (20).
Steps done: 2 dependency comparison, 3 code for all five findings, 4 KiCad check, 5 macOS and Linux discovery plus two tests.
Anchors that moved: shell/scene_table.rs now has probe-pin at 1019, model editor at 1822–1827 and simulator at 1902–1930. The registry reaches shell/sync_selection.rs, shell/tools and sim_model_dialog outside simulator/.
Steps not done: step 1 has only a partial archive across the batch. The [group log](../../../progress/release-U-3.md) identifies the available before pictures.
Ran: cargo check --workspace --all-targets passed on 8193d7672. Both ngspice search mutations failed. Restoration passed 2/2. Keyboard, sheet probe, range formatting and embedded model checks passed.
Ran: cargo xtask scenes selected 248 and rendered 547 with 20 repeat probes and three initial failures. See the group log for retests and gate counts.
Tests added: kelvin_ngspice_directory_wins_over_path finds libngspice.dylib under a dotted KELVIN_NGSPICE directory ahead of PATH. Seen failing without the directory in candidate_folders and passing on restoration.
Tests added: mac_search_finds_the_versioned_library_in_kicad_frameworks finds libngspice.0.dylib in a temporary mirror of the Mac search list. Seen failing without Frameworks in MAC_FOLDERS and passing on restoration.
Scenes rendered and judged: 44 PNGs in D:/kelvin/u3-editor-proof/screens, revised frames in D:/kelvin/u3-editor-proof/recheck. Pin cards, device assignments, docked AC, transient curves and measurements fit.
probe-pin, sim-model-editor-button, sim-model-editor, sim-model-editor-bjt, sim-model-editor-library
sim-model-editor-ibis, sim-model-editor-embedded, simulator, simulator-run, simulator-dock
simulator-op, simulator-tabs, simulator-probe, simulator-tune, simulator-cursors
simulator-tran, simulator-tune-multi, simulator-tune-wide, simulator-measure, simulator-format
Deviations from the package: KiCad parity for UI-b6-32. KiCad 10.0.8 eeschema/dialogs/dialog_sim_format_value.cpp:94 clamps digits to 1–9, as does Kelvin. The hint explains that 0 uses 1. The 8 px command inset already comes from Rune Kit (2 px spacer plus 6 px gap).
Unsure about: Native macOS and Linux installations were unavailable. The search tests use temporary directory trees.
Lead's verdict: accepted in batch 3. The 41-scene recheck passed. See [evidence](../../../progress/release-U-3.md).
