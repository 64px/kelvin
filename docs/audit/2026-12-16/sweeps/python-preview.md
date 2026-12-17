# Python sweep 2: `pcbnew` writers in a preview

State: the Python half is tested on the Mac. **Preview protection is not active yet:** `crates/plugins/src/invoke.rs` must call `preview_guest` (below). The `python.rs` edits are not compiled or run.

## The leak

With the real `worker.py`, asked for a preview, a plugin overwrote a board (`SaveBoard`), a netlist (`IPC356D_WRITER`, through a real `kelvin` child) and a text file (`FILE_OUTPUTFORMATTER`) in a temporary project. After the change all three raise `PermissionError` and the bytes are unchanged. The same calls still write in scratch during a preview, and write real files without one.

## Behaviour

In a preview, `python.rs` makes one folder `kp-XXXXXXXX` in the temporary folder and removes it with the worker. `worker.py` sets `KELVIN_PREVIEW`, `TMPDIR`, `TEMP`, `TMP` and `tempfile.tempdir` to it, so the package's own scratch boards, the plugin's `tempfile` files and child processes land inside. A run that is not a preview drops an inherited `KELVIN_PREVIEW`.

`pcbnew` writes, creates and deletes only inside that folder. A link does not lead out. The refusal reads:

> pcbnew did not write PATH: this is a preview. Run without preview to write it; a scratch file goes under tempfile.mkdtemp().

Covered: `SaveBoard` and `board.Save`, both formatters (when made and at `Finish`), footprint and library save and delete, drill, IPC-D-356, job file, plot, VRML and STEP writers. `WriteDRCReport` and `ExportSpecctraDSN` keep KiCad's `False` answer and print the refusal as a warning. No public signature changed. A refused `SaveBoard` keeps the pending edits and the board's name.

## Integration needed

1. In `invoke.rs`, `Runner::start`:

   ```rust
   let start = if mode == Mode::Preview { python::preview_guest } else { python::guest };
   let guest = start(&plugin, &script.params, logs).map(|guest| Box::new(guest) as Box<dyn Guest>);
   ```

   Until then `preview_guest` is dead code (a warning in `cargo check`).
2. In `docs/ax/ipc.md`, the headless paragraph says `pcbnew` saves are outside the run's preview. Change it to say that they are refused in a preview, except under the temporary folder of the run.
3. Then run `cargo check --workspace --all-targets` and `cargo test -p kelvin-plugins python`, and one `kelvin plugin run --preview` of a plugin that calls `SaveBoard`, with `kicad-python` installed. No Rust test covers the preview path yet.

## Limits

- **This is not a sandbox.** Only `pcbnew`'s writers are held. `open`, `shutil`, `subprocess` (including `kelvin` itself), direct `kipy` calls and third-party libraries still write anywhere.
- A plugin that keeps scratch files beside the project or in a fixed path such as `/tmp/x` is refused in a preview. It must use `tempfile`.
- An export from an unedited real board gives the board's own path to `kelvin pcb`, which creates a missing `.kicad_prl` beside it (seen with `ipcd356`). An existing `.kicad_prl` and `.kicad_pro` kept their bytes. The fix belongs in `kelvin pcb`: copying the board to scratch in `pcbnew` would lose the project's library tables and relative paths.
- With `KICAD_API_SOCKET` set, `pcbnew` edits still reach that live editor in a preview. Only its file save is refused.
- `kelvin plugin test` runs in apply mode, so its `pcbnew` writes are real. The preview script of a plugin is JavaScript and cannot call `pcbnew`.
- A refused plot or drill call raises before the output folder exists. Other writers may do their export work before the refusal.

## Evidence

- `cd crates/api/python && python3 -B -m unittest discover -s tests`: 91 pass, 8 of them new (`test_pcbnew_preview.py`). `test_plugin_worker.py` gained one argument.
- 15 one-line breakages of the guards and the worker: each made the new tests fail, and the files were restored.
- `tools/ax/pcbnew_index.py --check` passes.
- With `target-tokens16/debug/kelvin`: `api serve` opened its socket under a `kp-` folder (85 bytes of path on this Mac), `api serve` left its source project unchanged, and `pcb export ipcd356` and `pcb drill` changed no existing file.
- This Mac has no `kicad-python`: no `pcbnew` call reached a live server, and `SaveBoard` ran against a stand-in session. Windows was not run.

No plugin from a third party is on this Mac. The scratch use checked is the package's own (export copy, new board, library server) and the repository fixtures that save into `mkdtemp(dir=os.environ["TMP"])`.
