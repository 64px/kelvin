# Live update test: 0.2.1 to 0.2.2

Run this with the 0.2.2 release, on real machines, with the signed packages. No lane runs it, and nothing in it runs before the owner authorizes the 0.2.2 release (tag, GitHub release, registry). Background and limits: [updates.md](updates.md). Tick a box only with the output you saw; write the output under the box.

The update check reads GitHub's "latest release" of `hridaya423/kelvin`, and that skips drafts and pre-releases. So the only test of the real path is on the published release. Run stage 1 first (the real signed files, a local folder), then stage 2 (GitHub) on the three systems. Use a clean copy of 0.2.1 from its release page on every machine: do not use a dev build, and do not use a copy that ran an earlier rehearsal.

## Before you start

- [ ] `Cargo.toml` says `0.2.2`, `docs/release/0.2.2.md` and `docs/release/0.2.2-notes.md` hold the measured sizes and hashes, and `cargo xtask package-check <folder> --archives <dir>` passed on the three archives (it reads the files named for the version in `Cargo.toml`).
- [ ] The release folder holds `Kelvin-macos-arm64.dmg`, `Kelvin-windows-x64.exe`, `Kelvin-linux-x86_64.tar.xz`, `SHA256SUMS` and `SHA256SUMS.sig` (signed and verified with the second program, `updates.md`, "Sign `SHA256SUMS`").
- [ ] A copy of the 0.2.1 package for each system, from `https://github.com/hridaya423/kelvin/releases/tag/v0.2.1`, hash checked against its `SHA256SUMS`.
- [ ] Write down, per machine: system and version, the 0.2.1 install path, the time of each step.

## Stage 1: the real files from a folder (before the release is public)

Same code path as production except the download. Put `release.json` (`tag_name` `v0.2.2`, `html_url`, `body`) beside the five files in a folder `FEED`. Start the 0.2.1 copy with `KELVIN_UPDATE_SOURCE=FEED KELVIN_ALLOW_UPDATE_SOURCE=1` (a release build refuses the folder without the second variable).

- [ ] macOS: `kelvin update --check` names 0.2.2. The card in the app offers it, downloads it, and "Restart now" ends with 0.2.2 open. `kelvin-app --version` of the installed bundle says 0.2.2, `codesign --verify --deep --strict` and `spctl -a -vv` accept it, and `~/Library/Application Support/Kelvin/previous/Kelvin-0.2.1.app` exists.
- [ ] Windows: the same card and "Restart now". `Kelvin\app-0.2.1` and `Kelvin\app-0.2.2` sit side by side, `state\marks\0.2.2.ok` exists after the new window drew its first frame, and `Kelvin.exe` (the launcher) opened 0.2.2.
- [ ] Linux: the same, with `Kelvin/app-0.2.2` and `state/marks/0.2.2.ok`.
- [ ] Each system: a file of the user's in the install folder (a saved project next to `Kelvin.exe`, a file in `state/`) is still there and unchanged after the update.
- [ ] Each system: a tampered `SHA256SUMS` (one changed byte) in a copy of `FEED` is refused with the card's signature message, and 0.2.1 keeps running.

## Stage 2: live, on GitHub (after the owner publishes v0.2.2)

The owner publishes the release as a normal release (not a draft, not a pre-release) with the five files. Do this on the same three machines, each with a fresh 0.2.1 copy and **no** `KELVIN_UPDATE_SOURCE` set.

1. `curl -s https://api.github.com/repos/hridaya423/kelvin/releases/latest` names `v0.2.2` and lists `SHA256SUMS.sig`.
2. Start 0.2.1 (desktop start, not `--scene`). Kelvin checks at startup (Preferences > Packages and Updates > Check for Kelvin updates on startup must be on). The status bar must read **Kelvin 0.2.2 is available**; click it for the card. `kelvin update --check` must say the same.
3. Press **Download update** (or turn on **Install Kelvin updates automatically** and wait). When the card says it is ready, press **Restart now**.
4. The new window opens and shows the what's-new line for 0.2.2.

- [ ] macOS (Apple silicon, macOS 11 or later, notarized dmg, the 0.2.1 app downloaded through a browser so it carries the quarantine flag and moved to `/Applications`): steps 1 to 4, then `codesign --verify --deep --strict --verbose=2 /Applications/Kelvin.app`, `spctl -a -vv /Applications/Kelvin.app` (accepted, `Notarized Developer ID`, team `DV6NC6KRYL`), `/Applications/Kelvin.app/Contents/MacOS/kelvin version` (0.2.2), and the old app in `~/Library/Application Support/Kelvin/previous`.
- [ ] Windows 10 or 11 (0.2.1 unpacked from `Kelvin-windows-x64.exe` in a folder the user owns): steps 1 to 4, then `dir Kelvin` (both `app-` folders), `Kelvin\state\marks\0.2.2.ok`, and `Kelvin\kelvin-cli.exe version` (0.2.2). Quit once more and start `Kelvin.exe` again: it opens 0.2.2.
- [ ] Linux (x86_64, glibc 2.35 or later, 0.2.1 unpacked from the `tar.xz`): steps 1 to 4, then `ls Kelvin`, `Kelvin/state/marks/0.2.2.ok`, and `Kelvin/kelvin-cli version` (0.2.2).
- [ ] Each system: reopen a project saved by 0.2.1 in 0.2.2. It opens, and nothing in the project folder changed until the user saves.
- [ ] Each system: a second update check on 0.2.2 reports "up to date" and offers nothing.

## If a step fails

Stop. Do not tag, announce or publish the registry entry. Write the failing step, the system, `state/launcher.log` or `helper.log` (macOS: `~/Library/Application Support/Kelvin/`), and the card's text into `docs/progress/022-release-plumbing.md`. A release that was already published and cannot update 0.2.1 copies is fixed by a new release: tell people on the release page to download it by hand (the 0.2.0 route in `updates.md`).

## After it passes

The owner decides each of these, in this order:

1. Tag `v0.2.2`, if the tag is not already the published one.
2. Publish the registry entry (below).
3. Announce.

### MCP registry entry

The bundles are built by `scripts/mcpb/build.py` (one per system, `--version` defaults to the version in `Cargo.toml`) and uploaded to the GitHub release as `Kelvin-macos-arm64.mcpb`, `Kelvin-linux-x86_64.mcpb` and `Kelvin-windows-x64.mcpb`. Then, from a checkout of the release commit:

```sh
python3 -I scripts/mcpb/registry.py <folder with the three .mcpb files> --out server.json
```

It hashes each bundle, refuses a bundle whose `manifest.json` names another version, and writes `server.json` with identifiers under `releases/download/v0.2.2/`. Read `server.json`, compare each `fileSha256` with the digest GitHub shows for the uploaded asset, then (owner only) `mcp-publisher login github` and `mcp-publisher publish`. Check `https://registry.modelcontextprotocol.io/v0.1/servers?search=io.github.hridaya423/kelvin` shows `0.2.2`. `docs/launch/ready/mcp-registry-server.json` holds the generated entry of 0.2.1.
