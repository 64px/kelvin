# 021-hairline

Branch `021-hairline`. Port of Robbe Derks's PR 7 (1 px outline on translucent tracks). Render crate only, plus the `--track-opacity` flag of the two examples and one call site in the app.

## Done

- `layers.rs`: virtual view layers `track_border_layer_for(cu)` (ids from `LAYER_3D_END`), `is_track_border_layer`, placed above each copper layer in `gal_layer_order`, in the top-layer sets of `rendering_order`, and mapped to the copper layer in `required_layer`.
- `color.rs`: border layers take the copper layer's colour (and net colour); alpha is `sqrt(track opacity)`.
- `paint/track.rs`: `draws_track_borders` gates the extra layer (translucent, filled, not printing, not plotting); `track_lod` hides the border under 1 mm wide at the 91 dpi view scale; the stroke draws hairlines via `Gal::draw_segment` / `draw_arc_segment` with `fill = false`.
- `paint/mod.rs`: `PaintState::translucent_tracks`, `deps::TRACK_OPACITY`. `BoardScene::set_opacity(board, inputs, opacity)` repaints tracks only when the opacity crosses 100 %. App call site in `shell/pcb.rs` updated.
- `examples/pcb_snap.rs`, `examples/pcb_bench.rs`: `--track-opacity F`; `pcb_snap` also takes `--palette porcelain` (light).
- `docs/deviations.md` entry.
- Tests: `crates/render/src/pcb/track_border_tests.rs`.

## Decisions

- New view layer ids start at `LAYER_3D_END` instead of after `LAYER_CLEARANCE_END` as in the PR: the PR's position would move the ids of the bitmap, point, UI, schematic and Gerber layers. No file stores these ids.
- The border prims are not emitted at all at 100 % opacity (the PR hides them by LOD); this saves their memory. The price is a repaint of the tracks when the opacity crosses 100 %.
- Export check: plotters and `kelvin pcb export` do not use `Painter`; every `BoardScene` caller in `ax`, `plugins` and `render/library.rs` leaves `opacity.track` at 1.0, the project plate sets `printing`. Only the app's appearance panel sets a track opacity.

## Remaining / evidence

See the end of this file for gate numbers and snapshot paths once filled.
