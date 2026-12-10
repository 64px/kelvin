---
name: kicad-ipc
description: A running KiCad 10 board editor reached through its IPC API (the kipy Python package), for board work on a machine where the editor is already open with the job's board loaded. Use it only when your instructions say the editor is open; otherwise this skill does not apply.
---

# KiCad through its IPC API

A KiCad board editor is open on this machine with the job's board loaded,
and its IPC API server is enabled. You reach that editor through the
`kipy` Python package with `kipython`; you do not open, close or save
project files behind the editor's back.

Connect first and confirm you are talking to the open editor:

```python
from kipy import KiCad
from kipy.util.units import from_mm, to_mm

kicad = KiCad()
board = kicad.get_board()
print(board.get_board_name())
```

Work through the board object: list footprints and tracks before you
change them, place and rotate footprints with the board API, add tracks
and vias as board objects, refill zones through the API, and save the
board (`board.save()`) in place under its present name when a step is
done. Distances in `kipy` are millimetres at the API boundary; use the
unit helpers instead of hand-multiplying.

Rules that make this arm comparable to the others:

- Edit the open board only. Do not rename files, do not create a second
  copy of the project, and do not close the editor.
- Footprints, the schematic and file names stay untouched unless the job
  says otherwise.
- After saving, run `kicad-cli` DRC and ERC from the project folder and
  read the errors. Fix what you can through the API; if a fix needs the
  schematic editor, the IPC surface does not cover it on KiCad 10.0.x —
  say so in your last line instead of editing the schematic file while
  the editor has the board open.
- Finish with one short line that says what you did.

The board editor is the program under test here: the same job, the same
limits, the same files. If `KiCad()` cannot connect, stop and say so in
one line; do not fall back to inventing a board on disk.
