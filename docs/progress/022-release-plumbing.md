# 022-release-plumbing

Branch `022-release-plumbing`. Plan: section 11 of `docs/plans/2026-12-20-0.2.2.md`. Nothing is published, tagged or version-bumped by this lane.

## Done

- `xtask/src/readme_claims.rs`: `release_documents` reads `docs/release/<version>.md` and `<version>-notes.md`, with the version from `[workspace.package]` in `Cargo.toml` (it was `0.2.0` for both). `cargo xtask package-check --archives` goes through the same function.
  - The claim parser follows the notes that 0.2.1 actually uses: each archive appears once as `[name](url) (N MB)` (the 0.2.0 `## Download` table is gone), the Windows folder claim and the `Windows unpacked bytes` line are required only when the notes or README state a folder size, and the hashes from the release before are in `## Earlier release hashes` (was `## December 8 rehearsal`).
  - New `docs/release/0.2.1.md` (measurements from GitHub's asset sizes and digests of `v0.2.1`), also the template for `0.2.2.md`.
  - Test `release_documents_follow_the_workspace_version` pins the hardcoded-version bug. `package_claims_reject_an_earlier_release_hash_and_a_wrong_size` was ported to the new format.
- `scripts/mcpb/build.py`: `--version` defaults to the workspace version (was `0.2.0`).
- `scripts/mcpb/registry.py` (new): hashes the three `.mcpb` bundles, refuses a bundle whose manifest names another version, writes `server.json` with `releases/download/v<version>/` identifiers. Publishes nothing.
- `docs/launch/ready/mcp-registry-server.json`: was `version 0.2.1` with `v0.2.0` URLs and hashes; now the generated 0.2.1 entry.
- `docs/release/live-update-test-0.2.2.md`: checklist for 0.2.1 -> 0.2.2 on macOS (notarized), Windows, Linux: stage 1 with the real signed files from a folder, stage 2 on GitHub after the owner publishes; the registry steps.

## Remaining (needs the owner's release authorization)

- Write `docs/release/0.2.2.md` and `0.2.2-notes.md` from the real packages; run `cargo xtask package-check <folder> --archives <dir>`.
- Build the three `.mcpb` bundles, run `registry.py`, `mcp-publisher publish`.
- Run the live update test on the three systems.

## Decisions

- The updater only sees a published, non-prerelease GitHub release, so a true live test cannot run before publication; stage 1 (folder feed, real signed files) covers everything but the download.
- `scripts/mcpb/registry.py` and `build.py` each carry a copy of `workspace_version` (`python -I` does not put the script folder on `sys.path`).

## Not mine, seen

- `cargo xtask readme-claims` also fails on the README's "686 tools"; the server lists 687 (`--full-tools`). Another lane's tool count; fix in README at merge.
- `docs/release/0.2.0.md` and `tools/release/linux.sh` still describe how to build packages for 0.2.0 by name.

## Evidence

`~/kelvin-build/022/release-plumbing/`: `baseline.log` (main: `Kelvin-windows-x64.exe states 98.8 MB, data gives 97766580 bytes`, the stale 0.2.0 file), `after.log`.

## Gate numbers (seat-eng3, 2026-12-20)

- `cargo test -p xtask readme_claims`: 3 passed. Break-checks: hardcoding `0.2.0` in `release_documents` fails `release_documents_follow_the_workspace_version`; removing the download size comparison fails `package_claims_reject_an_earlier_release_hash_and_a_wrong_size`.
- `cargo xtask readme-claims`: the size error of main (`Kelvin-windows-x64.exe states 98.8 MB, data gives 97766580 bytes`) is gone; the one error left is the README tool count (686 against 687).
- `cargo check --workspace --all-targets` ok (3 min 16 s); `comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`: 0 problems. `021-size-check.py`: 0 over.
- `registry.py` on the real 0.2.1 bundles: hashes equal GitHub's asset digests; with `--version 0.2.2` it exits 1 (`manifest says 0.2.1, the release is 0.2.2`).
