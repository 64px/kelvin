# 0.2.1 updater lane

Order of the owner (2026-12-18): "in 0.2.1 make sure that there is auto updates, not just checks." Kelvin downloads, verifies and installs its own updates on macOS, Windows and Linux. No version bump, tag, release or upload. The private signing key never left the vault.

Branch `021-updater`, PC seat `seat-app3`. Round 1 was reported at `1fa49b03b`. Astra's review of that head said DO NOT MERGE (7 blockers, 9 majors, 2 minors). This file records round 2.

## Design (after round 2)

- Engine module `crates/engine/src/update/`: `version.rs` (strict version syntax), `target.rs` (what counts as an install), `journal.rs` (the durable transaction record and recovery), `swap.rs` (exchange, helper run, commit, supervision), `unpack.rs` (listing and tree checks, macOS disk image), `fetch.rs` (range download), `trust.rs` (signature and hash), `mod.rs` (the flow). `update_check.rs` reads the release. `kelvin update` (crate `ax`, `self_update.rs`) is the headless surface; `kelvin update --swap` is the helper and takes no arguments. The app is `update_notice.rs` plus the quit path in `shell/leaving.rs`.
- Trust: `SHA256SUMS` must carry a valid Ed25519 signature `SHA256SUMS.sig` of the public key compiled into `update/trust.rs`; the package hash must match its line. The private seed is the vault entry `KELVIN_UPDATE_SIGNING_KEY`. Both the running app (when it downloads) and the helper (right before it unpacks) do both checks.
- One folder per install: `<cache>/kelvin/updates/<fnv-1a of the install path>/` holds `transaction` (the record), `lock`, `helper.log`, `refused.txt`, `ack-<id>`, `launches-<id>`, `helper-<pid>/` (the helper's copy of `kelvin`) and `<version>/` (`SHA256SUMS`, `SHA256SUMS.sig`, the signed package, `ready.json`). The signed package stays until the new version has opened.
- Transaction record (`journal.rs`): text file written by temp file plus rename. Phases `pending`, `staging`, `swapping`, `swapped`, `rolling-back`. The id (16 hex) names every folder beside the install: `.<name>-update-<id>`, `.<name>-previous-<id>`, `.<name>-failed-<id>`. Nothing else is ever deleted: `revert` looks at the file system, puts the old version back and removes only those names. The record stays until the old version is back, so a crash between the two renames is repaired by the next start of Kelvin or of `kelvin update`.
- Install (`mod.rs`, `swap.rs`): the app (or `kelvin update --install`) writes a `pending` record and starts a copy of `kelvin` from `helper-<pid>` with `update --swap`. The helper reads root, version, pid and relaunch arguments from the record only (it refuses to run outside a `helper-` folder and refuses a record whose root does not hash to its own folder), takes the install lock, checks signature and hash again, requires the version to be newer than the installed one, unpacks into a fresh private folder, waits for the app to exit, exchanges the folders (`renameat2` `RENAME_EXCHANGE` on Linux, `renamex_np` `RENAME_SWAP` on macOS, two renames on Windows), runs `kelvin version` of the new copy, and on a restart starts the new app and waits for its acknowledgement.
- Acknowledgement: the new app writes `ack-<id>` at its first frame (`update::started`). Exit 0 without it counts as a failure. A new version that is still running after two minutes without it is never killed: the record stays `swapped`, the old version is kept, and the next first frame commits. `update::begin_launch` runs before the window opens: if an earlier start of this version died without an acknowledgement and no helper runs, it starts a rollback helper and exits.
- Commit (`swap::commit`): carries unknown files of the old install into the new one (not into a macOS bundle), deletes the old version, the record and the signed download.
- What counts as an install (`target.rs`): Windows and Linux need `KELVIN-PACKAGE` with `dev.kelvin.Kelvin` (written by `xtask package`), a regular `VERSION` and both programs; macOS needs the bundle identifier. A folder named like a shared prefix (`.local`, `usr`, `local`, `opt`, `bin`, `lib`, `Applications`, `Program Files`, ...) or holding the home folder is never replaced.
- Unpack (`unpack.rs`): the listing (`tar -tf`, `tar -tvf`) must hold only files and folders, no absolute path, `..`, backslash or colon, exactly one top folder; after extraction every entry is walked (no links, no hard links, no reparse points, depth and count limits); the programs, `VERSION` and the marker must be regular files. macOS: read-only mount, the same checks, `codesign --verify --deep --strict` and the team requirement `DV6NC6KRYL`.
- Download (`fetch.rs`): 8 MiB `Range` requests, HTTPS to `github.com`, `release-assets.githubusercontent.com`, `objects.githubusercontent.com` only, checked at every redirect hop; at most 2 GiB; a stable total, an exact range, at most 2 restarts with backoff. Offline mode is refused before the transport, so `network-check` sees nothing.
- Consent (`update_notice.rs`): a ready update installs on a plain quit only if updates are on and the install switch is on or the user pressed "Download update", read from `kelvin.json` at quit time; "Restart now" is the user's answer of the moment. The card and the install name the same release (`updates.ready`). `plan` takes the pending update once; `left` skips the install on a forced shutdown with unsaved work.
- Test seam (unchanged): `KELVIN_UPDATE_SOURCE=<folder>` with `KELVIN_UPDATE_PUBLIC_KEY` and `KELVIN_UPDATE_RUNNING_VERSION`; a release build refuses the folder unless `KELVIN_ALLOW_UPDATE_SOURCE=1`. With the folder set, scene and snap runs also count as launches (the end to end run uses `--snap`).

## The 18 findings of the review, and what each became

| # | Finding | What it became | Proof |
| --- | --- | --- | --- |
| 1 | Verification ends before install; archive deleted, `ready.json` trusted | The signed package stays in `<version>/`; the helper re-verifies signature and hash and unpacks into a fresh private folder right before the swap; `ready.json` is only UI state | `update::tests::an_archive_swapped_after_the_download_check_is_caught_by_the_installer_before_anything_unpacks`, `a_sums_file_changed_after_the_download_check_fails_the_installers_own_signature_check`, `the_installer_unpacks_the_verified_archive_into_its_own_fresh_folder_and_leaves_the_install_alone` |
| 2 | `--swap` takes arbitrary paths | No arguments; everything comes from the record; the helper refuses to run outside a `helper-` folder or for a record of another install | end to end N7 (exit 1 and exit 2 with paths); `update::helper_work`, `run_helper` |
| 3 | `~/.local/bin` with both programs counts as a package | Marker file plus shared-prefix refusal; unknown files of a real install are kept by `carry_over` | `target::tests::two_programs_in_a_bin_folder_without_the_package_marker_are_not_an_install_and_a_shared_prefix_never_is` (Windows and Linux), `a_shared_prefix_the_home_folder_and_its_parents_are_refused_and_a_folder_of_its_own_is_not`; end to end N5, N6; `swap::tests::what_the_old_package_held_and_the_new_one_does_not_is_carried_into_the_install_and_nothing_is_overwritten` |
| 4 | `started()` and `tidy()` delete paths from `installed.txt` or `.previous` without proof | Backup paths derive from the install and the record id; only those are deleted; `tidy` deletes only version folders, dead helper folders, orphan ack files | `journal::tests::nothing_but_what_a_record_names_is_ever_removed`, `update::tests::tidying_removes_only_what_the_updater_made_and_no_longer_needs` |
| 5 | Loose version parsing; raw string becomes a path | `valid_version`: three plain numbers, optional preview of `[0-9A-Za-z-]`, no `+`, 40 characters; used for tags, records, folder names | `version::tests::only_a_plain_three_number_version_with_an_optional_preview_can_name_a_folder`, `update_check::tests::a_tag_that_is_not_a_plain_version_is_not_a_release_so_its_text_never_becomes_a_path` |
| 6 | Startup-record write errors are dropped; a working editor can be killed after 120 s | The ack write is checked and logged; the helper never kills a running new version (`Watched::Unconfirmed` keeps it) | `swap::tests::scripted::a_new_version_that_runs_but_never_confirms_is_not_killed_and_the_old_one_is_kept_until_it_does` |
| 7 | A crash between the renames leaves nothing installed | Durable record until the old version is back; atomic exchange where the system has one | `journal::tests::a_crash_between_the_two_renames_puts_the_old_version_back_where_nothing_is_installed` and four more crash cases, `swap::tests::two_folders_change_places_in_one_step_and_the_old_one_is_never_missing`, `update::tests::a_crash_after_the_swap_rolls_forward_in_the_new_version_and_back_in_the_old_one` |
| 8 | One shared stage for all releases and processes | A stage named by the record id beside the install, a folder per version, a download lock per version, an install lock and a work folder per install | `journal::tests::every_path_of_a_transaction_is_a_sibling_of_the_install_named_with_its_own_id`, `a_lock_is_held_by_one_process_at_a_time_and_a_dead_holder_does_not_keep_it`, `swap::tests::scripted::a_second_helper_while_one_runs_does_nothing`, `update::tests::an_install_key_is_the_published_fnv_1a_hash_so_every_version_of_kelvin_finds_the_same_folder` |
| 9 | A plain quit only smoke-tests; supervised exit 0 accepted without a first frame | First-frame acknowledgement for this transaction; exit 0 without it is a failure; `begin_launch` rolls back a start that died without it | `swap::tests::scripted::a_new_version_that_stops_before_the_first_frame_even_with_exit_code_zero_is_rolled_back_and_the_old_one_is_started_again`, `update::tests::a_new_version_that_died_before_it_opened_is_rolled_back_at_the_next_start_and_one_that_opened_is_not`, `journal::tests::a_start_is_judged_a_failure_only_when_an_earlier_start_ended_without_the_acknowledgement` |
| 10 | Unpack checks only the top level | Listing check before extraction, tree walk after, regular-file check of programs, `VERSION`, marker | `unpack::tests::*` (real `tar` archives with a symbolic and a hard link, an archive with `../escaped`) |
| 11 | Auto-install off does not stop a staged update; card and install can name different releases | Consent read at quit time; the card shows `updates.ready`; `asked_for_it` marks a user's download | `update_notice::tests::a_ready_update_installs_on_a_plain_quit_only_while_the_user_still_agrees_to_it`, `the_card_shows_the_update_that_is_ready_and_not_a_newer_release_that_was_only_found`, `only_a_download_that_the_user_asked_for_counts_as_agreement_to_install_it` |
| 12 | A dirty parked tab hands the quit on and drops `restart` | `hand_to` carries `restart`; a cancelled quit clears it | `shell::leaving::tests::a_quit_that_moves_to_another_tab_keeps_the_restart_and_a_cancel_clears_it` |
| 13 | Fetch: 416 resets without backoff, unbounded total | Maximum size, stable total, exact range, bounded restarts with backoff, bounded request count | `update::fetch::tests::a_file_larger_than_the_limit_is_refused_at_its_first_reply_and_nothing_is_kept`, `a_total_that_grows_between_replies_or_a_range_that_is_not_the_one_asked_for_is_refused`, `a_server_that_keeps_saying_the_file_changed_is_asked_a_bounded_number_of_times` |
| 14 | Host filter covers only the first URL; redirects can go anywhere, also HTTP | HTTPS and the allow list at every hop, relative redirects only inside the host | `update::fetch::tests::only_https_addresses_on_githubs_download_hosts_are_allowed`, `a_redirect_is_followed_inside_the_server_and_refused_towards_any_other_host` |
| 15 | Rune can run `on_quit` and `on_close`: two helpers | `plan` takes the pending update once; `left` skips the install on a forced shutdown with unsaved work; the install refuses while a record is live | `shell::leaving::tests::a_window_that_is_left_twice_installs_once_and_one_that_is_forced_with_unsaved_work_installs_nothing` |
| 16 | `xtask sign-update` panics without `KELVIN_KICAD_CONFIG`; wrong rotation text | Dispatched before the KiCad setup in `xtask/src/main.rs`; `docs/release/updates.md` has a planned rotation (sign the rotation release with the old seed) and a separate manual path for a lost or leaked seed | PC run below |
| 17 | The offline test goes into the transport and records a refused attempt | Offline is refused before the transport in `get`, which every download goes through | `update::fetch::tests::offline_mode_never_downloads_leaves_no_file_and_records_no_attempt` asserts that the refusal log gains no line of its thread |
| 18 | Weak tests | The reopen test claims a project (`claim_at_launch`) and expects its absolute path; the missing-file test uses a real 404 and counts one request; the interrupted download is stopped after one saved chunk and continued | `leaving::tests::a_confirmed_restart_installs_the_update_and_starts_the_new_version_with_the_open_project`, `fetch::tests::a_busy_server_is_asked_again_and_a_missing_file_is_asked_for_only_once`, `a_download_stopped_after_one_saved_chunk_keeps_it_and_the_next_run_continues_from_there` |

## Evidence

Head of this round: `fdaf2a014`. Windows and Linux results are from the PC seat `seat-app3` (Windows 11, WSL2 Ubuntu); the macOS results are from the Mac, with plain `rustc` harnesses of the std-only modules and no cargo there.

### Whole test filters of every module that changed (PC, Windows)

| Command | Result |
| --- | --- |
| `cargo te update` (`update::`, `update_check::` and every other test with `update` in its name) | 88 passed, 0 failed, 5 ignored |
| `cargo test -p kelvin-app -- update_notice leaving shell::workspace shell::confirm scene contrast program_tests` | 88 passed, 0 failed, 7 ignored |
| `cargo test -p kelvin-ax --lib` | 279 passed, 0 failed, 1 ignored |
| `cargo test -p xtask` | 140 passed, 0 failed, 5 ignored |
| `python3 ~/kelvin-build/021-size-check.py` | `size-check: 0 over` (`scene_table.rs` 2127 lines against 2134; no allow list raised) |

The ignored tests are the release tests and the tests that need a desktop session.

### Linux (WSL2 Ubuntu, real `tar`, real `renameat2`)

The std-only modules (`version`, `target`, `journal`, `swap`, `unpack`) as a harness: 38 passed, 0 failed. This includes the refusal of `~/.local/bin` with both programs and no marker, the real `tar` listings with a symbolic and a hard link, and the atomic exchange.

### macOS (Mac, std-only harness, no cargo)

The same five modules: 39 passed, 0 failed, 1 ignored (the ignored test is the one that opens a real release disk image). That test, run by hand on the signed and notarized `Kelvin-macos-arm64.dmg` of 0.2.0 (hash equal to the published `SHA256SUMS`), also passed: `unpack::inspect` accepted it with the team requirement in 4.4 s. `swap::run` then replaced a fake 0.1.9 app in a scratch folder with it: the record read `swapped`, the new app's signature verified, the old version sat in `previous` as 0.1.9, and `commit` removed `previous` and the record. No window opened.

### Mutation runs

Each test of this round was seen to fail with one line of the code under test changed, then the line was restored. The first round of mutations found weak tests (the tidy keep rule, the offline check, the `quit` hand-over, the root names in the journal test, the fixture folder named `missing`, the DMG without its command line program, the `+build` version, the stranger identifier, the `../../etc` version, the marker-less folder); each was strengthened and the mutant killed.

| Where | Mutants | Result |
| --- | --- | --- |
| Mac harness, 5 modules | 51 (`J1a` to `V5`) | 50 caught, 1 alive: `J8` (the failure of the second rename cannot be injected without a seam; the case is killed by other mutants of the same function) |
| Linux, targets the Mac cannot compile | 10 (`T2a`, `T2b`, `T4l`, `T4m`, `T5`, `S6l`, `S8`, `U3b`, `S2`, `S3`) | all caught, on the final tree |
| PC, engine, ax and app | 38 (`e1` to `e18`, `f1` to `f9` with `f8a` and `f8b`, `c1`, `a1` to `a9`) | the second run caught 35; the three survivors were fixed and re-run on the final tree: `e17` (tidy keep rule) and `a9` (`quit` hand-over) by stronger tests, `f8a`/`f8b` (offline) by a stronger test and by removing the redundant check in `download`; all three caught |

### End to end on Windows (A 0.2.0 to B 0.2.1)

Two real debug builds of `kelvin` and `kelvin-app` (version bumped only in the PC checkout, restored afterwards), a 7-Zip self-extracting package with `KELVIN-PACKAGE`, test keys made by `openssl`, `KELVIN_OFFLINE=1`, the local source seam. The install tree hash is `9c62f45bc1e9a008` before and after every refused case.

| Case | Result |
| --- | --- |
| N0 offline, no local source | exit 1, "network access is off", no file |
| N1 one byte changed in `SHA256SUMS` | exit 1, signature refused, only `refused.txt` left, install unchanged |
| N2 one byte changed in the archive | exit 1, checksum refused, install unchanged |
| N3 a signature of another key | exit 1, refused, install unchanged |
| N5 no `KELVIN-PACKAGE` | exit 3, "does not run from an installed package" |
| N6 package folder named `.local` | exit 3, "a folder that other programs use", files unchanged |
| N7 `--swap` from the installed program; `--swap` with paths | exit 1 "runs only from the copy that Kelvin starts"; exit 2 "takes no arguments" |
| R1 the new app exits with code 1 | `rolling back`, `the old version is back`; `VERSION` 0.2.0, tree hash identical, `refused.txt` written, only `Kelvin` beside the install |
| R2 plain quit install, then a start that died with no acknowledgement | the next start of the new app rolls back; `VERSION` 0.2.0, tree hash identical, `refused.txt` written; the old version opened again with the launch arguments of that start (`p2-snaps/r2-new.png`) |
| U1 update with restart | `the new version opened; the old one is deleted`; `VERSION` 0.2.1; `kelvin version` prints 0.2.1; the record, the acknowledgement and the signed download are gone; the new app drew the project (`p2-snaps/after.png`) |
| U2 `kelvin update` in the new copy | "Kelvin 0.2.1 is up to date." |

A copy of the helper (`helper-<pid>/kelvin.exe`) stays in the work folder after R1 and U1, because Windows cannot delete a running program; the next start's `tidy` removes it (`tidying_removes_only_what_the_updater_made_and_no_longer_needs`).

### Finding 16 on the PC

- `xtask sign-update` with `KELVIN_KICAD_CONFIG` unset and no seed: `KELVIN_UPDATE_SIGNING_KEY is not set. Run: KELVIN_UPDATE_SIGNING_KEY=$(envsync get KELVIN_UPDATE_SIGNING_KEY) xtask sign-update SHA256SUMS`, exit 1, no panic.
- The same with a throwaway seed from `openssl rand`: "the signing key is not the key that Kelvin trusts", exit 1, no `.sig` written.
- `cargo xtask package-check` on a folder without `KELVIN-PACKAGE`, and on a folder with the marker but another `VERSION`: "lacks the package marker or the VERSION file that automatic updates need", exit 1.

### Not done

- No cargo on the Mac, by the rule; the macOS code that needs the rest of the crate (`update/mod.rs`, the app) was not compiled on macOS. The std-only modules were, and the disk image path ran on a real release.
- The vault seed was not used. A signature made with the real key is the release step; the test run used a throwaway key through the seam.
- The unsupervised crash loop of the real app is covered by R2 (a fake dead launch record) and the unit tests, not by a real crash.
- The check at each redirect hop against a real non-loopback host was not run: it would reach the network. The table test and the loopback redirect tests cover the rule.
- `package-check` was run only for its refusals; a full package with the marker passes through `xtask package` on the release machine.
- `J8` stays alive (see above).
