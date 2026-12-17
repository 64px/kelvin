# M-OP-01..06: the four item reads

State: written, **not built and not run**. `rustfmt` parses the changed Rust files. No KiCad result was measured.

## Replies

All lengths are nanometres.

| Query | Change |
| --- | --- |
| `pad.polygon` | Description says the shape has no mask or paste margin (M-OP-01). Each pad gains `layer`, `on_layer`, `outline_count`. Without `layer`, each pad answers on its own side (F.Cu, then B.Cu, then its first layer) instead of F.Cu (M-OP-02). |
| `item.bounding_box` | A stale id goes to `missing` and the other boxes are returned. Description says the box is axis-aligned (M-OP-03). |
| `text.extents` | A width or height under 1000 nm is refused (KiCad's `TEXT_MIN_SIZE_MM`). Reply gains `font` (the face that measured) and `font_substituted` (M-OP-04). |
| `board.origin` | `type` is optional. With it, the reply is `{type, point}` as before, so it still feeds `board.set_origin`. Without it, `{type: "grid", point, grid, drill}` (M-OP-06). |

`query_returns.rs` and `query_results.d.ts` match, with a unit line on each of the four types.

Two choices differ from the recommendation text:

- `font` for an unknown name is the face that fontconfig substituted. It is `KiCad Font` only when no outline face loads.
- The origin reply without `type` also holds `type` and `point`, so that typed calls with `{type}` keep `point: [number, number]`.

No size is refused for being large. KiCad's `SetTextSize` clamps at 250 mm (read in `eda_text.cpp`, not measured). The IPC handlers are unchanged.

## Tests

`crates/engine/src/core/pcb_item_reads_tests.rs`, 7 tests. None has been compiled. Break each line, see the named test fail, restore it.

| Test | Break |
| --- | --- |
| `a_stale_id_is_listed_as_missing_…` | remove `missing.push` |
| `a_mask_layer_gives_the_pad_shape_without_the_mask_margin` | in `first_outline`, clearance `0` to `50_000` |
| `a_back_pad_answers_on_its_own_side_…` | `own_side` returns `F_CU` |
| `both_origins_come_in_one_call_…` | swap `grid` and `drill` in the reply without `type` |
| `a_millimetre_size_is_refused_…` | `smallest` becomes `1` |
| `a_missing_font_is_not_reported_…` | `measured_font` returns `(name.to_string(), false)` |
| `a_quarter_turn_swaps_the_sides_…` | `text_extents` returns `bbox` for every angle |

## KiCad probes (M-OP-05)

`xtask/src/api/text_script.rs` `kicad_probes`, called once at the end of `run_script` in `xtask/src/api.rs`. Per golden board it adds 9 requests:

- `GetTextExtents`: 30, 90, 225 degrees, multiline, multiline at 30, italic, italic at 225.
- `GetPadShapeAsPolygon`: the first 8 pads with a unique id, on `F.Mask` and `B.Cu`.

The expected side of the text rows is the `text.extents` query, so those rows also compare the query with the IPC handler. **Only the recorded KiCad goldens compare with KiCad**, so M-OP-05 stays open until they pass. The two golden boards may have no mask margin, in which case the `F.Mask` rows do not prove M-OP-01 on their own.

Existing goldens lack the 9 new replies and will report them as missing. Move the two golden folders under `oracle_dir("ipc")` away by hand, then record again in the desktop session (`record_kicad_ipc_replies`, ignored test).

## Parent PC proof

```sh
cargo test -p kelvin-engine pcb_item_reads
cargo test -p kelvin-engine ax::
cargo test -p kelvin-plugins
cargo test -p kelvin-api
cargo xtask api-compare
cargo xtask agent-text    # descriptions changed
cargo xtask comments && cargo xtask dead-pub && cargo xtask dup-fn && cargo xtask swallow && cargo xtask file-size && cargo xtask test-bar
```

Watch the search ranking tests: four query descriptions changed.
