# Releases that Kelvin installs by itself

## Threat model

**In scope: the network and the release.** Anyone on the network, a compromised mirror or redirect, and a tampered or old release (replay). The defence is the signature: `SHA256SUMS` must carry a valid Ed25519 signature of the key that is compiled into Kelvin, the archive must match its line in that list, the package must say the version of the release and that version must be newer than the one installed, the download goes over HTTPS to GitHub's hosts only (checked at every redirect hop, also for the release information), and on macOS the app must pass `codesign` for team `DV6NC6KRYL`. The running app and the helper both check signature and hash, the helper right before it unpacks.

**In scope: accidents.** A crash, power loss, two Kelvin processes, a full disk and an install folder that is not what Kelvin expects. The updater must never lose a user's file and never leave the user without a working Kelvin. It does that with four rules: one lock per install for every change of state; only what the transaction created is deleted, and only after the record says it was created; a state that Kelvin does not recognise stops everything and keeps every folder; and an install folder that holds a file which is not in the package's file list is not replaced at all.

**Out of scope: a local attacker of the same user.** Someone who can already write to the user's cache folder or to the install folder can edit the program directly. Like Sparkle and Squirrel, the updater does not defend against that, and it does not claim to. The checks that are cheap (a helper that takes no paths, a record that must belong to its install, regular files only) stay as they are, but they are not a guarantee against that attacker.

From 0.2.1 on, Kelvin downloads, checks and installs updates (`crates/engine/src/update/`). A release works for it when it has these assets:

| Asset | What Kelvin does with it |
| --- | --- |
| `Kelvin-macos-arm64.dmg` | Mounts it, copies `Kelvin.app`, requires a valid signature of team `DV6NC6KRYL`. |
| `Kelvin-windows-x64.exe` | Unpacks it with the system `tar.exe` (it reads the 7-Zip archive; the self-extractor would open a window). |
| `Kelvin-linux-x86_64.tar.xz` | Unpacks it with `tar -xJf`. |
| `SHA256SUMS` | One line per archive, as `shasum -a 256` writes it. |
| `SHA256SUMS.sig` | The Ed25519 signature of `SHA256SUMS`, 64 bytes as 128 hex characters and a newline. |

A release without `SHA256SUMS.sig` is not installed by Kelvin; the card says so and opens the release page. The tag must be `v<version>` with three plain numbers and an optional `-preview` part (`v0.2.1`, `v0.3.0-rc.1`; no `+build` text), and the package must say the same version (`Kelvin/VERSION` on Windows and Linux, written by `xtask package`; `CFBundleShortVersionString` on macOS), or Kelvin deletes the download.

A Windows or Linux package also holds two files that `xtask package` writes and `xtask package-check` verifies:

- `Kelvin/KELVIN-PACKAGE` with the line `dev.kelvin.Kelvin`. Kelvin replaces a folder only when it holds that file, a regular `VERSION` file, the file list and both programs; a macOS bundle needs the identifier `dev.kelvin.Kelvin`. A package folder that is a shared prefix (`~/.local`, `/usr`, `/usr/local`, `/opt`, a home folder, `Program Files`, and the like) is never replaced, marker or not, so a person who unpacks Kelvin into `~/.local` is told to update by hand.
- `Kelvin/KELVIN-FILES`, the list of every file and folder of that package (one path per line, `/` as the separator, a folder ends in `/`). Before an install, Kelvin walks the install folder. A file or folder that the list of the installed version does not name (Python's `__pycache__` folders excepted) is a user's, so Kelvin does not replace the folder: the card or `kelvin update` says which entries it found and opens the release page. Nothing is carried over from the old install into the new one. A macOS bundle is replaced as a whole and is not checked, because a signed bundle holds nothing of the user's.

## How an update is installed

1. The running Kelvin downloads the three files into its own folder `<cache>/kelvin/updates/<install>/<version>/` (`SHA256SUMS`, `SHA256SUMS.sig`, the package for this computer), checks the signature and the hash, and reads the version out of the package without unpacking it. The signed package stays there until the install. One download lock per install keeps two copies of Kelvin from writing the same file.
2. At "Restart now" or at a quit that the user has agreed to (the install switch is on, or the user pressed "Download update"), Kelvin takes the install lock, writes the transaction record (`transaction`, phase `pending`) and starts a copy of its command line program from the folder `helper-<pid>`. "Restart now" installs the release that was on the card when the button was pressed, also when a newer download finishes while a save prompt is open. A settings file that cannot be read is no agreement.
3. The helper takes the install lock (a real file lock, `File::try_lock` on `lock`, so it is released when the process ends, however it ends) and reads the record only then. It takes no path arguments and refuses a record that does not belong to its install folder. It creates the folder `.Kelvin-update-<id>` beside the install, records that it did (phase `staging`), checks the signature and the hash again, checks that the package is newer than the installed version, and unpacks into that folder, rejecting links, absolute paths and `..`.
4. Every running copy of Kelvin of this install holds a shared lock on the file `running`. The helper waits until it can take that lock for itself (up to a minute). If a copy is still open it changes nothing, removes its folder, and the update waits for the next quit; the release is not refused.
5. With the install to itself, the helper checks again that the install folder holds nothing outside the file list, records phase `swapping`, and swaps the folders with one atomic exchange (`renameat2` on Linux, `renamex_np` on macOS; a real failure of the exchange stops the install). Where the system has no exchange (Windows) it does two renames and keeps the gap between them as short as it can. The old version ends up in the helper's own folder (`.Kelvin-update-<id>/old`, or in `.Kelvin-update-<id>/Kelvin` after an exchange). It syncs the directories and records phase `swapped`.
6. It runs `kelvin version` and `kelvin-app --version` of the new copy, and on a restart starts the new app and waits for it to confirm that it drew its first frame (the app writes `ack-<id>` from Rune's `on_frame_drawn` on a desktop window, and only a start that registered itself with this transaction does; scene, snap, script, calculator and drawing sheet starts never do). Exit 0 without the confirmation is a failure, unless another copy of Kelvin is open: then the new version handed its start over, which is not a crash.
7. Any failure puts the old version back, from whatever state a crash left, and records the version as refused (a full disk or a read error is not a refusal). A new version that opens and confirms deletes the old one, the download and the record. A plain quit installs and starts nothing; the first start registers itself in `launch-<id>`, and a start that dies before it confirms is rolled back by the next start of any Kelvin program (`kelvin update` too), when no copy is running.

Kelvin deletes only what the transaction created: the folder `.Kelvin-update-<id>` named by the random id of the record (and only when the record says the helper made it), the download folder of a version, and the helper copies. A state that Kelvin does not recognise (a version that cannot be read, a record for another install, a folder in the way) stops everything and keeps every folder and the record. A damaged record is set aside as `transaction.damaged`.

**Known limit.** On Windows the two renames leave a gap of a few milliseconds in which the install folder does not exist. If the computer loses power exactly then, Kelvin is missing at its place until the folder `.Kelvin-update-<id>\old` is renamed to the install folder's name (the helper log in the same cache folder names it, and so does the record `transaction`). Linux and macOS have no such gap.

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
kelvin update --install --relaunch   # replace this install and start the new version
```
