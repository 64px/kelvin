# T4a Work like KiCad
Lane: [Kelvin T4a · KiCad and Kelvin interaction presets](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A0c327772-a199-4052-8e1e-fa94b8de60db)   Model: GPT-6.3 Astra High   Branch: t3/work-like-kicad-t4a   Commits: 1bf414bdf plus this record
Files changed: 13 including records. Largest by lines changed are work_like_tests.rs, release-T4a.md, shell/mod.rs, first_run/mod.rs and done/T4a.md.
Steps done: 1–5 on v02 at 29b93192e. T-C integrated O-L and ran the checks below.
Anchors that had moved or were gone: use_keymap, session_settings_dir, apply_habits, say_with_action and palette/enable.rs. O2b owns receipt.rs only on O-L.
The worker ran static checks. T-C ran the PC checks below.
`git diff --check 29b93192e HEAD` passed for the implementation.
Rustfmt parsed 11 changed Rust files and the 3 patched O-L files.
`git apply --check docs/progress/release-T4a.md` passed against O-L working changes and the equivalent cached check passed on fc077351b.
Tests added in shell/work_like_tests.rs, in break order. Seen failing: yes for all four on seat-app2. Exact breaks are in docs/progress/release-T4a.md.
1. work_like_kicad_sets_keys_scroll_and_motion_and_work_like_kelvin_restores_them covers Cancel, both saves, custom Q, untouched KiCad files and canvas flights.
2. the_two_commands_are_disabled_when_nothing_would_change covers both directions and mixed habits.
3. a_precise_scroll_zooms_after_work_like_kicad covers the stage wheel mapping.
4. the_first_run_import_with_keys_applies_the_whole_switch covers a real hotkey import and one actionable receipt.
T-C rendered and judged palette-work-like, preferences-mouse and preferences-invalid.
Deviations from the package: Preferences stages the command until OK. First run applies after settings reload so session-only habits survive. Linux uses 10 rotation units for dy 10, Windows and macOS use 30.
Integration: keep O-L's first_run/mod.rs, apply the delta in docs/progress/release-T4a.md once and retain both sets of keymap additions. The progress file lists Preferences context conflicts and their resolutions.
Unsure about: the receipt has one action slot. Imported keys get See what differs. Other imports keep See report or Run checks. Verify both board and no-board paths after O2a.
Lead's verdict: ready for orchestrator review. Keep the root receipt formatting fix.

## T-C batch 12

Merged `7efce8fc7` with the first-run and demo handling from `0869b0b0c` in `c990bb268`. The profile is applied after loading settings. Imported keys get See what differs on the existing receipt. Other imports keep See report or Run checks. Preferences holds a draft until Save preferences. The shared keymap import handles W7 and C4. The first build exposed a missing preset qualifier in the scene table and a camera Spring passed where Curve was required. Commit `f9677606c` fixed both.

PC seat-app2 snapshot `ce56cf39a99e` ran the four deliberate breaks in one test binary. The tests failed on the stored pan value, the missing Already on reason, the wheel panning and the import keeping Kelvin. The restored run passed 22/22 across Work like, habits, saved keys, first run, State size, project creation, the overwrite guard and C4.

Judged the 1440 × 900 PNGs in C:/kelvin-build/tmp-v02-seat-app2/tc-b12-app. In palette-work-like.png both commands appear and Kelvin reads Already on. In preferences-mouse.png both choices fit above Pan and Zoom. Kelvin is selected and Save preferences remains the only primary button. In preferences-invalid.png the zoom-speed error and Show Field fit, and Save preferences is disabled. The precise wheel assertion ran on Windows. The macOS-only initial pan branch remains platform-specific.

Comments, file-size, test-bar, dead-pub, dup-fn and swallow returned zero problems. Theme reported one problem with two existing decimal formats in receipt.rs, 49 sites against 47 allowed. The orchestrator owns that formatting fix. T4a left format_ms and words untouched.
