# S-IPC-07: reads that only IPC answered

State: written, not built, not run. `rustfmt` parses the new module.

## Names

| Read | Name | Input | Output |
| --- | --- | --- | --- |
| Grid or drill origin | new query `board.origin` | `{type: "grid"\|"drill"}` | `{type, point: [x, y]}`, the object that `board.set_origin` takes |
| Item bounding box | new query `item.bounding_box` | `{ids, include_text?: false}` | `{items: [{id, x, y, width, height}]}` |
| Pad shape as polygon | new query `pad.polygon` | `{ids, layer?: "F.Cu"}` | `{pads: [{id, outline: [[x, y]]}]}` |
| Text extents | new query `text.extents` | `{text, position?, size?, thickness?, angle?, line_spacing?, font?, h_align?, v_align?, bold?, italic?, mirrored?, multiline?}` | `{x, y, width, height}` |
| Title block | existing `setup {page: "title_block"}` | | `{title, date, revision, company, comment1..comment9}`, the fields of `TitleBlockInfo` |

All lengths are nanometres. No `board.title_block` was added: the `setup` page is the same read. It now answers for a board with no `.kicad_pro`, as the IPC request does.

Return shapes are in `query_returns.rs`, phrases in `discovery.tsv`, `text.extents` units in `unit_baseline.txt`. The call lines come from `invocation.rs` without an override.

## Shared code

`crates/engine/src/core/pcb_item_reads.rs` holds `with_expr_board`, `item_bounding_box`, `pad_outline` and `text_extents`. `crates/api/src/pcb/geometry.rs` and `crates/api/src/text.rs` call them, so the IPC handlers and the queries compute with one function.

## Not added

The recommendation skips reads with no agent task. None of the four has a row in a `search_needs*.tsv` table (neither have `pad.polygon` and `text.extents`, which its fix names).

| IPC request | Reason |
| --- | --- |
| `GetTextAsShapes` | no agent task |
| `HitTest` | `board.select_point` answers what is at a point; it follows KiCad's selection rules, not the `HitTest` tolerance rule |
| `CheckPadstackPresenceOnLayers` | no agent task |
| `GetGraphicsDefaults` | `setup {page: "board_defaults"}` reads the stored defaults; the units and grouping differ from the IPC reply |

## Behaviour that differs from IPC

- An unknown id is an error in the queries. IPC leaves it out of the reply.
- A non-pad id is an error in `pad.polygon`. IPC leaves it out.
- `text.extents` defaults are those of a `Text` with no `attributes` (1.27 mm, centred, multiline, spacing 1). A `Text` with `attributes` takes each proto zero as given, so compare with every field set.

## Independent comparisons to run

One board with a project, one copy without `.kicad_pro`. Send the IPC request, decode the reply, call the query, compare numbers.

| IPC | Query | Equal when |
| --- | --- | --- |
| `GetBoardOrigin` `BOT_GRID`, `BOT_DRILL` | `board.origin` | `point == [x_nm, y_nm]`, with both origins set to different non-zero points |
| `GetTitleBlockInfo` | `setup {page: "title_block"}` | each of the 13 fields, on both boards |
| `GetBoundingBox` `BBM_ITEM_ONLY`, `BBM_ITEM_AND_CHILD_TEXT` | `item.bounding_box` | `position` and `size` equal `x, y, width, height`, for a footprint with text outside its pads, a pad, a track, a via, a zone, a graphic |
| `GetPadShapeAsPolygon` | `pad.polygon` | outline node points equal `outline`, for round, oval, rounded and custom pads, on `F.Cu`, `B.Cu`, `F.Mask`, a rotated footprint |
| `GetTextExtents` | `text.extents` | box equal, for one line, two lines, angle 30, mirrored, bold, each alignment, an outline font |

The Kelvin IPC handlers and the queries share code, so their agreement proves the schema and the wiring, not the numbers. For the numbers, send the same requests to KiCad 10's own IPC server on the same board.

## PC proof

```
cargo test -p kelvin-engine core::
cargo test -p kelvin-engine ax::
cargo test -p kelvin-api
cargo test -p kelvin-ax
cargo test -p kelvin-cli
cargo xtask comments && cargo xtask dead-pub && cargo xtask dup-fn && cargo xtask swallow && cargo xtask file-size && cargo xtask test-bar
```

Watch the search ranking tests (`search_needs*`, `discovery.rs`): four new documents hold the words `origin`, `box`, `pad` and `text`. `crates/engine/src/core/mod.rs` is now at 1,000 lines, the limit of `file-size`.
