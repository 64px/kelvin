# Python sweep: headless `pcbnew` and the plugin worker

State: Python is tested on the Mac. **The Rust edits are not compiled or run.** No git writes, network, GUI, Windows or agents.

## Fixed

| Problem | Change |
| --- | --- |
| `import pcbnew` failed in `kelvin plugin test` and `run` (N-12), with a wrong pip hint | `crates/plugins/src/python.rs` puts the package first on `PYTHONPATH`, keeps the user's entries behind it, and sets `KELVIN_BINARY` |
| Headless ran a different Python from the app | Both use `KELVIN_PYTHON`, else `plugin-venv`, else `python3` |
| Missing `kipy` said "pip install the module" | The hint names `kicad-python`, the exact interpreter and `KELVIN_PYTHON` |
| `GetBoard` without an editor raised a bare socket error | Same exception, with a hint to use `LoadBoard(path)`. With `KICAD_API_SOCKET` set, nothing changes |
| `kelvin.*` lacked many host calls in Python | Added `item`, `rules`, `review`, `datasheet`, `checkpoint`, `changes`, `try_copper`, `try_labels`, `find(kind, ...)`, `fab()`, `fab.check`, `export.layers`, `sim.run`, `lib.{find,symbol,footprint,pick,libraries}`, `measure`, `measure.{neck,coverage}`, `parts.spec_from_datasheet` |
| A missing method gave a bare `AttributeError` | The hint gives the Python spelling, the replacement for a JavaScript-only helper, or the list of methods |
| `KelvinError` dropped `reason`, `next`, `problems` and the other host fields | Kept as attributes |
| `kelvin.mm(kelvin.mm(x))` passed a wrong length on | Refused outside ±2147483647 nm, as in JavaScript |
| No examples for the board entry points | Docstrings on `LoadBoard`, `GetBoard`, `NewBoard`, `SaveBoard`; `pcbnew_index.tsv` regenerated; a headless section in `docs/ax/ipc.md` |

Collection loading in `pcbnew` was already batched (footprints and pads once per board), so it is unchanged.

## Edit outside the owned paths

`crates/app/src/shell/plugin_runner.rs` now calls `kelvin_plugins` for the package folder, interpreter and program, so there is one copy of each. Its venv test moved to `python.rs`. The earlier uncommitted warning lines in that file are untouched. `crates/plugins/src/lib.rs` has one re-export line.

## Evidence

- `cd crates/api/python && python3 -B -m unittest discover -s tests`: 83 pass, 7 of them new (`test_plugin_worker.py`).
- Seven one-line breakages (export op name, JavaScript-only hint, kipy hint, length guard, error fields, both `GetBoard` hint conditions): each made the new tests fail, and the files were restored.
- Reproduced before the fix with `target-tokens16/debug/kelvin`: `No module named 'pcbnew'`. The untrusted project plugin was refused first.
- New `worker.py` with the package on `PYTHONPATH`: the import now stops at `No module named 'kipy'` with the new hint. This Mac has no `kipy`, so **no `pcbnew` call reached a live server**.
- The `docs/ax/ipc.md` example ran on the same binary: 22 resistors on `pic_programmer`.
- `python3 -B tools/ax/pcbnew_index.py --check` passes; `plugin_raises.tsv` matches.

## For the parent

```sh
cargo test -p kelvin-plugins python
cargo test -p kelvin-ax ipc_docs
cargo check --workspace --all-targets
cargo xtask dead-pub
cargo xtask dup-fn
cargo xtask test-bar
```

`ipc_docs` matters because the new docstrings add words to the Python search rows; its ranking was not observed.

| New Rust test | Change that must make it fail |
| --- | --- |
| `contract_a_headless_python_plugin_finds_kelvins_pcbnew` | remove the `PYTHONPATH` line in `spawn_in` |
| `contract_the_users_python_path_stays_behind_kelvins_package` | drop `.chain(kept)` in `search_path` |
| `contract_the_private_python_is_the_plugin_venv…` | change `plugin-venv` |

Then, with `kicad-python` installed, run a plugin that calls `pcbnew.LoadBoard` through `kelvin plugin test`.

## Still open

- `GetBoard` finds no board in a headless run. Giving it the run's in-memory board needs the runner to serve that board; that is a design change.
- `pcbnew` edits saved by a headless plugin are outside `--preview` and the checked save, and outside the manifest permissions. This matches the app and trusted unsandboxed Python, but the import failure used to hide it.
- JavaScript only: `setup`, `build`, `inspect`, `connections`, `shape.setPoints`, `lib.create`, `lib.resolve`, `board.pour`, `board.setOutline`, `board.opens`. Porting them would copy logic; moving it into the host would serve both.
- `search` and `kelvin plugin api --python` describe `pcbnew`, not the worker's `kelvin` object.
