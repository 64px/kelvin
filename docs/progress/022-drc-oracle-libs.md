# 022-drc-oracle-libs

Lane of the 0.2.2 work. Branch `022-drc-oracle-libs`, seat `seat-eng3`. Started 2026-12-21 08:42 (Mac clock).

## Finding

`cargo xtask drc-compare` on `main` (5ca0b1917) against the stored KiCad oracle: boards equal 166, different 135, no oracle 6, errors 0. On 2026-12-07: 301 equal, 0 different. Every difference is a library kind: 188 extra `lib_footprint_mismatch`, 137 missing and 28 extra `lib_footprint_issues`.

## Cause

Not `1ea4b5076` (path variables of `kicad_common.json`). The oracle's `kicad_common.json` has `environment.vars` empty (`C:/kelvin-build/kicad-config/10.0/kicad_common.json`), and `FootprintLibraries::with_settings` already read it before that commit.

The cause is `4a1a8266d7` (2026-12-17, "Refine the editor and expand agent and KiCad API workflows"), in `crates/engine/src/library/tables.rs` `configured_rows`: it changed `TableFiles::find(kind, settings_dir, None, project_dir)` to pass `stock_data_dir()`. `TableFiles::find` then falls back to `<stock>/template/fp-lib-table` (155 libraries) when the settings folder has no table. The settings folder of the oracle (`C:/kelvin-build/kicad-config/10.0`) has no `fp-lib-table`, so:

- `kicad-cli` finds no global table: every footprint library is "not included in the current configuration" (`lib_footprint_issues`);
- Kelvin finds the stock table: the library exists, so it reports `lib_footprint_mismatch` where the board copy differs from the library copy, and `lib_footprint_issues` for the other kinds ("not found in library", not enabled).

KiCad 10.0.8 `LIBRARY_MANAGER::loadTables` (`common/libraries/library_manager.cpp:87-145`) reads the global table from `PATHS::GetUserSettingsPath()` only, `tableFileName(type)`; a missing file logs "No library table found" and leaves the table unset. `kicad-cli` never calls `CreateGlobalTable` (only `startwizard_provider_libraries.cpp:349-360` and the two library table panels do). Between `e02e045bc` (2026-12-08, `configured_rows` passes `None`) and `4a1a8266d7`, Kelvin did the same.

## Which side was wrong

Kelvin. It read a file KiCad does not read in that configuration, and no entry in `docs/deviations.md` allows it (rule 2 of that file: no number in an output may differ because of a deviation, and this one changes DRC and ERC counts).

## Fix

`configured_rows` passes `None` for the stock folder again (exact port of `loadTables`). The first run of Kelvin still writes the global tables the way KiCad's GUI does (`project/start_wizard.rs` `create_global_table`), so a user of the app has tables; only a settings folder that has none (a fresh `KICAD_CONFIG_HOME`, as `kicad-cli` sees it) now gives "no libraries".

Test: `library::tables::tests::a_settings_folder_without_library_tables_gives_the_checks_no_libraries_whatever_the_stock_template_lists`.

## For the orchestrator

- `docs/plans/2026-12-14-ship.md` line 35 speaks of "the new stock-library fallback". If the owner wants that fallback as a product feature for headless use (MCP with no first run), it is a deviation (rule 5 of `docs/deviations.md`): it cannot qualify under rule 2, because it changes counts against `kicad-cli` under the same settings folder. The conservative answer, taken here: exact port.
- `LibraryManager` (`library/manager.rs:103`, the app's library lists) still passes the stock folder to `TableFiles::find`. Not touched: it does not feed ERC or DRC.

## Evidence

(filled in below as the runs finish)
