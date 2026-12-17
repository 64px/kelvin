# pcbnew call effects: M-PY-04, M-PY-12

Written on 2026-12-16. Python ran on the Mac (3.14.2). No Rust was compiled or run.

## What changed

| File | Change |
| --- | --- |
| `tools/ax/pcbnew_index.py` | Each `F` and `M` row gets a last column, `effect`. It is read from the package source with `ast`. No file under `docs/` is read. |
| `crates/ax/src/ax/ipc_docs/pcbnew_index.tsv` | Regenerated. |
| `crates/ax/src/ax/ipc_docs/python.rs` | Reads the column and prints one `Effects:` line in `kelvin plugin api --python` and in the `about` of a search row. One new test. |

| Effect | Printed text | Rows |
| --- | --- | --- |
| `board` | can edit the board, at once or at the next flush | 412 |
| `kelvin` | can start the kelvin program | 302 |
| `raises` | every call raises an error | 190 |
| `files` | writes or removes files | 33 |
| `plot` | can write plot files in the output directory of the plot options, relative to the board's folder (that folder when unset) | 4 |

A row can carry several effects, except `raises`, which stands alone.

M-PY-12: the effect belongs to the owner's row, so a subclass lookup prints it too. 365 inherited lookups always raise: 65 already had a gap-table reason, 300 (`TypeError` stubs such as `PCB_TRACK.IsType`) showed only a signature before.

## Rules of the derivation

- `files`: the call reaches `_files.*`, `os.makedirs`, a query with `output=`, or `Session.save`. Writes into scratch folders do not count.
- `board`: the call reaches `_touch` (not the net class one), `_mark_changed`, `_added`, `_removed`, or a session edit request.
- `raises`: the body ends in `raise` and has no `return` or `yield`, or it only delegates to such a function.
- Effects follow calls to module functions, to `self` methods and to method names that are unique in the package.
- A read does not take the effect of `_flush`, `_sync_outline`, `_dim_slots`, `GetField` or `_query` (`CACHE_ONLY`). `GetField` itself keeps `board`: asked for a missing field by number, it adds one.

The audit's categories (`members/definitions.tsv`) were a cross-check. All 24 `file_effects` rows carry `files` or `plot`. The `unsupported` rows without `raises` return a value, raise in some subclasses only, or were implemented today by another change (`PCB_TABLE.ViewGetLOD`, `PCB_TARGET.TransformShapeToPolygon`).

## Tests run

- `python3 -B tools/ax/pcbnew_index.py`, then `--check`: passes, also with `PYTHONHASHSEED` 1 and 2.
- Six one-line changes to the indexer (no `plot`, no `raises`, no `_dim_slots` exception, no `CACHE_ONLY` filter, no `output=` rule, no `_plotter._run`) each made `--check` fail.
- Without the new column, every row of the index equals the one at the start, except one new row, `Session.commit`, from a package edit made during this task.

## For the parent (Windows)

- Regenerate after the last package edit: `python -B tools/ax/pcbnew_index.py`. `_board.py`, `_session.py`, `_table.py` and `_containers.py` changed while this task ran.
- `cargo test -p kelvin-ax ipc_docs`, then the `kelvin-ax` search tests: function rows have longer `about` text, so ranked results could move.
- Mutation proof for Rust: remove `.chain(effects)` in `notes`; `contract_the_python_api_says_what_a_call_does_also_through_a_subclass` must fail.
- `kelvin plugin api --python PLOT_CONTROLLER.PlotLayer` should name the output directory.

## Limits

- The analysis is static. `can` means that some argument or state reaches the effect.
- It can miss an effect behind a generated accessor (`ZONE_SETTINGS`), a callable passed in, or a method name that several classes share when the receiver is not `self`.
- A setter that changes only the Python object until `SaveBoard` carries no effect.
- `Session` is internal but listed; `Session.commit` has no effect.
- Found on the way, not changed: `UTILS_STEP_MODEL.SaveSTEP` has the engine write the file, so `_files.report()` does not list it (S-PY-08).
