# pcbnew output formatters: one publish path

`FILE_OUTPUTFORMATTER` and `PRETTIFIED_FILE_OUTPUTFORMATTER` each had their own temp file and `os.replace`, without `fsync` or a `chmod`. Both now hold the text in memory and publish it in `Finish` through `_files.write`. `_files.py` is unchanged.

## Behaviour that changed

- The replaced file keeps its permission bits, and the data is `fsync`ed before the rename.
- A failed `Finish` keeps the old file, leaves no temporary file and records nothing. A second call retries. Before, it returned `True` with nothing written.
- From `_files.write`: a symbolic link stays a link, and a read-only file is refused with `PermissionError`.
- No `.kicad-save-*` file sits beside the target between construction and `Finish`. The constructor still raises `RuntimeError` when the folder cannot be written.

## Evidence

macOS, Python 3.14.2, `python3 -B -m unittest discover -s tests` in `crates/api/python`, stand-in `kipy`.

- Three new tests in `tests/test_pcbnew_life.py` (`Formatters`), each on both classes.
- Old formatters: 6 failures (mode `0o644` for `0o750`, no `fsync`, temporary file left after a failed rename). After the change: 23 of 23 tests pass.
- Mutations on a scratch copy, each caught: no `chmod`, no `fsync`, no temporary cleanup, a plain `open` in either class, text dropped before the write in either class, no folder check in the constructor.

## Not checked

- Windows.
- The real `library.prettify`: the tests stub it.
- The `xtask` pcbnew oracle (needs a build). The classes' MRO is unchanged.
- `_files.write` does not `fsync` the parent folder and copies only permission bits, not the owner or extended attributes.
