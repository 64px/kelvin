# 0.2.1 updater lane

Order of the owner (2026-12-18): "in 0.2.1 make sure that there is auto updates, not just checks." Kelvin downloads, verifies and installs its own updates on macOS, Windows and Linux. No version bump, tag, release or upload.

Branch `021-updater`, PC seat `seat-app1`.

## Design (decisions)

- Engine module `crates/engine/src/update/` holds the logic; `update_check.rs` reads the release and now carries its assets. `kelvin update` (crate `ax`, `self_update.rs`) is the headless surface and the helper (`kelvin update --swap ...`). The app (`update_notice.rs`) drives the same functions.
- Trust: `SHA256SUMS` must carry a valid Ed25519 signature `SHA256SUMS.sig` (hex of the 64 bytes) from the public key compiled in `update/trust.rs`. The archive's SHA-256 must match its line. Crate `ed25519-compact` (MIT, no dependencies with `default-features = false`); `sha2` was already in `Cargo.lock` through `lopdf`. The private seed lives only in the owner's vault (`envsync get KELVIN_UPDATE_SIGNING_KEY`), 64 hex characters; the public key is `b02910e854247bc4f03bff3b89c7d3badef37402326c8836818777f56233f670`.
- Version binding: the unpacked package must name the release version (macOS `Info.plist`; Windows and Linux a `VERSION` file at the package root, written by `xtask package`), so an old signed package cannot be replayed under a new tag.
- macOS also needs `codesign --verify --deep --strict` and the requirement "Developer ID Application, team DV6NC6KRYL" on the unpacked app, and the bundle identifier `dev.kelvin.Kelvin`.
- Download: `Range` requests of 8 MiB through the engine's own HTTP transport, appended to `<cache>/kelvin/updates/<version>/<asset>.part`, resumed from the file length, 3 retries per chunk (2 s, 8 s, 30 s). Offline mode refuses it.
- Unpack: macOS `hdiutil attach` + `ditto` + `hdiutil detach`; Windows the system `tar.exe` (bsdtar reads the 7-Zip SFX archive directly: measured 16,808 files in 19 s, same count as the SFX run itself, and the SFX would open a progress window); Linux `tar -xJf`. The result is staged beside the install (`<parent>/.<name>-update/<folder>`) so the swap is a rename on one volume.
- Install: a helper copy of the `kelvin` CLI runs from the cache folder, waits for the app to exit, renames the install to `.<name>.previous`, renames the staged folder into place, and runs `kelvin version` from it. On "Restart now" it also starts the new app and watches for a marker file that the new app writes after its first frame (120 s). A failure at any step renames the old version back, writes the version to `refused.txt` and (on restart) starts the old version again. On a plain quit nothing is restarted, `previous` stays until the new version has opened once, then the new app deletes it.
- Not writable (read-only folder, translocated macOS app, no package layout): `prepare` returns `Failure::Manual(reason)` and the card keeps the old behaviour: it says why and opens the release page.
- Test seam: `KELVIN_UPDATE_SOURCE=<folder>` (a `release.json` in GitHub's shape and the assets as files), `KELVIN_UPDATE_PUBLIC_KEY` (hex) and `KELVIN_UPDATE_RUNNING_VERSION`. All three only work together with the folder, which a release build refuses unless `KELVIN_ALLOW_UPDATE_SOURCE=1`.

## Evidence so far

macOS, this MacBook, no cargo (the std-only modules `target.rs`, `swap.rs`, `unpack.rs` compiled with plain `rustc --test` through a harness that `#[path]`-includes the real files):

- 18 tests pass, 1 ignored (`the_signed_and_notarized_disk_image_of_a_release_passes_the_team_check`, run by hand below).
- Real signed 0.2.0 `Kelvin-macos-arm64.dmg` (SHA-256 from the release `SHA256SUMS`): attached in 0.8 s, `ditto` 8 s, `codesign --verify --deep --strict` passes, the requirement "anchor apple generic, Developer ID CA, Developer ID Application leaf, OU = DV6NC6KRYL" passes, `Info.plist` says `dev.kelvin.Kelvin` 0.2.0.
- An ad-hoc signed copy of the same app passes `--deep --strict` (integrity alone is not identity) and fails the team requirement with exit 3: the second check is what refuses it. Unit test `an_app_of_another_identity_has_no_version_and_an_ad_hoc_signed_app_is_refused`.
- Real install in a scratch folder (`~/kelvin-build/021/updater/mac-e2e.log`, never `/Applications`): a fake older `Kelvin.app` (OLD-VERSION 0.1.9) replaced by the unpacked real 0.2.0 app through `swap::run`: team check ok, version 0.2.0, swap ok, `kelvin version` of the new bundle ran as the smoke test, the old version kept in `.Kelvin.app.previous`, stage folder gone, then `commit` removed the previous version and the marker. No window was opened.
- Mutation checks (one changed line, test fails, line restored), 13 of 13 caught: no put-back after a failed second rename, leftover `previous` kept, `roll_back` not restoring, early exit counted as success, smoke test always ok, no undo after a failed smoke test, start limit ignored, job arguments crossed, any folder counted as an install, translocation allowed, no team requirement, bundle identity unchecked, process wait returning at once.

## PC evidence (seat-app1 and seat-app3, 2026-12-18)

- `cargo te update::`: 30 tests pass (trust vectors including a signature made by the owner's vault key with openssl, tampered sums, wrong key, hash vectors; fetch: ranged, resume, retry, stop, offline refusal, local copy; swap and rollback; target; unpack of a real tar.xz; the prepared-release tests of `update/tests.rs`). `cargo te update_check::`: 4 pass, one of them the new test that reads a trimmed real GitHub reply of v0.2.0 (asset names, download host, a name with a path).
- App tests on the final tree: `update_notice` 5 pass (2 new), `shell::leaving` restart tests 2 pass (new), `contrast` 2 pass with the 23 scene names, `program_tests` pass. `cargo test -p kelvin-ax --lib cli::`: 68 pass (the command list holds `update`).
- Builds (debug): A = workspace version 0.2.0, B = the same tree with the version changed to 0.2.1 for one build and restored (`git status` clean after it).
- Snapshots (headless `kelvin-app --scene ... --snap`, 1440x900 and 960x640, light and dark): `~/kelvin-build/021/updater/snaps/`. Judged by eye against `docs/design-bar.md` and `docs/screen-grades.md`: the ready card ("Kelvin 0.3.0 is ready", "Later" and "Restart now", status bar "Restart to update to Kelvin 0.3.0") and the fallback card ("Kelvin cannot update this copy by itself: the folder C:\Program Files is not writable. This copy is version 0.2.1.", "Remind me later", "Open release page") sit at the bottom right above the status bar, cover no tool or panel, and keep their text and both buttons inside the frame at 960x640 in both themes. Worst grade: none found. Not tested: the pointer path of the buttons in a real window (session 0 has no window); the button handlers are covered by the app tests above.

### End to end on Windows (`~/kelvin-build/021/updater/e2e.sh`, run on the PC; output of that run is summarised here)

A is the real debug build `kelvin.exe` and `kelvin-app.exe` (0.2.0) in a package folder `Kelvin/bin` with a `VERSION` file; B is the build of the same tree at 0.2.1, packed as a real 7-Zip SFX archive (`7z a -t7z -sfx7z.sfx`, 76 MB) with `SHA256SUMS` and a `SHA256SUMS.sig` made by openssl with a throwaway test key (the compiled key is used only by the unit tests; the test seam `KELVIN_UPDATE_SOURCE` and `KELVIN_UPDATE_PUBLIC_KEY` replaces the release page and the key for the run). `KELVIN_OFFLINE=1` stayed set for the whole run, so nothing touched the network.

| Run | Result |
| --- | --- |
| N0 offline, no local source | `kelvin update` exit 1, "network access is off", no cache files |
| N1 one byte of `SHA256SUMS` changed after signing | exit 1, "the signature of SHA256SUMS does not match Kelvin's update key", nothing downloaded, install tree hash unchanged, refusal recorded |
| N2 one byte of the archive changed | exit 1, "does not match its checksum in SHA256SUMS", the download deleted (only `refused.txt` is left), install tree unchanged |
| N3 signature checked against another key | exit 1, same refusal, install tree unchanged |
| R1 the new version's app exits with code 1 (`PING.EXE` as `kelvin-app.exe`) | helper log: "the new version is in place", "rolling back: the new version stopped before it opened (exit code: 1)", "the old version is back"; `VERSION` is 0.2.0 again, the install tree hash equals the one before, `refused.txt` has the version, the old app was started again with the launch arguments (it wrote `rb-old.png`) |
| U1 A updates itself to B with `--install --relaunch` | downloaded, signature and checksum checked, unpacked, A ended, helper: "the new version is in place", "the new version opened; the old one is deleted"; installed `VERSION` 0.2.1, installed `kelvin version` prints 0.2.1, the stage folder and `.Kelvin.previous` are gone, `started-0.2.1` was written by the new app, the new app drew `after.png` from the launch arguments |
| U2 the new copy checks again | "Kelvin 0.2.1 is up to date." |

Mutation checks on the PC (one line changed in the code under test, the named test fails, line restored; patches and script in `~/kelvin-build/021/updater/mutations.sh`):

| Changed line | Test that fails |
| --- | --- |
| last digit of the compiled `PUBLIC_KEY` | `a_signature_that_the_owners_vault_key_made_with_openssl_verifies_with_the_compiled_key` |
| signature check returns `Ok(())` | the same test, `a_signature_of_the_right_key_verifies_and_one_changed_byte_or_a_wrong_key_does_not`, `a_changed_byte_in_the_checksum_list_or_a_signature_of_another_key_is_rejected_before_anything_downloads` |
| download resumes from byte 0 | `a_partial_file_from_an_earlier_run_is_continued_and_not_started_again` |
| the `.part` file is created before the request | `offline_mode_never_downloads_and_leaves_no_file` |
| archive hash check skipped | `an_archive_with_one_changed_byte_is_deleted_and_never_unpacked` |
| version binding skipped | `a_package_that_says_it_is_another_version_than_the_release_is_rejected_and_its_files_are_deleted` |
| unsigned-release check skipped | `a_release_without_a_signature_asset_is_left_to_the_release_page` |
| `writable` always ok (Mac harness; the Windows run asserts the message only on unix) | `a_folder_that_cannot_take_new_files_is_not_writable_and_says_which` |
| asset host filter removed; asset name filter removed | `the_assets_of_a_real_github_reply_are_read_by_name_and_a_download_from_another_site_or_a_name_with_a_path_is_dropped` (both) |
| the install switch no longer makes an offer | `a_newer_release_is_downloaded_by_itself_unless_the_install_switch_is_off_and_a_copy_that_cannot_be_replaced_says_why` |
| a rejected release stays listed | `the_end_of_a_download_readies_the_update_or_drops_it_and_tells_why` |
| a plain quit request no longer clears "restart" | `restart_now_asks_about_unsaved_work_first_and_a_cancel_stops_the_restart_but_not_the_install_on_quit` (the first version of this test passed with the mutation: it now quits plainly after the cancel and fails) |
| the confirmed quit no longer relaunches | `a_confirmed_restart_installs_the_update_and_starts_the_new_version_with_the_open_project` |

One mutant stayed alive and is equivalent: ignoring the result of the probe write in `writable` still fails at the probe delete.

Last run of the final tree on the PC: `cargo te update::` 30 pass, `update_check::` 4 pass, app `update_notice` 5, `leaving::` 8 (2 restart tests), `contrast` 2, `program_tests` pass.

Not done on purpose, by the owner's speed rule of 2026-12-18: `cargo check --workspace --all-targets` and the xtask slop checks (the orchestrator runs them once on `main`).

## State

Done: engine modules, `kelvin update`, app (state machine, notice, card, preference, restart and quit hooks), `xtask sign-update`, `xtask package` writes `VERSION`, `docs/release/updates.md`, deviations entry, tests and evidence above.

What is left, and why:

- The Mac path was proven with the real signed and notarized 0.2.0 DMG through the std-only modules (no cargo on the MacBook). The whole app has not been built or run on macOS; a bundle launched from a read-only or translocated place takes the "cannot update by itself" path, which the unit tests cover.
- `xtask sign-update` with the real seed was not run (the seed never leaves the vault). Its positive path is the same `ed25519-compact` signing that the test fixtures use; the compiled key was cross-checked with a signature that openssl made with the vault key. The release doc has the openssl check to run before uploading.
- The helper that swaps the folders is a copy of the 83 MB `kelvin` command line program. A small dedicated helper would copy faster; the cost is one copy per update.
- Install on a plain quit relies on the smoke test (`kelvin version` of the new copy) and on the new app's first frame (it deletes the old version). There is no watched first window as in the restart path.
- Windows unpacking uses the system `tar.exe` (Windows 10 build 17063 and later).
- The GUI buttons ("Restart now", "Later") were not clicked in a real window; the PC session has no window. The same paths run in the app tests and, through `kelvin update --install --relaunch`, in the Windows end to end run.
