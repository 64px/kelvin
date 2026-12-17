# R2-09: release packages stage `pcbnew`

State: edited, **not compiled**. No cargo build, test or release script ran. Follows `python-bin.md`.

## Layout

| Platform | Adapter | Why it is found |
| --- | --- | --- |
| macOS | `Kelvin.app/Contents/MacOS/python/pcbnew` | `package_folder()` looks in `python/` beside the executable |
| Windows, Linux | `bin/python/pcbnew` | same |

A standalone script with that `python` folder on `PYTHONPATH` also finds `kelvin` through `_host._beside_package`.

## Changes

| File | Change |
| --- | --- |
| `xtask/src/package.rs` | `stage_pcbnew` copies the modules that `__init__`, `_console` and `_runner` import, and replaces an older copy |
| `xtask/src/package.rs` | `package-check` has a `pcbnew` line: the shipped files equal the source modules, and a plugin of the packaged CLI takes `pcbnew` from the package |
| `xtask/src/package.rs` | `Info.plist` sets `PYTHONDONTWRITEBYTECODE=1`; `isolated` replaces the copied environment setup; one test |
| `tools/release/macos.sh` | signs each file under `Contents/MacOS/python`, and verifies the seal of the copy taken from the DMG |
| `docs/ax/ipc.md` | says where a release package has the adapter |

The selection is by import, not by `git ls-files`: `_files.py` and `_host.py` are untracked today and are needed. Nothing else is copied, so no `__pycache__`, test, stray file, symlink or third-party package ships. `kipy` still comes from the user's `kicad-python`. A `from . import` split over lines stops the packaging with an error.

## Observed offline

| Check | Result |
| --- | --- |
| Import rule, repeated in Python on the source tree | 96 of 96 modules, no extra, none missing |
| Developer paths in those modules | none (`user folder` in `package-check` also scans them) |
| Scratch bundle, Mach-O and bundle signed only, as `macos.sh` did | `codesign` fails: `code object is not signed at all` on a `.py` |
| Scratch bundle, each `.py` signed | verifies; also on the mounted DMG and on a `ditto` copy of it |
| Same bundle unpacked with `/usr/bin/unzip` | fails: the `.py` signatures are extended attributes and were lost |
| `__pycache__` added after signing | seal fails |
| Prebuilt `tmp-tokens16/first-checked` in a scratch bundle, adapter staged | a plugin gets `pcbnew` from the bundle |
| Same, adapter removed | it gets the source tree (debug build; a release build has no such fallback) |
| Generated `Info.plist` | `plutil -lint` passes |
| `comments`, `swallow`, `dup-fn`, `test-bar` (prebuilt `target-tokens16/debug/xtask`) | 0 problems |
| `file-size` | 1 problem, not from this work: `crates/engine/src/core/mod.rs` has 1001 lines |
| `rustfmt` parse of `package.rs`, `bash -n macos.sh` | pass |

## Limits

- The installed `/Applications/Kelvin.app` (0.2.0, Dec 14) has no adapter lookup: in it, a staged adapter is not found. The release must be built from a tree that has the v02 `crates/plugins/src/python.rs`.
- A symlink to the macOS CLI (for example in `/usr/local/bin`) does not find the adapter. Observed: macOS gives the link's path as the executable.
- The app's console and action plugins run Python without a bytecode prefix (`shell/console.rs`, `shell/plugin_runner.rs`). `LSEnvironment` covers a launch from Finder or the Dock, not a launch of `kelvin-app` from a terminal, which can write `__pycache__` into the bundle. A standalone script needs `python3 -B`.
- Notarization of a bundle with signed `.py` files was not tried. It needs Apple's service.
- Apple's layout puts data in `Contents/Resources`, which needs no per-file signature and survives any unzip. That needs a change outside this scope: `package_folder()` (and `_beside_package`) would have to look in `../Resources/python`. Consider it if notarization objects, together with the symlink case and `.env("PYTHONDONTWRITEBYTECODE", "1")` in the two app launchers.

## For the parent

```sh
cargo test -p xtask package
cargo check --workspace --all-targets
cargo xtask dead-pub
```

Mutations for `contract_a_package_takes_only_the_pcbnew_modules_it_imports`. Each should fail it; none has been run.

| Change in `package.rs` | What fails |
| --- | --- |
| `stage_pcbnew` copies every file of the source folder | the staged list |
| remove the `remove_dir_all` | `_stale.py` stays in the list |
| remove the `is_file` check on a source module | the symlink case |

Proof on a release build, on the Mac: `bash tools/release/macos.sh <lane>`. Expect `pcbnew adapter: 96 modules` from `package`, `pcbnew: 96 modules match the source, and a plugin of the packaged CLI finds them` from `package-check`, an accepted notarization and no `codesign` error. `package-check` runs `python3` from `/usr/bin` (3.9 here); Windows uses the packaged `python-runtime`. On Windows and Linux the same two lines must appear.

To see the check fail: delete `python/pcbnew/_files.py` from a staged folder and run `cargo xtask package-check <folder>`.
