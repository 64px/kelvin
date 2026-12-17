# R2-08: `KELVIN_BINARY` for a renamed or standalone CLI

State: edited, **not compiled or run**. The "before" behaviour and the packaging gap were observed. No builds, git writes, network, GUI or agents.

## Cause

`kelvin_program()` in `crates/plugins/src/python.rs` looked only for a file named `kelvin` beside the running executable. A CLI with another name set nothing, or handed Python whatever `kelvin` sat beside it. `pcbnew` then executes that value (`_host.py` `program()`, `_session.py` `Popen`).

## Change

Python is now given, in this order:

1. A non-empty `KELVIN_BINARY` from the user. A relative path with a separator is made absolute, because the worker runs in the plugin folder. A bare name is left for `PATH`.
2. The running executable, only if the CLI's `main` declared it.
3. `kelvin` (`kelvin.exe`) beside the executable, which covers `kelvin-app`.
4. Nothing. `pcbnew` then does its own lookup (`PATH`, then beside its package).

The app and test runners never declare themselves, so their own path is never used. The declaration is a write-once static in the process; no environment variable is changed.

| File | Edit |
| --- | --- |
| `crates/plugins/src/python.rs` | `this_program_is_kelvin`, `find_kelvin`, one test |
| `crates/cli/src/main.rs` | one call at the start of `main` |
| `crates/plugins/src/lib.rs`, `crates/ax/src/lib.rs` | one name added to a re-export each (outside the owned paths; `cli` may not import `kelvin-plugins`) |

## Before, on the Mac

`~/kelvin-build/tmp-tokens16/first-checked`, copied to scratch, isolated `HOME`, `TMPDIR` and config folders, `KELVIN_OFFLINE=1`. A Python plugin returned `os.environ.get('KELVIN_BINARY', '<unset>')` through `kelvin plugin test` on a copy of `pic_programmer`.

| Copy that ran | `KELVIN_BINARY` in Python |
| --- | --- |
| `named/kelvin` | its own path |
| `renamed/kelvin-renamed` | `<unset>` |
| `decoy/kelvin-renamed`, with a shell script `decoy/kelvin` beside it | `decoy/kelvin`, the other program |

The renamed copy also ran `api serve board.kicad_pcb --keep-nets --exit-on-eof --socket …`, the command `_session.py` launches: it printed `KICAD_API_SOCKET=ipc://…`, made the socket and exited 0.

## Release packaging: `pcbnew` is not shipped

- `xtask/src/package.rs` stages the two programs, KiCad stock folders, ngspice and KiCad's Python runtime (without `site-packages`). It never copies `crates/api/python/pcbnew`.
- `/Applications/Kelvin.app` on this Mac has no `pcbnew` folder.
- `package_folder()` looks for `KELVIN_PCBNEW_PATH`, then `python/` beside the executable, then the source tree in debug builds only. So a release build has no `pcbnew` unless the user sets `KELVIN_PCBNEW_PATH`.

This change does not fix that. `docs/ax/ipc.md:149` says the runner puts Kelvin's `pcbnew` on `PYTHONPATH`; that is true of a debug build in the source tree, not of a release package. Either `package.rs` copies the package to `<program folder>/python/pcbnew` (macOS signing of files under `Contents/MacOS` needs a check), or the doc says to set `KELVIN_PCBNEW_PATH`. Not decided here.

## Limits

- No `pcbnew` call reached a server from Python: this Mac has no `kipy`.
- The declaration in `main.rs` is proven only by the real run below. The unit test covers the choice, not the wiring.
- IPC `GetKiCadBinaryPath` (`crates/api/src/common.rs`) has its own lookup, not touched.
- A relative `KELVIN_PYTHON` is still resolved by the OS as before.

## For the parent

```sh
cargo test -p kelvin-plugins python
cargo check --workspace --all-targets
cargo xtask comments
cargo xtask dead-pub
cargo xtask test-bar
```

Mutations for `contract_python_is_given_the_users_kelvin_or_a_kelvin_cli_never_another_program`. Each should fail it; restore after each. None has been run.

| Change in `find_kelvin` | Failing assert |
| --- | --- |
| try `folder.join(name)` before `running` | a renamed CLI beats a kelvin beside it |
| remove `.filter(\|value\| !value.is_empty())` | an empty override is no override |
| return `chosen` without `std::path::absolute` | the `./tools/kelvin` case |

Real run after the build:

```sh
P=$(mktemp -d); mkdir -p $P/bin $P/plugin $P/home
cp "$CARGO_TARGET_DIR/debug/kelvin" $P/bin/kelvin-renamed
printf '#!/bin/sh\nexit 1\n' > $P/bin/kelvin; chmod +x $P/bin/kelvin
printf "id='p'\nname='P'\nversion='1'\nruntime='python'\nentry='p.py'\n" > $P/plugin/kelvin-plugin.toml
printf "import os\ndef run(kelvin, params):\n    return os.environ.get('KELVIN_BINARY', '<unset>')\n" > $P/plugin/p.py
cp ~/Honey/kelvin-ref/kicad/demos/pic_programmer/pic_programmer.kicad_* $P/
k() { env -i PATH=/usr/bin:/bin HOME=$P/home TMPDIR=$P KICAD_CONFIG_HOME=$P/home/kicad KELVIN_OFFLINE=1 $P/bin/kelvin-renamed "$@"; }
k plugin trust $P/plugin
k plugin test $P/plugin --board $P/pic_programmer.kicad_pcb
```

Expected: `result` is `$P/bin/kelvin-renamed` (macOS may show it under `/private`). With the call removed from `main.rs`, it is `$P/bin/kelvin`.
