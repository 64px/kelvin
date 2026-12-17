# R2-09: stock symbol and footprint discovery on macOS

State: patched in the shared v02 tree. Not built or tested. The root agent runs the checks below.

## Cause

`stock_data_dir` looked in two places: the program's own bundle, then `share/kicad` two levels above `KICAD_CLI`. A development or loose binary has no bundle libraries. A KiCad.app keeps its data in `Contents/SharedSupport`, so the `KICAD_CLI` path never matched on macOS either.

## Change

The search order in `crates/engine/src/project/paths.rs` (`find_stock_data_path`):

1. `KICAD_STOCK_DATA_HOME`, `KICAD_RUN_FROM_BUILD_DIR` or the program's own bundle, as before, when the folder exists.
2. From `KICAD_CLI`: `share/kicad`, then on macOS `SharedSupport`.
3. On macOS only: `~/Applications`, then `/Applications`, each with `KiCad/KiCad.app` and `KiCad.app`. Skipped when `KICAD_STOCK_DATA_HOME` or `KICAD_RUN_FROM_BUILD_DIR` is set.

Windows and Linux search the same folders as before. User and project library tables, `kicad_common.json` variables and `KICAD10_*_DIR` variables keep their precedence.

When no table lists a library, `lib.find` and `lib.libraries` now say what to do. With a global table, the note names that file. Without one, it names KiCad, `KICAD_STOCK_DATA_HOME` and the project table. `LibList` gained an optional `note` for this.

## Proof so far

Pinned binary `~/kelvin-build/tmp-tokens16/first-checked`, MCP, `KELVIN_OFFLINE=1`, fresh `HOME`, settings and cache folders, a scratch project:

```sh
mkdir -p "$SCRATCH"
python3 -I docs/audit/2026-12-16/sweeps/stock_probe.py <kelvin binary> "$SCRATCH"
```

| Run | Symbol search `resistor` | Footprint search `0603` | `libraries()` |
| --- | --- | --- | --- |
| no overrides | 0 hits, "nothing was searched" | 0 hits | `[]`, no reason |
| control, `KICAD_STOCK_DATA_HOME` set by hand | 178 | 317 | lists libraries |

The control shows that the stock folder is the only missing input. It does not show that the patch works.

## Root checks

1. `cargo test -p kelvin-engine` without `KICAD_CLI` and with it. New test: `a_mac_without_variables_finds_the_stock_data_of_an_installed_kicad_and_an_override_stops_that_search`. Extended: the empty-manager assertions in `ax/tests/identities.rs`.
2. Break `stock_data_path_of_kicad_app` to return `None` and see the new test fail. Not done here.
3. Build `kelvin`, rerun the probe. The `no-env` run should match the control.

## Limits

- `crates/plugins/kelvin.d.ts` (the `lib.libraries` signature) does not declare `note?: string`. It is outside this task's paths.
- On a Mac with KiCad installed, engine tests that returned early without stock data now run. They may fail for reasons this task did not cause or did cause; neither is known yet.
- To isolate a test from the installed KiCad, set `KICAD_STOCK_DATA_HOME` to a missing or empty folder. A fresh `HOME` alone does not hide `/Applications`. `probe.py` with `stock=None` therefore finds the libraries after this patch.
- Renamed or versioned app folders (nightlies, a second KiCad beside the first) are not searched. Set `KICAD_STOCK_DATA_HOME` for those. The KiCad version of a found app is not checked.
- A global table that chains to a removed `Kelvin.app` or `KiCad.app` stays as the user wrote it. The search reports it and does not replace it.
- KiCad itself searches only its own bundle. Kelvin is a separate app, so this lookup has no upstream source. `docs/deviations.md` is unchanged; the orchestrator decides whether it needs an entry.
