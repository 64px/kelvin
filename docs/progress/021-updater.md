# 0.2.1 updater lane

Order of the owner (2026-12-18): "in 0.2.1 make sure that there is auto updates, not just checks." Kelvin downloads, verifies and installs its own updates on macOS, Windows and Linux. No version bump, tag, release or upload. The private signing key never left the vault.

Branch `021-updater`, PC seat `seat-app3`. Round 1 was reported at `1fa49b03b`, round 2 at `f53a42d29`, round 3 at `5783b1488` (Astra: DO NOT MERGE, 8 blockers B1 to B8, 9 majors, test gaps; `~/kelvin-build/021/updater/review/r3-astra.md`). This file records round 4, the orchestrator's redesign: most blockers came from replacing the live install folder in place, so on Windows and Linux nothing live is replaced any more.

## Design after round 4

Full text and the threat model: `docs/release/updates.md`. The deviation entry is in `docs/deviations.md`.

**Windows and Linux: versions side by side and a stable launcher.**

```
Kelvin/
  Kelvin.exe     (Linux: kelvin)       the launcher; shortcuts point here
  kelvin-cli.exe (Linux: kelvin-cli)   the same for the command line
  state/                               locks, markers, downloads, notes (belongs to the install)
  app-0.2.1/  app-0.2.2/               one folder per version: KELVIN-PACKAGE, VERSION, KELVIN-FILES, bin/, share/
```

- `crates/launcher` (standard library only): `layout` (folder names, markers `<v>.pending|ok|bad`, presence locks `running-<v>`, `refused.txt`), `launch` (the supervision), two bins (`kelvin-launcher` for the window, `kelvin-cli-launcher`). The GUI launcher starts the newest version that is not bad. A pending version (nobody has opened it) is started with `KELVIN_UPDATE_LAUNCH=<version>` and watched: the first drawn desktop frame writes `<v>.ok`; if it stops without that and no other copy took its start, it is marked bad and the version before it is started. A copy that still runs after two minutes stays pending. The command line launcher runs the newest known good version and holds its presence lock while it runs.
- An install (`engine/src/update/side.rs`): the download is copied into a private `stage-<id>` while it is hashed, unpacked with limits from that copy, checked against its own file list, synced and moved to `state/<v>/unit`. `install` takes the state lock, refuses a version that is not newer than the newest `app-*` or the running version, refuses a version that was found bad, rechecks the staged files, writes the pending mark, renames the unit to `app-<v>` (one rename) and syncs the root. No live file is moved, replaced or deleted.
- Cleanup (`side::tidy`, also `kelvin update`): keeps the running version, the nearest older known good one, and everything newer or pending. It deletes another version only when no copy of it runs (the presence lock is taken exclusively) and the folder equals its inventory in type, size and digest (`kelvin-files 2`; `__pycache__` with only `.pyc`/`.pyo` is tolerated). Otherwise it keeps the folder and tells the user once.
- Packaging (`xtask package`) builds `app-<v>/`, the launchers and an empty `state/`, then the inventory; `package-check` runs on the extracted artifact in the release scripts.

**macOS: the bundle swap, hardened** (`engine/src/update/bundle.rs`, moved out of `mod.rs`). The helper copies the verified archive into the transaction folder, mounts that copy, checks signature and team, exchanges the bundles with one atomic `renamex_np` (an error stops the install), smoke-runs both programs, starts the new app and waits for its first frame. The old bundle stays until the new one acknowledged; it is deleted only when `codesign --verify --deep --strict` passes on it, otherwise it is kept and named.

## Astra's eight blockers

| # | What was wrong | What it is now | Proof |
| --- | --- | --- | --- |
| B1 | The helper could unpack bytes it never authenticated | A download is verified before it is published under its trusted name. Both flows copy the archive into a private folder while hashing the copy and unpack that copy (`side::stage`, `bundle::verified_archive`) | `update::tests::an_archive_with_one_changed_byte_is_deleted_and_is_never_published_under_the_name_that_the_installer_trusts`, `an_archive_that_changes_between_the_checksum_check_and_the_unpacking_is_never_unpacked`; `bundle::tests::the_installer_copies_the_verified_archive_into_the_folder_of_its_own_transaction_and_unpacks_that_copy`, `an_archive_changed_after_the_download_check_a_changed_sums_file_or_an_unreadable_archive_never_unpacks`; mutants S9, B1 |
| B2 | A rollback deleted files that were added to the live install | Windows and Linux: there is no rollback of a live folder. A failed version is marked bad and its folder stays; cleanup deletes a folder only when every file equals its inventory. macOS: see the limits | `side::tests::a_folder_with_a_users_file_a_changed_file_or_no_readable_list_is_kept_and_the_user_is_told_once`; end to end E4 (a user file in `app-0.2.0` kept, one notice) |
| B3 | Cleanup destroyed user files and unidentified backups | Inventory v2 (type, size, SHA-256); `__pycache__` tolerated only for `.pyc`/`.pyo`; macOS deletes the old bundle only after a passing `codesign --verify`; `seen` tells a missing folder from an unreadable one; `commit` keeps a backup that cannot be identified | `target::tests::the_file_list_holds_every_folder_and_the_size_and_digest_of_every_file_and_names_what_differs`; `swap::tests::committing_deletes_the_folder_that_held_the_old_version_and_the_download_and_keeps_an_old_install_that_holds_a_users_file`, `an_old_version_that_cannot_be_identified_is_kept_with_everything_else_in_its_folder_and_never_deleted_on_a_guess`, `an_old_folder_without_its_program_is_not_taken_for_the_old_version_and_a_folder_that_cannot_be_read_is_unreadable_and_not_missing`; mutants T1n to T7n, SW10, SW14 |
| B4 | A quit could discard edits made after a tab was answered | `Tab.resolved` and `leaving.discarded` hold the work stamp (`State::work_stamp`: revision, job set, symbol edit) at the answer; `ask_next` asks a stale tab again before the quit goes on; the autosave copy is kept when the stamp differs | `shell::workspace::recheck_tests::an_edit_made_after_a_tab_was_answered_makes_it_unresolved_again_keeps_its_recovery_files_and_asks_again_before_the_quit_goes_on`; mutants AB1 to AB6 |
| B5 | Two updaters with different cache variables bypassed each other's locks and could install an older release | The state folder belongs to the install: `<install>/state` on Windows and Linux, `~/Library/Caches/kelvin/updates/<hash of the path>` on macOS (no cache variable). `install` rechecks "newer than every app folder and than the running version" under the lock; `fill` rechecks the exact old version | `update::tests::the_state_folder_belongs_to_the_install_and_two_copies_with_different_cache_variables_use_the_same_one`; `side::tests::an_update_that_is_not_newer_than_the_newest_folder_or_the_running_version_is_refused_under_the_lock_even_when_the_download_was_made_before`, `two_copies_that_install_at_once_do_not_both_run_and_a_busy_lock_is_not_waited_for`; `bundle::tests::the_state_of_a_bundle_install_is_in_the_home_folder_and_does_not_follow_a_cache_variable`; mutants S1, S1b, B9, B12; end to end E5 |
| B6 | A crash could remove the entry point | Windows and Linux: nothing is renamed away, the launcher never changes, and every start goes through the launcher, which supervises a version that was never confirmed (also a failure before `main`). macOS: the exchange is atomic; the first start is judged at the next start | `side::tests::a_crash_between_the_steps_of_an_install_leaves_the_old_version_whole_and_the_next_install_and_tidy_repair_the_rest`; the launcher tests; end to end E3 (a crash at `extracted`, `marked`, `moved`) and E2 |
| B7 | The last known good version was discarded before the replacement was proven | Windows and Linux: cleanup keeps the nearest older known good version and deletes nothing while the successor is pending. macOS: a new update waits for an unconfirmed one (a confirmed one is committed first); an unreadable or unidentified backup is kept; a rollback with no backup to go back to no longer makes Kelvin exit at every start | `side::tests::tidying_keeps_the_running_version_the_nearest_older_good_one_and_anything_newer_and_deletes_the_rest_only_when_it_matches_its_file_list`; `bundle::tests::a_new_update_waits_for_the_one_before_it_to_open_and_a_confirmed_one_is_committed_first`, `a_new_version_that_cannot_be_rolled_back_because_its_backup_is_gone_lets_kelvin_open_instead_of_leaving_at_every_start`; mutants S13, S16, B3, B3b, B7n; end to end E4 |
| B8 | Windows and Linux packaging failed its own inventory | `stage` builds the unit, the launchers and `state/` before the inventory; `check_root` verifies the exact root; `tools/release/windows.sh` and `linux.sh` run `package-check` on the extracted artifact | `xtask` package tests (140 passed). The release scripts were not run (no release) |

## Astra's nine majors

| # | Fix | Proof |
| --- | --- | --- |
| 1 A pending request could be replaced before the helper took the lock | The helper is bound to its transaction id (`claimed`); a young pending record is not cleared by another copy. Windows and Linux have no helper | `bundle::tests::a_record_that_a_helper_is_about_to_take_is_not_cleared_by_another_copy_and_an_abandoned_one_is_dropped`, `a_helper_runs_only_the_record_it_was_started_for_and_only_in_the_folder_of_its_own_install`; mutants B2, B5, B6 |
| 2 A single-instance handoff rolled back at the next launch | Launcher: a child that exits while another copy runs leaves the version pending, not bad. macOS: the helper removes the launch marker of a handed-over start | `launch::tests::a_pending_version_that_hands_its_start_to_a_copy_that_is_open_is_not_marked_bad`; `swap::tests::scripted::a_new_version_that_hands_its_start_to_a_copy_that_is_already_open_is_a_success_and_not_a_crash`; mutants LM1, SW17, SW17b |
| 3 Presence and ack eligibility were one thing | `shell::launch::auxiliary_mode` (drawing sheet by name, calculator, scripted, headless) joins the presence only; a main window registers and acknowledges. A failure to join the presence goes to the update log and the console | `shell::launch::tests::a_drawing_sheet_opened_by_name_a_calculator_and_a_scripted_run_are_not_the_main_window_that_confirms_an_update`; `side::tests::a_new_version_that_was_not_started_by_the_launcher_for_it_does_not_confirm_itself`; `bundle::tests::a_command_line_run_never_registers_a_start_and_a_window_does`; mutants AL1, S4, B8 |
| 4 Power-loss durability | `sync_dir` returns its error (and works on Windows); `sync_tree` after the extraction; `journal::clear` removes the markers before the record and stops on an error | `journal::tests::a_marker_that_cannot_be_removed_stops_the_clearing_and_leaves_the_record_so_that_nothing_is_forgotten_half_way`; mutants J1 to J3, JL5c to JL5e. The barriers themselves cannot be tested without a power cut |
| 5 Cleanup took a read error for absence | `tidy` stops and logs when the record cannot be read | `bundle::tests::tidying_removes_only_what_the_updater_made_and_no_longer_needs_and_nothing_when_the_record_cannot_be_read` |
| 6 Consent withdrawal was bypassed | `Updates.choices` holds the window's answer even when the write fails; `stop_if_switched_off` also drops the pending metadata request; `poll_check` and `poll_work` recheck | `update_notice::tests::a_withdrawal_that_could_not_be_saved_still_stops_the_download_and_the_pending_check`, `a_check_that_answers_after_the_user_switched_updates_off_leaves_no_notice_and_no_record`, `a_download_that_finishes_after_the_user_withdrew_consent_is_dropped_and_one_the_user_asked_for_is_kept`; mutants AC1 to AC3, AC5, AC7, A10 |
| 7 Transient failures refused good releases | `unpack::Fault` is `Bad`, `Io` or `Said`; a failed `tar`, a version read or a `codesign` run that gave no verdict is `Io`; a full disk at the launch marker is `Watched::Environment` and refuses nothing | `update::tests::a_signed_download_that_tar_cannot_list_is_tried_again_later_and_is_not_refused_for_good`; `swap::tests::scripted::a_state_folder_that_cannot_take_the_record_of_the_start_is_the_machines_fault_and_not_the_releases`; mutants SW20, SW21, SW25, SW32 |
| 8 Archive and subprocess limits | `unpack::run_with` has a deadline (it kills the process), an output cap, and a watch on the unpacked size (6 GiB) while it writes | `unpack::tests::a_program_that_hangs_is_stopped_at_its_deadline_and_one_that_prints_too_much_is_stopped_at_its_limit_and_neither_is_a_verdict_on_the_release_except_the_flood`, `a_program_that_unpacks_more_than_its_budget_is_stopped_while_it_writes`; mutants U1 to U4 |
| 9 An install named `old` collided with its backup | `target::shape` refuses `old`, `failed` and shared prefixes. Windows and Linux have no backup path at all | `target::tests::an_install_folder_named_like_a_name_that_the_update_uses_for_its_backup_is_refused` |

Tests that Astra named as weak: the swap tests were rewritten (`two_folders_change_places_in_one_step_and_the_old_one_is_never_missing` shows the exchange itself; the macOS user-file test injects a failing verifier instead of accepting the deletion; the handoff test asserts that the launch marker is gone), `update::tests` and `side::tests` have the not-newer cases, the app tests listed above exist, and the Mac mutants JL7, SW1, SW7 and SW24 were rerun. Not rewritten: `unpack::tests::the_requirement_names_the_team_and_the_developer_id_certificates_and_nothing_looser` is still a substring test of a string builder; the real check is the Mac harness with a real `codesign` (`an_app_of_another_identity_has_no_version_and_an_ad_hoc_signed_app_is_refused`, `a_disk_image_is_inspected_and_unpacked_to_the_app_and_the_version_and_identity_are_read_from_it`).

## Evidence

Windows results are from the PC seat `seat-app3` (Windows 11). The macOS flow in `bundle.rs` takes an injectable extractor, so its tests run on the PC; the std-only modules (`target`, `journal`, `swap`, `unpack`, the launcher) also ran on the Mac with a plain `rustc` harness (no cargo on the Mac).

### Whole test filters

| Command | Result |
| --- | --- |
| PC `cargo te update` | 116 passed, 0 failed, 5 ignored |
| PC `cargo test -p kelvin-launcher` | 6 passed (the layout and version tests; the supervision tests need a Unix shell) |
| Mac `rustc --test` of the launcher crate | 17 passed (layout 5, launch 11, version 1) |
| PC `cargo test -p kelvin-ax --lib` | 279 passed, 0 failed, 1 ignored |
| PC `cargo test -p xtask` | 140 passed, 0 failed, 5 ignored |
| PC `cargo test -p kelvin-app -- update_notice leaving shell::workspace shell::launch preferences kelvin_json` | 117 passed, 0 failed, 1 ignored |
| Mac harness of `target`, `journal`, `swap`, `unpack` (real `hdiutil` and `codesign`) | 45 passed, 0 failed, 1 ignored |
| `python3 ~/kelvin-build/021-size-check.py` | `size-check: 0 over` (the swap tests moved to `swap_tests.rs`; no allow list raised) |
| `cargo check` warnings in the updater files of the engine and in the app files this lane touched | none |

The `ax` and `xtask` runs are from before the last edits of this round; none of those edits touch either crate. The ignored tests are the release tests and the tests that need a desktop session.

### End to end on Windows (A 0.2.0 to B 0.2.1 to C 0.2.2)

Real debug builds of `kelvin`, `kelvin-app` and the two launchers (the version bumped only in the PC checkout and restored with `git checkout`), test keys made by `openssl`, a local release folder (`KELVIN_UPDATE_SOURCE`), a 7-Zip self-extracting package. The script is `~/kelvin-build/021/updater/e2e4/e2e4.sh`, the log `r4-e2e.log`. The pictures in `out4/` are the stock `update-notice` scene; they only show that the window of the launched version drew, and prove nothing about the updater.

| Case | Result |
| --- | --- |
| N0 offline, no local source | exit 1, "network access is off"; nothing downloaded |
| N1 / N2 / N3 a changed byte in `SHA256SUMS`; a changed byte in the archive; a signature of another key | exit 1 each with the reason; `refused.txt` names the version; the tree hash of `app-0.2.0` is unchanged |
| N5 / N6 no package marker; install in a folder named `.local` | exit 3 each ("does not run from an installed package", "a folder that other programs use"); nothing written |
| N7 `kelvin update --swap` on Windows | exit 1, the helper command runs only on a Mac |
| E5 two updaters with different `KICAD_CACHE_HOME` and `XDG_CACHE_HOME` start together | one installs; the other says "another copy of Kelvin is downloading an update" (exit 1); `app-0.2.1` equals its package; `app-0.2.0` is unchanged; the cache folders hold nothing of the update |
| E1 the launcher starts the pending B | the launcher exits 0; B drew its first frame (949 ms); `0.2.1.ok` exists; `kelvin version` through the command line launcher says 0.2.1 (E1b) |
| E3 a crash at `extracted`, `marked`, `moved` (`KELVIN_UPDATE_CRASH_AT`, exit 86) | after each crash `app-0.2.0` keeps its tree hash and the next start opens; a repair run installs `app-0.2.1`, which equals its package. After `moved`, B is in place and pending, and the next start confirms it |
| E2 B stops before its first frame | `0.2.1.bad` is written, `refused.txt` says why, A starts, a second start does not try B again; `app-0.2.0` is unchanged |
| E4 C after B | C confirmed; a user file `my-notes.txt` inside `app-0.2.0` keeps that folder and gives one notice; after the file is gone, a pristine `app-0.2.0` stays while a copy of it holds its presence lock (25 s) and is deleted after the copy closes; `app-0.2.1` (the last confirmed) and `app-0.2.2` stay |

Two observations, not failures: `state/launcher.log` is not written in the normal fall-back (the reason is in `refused.txt`), and `state/running-<v>` files stay behind (they are the lock files; nothing reads their contents).

### Mutation runs

Each new or rewritten test was seen to fail with one changed line of the code under test; the line was restored and the tree checked clean afterwards. The patterns are in `~/kelvin-build/021/updater/mut4/` (`run4.py` and `run4b.py` for the Mac harness, `runl.py` for the launcher, `gen4.py` and `pcmut4.sh` for the PC); the logs are `r4-mutants-*.log` and `r4-mut-*.log` in `~/kelvin-build/021/updater/`.

| Where | Mutants | Result |
| --- | --- | --- |
| Mac harness: `target`, `journal`, `swap`, `unpack` (`JL1` to `JL4`, `JL6` to `JL10`, `SW1` to `SW3`, `SW5` to `SW12`, `SW14`, `SW16`, `SW18` to `SW25`, `SW27`, `SW32`; `JL5c` to `JL5e`, `SW4`, `SW15`, `SW17`, `SW17b`; `U3`) | 40 | 40 caught. The four that Astra named, `JL7`, `SW1`, `SW7`, `SW24`, are among them. Five patterns of the old run did not match the new code and were rewritten (`JL5c` to `JL5e`, `SW4`, `SW15`, `SW17`) |
| Mac launcher (`LM1` to `LM14`, `LM8b`) | 15 | `LM8` and `LM14` were alive on the first run (the launcher passed its own environment variables on to a child; the presence did not wait for a cleanup that held the version). Two tests were added and both are caught now: `a_version_that_the_launcher_starts_never_inherits_the_watch_or_the_wait_of_the_start_that_made_the_launcher`, `a_presence_waits_for_a_cleanup_that_holds_the_version_for_a_moment_and_gives_up_at_its_limit`. 15 caught |
| PC engine, first set (`M18`, `F1`, `F3`, `T4`, `S1` to `S16`, `B1` to `B12`, `J1` to `J3`, `SW4`, `SW15`, `SW17`, `SW17b`, `T1n` to `T7n`, `U1` to `U4`) | 51 | 44 caught. Alive or not run: `S14` (a guard in `side::install` that the newest-version check already covers: the guard was deleted, not tested), `S15` (no test of `held`: test added), `B7` (a cargo error, not a result; the code changed, see `B7n`), `SW15`, `SW17`, `SW17b`, `U3` (their tests are Unix-only and were caught on the Mac) |
| PC engine, second set (`S15`, `B7n`, `B7m`, `S9b`, `B1b`) | 5 | 5 caught. `S9` and `B1` of the first set also removed the copy call; `S9b` and `B1b` change only the comparison. `B7n` and `B7m` are the two halves of the rollback loop fix |
| PC app, first set (`A1`, `A5`, `A6`, `A8`, `A9`, `A10`, `AB1` to `AB6`, `AC1` to `AC3`, `AC5`, `AC7`, `AL1`) | 18 | 15 caught. Alive: `AB2` and `AB4` (the quit kept the recovery copy only by the test title, not by an assertion) and `AC7` (the preferences window did not pin the in-memory withdrawal). Three tests were added |
| PC app, third set (`AB2`, `AB4`, `AC7`) | 3 | 3 caught, each by its own new test: `a_parked_tab_that_was_edited_after_its_answer_keeps_its_recovery_copy_when_kelvin_quits`, `an_edit_made_after_the_user_discarded_the_open_document_keeps_its_recovery_copy_when_kelvin_quits`, `switching_updates_off_in_the_preferences_stops_the_running_download_even_when_the_setting_cannot_be_saved` |

The PC tree was identical before and after every mutation run (`pcmut4.sh` compares `git diff` before and after). A restart of the PC at 12:12 interrupted one run in the middle of `S15`; the next run undid that mutant with `git checkout` first and the patch was applied again afterwards.

## Not done, and limits

- On macOS the rollback removes the failed new bundle without a file check. A signed bundle holds no user data by design, and a file added inside it breaks its signature, but the code does not look. Windows and Linux keep every failed version's folder.
- The launcher is not updated by an update (Windows and Linux). A release that needs a new launcher says so and the person replaces the two files by hand. The protocol between launcher and app (markers and two variables) is stable.
- 0.2.0 installs are not migrated: a 0.2.0 install has no launcher and no `app-<version>` folder, so it takes the next release by hand.
- A plain quit install on macOS is judged at the next start; a start that dies before Kelvin's first line of code runs cannot be recorded.
- The `fsync` and directory sync calls cannot be tested without a power cut; the tests prove what is written and in which order, not the barriers.
- The acknowledgement from a real desktop frame ran end to end on Windows (E1, E4). It did not run on macOS or Linux; the Unix paths ran only in the Mac harness and the unit tests.
- The release scripts `tools/release/windows.sh` and `linux.sh` were edited and not run (no release, no artifact). `package-check` ran in the xtask tests only.
- `failpoint` (`KELVIN_UPDATE_CRASH_AT`) exits the process, so only the end to end run covers it; no unit test does.
- The Linux harness under WSL (`linux-harness.sh`) was not adapted to the new modules this round.
- No release, tag, version bump or upload; the vault seed was not used.
