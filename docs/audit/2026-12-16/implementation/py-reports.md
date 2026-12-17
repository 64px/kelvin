# Python plugin reports: S-PY-08, S-PY-10, S-IPC-05

Written on 2026-12-16. No Rust was compiled or tested. The parent's Windows run is the proof of the Rust side.

## What changed

| Row | Behaviour | Code |
| --- | --- | --- |
| S-PY-08 | A Python run reports `files_written` and `files_removed` in `kelvin plugin run`, `kelvin plugin test` and the `do {plugin}` reply. The worker listens to `pcbnew._files` (the interface in `py-life.md`), so the list survives a raised error, a time limit and a cancel. A failed run also names up to 10 paths of each kind in `cause` and reports the exports as written. | `worker.py`, `python.rs`, `logs.rs`, `run.rs`, `report.rs` |
| S-PY-10 | `kelvin plugin list` adds `footprint_wizard: "footprint wizard: loads, not run by Kelvin"` to a Python plugin that declares one, and `footprint_wizards` for a `.py` file or folder without a manifest in a plugin root. `kelvin plugin test` adds `footprint_wizard`. The scan reads source and runs nothing. | `report.rs`, `ax/src/plugin.rs` |
| S-IPC-05 | One line per kind of request that did nothing goes to the existing `warnings` list. IPC replies and errors reach the plugin unchanged. | `worker.py` |

The requests that get a line:

| Request | Condition |
| --- | --- |
| `ParseAndCreateItemsFromString` | the reply holds no item |
| `DeleteItems`, `HitTest` | a schematic document |
| `RefillZones` with a zone list, `RunAction`, `InteractiveMoveItems` | the server answers `AS_UNIMPLEMENTED` |
| selection, visible layers, active layer, appearance | the server is one that `pcbnew.LoadBoard` started |

The worker also sets `KELVIN_RUN_DEADLINE` for S-PY-09 (`pcbnew/_host.py` reads it): 59 s from the start, the 60 s script limit less 1 s to report.

No file of the `pcbnew` package was edited. The worker wraps `pcbnew._session.Session` and `kipy.client.KiCadClient.send` at import.

## Coverage

Run on the Mac, Python 3.14.2: the real `worker.py` under a framed host, with the real `_files.py` and stand-ins for `kipy` and `pcbnew._session`. It passed for a finished run and for a killed run. The body of the new `python.rs` test also ran against the real worker and sent the four expected frames. The harness lived in the session scratch folder and is not in the repository.

Not run: every Rust line, both new Rust tests, and anything with the real `kipy` (it is not installed here).

For the Windows run:

- `cargo check --workspace --all-targets`
- `python::tests::a_killed_plugin_still_reports_its_package_files_and_requests_that_did_nothing`
- `report::tests::list_names_a_footprint_wizard_as_loaded_and_not_run`
- With the real `kipy`: a plugin that calls `ParseAndCreateItemsFromString` and `FootprintSave` under `kelvin plugin test` shows the warning and the path.

## Mutations

Each of these changes to `worker.py` made the harness fail (14 of 14):

- drop the `pcbnew._files` hook
- send every file as written
- never mark a served client as headless
- mark every client as headless
- drop the empty-reply condition of `ParseAndCreateItemsFromString`
- drop the schematic condition of `DeleteItems`
- drop the `RefillZones` line
- drop `RunAction` from the no-editor line
- accept any error code as unimplemented
- drop the `HitTest` line
- repeat a warning on every call
- lose the reply of a wrapped `send`
- swallow the error of a wrapped `send`
- leave `KELVIN_RUN_DEADLINE` unset

Still to do on Windows for the two Rust tests, one at a time:

- In `PythonGuest::abandon`, remove the drain loop: the `python.rs` test must fail.
- In `noted`, pass `false` for a `removed` frame: the `python.rs` test must fail.
- In `listing`, remove the `footprint_wizard` field: the `report.rs` test must fail.
- In `declares_a_wizard`, remove `indent.trim().is_empty()`: the `report.rs` test must fail.

## Limits

- The file lists hold what the `pcbnew` package writes. A plugin's own `open`, a save through `kipy`, a program it starts and a child Python process are not listed.
- A report shows 100 paths per list and then adds `files_written_total` or `files_removed_total`. After 10,000 distinct paths it sets `files_untracked`.
- A successful run that only writes files has no `effects` field, so the `do` idempotency key does not record it.
- The app's plugin panel and its auto-review test still look at `outputs.files` only.
- The selection and view line needs a server from `LoadBoard`. A `kelvin api serve` that the plugin started itself, or one behind `KICAD_API_SOCKET`, may or may not have an editor, so no line is written.
- Under `LoadBoard`, `GetCurrentSelection` sends no request. The package writes its own line for it into `logs`, not `warnings`.
- The request lines cover Kelvin Python plugins, not KiCad IPC action plugins.
- The `kipy` wrapper assumes `KiCadClient.send(command, response_type)` and `ApiError.code`.
- The deadline comes from the default Python limits. A caller that overrides the limits does not change it.
- The wizard scan finds bases named `FootprintWizardPlugin`, `FootprintWizard` or `HelpfulFootprintWizardPlugin`, in files up to 1 MiB, 3 folders deep, 500 entries per plugin. An aliased base is missed. KiCad's own scripting folders are not scanned.
- S-PY-10 also asks for a row in `docs/ax/ipc.md`. It is not written: the file is outside this task, and its gap table is read as the list of `NotImplementedError` sites, so the wizard note belongs below the table.
