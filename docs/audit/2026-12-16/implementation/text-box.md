# `GetTextBox` of rotated text

Result: fixed for `PCB_TEXT` (every line) and for `PCB_FIELD` (whole box, literal text). Other classes still refuse rotated text.

## KiCad 10.0.8 behaviour

- `EDA_TEXT::GetTextBox` (`common/eda_text.cpp:721`) never reads the text angle. It builds the box at `GetDrawPos()`. `PCB_TEXT::GetBoundingBox` adds the knockout margin and the rotation afterwards.
- `GetDrawPos()` is `GetTextPos()` (`include/eda_text.h:399`), except in `PCB_TEXTBOX`, where it depends on the draw rotation.

## Change (`crates/api/python/pcbnew/_eda_text_set.py`)

- `PCB_TEXT` asks `item.text_line_box` for line -1 too. Before, line -1 used `GetBoundingBox`, which also added the knockout margin to unrotated text.
- `PCB_FIELD`, line -1: `GetTextExtents` with the angle set to 0 (the handler rotates the box for any other angle). The text is the current variant's value when the variant overrides the field, as in `PCB_FIELD::GetShownText`.
- A field whose text holds `${`, `@{` or an escape sequence raises `NotImplementedError`: the handler would unescape a second time, and the Python variable resolution was not verified.

## Evidence

- `python3 -B -m unittest discover -s crates/api/python/tests`: 27 tests, OK. Four are new, in `test_pcbnew_text_box.py`.
- In a scratch copy, each of five breaks made a new test fail: refusing rotated `PCB_TEXT`, angle 90 instead of 0, variant value ignored, literal-text guard removed, rotated refusal of other classes removed.
- The Rust side was read, not built or run: `font/text.rs` `text_box` does not use the angle, `core/pcb_item_reads.rs` `text_extents` rotates only for a non-zero angle.

## Limits

- The tests use stand-ins for the session. No query reached an engine, and no box was compared with KiCad.
- `item.text_line_box` and `text_extents` load no embedded fonts (`get_font(..., &[])`), so an embedded outline font may measure differently.
- Rotated `PCB_TEXTBOX` and dimensions stay refused. A text box needs KiCad's line breaking and anchor, and the line query accepts `PcbText` only (`crates/api/src/pcb/query_item.rs:253`).
- A field's box for one line (`aLine >= 0`) still has no working query, for the same reason.
- Not changed, found by reading: unrotated text boxes and dimensions return `GetBoundingBox` (the whole item) from `GetTextBox`, which is not KiCad's text box. `PCB_FIELD.GetShownText` ignores variant overrides.
- Text that is not on a board now raises for `PCB_TEXT`; by reading, it returned a zero-size box.

## Gap row in `docs/ax/ipc.md`

Replace the row, do not remove it:

```
| `_eda_text_set.py` | `EDA_TEXT_SET._text_box` | `GetTextBox` of rotated text boxes and dimensions, of a field with text variables or escape sequences, and of one line of a field. |
```
