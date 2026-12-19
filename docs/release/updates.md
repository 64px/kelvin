# Releases that Kelvin installs by itself

## Threat model

**In scope: the network and the release.** Anyone on the network, a compromised mirror or redirect, and a tampered or old release (replay). The defence is the signature: `SHA256SUMS` must carry a valid Ed25519 signature of the key that is compiled into Kelvin, the archive must match its line in that list, the package must say the version of the release and that version must be newer than every version in the install folder, the download goes over HTTPS to GitHub's hosts only (checked at every redirect hop, also for the release information), and on macOS the app must pass `codesign` for team `DV6NC6KRYL`. A download is renamed to the name that the installer trusts only after its hash matched, and it is copied into a private folder and hashed again while it is copied; Kelvin unpacks that copy and never the file that was checked.

**In scope: accidents.** A crash, power loss, two Kelvin processes, a full disk, an install folder that is not what Kelvin expects and files of the user's in an install folder. The updater must never lose a user's file and never leave the user without a working Kelvin. On Windows and Linux it does that by never touching a version that exists: a new version is unpacked into its own folder next to the old ones and the old ones are only deleted later, after a newer one has opened, and only when they still match their file list.

**Out of scope: a local attacker of the same user.** Someone who can already write to the install folder can edit the program directly. Like Sparkle and Squirrel, the updater does not defend against that, and it does not claim to.

From 0.2.1 on, Kelvin downloads, checks and installs updates (`crates/engine/src/update/`, the launcher in `crates/launcher/`). A release works for it when it has these assets:

| Asset | What Kelvin does with it |
| --- | --- |
| `Kelvin-macos-arm64.dmg` | Mounts it, copies `Kelvin.app`, requires a valid signature of team `DV6NC6KRYL`. |
| `Kelvin-windows-x64.exe` | Unpacks it with the system `tar.exe` (it reads the 7-Zip archive; the self-extractor would open a window). |
| `Kelvin-linux-x86_64.tar.xz` | Unpacks it with `tar -xJf`. |
| `SHA256SUMS` | One line per archive, as `shasum -a 256` writes it. |
| `SHA256SUMS.sig` | The Ed25519 signature of `SHA256SUMS`, 64 bytes as 128 hex characters and a newline. |

A release without `SHA256SUMS.sig` is not installed by Kelvin; the card says so and opens the release page. The tag must be `v<version>` with three plain numbers and an optional `-preview` part (`v0.2.1`, `v0.3.0-rc.1`; no `+build` text), and the package must say the same version (`app-<version>/VERSION` on Windows and Linux, written by `xtask package`; `CFBundleShortVersionString` on macOS), or Kelvin deletes the download.

## The install folder on Windows and Linux

```
Kelvin/
  Kelvin.exe       (Linux: kelvin)   the launcher: the only thing a shortcut points to
  kelvin-cli.exe   (Linux: kelvin-cli) the same for the command line
  state/           locks, markers, downloads, notes: it belongs to the install
  app-0.2.1/       one folder per version: bin/kelvin-app, bin/kelvin, VERSION, KELVIN-PACKAGE, KELVIN-FILES, share/...
  app-0.2.2/
```

Every `app-<version>` folder holds `KELVIN-PACKAGE` (the line `dev.kelvin.Kelvin`), `VERSION` and `KELVIN-FILES`. The file list names every folder and, for every file, its size and its SHA-256 (`kelvin-files 2`, tab separated, `/` as separator). `xtask package` writes the launchers and the list, `xtask package-check` verifies them on the extracted archive that ships. Nothing outside `state/` and the version folders is Kelvin's to change, and nothing in a version folder is changed after it was unpacked.

**The launcher** (`crates/launcher`, standard library only, about 300 lines) lists the `app-<version>` folders and starts the newest one that is not marked bad. A version that nobody has opened yet is *pending*: the launcher starts it with `KELVIN_UPDATE_LAUNCH=<version>` and watches it. The app writes `state/<version>.ok` from the first frame of a desktop window (the launcher variable must name the running version; scene, snap, script, calculator and drawing sheet starts never confirm). If the new version stops before it confirms and no other copy of Kelvin took over its start, the launcher writes `state/<version>.bad` and starts the version before it. The only version in the folder is never marked bad. A copy that is still running after two minutes without confirming stays pending and is judged again at the next start. Rollback is only "start the previous folder": no file of a running version is moved, renamed or overwritten, so there is no state to repair after a crash.

The launcher itself is not replaced by an update. It changes only when it must, and then by hand (the release notes say so); its protocol (`state/` markers and two environment variables) stays compatible.

## How an update is installed on Windows and Linux

1. The running Kelvin downloads the three files into `state/<version>/`, checks the signature, renames the download to its trusted name only when the hash matched, copies it into a private folder `stage-<id>` while hashing the copy, unpacks that copy with limits (a deadline, a cap on the listing and on the unpacked bytes), requires `Kelvin/app-<version>` with no links, checks that the files equal the list inside it and that the package says the release's version, syncs every file and folder, and moves the unpacked version to `state/<version>/unit`. The archive is deleted.
2. At "Restart now" or at a quit that the user has agreed to, Kelvin takes the state lock and checks again, under the lock, that the release is newer than every `app-*` folder and than the running version and that the version was not found bad. It writes the pending marker, renames `state/<version>/unit` to `app-<version>` (one rename, same volume), syncs the install folder and deletes the rest of the download. On "Restart now" it then starts the launcher with `KELVIN_UPDATE_AFTER=<running version>`; the launcher waits until no copy of that version runs and starts the new one. A plain quit installs the folder and starts nothing; the next start of the launcher picks it up.
3. A crash between the steps leaves either nothing, a pending marker without a folder (ignored, removed by the next cleanup), or an installed version that has not opened yet (judged at the next start).
4. Cleanup runs on `kelvin update` and in the background of the app. Under the state lock it keeps the running version, the newest older version that is known good, and everything newer; it removes the others only when no copy of them runs (a per-version lock `running-<version>` that every Kelvin process holds) and only when the folder equals its file list in type, size and digest (Python's compiled files in a `__pycache__` folder that Kelvin did not list are the one exception). A folder with a file of the user's, a changed file or no readable list stays, and Kelvin says so once (`state/kept-<version>`). A folder is renamed into `state/trash-<id>` before it is deleted, so a half-deleted version is never a candidate for the launcher.

Two copies that install at the same time, with any cache variables, meet in the same `state/lock`. The downloads, the markers and the locks are in the install, so no environment variable splits them.

## How an update is installed on macOS

A bundle cannot live next to its old versions, so macOS keeps the swap: the helper (`kelvin update --swap <id>`, a copy of the command line program that reads the record that it was started for and only that record) copies the verified disk image into a private folder `.<name>-update-<id>` beside the bundle, mounts that copy, checks the signature and the team, exchanges the two bundles with one atomic `renamex_np` (a volume that cannot do that stops the install), runs the new `kelvin version` and `kelvin-app --version`, starts the new app on a restart and waits for its first frame. A failure puts the old bundle back. The old bundle stays in the transaction folder until the new one has confirmed its first frame, and is deleted only when `codesign --verify --deep --strict` passes on it; otherwise it stays and the message names it. A new update waits for an unconfirmed one. The state folder is `~/Library/Caches/kelvin/updates/<hash of the bundle path>`; no cache variable moves it.

## Limits

- On macOS a plain quit installs the bundle and the first start is judged later; a start that dies before Kelvin's first line of code runs cannot be recorded. `kelvin-app --version` and `kelvin version` of the new bundle have run before the install is final.
- On Windows and Linux the launcher is not updated by the updater. A release that needs a new launcher says so, and the person replaces the two launcher files by hand.
- A user who edits a file inside an `app-<version>` folder keeps the folder (and a note) when it is old; nothing is deleted on a guess.
- A copy of Kelvin that cannot create `state/running-<version>` (a read-only install) runs without the lock and is told so on the console; such an install cannot update itself either.

## Sign `SHA256SUMS`

The private key is the vault entry `KELVIN_UPDATE_SIGNING_KEY` (a 32-byte seed as 64 hex characters). The public key is compiled into Kelvin as `PUBLIC_KEY` in `crates/engine/src/update/trust.rs`. The signing step refuses a seed whose public key is not that one.

Run it on the MacBook after `SHA256SUMS` is written (the release script already builds `xtask`), and upload the two files together with the three packages:

```sh
cd ~/kelvin-build/release-<version>
KELVIN_UPDATE_SIGNING_KEY=$(envsync get KELVIN_UPDATE_SIGNING_KEY) ~/kelvin-build/target-install/release/xtask sign-update SHA256SUMS
cat SHA256SUMS.sig
```

Check the signature with a second program before uploading (Homebrew's `openssl`; the macOS `/usr/bin/openssl` cannot verify Ed25519):

```sh
(printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'; printf '%s' b02910e854247bc4f03bff3b89c7d3badef37402326c8836818777f56233f670 | xxd -r -p) | openssl pkey -pubin -inform DER -out update-key.pem
tr -d '\n' < SHA256SUMS.sig | xxd -r -p > SHA256SUMS.sig.bin
openssl pkeyutl -verify -pubin -inkey update-key.pem -rawin -in SHA256SUMS -sigfile SHA256SUMS.sig.bin
```

It must print `Signature Verified Successfully`. Delete `update-key.pem` and `SHA256SUMS.sig.bin` after.

Never print the seed, never write it to a file, never pass it on a command line.

Planned rotation: generate a new pair (`openssl genpkey -algorithm ED25519`), put the new public key into `PUBLIC_KEY`, and sign that one release with the old seed. The signing step refuses a seed that does not match `PUBLIC_KEY`, so build `xtask` from the commit before the `PUBLIC_KEY` change for that one signature. Copies of 0.2.x trust the old key and install the rotation release; it carries the new key, and every later release is signed with the new seed (keep the old vault entry until the rotation release is out, then replace it).

A copy that does not check between the rotation release and the next one sees only a release signed by the new key, refuses it (the notice says that the signature does not match), and stays on its version. It cannot catch up by itself. So the rotation release is announced on the release page and in its notes as the one to take, stays the newest release for as long as the people who update rarely need to reach it (two weeks), and the release after it says "download this one by hand" if someone missed it. A copy that missed the transition replaces itself from the release page once; after that it trusts the new key.

Lost or leaked seed: the old key cannot sign safely any more, and a copy that trusts only the old key refuses a release that the new key signed. Publish the new version with the new `PUBLIC_KEY`, mark the release page "download this one by hand", and tell people to replace their copy from the release page. Do not try to push it through the updater.

## Try an update without publishing

Debug builds read a folder instead of GitHub when `KELVIN_UPDATE_SOURCE=<folder>` is set. The folder holds `release.json` (GitHub's reply: `tag_name`, `html_url`, `body`), the packages, `SHA256SUMS` and `SHA256SUMS.sig`. `KELVIN_UPDATE_PUBLIC_KEY=<hex>` names the key that signed it and `KELVIN_UPDATE_RUNNING_VERSION` the version to compare against. All three are ignored without the folder, and a release build refuses the folder unless `KELVIN_ALLOW_UPDATE_SOURCE=1` is set too.

```sh
kelvin update --check            # is there a newer release
kelvin update                    # download and check it
kelvin update --install --relaunch   # install the new version beside this one and start it
```
