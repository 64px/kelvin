# U4i Simulator, probe, tuner and measurements
Lane: thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab0c9e282-a0e8-41ed-b338-872dbc0b07c2   Model: Astra 6.3 High   Branch: t3/kelvin-u4i-simulator   Commits: 147a8547fbf624ea18108231dadd4989f981347c
Engineers repeatedly probe a pin, adjust a value and check the plot. Keep the net answer at the pin and the plot controls in order at either width.
Files changed: 15 implementation files. Largest by churn are simulator/view.rs (396), sim_model_dialog/view.rs (160), shell/tools/probe.rs (114), sim/simulator/ngspice.rs (92) and simulator/plot.rs (20).
Steps done: 2 dependency comparison, 3 code for all five findings, 4 KiCad check, 5 macOS and Linux discovery plus two tests.
Steps not done: 1 full before set and 3 after pictures. EXECUTION §4 assigns builds, mutations and scene judgments to U-3. U2d pending integration.
Anchors that moved: shell/scene_table.rs now has probe-pin at 1019, model editor at 1822–1827 and simulator at 1902–1930. The registry reaches shell/sync_selection.rs, shell/tools and sim_model_dialog outside simulator/.
Ran: `git diff --check` and `git diff --cached --check` returned 0 with no output.
Ran: `rustfmt --edition 2024 --config skip_children=true --emit stdout $(git diff --name-only HEAD -- '*.rs') >/dev/null` before commit returned 0. Parsing only.
Ran: Python compared `git show e49dc4b53:<file>` to the common base with `git merge-file -p <file> <base> <U2d>` in scratch and parsed stdout with rustfmt. "14 parsed Rust files, 5 U2d overlaps, 12 grid budgets" and "20 scenes registered". T2b handlers and U1c frame present.
Integration: "bare truncate budget delta vs U2d -4". After combining with U2d, lower xtask/src/theme_scan.rs BARE_TRUNCATE_BUDGET by four (175 to 171 in isolation). This constant is absent on the lane base. Three fewer in sim_model_dialog/view.rs and one fewer in simulator/view.rs.
Tests added: kelvin_ngspice_directory_wins_over_path finds libngspice.dylib under a dotted KELVIN_NGSPICE directory ahead of PATH. Seen failing without the directory in candidate_folders and passing on restoration.
Tests added: mac_search_finds_the_versioned_library_in_kicad_frameworks finds libngspice.0.dylib in a temporary mirror of the Mac search list. Seen failing without Frameworks in MAC_FOLDERS and passing on restoration.
U-3 test command after each mutation and restoration: `cargo test -p kelvin-engine --lib -- kelvin_ngspice_directory_wins_over_path mac_search_finds_the_versioned_library_in_kicad_frameworks`.
U-3 regression command: `cargo test -p kelvin-app -- the_simulator_keys_work_in_the_full_view_and_in_a_clicked_dock the_units_and_form_follow_the_ending_of_the_range a_probe_click_on_a_sheet_below_the_root_adds_the_net_of_that_sheet the_simulation_model_editor_embeds_a_library_file_in_the_schematic`.
Scenes rendered and judged: none by this lane. Earlier images opened under /tmp/claude-501/-Users-hridyaagrawal--t3-worktrees-kelvin-t3-ea572813-33e21835f66ae28f/6c93169a-fef8-49a8-8b9c-04590eff139c/scratchpad/b8/
simulator-dock.png shows clipped cursor controls. simulator-tran.png and simulator-run.png show the legend over traces.
sim-model-editor-library.png shows unexplained diode codes. sim-model-editor-bjt.png shows a blank temperature and excess preview space.
U-3 batch with ngspice: `cargo build --bin kelvin-app`, `cargo xtask scenes --only probe-pin`, `cargo xtask scenes --only sim-model-editor`, `cargo xtask scenes --only simulator`. Filters can include extra scenes.
Grade at 1440×900 light and dark and 960×640 light: probe-pin, sim-model-editor-button, sim-model-editor, sim-model-editor-bjt, sim-model-editor-library, sim-model-editor-ibis, sim-model-editor-embedded, simulator, simulator-run, simulator-dock, simulator-op, simulator-tabs.
Also open: simulator-probe, simulator-tune, simulator-cursors, simulator-tran, simulator-tune-multi, simulator-tune-wide, simulator-measure, simulator-format.
Orchestrator gates pending: `cargo check --workspace --all-targets`, `cargo xtask theme-check` and the full `cargo xtask scenes` sweep.
Deviations from the package: KiCad parity for UI-b6-32. KiCad 10.0.8 eeschema/dialogs/dialog_sim_format_value.cpp:94 clamps digits to 1–9, as does Kelvin. The hint explains that 0 uses 1. The 8 px command inset already comes from Rune Kit (2 px spacer plus 6 px gap).
Shared edits: U1c header actions, actual dock width, list hover IDs, probe and hint overlays, model filter and read-only device descriptions from the engine. Model names retain their original order and shape.
Unsure about: U-3 should check the pin card on a shared sheet, E-series and format buttons at 960 px, selection filter expansion, and wrapped IBIS previews. Mac and Linux library loading remains untested.
Lead's verdict: pending renders and final gates. Both ngspice discovery mutations failed and the restored engine passed 2/2. Simulator keyboard, units, sheet probe and embedded model checks passed. [Proof](../../../progress/release-U-3.md).
