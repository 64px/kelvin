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

## State

Written, not yet built: engine modules, ax command. Remaining: app (state, notice, card, preference, quit and first-frame hooks), xtask `sign-update`, `xtask package` VERSION file, docs/release, deviations entry, tests on the PC, end to end on the PC, Mac check, snapshots.
