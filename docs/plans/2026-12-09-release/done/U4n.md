# U4n Plugins, console, remote symbols and database library
Lane: [U4n](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3Ab864fcd1-9947-48b9-adc2-7df419d14a26)   Model: GPT-6.3 Astra High   Branch: t3/implement-u4n-plugins-console-remote   Commits: 2bb622b31 plus this record
Files changed: 15 including records. Largest are shell/plugins/panel.rs, shell/console.rs, shell/plugins/assembly.rs, database_settings/mod.rs and remote_symbols/view.rs.
Steps done: 2 dependency review, 3 code for UI-b0-08, UI-b1-40, UI-b5-57 and UI-b6-10, 4 no decision required a KiCad source read, 5 and 6 implemented.
Anchors that had moved or were gone: scene_table.rs lines 44–45, 47, 51–52, 530, 1833–34 and 1884–88. All 13 present.
Steps not done: step 1 has only a partial archive across the batch. The [group log](../../../progress/release-U-3.md) identifies the available before pictures.
Ran: cargo check --workspace --all-targets passed on 8193d7672. Two panel runs passed 5/5 each. The stale folder mutation wrote into the next project and the restored guard passed.
Ran: cargo xtask scenes selected 248 and rendered 547 with 20 repeat probes and three initial failures. See the group log for retests and gate counts.
Tests added: a_pending_folder_choice_cannot_change_the_next_project at c954ff153. The PC-only panel fixture also checks output safety. Seen failing in first.log and passing in green.log.
Scenes rendered and judged: 55 PNGs in D:/kelvin/u3-editor-proof/screens, revised frames in D:/kelvin/u3-editor-proof/recheck. Checked file outcomes, placement progress, hidden credentials and failed sign-in.
plugin-panel-written, plugin-fab-written, plugin-fab-written-dark, assembly, assembly-dark
python-console, database-settings, database-settings-unreachable, remote-symbols, remote-symbols-empty
remote-symbols-invalid, remote-symbols-failed, remote-symbols-signing-in
Deviations from the package: approved builtin/panelizer/{kelvin-plugin.toml,index.js} add optional project-relative output. Variable-height assembly and provider rows use Rune matched hover with shared row states. Assembly offers a copy and keeps the original save warning.
Unsure about: The offline fixtures leave live ODBC, embedded Python and interactive authentication unverified.
Lead's verdict: accepted in batch 3. The 41-scene recheck passed. See [evidence](../../../progress/release-U-3.md).
