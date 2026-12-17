# pcbnew text and table: M-PY-03, M-PY-07, M-PY-11

KiCad source: 10.0.8 (`e432beac`, local copy at `~/kelvin-ref/kicad`).

## M-PY-03: done for board text and fields

`EDA_TEXT_SET.TextHitTest` follows `PCB_TEXT::TextHitTest` and `EDA_TEXT::TextHitTest`:

- Point form: the point turns by minus the draw rotation around the text position, then meets the text box. Knockout text adds `GetKnockoutTextMargin` to the accuracy. Text boxes (`PCB_TEXTBOX`) do not.
- Unrotated text without knockout keeps `GetBoundingBox`, which is the same rectangle for `PCB_TEXT` and `PCB_FIELD` and expands text variables.
- Box form: `(box, True)` now means "contains". Before, `aContains` was ignored unless an accuracy followed it.
- A rotated `PCB_TEXTBOX` or dimension raises `NotImplementedError` in the point form, a rotated `PCB_TEXTBOX` also in the box form. Before, both answered from the bounding box.

The audit's fix for the box form does not match KiCad for board text. `PCB_TEXT::TextHitTest(BOX2I)` uses a plain intersection with `GetBoundingBox`, which Kelvin already did. Only `PCB_TEXTBOX` reaches the rotated intersection in `EDA_TEXT`.

## M-PY-07: not ported, reason corrected

`PCB_TABLE::Autosize` sizes each column and row from the bounding box of the cell's `TransformTextToPolySet`, adds the cell margins and calls `Normalize`. `GetTextExtents` gives a different rectangle, so a port on it would give other widths.

The blockers are outside the Python table file:

- `item.text_polygons` accepts board text only, and `textbox.attributes` accepts text boxes only. Neither takes a table cell.
- `pcbnew` has no `PCB_TABLECELL`.

The engine already has `textbox_text_to_poly_set` (`crates/engine/src/pcb/plot/brditems_textbox.rs`), so a Rust query for a table's cells is the next step. The `NotImplementedError` now says what is missing.

## M-PY-11: done

| Member | KiCad 10.0.8 | Action |
| --- | --- | --- |
| `PCB_TARGET.TransformShapeToPolygon` | has its own implementation | uses the board's `item.polygon`; `ignoreLineWidth=True` raises, because that query drops the flag |
| `PCB_TABLE.ViewGetLOD` | reads the view only on the locked-shadow layer | returns `LOD_SHOW` for `(layer, None)`; the shadow layer and any view raise `TypeError` |
| `FOOTPRINT`, `PAD`, `PCB_TRACK` family `ViewGetLOD` | dereferences the view | kept: returning the base value would invent an answer where KiCad crashes |
| `SHAPE_ARC.NearestPoints` | its own overloads hide `SHAPE::NearestPoints` | kept |
| `str_utf8_Map.asdict` | the oracle run behind `bfd651e6d` matched this `SystemError` | kept |

## Changes for the parent (`docs/ax/ipc.md` gap table and its test)

1. Line 217, `PCB_TABLE.Autosize`: "Needs the text polygons of each cell, which no board query returns."
2. Line 225, `PCB_TABLE.ViewGetLOD`: delete the row.
3. Line 177, `PCB_TARGET.TransformShapeToPolygon`: delete the row, or "Not without the line width."
4. `crates/ax/src/ax/ipc_docs/python.rs:296` asserts "Needs text metrics." and changes with item 1.
5. Optional new rows: `TextHitTest` for rotated text boxes and dimensions.

## Tests

macOS, Python 3.14.2, stand-in `kipy`, run from `crates/api/python`.

- `python3 -B -m unittest discover -s tests`: 45 of 45 pass (other owners' tests included).
- New `tests/test_pcbnew_text_hit.py`, 8 tests. Against the old three source files: 4 failures, 2 errors.
- 12 mutations on a scratch copy, each caught: rotation sign, no rotation, bounding box when rotated, no knockout margin, bounding box for knockout, text box for unrotated text, `aContains`, text box in the box form, old target override, line-width flag, table shadow layer, table view argument.
- `tools/ax/pcbnew_index.py --check`: exit 0.
- `members/build.py`: `shadowed_implementations` is 0, measured on a scratch copy with a one-line guard. The unpatched script stops with `KeyError: 'contextlib.py'` on an index row this work does not touch.

## Limits

- Not run on Windows, against a Kelvin server, or against KiCad's module. The expected values in the tests come from the KiCad source.
- The tests stub the text box and the `item.polygon` answer.
- An unrotated `PCB_TEXTBOX` or dimension is still hit-tested on its bounding box. KiCad uses the text's own box, which no query returns for these items.
- A rotated or knockout field with text variables or escapes now raises through `GetTextBox`.
- A `PCB_TARGET` outside a board raises for `TransformShapeToPolygon`; KiCad works there.
- `TextHitTest(box)` without `aContains` still answers; SWIG rejects that call. The `SHAPE_LINE_CHAIN` form is still not provided.

## Found, not changed

`BOARD_ITEM_EXTRA.IsKnockout` and `SetIsKnockout` (`_items_board_extra.py`) use a private `_knockout` value and never the message's `knockout` field. A loaded knockout text answers `False`, and `SetIsKnockout` is not saved. `TextHitTest` reads the message field itself unless `SetIsKnockout` was called.
