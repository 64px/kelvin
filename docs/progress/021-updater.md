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

## State

Written: engine modules, `kelvin update`, app (state machine, notice, card, preference, restart and quit hooks), `xtask sign-update`, `xtask package` writes `VERSION`, `docs/release/updates.md`, deviations entry. Not yet built or tested on the PC; remaining after that: end to end on Windows with real builds A and B, snapshots, gates.
