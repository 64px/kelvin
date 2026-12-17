# pcbnew lifecycle: S-PY-01 to 07 and 09

State: implemented in `crates/api/python/pcbnew`. 20 tests pass on macOS (Python 3.14, stand-in `kipy`). Nothing has run against a real `kelvin` program or on Windows. One Rust test fails until the parent edits `docs/ax/ipc.md` (below).

## S-PY-08 interface (ready now, `crates/api/python/pcbnew/_files.py`)

The package records every file it writes or removes. The report owner reads it; nothing in the package sends it yet.

```python
from pcbnew import _files

_files.report()          # {"files_written": [absolute paths], "files_removed": [absolute paths]}
_files.listen(callback)  # callback(kind, absolute_path), kind "written" or "removed", called at each change
```

- A path is in one list only: its last change wins.
- Entries are files, plus a footprint library folder that was created or deleted.
- Recorded: `SaveBoard` (board, `.kicad_pro`, `.kicad_prl`), footprint save and delete, library create and delete, the two output formatters, DSN export, DRC report, and every plot, drill and export output, including what a `kelvin` child wrote into a `--output` path or models folder.
- Not recorded: scratch files the package makes for itself, and what a plugin writes with its own `open` or through `kipy` directly.
- A listener sees changes as they happen, so it also covers a plugin that raises or is killed.

## From py-reports

S-PY-08 is wired to `_files.listen`, and the worker sets `KELVIN_RUN_DEADLINE`. Details and limits: `py-reports.md`. The package needs no change for them.
- `SaveBoard` lists a board or project file only when it changed on disk.

## What changed

| Id | Change |
| --- | --- |
| 01 | `_files.write` (temporary file in the same folder, `fsync`, `os.replace`) for `SaveBoard` project files, `FootprintSave`, DRC report, DSN export, and every plot and drill file moved out of scratch. Bytes are unchanged. |
| 02 | `kelvin api serve` stderr goes to a scratch log; the `RuntimeError` carries its last 12 lines, the program and the exit code. |
| 03 | `KELVIN_BINARY`, then an absolute `kelvin` on `PATH`, then `kelvin[.exe]` beside the folder that holds the `pcbnew` package. A fallback prints the path used. A `PATH` hit in the current folder is refused. |
| 04 | `weakref.finalize` stops and waits for a board's server; `LoadBoard` collects garbage first. Items keep their board, so their server stays. |
| 05 | One `pcbnew: <call>: <reason>` line on stderr. `FocusOnItem`, `IsActionRunning`, `GetCurrentSelection` and the three library-table calls say it once per process. Return values are unchanged. |
| 06 | `NewBoard(filename)` serves a scratch board with KiCad's default layers and the `.kicad_pro`, `.kicad_prl`, `.kicad_dru` beside `filename`. Nothing of the user's is written before `SaveBoard`. `CreateEmptyBoard()` takes no argument, as KiCad's does. |
| 07 | A non-zero `kelvin pcb drc` returns `False` with its stderr; the old report stays; the scratch folder is removed. |
| 09 | Every `kelvin` child has a time limit: `KELVIN_RUN_DEADLINE` (Unix time in seconds, when the run ends), else 900 s. It raises `TimeoutError` with the command and stderr. |

Behaviour a script can notice:

- A read-only output file now raises or returns `False`. On POSIX a plot used to replace it.
- A replaced file is a new file: hard links to it keep the old content.
- `NewBoard` does not become `GetBoard()`, so a running plugin keeps its open board. The new board's `fp-lib-table` is not copied.

## Parent actions (files outside this package)

1. `docs/ax/ipc.md`: delete the row ``| `_board.py` | `NewBoard` | ... |``. Without this, `contract_the_gap_table_lists_each_method_of_pcbnew_that_raises_not_implemented` fails (checked with a copy of its parser: that row is the only difference).
2. `docs/ax/ipc.md`, new paragraph for S-PY-03: "A `pcbnew` script runs outside a plugin with the `pcbnew` folder's parent on `PYTHONPATH` and `kicad-python` installed. `LoadBoard` and `NewBoard` start `kelvin api serve`: the program is `KELVIN_BINARY`, else `kelvin` on `PATH`."
3. Host, S-PY-09: set `KELVIN_RUN_DEADLINE` for the plugin process. No host sets it today, so the limit is 900 s.
4. Host, S-PY-05 with S-IPC-05: the app's runner (`crates/app/src/shell/plugin_runner.rs`, `run_swig`) drops stderr written before a successful return, so the warning lines are lost there until that lands.

## Windows proof

Unit tests, with the plugin venv (real `kipy`), `TMP` and `TEMP` set to the stream's scratch folder:

```sh
"$KELVIN_PLUGIN_VENV/Scripts/python.exe" -B crates/api/python/tests/test_pcbnew_life.py
```

End to end, with a built `kelvin.exe`, `KELVIN_BINARY` unset, its folder on `PATH`, `PYTHONPATH=crates/api/python`, `KELVIN_OFFLINE=1`. Save as `proof.py` in the scratch folder and run it with an empty folder and a copy of a demo board:

```python
import os, subprocess, sys
import pcbnew
from pcbnew import _files, _session

folder, demo = sys.argv[1], sys.argv[2]
target = os.path.join(folder, "new.kicad_pcb")
board = pcbnew.NewBoard(target)
assert os.listdir(folder) == []
track = pcbnew.PCB_TRACK(board)
track.SetStart(pcbnew.VECTOR2I(0, 0))
track.SetEnd(pcbnew.VECTOR2I(1000000, 0))
track.SetLayer(pcbnew.F_Cu)
track.SetWidth(250000)
board.Add(track)
pcbnew.SaveBoard(target, board)
again = pcbnew.LoadBoard(target)
assert len(again.GetTracks()) == 1 and again.IsLayerEnabled(pcbnew.F_SilkS)
second = os.path.join(folder, "second.kicad_pcb")
pcbnew.SaveBoard(second, again)
assert open(second, "rb").read() == open(target, "rb").read()

del board, again, track
for _ in range(20):
    pcbnew.LoadBoard(demo)
print("live servers", sum(p.poll() is None for p in _session._servers))

cut = os.path.join(folder, "cut.kicad_pcb")
with open(cut, "wb") as handle:
    handle.write(open(demo, "rb").read()[:2000])
try:
    pcbnew.LoadBoard(cut)
except RuntimeError as error:
    print(error)

loaded = pcbnew.GetBoard()
assert pcbnew.WriteDRCReport(loaded, os.path.join(folder, "drc.rpt"), pcbnew.EDA_UNITS_MM, False)
writer = pcbnew.EXCELLON_WRITER(loaded)
writer.CreateDrillandMapFilesSet(os.path.join(folder, "drill"), True, False)
assert pcbnew.ExportSpecctraDSN(os.path.join(folder, "x.dsn")) is False
print(_files.report())
```

Expect: at most 2 live servers, the parse error of `cut.kicad_pcb`, one `ExportSpecctraDSN: no board in an editor` line, and `drc.rpt`, the drill files and the saved board in the report.

S-PY-06 against KiCad: run `NewBoard` and `SaveBoard` with `D:/KiCad/bin/python.exe` under `KICAD_CONFIG_HOME=C:/kelvin-build/kicad-config` and `KICAD_CACHE_HOME=C:/kelvin-build/kicad-cache`, diff the `(general)`, `(layers)` and `(setup)` blocks against Kelvin's `new.kicad_pcb`, then run `sh C:/kelvin-build/user-files-check`.

## Mutation proof (done on macOS, each in a scratch copy of the package)

| One change to the package | Test that failed (`test_contract_...`) |
| --- | --- |
| `_files.write` truncates the target | `a_write_that_dies_midway_keeps_the_old_file_and_leaves_no_temporary` and 5 more |
| project files back to `open(.., "w")` | `save_board_project_files_survive_a_failed_write` |
| `newline` ignored | `the_bytes_equal_those_of_a_plain_open` |
| no read-only check | `a_read_only_file_is_refused_and_kept` |
| no `realpath`, or no `chmod` | `a_linked_file_stays_a_link_and_the_mode_stays` |
| `move` back to `shutil.move` | `a_plot_moved_from_scratch_keeps_the_old_output_when_the_copy_fails` |
| footprint removal back to `os.remove` | `library_calls_list_what_they_wrote_and_removed` |
| child output not tracked | `an_output_that_a_child_wrote_is_listed_and_an_untouched_one_is_not` |
| `SaveBoard` not saving, or not tracked | `save_board_lists_what_the_server_wrote_and_not_what_it_left` |
| serve stderr to `DEVNULL` | `a_server_that_does_not_start_says_why` |
| serve timer not started | `a_server_that_never_answers_ends_with_the_run` |
| `close` keeps the folder | `close_ends_the_process_and_removes_its_folder` |
| relative `PATH` hit accepted, or no beside-package fallback | `the_program_comes_from_the_variable_then_path_then_beside_the_package` |
| no `finalize` | `boards_that_no_name_holds_stop_their_servers` |
| server closed at load | `an_item_keeps_the_server_of_its_board` |
| project not copied, default board not swapped in, or name not kept | `a_new_board_writes_nothing_of_the_user_and_reads_the_project_beside_it` |
| VRML or selection warning removed, or repeated every call | `editor_only_calls_keep_kicads_answer_and_name_the_reason` |
| DRC exit code ignored | `a_drc_that_fails_returns_false_names_the_cause_and_keeps_the_old_report` |
| DRC scratch folder kept | `a_drc_report_is_written_and_its_folder_removed` |
| `run` waits without limit, or deadline ignored | `a_child_that_hangs_raises_with_its_command_and_error_output` |
