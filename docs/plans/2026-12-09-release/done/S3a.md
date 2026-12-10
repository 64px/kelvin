# S3a Plugin consent, trust and sandbox edges
Lane: the S-2 lead (thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A1eba2ca9-6fb1-4994-9de3-4c2bdc1577da)   Model: Sonnet 5.5   Branch: int/S-2   Commits: 7ef64257b..8fcf2fbc3, fixes in 9ba52bd74
Files changed: 31, plugins/python.rs 151, plugins/tests.rs 132, plugins/trust.rs 116, plugins/registry.rs 72, app/shell/plugins/panel.rs 68 (lines changed)
Steps done: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11   Steps not done: none
Anchors that had moved or were gone: v02 added a net check in host.rs apply; the permission check runs before it
Ran: seat-eng cargo test -p kelvin-plugins: "test result: ok. 122 passed; 0 failed"
Ran: seat-eng cargo test -p kelvin-ax --lib scaffold: "test result: ok. 1 passed; 0 failed"
Ran: seat-router cargo test -p kelvin-app (batch filter, before the v02 merge): "test result: ok. 73 passed; 0 failed; 1 ignored"
Ran: spawn timing, five runs of a trivial Python plugin: 572, 160, 122, 127, 159 ms (no pool, each run is a new interpreter; the first is above the 300 ms line of step 10)
Tests added: a_project_js_plugin_that_asks_for_network_is_refused_until_trusted, a_manifest_edit_that_adds_a_permission_takes_the_trust_back, a_project_plugin_cannot_replace_a_built_in, an_edit_four_folders_deep_reaches_the_next_run, a_board_only_plugin_cannot_read_a_schematic_symbol, a_second_run_starts_from_a_fresh_interpreter, an_agent_cannot_scaffold_into_the_user_folder, and the app panel tests (no auto run, removed plugin, preview waits); seen failing: yes, by one broken line each (the fresh-interpreter test against the base plugins crate)
Scenes rendered and judged: plugin-consent-js, plugin-consent-python, plugin-project-trusted at 1440x900: meet section 8 (sentences whole, Show files and Trust and run the only actions besides close, no Run button while untrusted)
Deviations from the package: the plugin is reloaded before the trust check, not after (a stale manifest decides whether trust is needed); a project plugin's live preview waits for its first Run; apply with preview needs read permission on every document in its diff; no PLUG-07 test (the pool held only idle workers, so a running one could not be killed; the pool is gone); scene names use hyphens
Unsure about: project settings queries (setup, variants, history) have no permission of their own; the 320 px width was not rendered (the panel is narrower than that at 1440x900); the KiCad sentence about project plugins was not re-checked against KiCad's source
Lead's verdict: built by the lead; the orchestrator reviews
