# Releases that Kelvin installs by itself

From 0.2.1 on, Kelvin downloads, checks and installs updates (`crates/engine/src/update/`). A release works for it when it has these assets:

| Asset | What Kelvin does with it |
| --- | --- |
| `Kelvin-macos-arm64.dmg` | Mounts it, copies `Kelvin.app`, requires a valid signature of team `DV6NC6KRYL`. |
| `Kelvin-windows-x64.exe` | Unpacks it with the system `tar.exe` (it reads the 7-Zip archive; the self-extractor would open a window). |
| `Kelvin-linux-x86_64.tar.xz` | Unpacks it with `tar -xJf`. |
| `SHA256SUMS` | One line per archive, as `shasum -a 256` writes it. |
| `SHA256SUMS.sig` | The Ed25519 signature of `SHA256SUMS`, 64 bytes as 128 hex characters and a newline. |

A release without `SHA256SUMS.sig` is not installed by Kelvin; the card says so and opens the release page. The tag must be `v<version>` and the package must say the same version (`Kelvin/VERSION` on Windows and Linux, written by `xtask package`; `CFBundleShortVersionString` on macOS), or Kelvin deletes the download.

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

Never print the seed, never write it to a file, never pass it on a command line. If the seed is lost or leaks: generate a new pair (`openssl genpkey -algorithm ED25519`), replace the vault entry and `PUBLIC_KEY`, and ship that as a release that 0.2.1 installs, signed with the old key. Every copy that is older than that release then cannot update past it until it is installed by hand.

## Try an update without publishing

Debug builds read a folder instead of GitHub when `KELVIN_UPDATE_SOURCE=<folder>` is set. The folder holds `release.json` (GitHub's reply: `tag_name`, `html_url`, `body`), the packages, `SHA256SUMS` and `SHA256SUMS.sig`. `KELVIN_UPDATE_PUBLIC_KEY=<hex>` names the key that signed it and `KELVIN_UPDATE_RUNNING_VERSION` the version to compare against. All three are ignored without the folder, and a release build refuses the folder unless `KELVIN_ALLOW_UPDATE_SOURCE=1` is set too.

```sh
kelvin update --check            # is there a newer release
kelvin update                    # download, check and unpack it beside this install
kelvin update --install --relaunch   # replace this install and start the new version
```
