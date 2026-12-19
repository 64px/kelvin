# Releases that Kelvin installs by itself

From 0.2.1 on, Kelvin downloads, checks and installs updates (`crates/engine/src/update/`). A release works for it when it has these assets:

| Asset | What Kelvin does with it |
| --- | --- |
| `Kelvin-macos-arm64.dmg` | Mounts it, copies `Kelvin.app`, requires a valid signature of team `DV6NC6KRYL`. |
| `Kelvin-windows-x64.exe` | Unpacks it with the system `tar.exe` (it reads the 7-Zip archive; the self-extractor would open a window). |
| `Kelvin-linux-x86_64.tar.xz` | Unpacks it with `tar -xJf`. |
| `SHA256SUMS` | One line per archive, as `shasum -a 256` writes it. |
| `SHA256SUMS.sig` | The Ed25519 signature of `SHA256SUMS`, 64 bytes as 128 hex characters and a newline. |

A release without `SHA256SUMS.sig` is not installed by Kelvin; the card says so and opens the release page. The tag must be `v<version>` with three plain numbers and an optional `-preview` part (`v0.2.1`, `v0.3.0-rc.1`; no `+build` text), and the package must say the same version (`Kelvin/VERSION` on Windows and Linux, written by `xtask package`; `CFBundleShortVersionString` on macOS), or Kelvin deletes the download.

A Windows or Linux package also holds the file `Kelvin/KELVIN-PACKAGE` with the line `dev.kelvin.Kelvin`, written by `xtask package`; `xtask package-check` fails on a Windows or Linux package without it, because such a release could never update itself. Kelvin replaces a folder only when it holds that file, a regular `VERSION` file and both programs; a macOS bundle needs the identifier `dev.kelvin.Kelvin`. A package folder that is a shared prefix (`~/.local`, `/usr`, `/usr/local`, `/opt`, a home folder, `Program Files`, and the like) is never replaced, marker or not, so a person who unpacks Kelvin into `~/.local` is told to update by hand.

## How an update is installed

1. The running Kelvin downloads the three files into its own folder `<cache>/kelvin/updates/<install>/<version>/` (`SHA256SUMS`, `SHA256SUMS.sig`, the package for this computer), checks the signature and the hash, and reads the version out of the package without unpacking it. The signed package stays there until the install.
2. At "Restart now" or at a quit that the user has agreed to (the install switch is on, or the user pressed "Download update"), Kelvin writes a transaction record (`transaction`) and starts a copy of its command line program from the folder `helper-<pid>`. The helper takes no path arguments: it reads everything from the record and refuses a record that does not belong to its install folder.
3. The helper checks the signature and the hash again, checks that the package is newer than the installed version, unpacks it into a fresh folder beside the install (`.Kelvin-update-<id>`, names with a random id), rejects links, absolute paths and `..` at any depth, and checks the programs and `VERSION` are regular files (macOS: also `codesign` with the team requirement).
4. After Kelvin has exited, the helper swaps the folders with one atomic exchange (`renameat2` on Linux, `renamex_np` on macOS; two renames on Windows), runs `kelvin version` of the new copy, and on a restart starts the new app and waits for it to confirm that it drew its first frame. Exit 0 without that confirmation is a failure.
5. Any failure puts the old version back. The record stays until the old version is back, so a crash between the two renames is repaired by the next start of Kelvin (`kelvin update` repairs it too). A new version that opens and confirms deletes the old one and the record; a start that dies before it confirms is rolled back by the next start. A new version that runs for two minutes without confirming is never killed: the old version waits until it confirms.

Kelvin deletes only what the transaction created: the folders named by the random id of the record, and the download folder of a version.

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

Lost or leaked seed: the old key cannot sign safely any more, and a copy that trusts only the old key refuses a release that the new key signed. Publish the new version with the new `PUBLIC_KEY`, mark the release page "download this one by hand", and tell people to replace their copy from the release page. Do not try to push it through the updater.

## Try an update without publishing

Debug builds read a folder instead of GitHub when `KELVIN_UPDATE_SOURCE=<folder>` is set. The folder holds `release.json` (GitHub's reply: `tag_name`, `html_url`, `body`), the packages, `SHA256SUMS` and `SHA256SUMS.sig`. `KELVIN_UPDATE_PUBLIC_KEY=<hex>` names the key that signed it and `KELVIN_UPDATE_RUNNING_VERSION` the version to compare against. All three are ignored without the folder, and a release build refuses the folder unless `KELVIN_ALLOW_UPDATE_SOURCE=1` is set too.

```sh
kelvin update --check            # is there a newer release
kelvin update                    # download and check it
kelvin update --install --relaunch   # replace this install and start the new version
```
