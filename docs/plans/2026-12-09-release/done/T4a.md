# T4a Work like KiCad
Lane: [Kelvin T4a · KiCad and Kelvin interaction presets](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A0c327772-a199-4052-8e1e-fa94b8de60db)   Model: GPT-6.3 Astra High   Branch: t3/work-like-kicad-t4a   Commits: 1bf414bdf plus this record
Files changed: 13 including records. Largest by lines changed are work_like_tests.rs, release-T4a.md, shell/mod.rs, first_run/mod.rs and done/T4a.md.
Steps done: 1–5 on v02 at 29b93192e. Steps not done: O-L integration and runtime proof belong to T-C.
Anchors that had moved or were gone: use_keymap, session_settings_dir, apply_habits, say_with_action and palette/enable.rs. O2b owns receipt.rs only on O-L.
Ran: nothing, batch-built. Static checks only.
`git diff --check 29b93192e HEAD` passed for the implementation.
Rustfmt parsed 11 changed Rust files and the 3 patched O-L files.
`git apply --check docs/progress/release-T4a.md` passed against O-L working changes and the equivalent cached check passed on fc077351b.
Tests added in shell/work_like_tests.rs, in break order. Seen failing: no for all four. Exact breaks are in docs/progress/release-T4a.md.
1. work_like_kicad_sets_keys_scroll_and_motion_and_work_like_kelvin_restores_them covers Cancel, both saves, custom Q, untouched KiCad files and canvas flights.
2. the_two_commands_are_disabled_when_nothing_would_change covers both directions and mixed habits.
3. a_precise_scroll_zooms_after_work_like_kicad covers the stage wheel mapping.
4. the_first_run_import_with_keys_applies_the_whole_switch covers a real hotkey import and one actionable receipt.
Scenes rendered and judged: none. T-C has palette-work-like, preferences-mouse and preferences-invalid.
Deviations from the package: Preferences stages the command until OK. First run applies after settings reload so session-only habits survive. Linux uses 10 rotation units for dy 10, Windows and macOS use 30.
Integration: keep O-L's first_run/mod.rs, apply the delta in docs/progress/release-T4a.md once and retain both sets of keymap additions. The progress file lists Preferences context conflicts and their resolutions.
Unsure about: the receipt has one action slot. Imported keys get See what differs. Other imports keep See report or Run checks. Verify both board and no-board paths after O2a.
Lead's verdict: pending T-C batch review and orchestrator review.
