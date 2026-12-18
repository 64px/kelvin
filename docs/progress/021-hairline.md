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

## Evidence (2026-12-18)

PC seat `seat-eng`, debug tests. The two examples for the snapshots and the frame time were built with `--profile perf` before the orchestrator's rule of 2026-12-18 20:35 (debug profile only on the PC seats); the perf build filled drive C and the orchestrator removed it, and the binaries and images on the PC (`C:/kelvin-build/hairline-021`) are deleted. The frame times below are GPU times from those perf binaries; they were not re-measured on a debug build. Board for snaps: `kit-dev-coldfire-xilinx_5213` (4 copper layers), bus area near U102, views 130,109 to 150,124 mm (wide, 80 px/mm) and 138,114 to 146,120 mm (close, 200 px/mm). Images are in `~/kelvin-build/021/hairline/png/png2/` (`{wide,close}-{porcelain,kelvin}-{0.5,1.0}-{before,after}.png`, `plot-{before,after}.png`; before = `903c10b38` plus the example flag). The PC copies are deleted.

- `cargo test -p kelvin-render track_border`: 5 passed, 0 failed.
- Judged by eye (light = porcelain, dark = kelvin, 50 %): the outline is a 1 px edge in the track colour, crisp and thin, no glow. It separates the F and B bus lines where they overlap, and the round end caps mark where one segment ends and the next starts (as in the PR). At 100 % opacity before and after are byte-identical in all four views (md5 equal).
- Plots: `pcb_snap --plot --track-opacity 0.5`, before and after, are byte-identical (md5 `44b22c432b244aca124037d736cc965f`). No export path draws the outline: plotters and `kelvin pcb export` do not use `Painter`; the project plate sets `printing`; `ax`, `plugins` and `render/library.rs` leave `opacity.track` at 1.0; `draws_track_borders` also requires `!printing && !plotting`.
- Frame cost, `pcb_bench` on the largest demo board `jetson-agx-thor-baseboard` (84.8 MB), perf profile, 1440x900, GPU p50, three runs of 30 frames each, track opacity 0.5:

| View | Before | After | Change |
| --- | --- | --- | --- |
| Whole board (zoom 1) | 51.67, 51.38, 51.41 ms | 52.51, 52.46, 52.42 ms | +1.0 ms (+2 %) |
| Zoom 8 | 18.92, 18.95, 18.92 ms | 20.06, 19.91, 19.98 ms | +1.0 ms (+5.5 %) |

  At 100 % opacity before and after are equal within noise (zoom 1: 52.20 and 51.93 ms; zoom 8: 19.67 and 19.16 ms), because no border shape exists. At 50 % the scene holds 3,887,480 shapes instead of 3,798,906 (+88,574, +2.3 %); build time 300 ms instead of 280 ms.

## Not done

- Mutation checks of the five tests (AGENTS.md "Verification"): queued on seat-eng, not yet run when the lane was closed at the orchestrator's request. Script `~/kelvin-build/021/hairline/jobM.sh` (five one-line breaks: no repaint on crossing 100 %, no sqrt, draw when printing, draw in sketch mode, lod threshold 2 mm; each must fail `cargo test -p kelvin-render track_border`; then one `cargo build --bin kelvin-app`); result goes to `~/kelvin-build/021/hairline/jobM.log`.
- `cargo build --bin kelvin-app`: the one app edit (`shell/pcb.rs`: `b.set_opacity(board, inputs, opacity)`) has not been compiled; it is in the same queued job.
- `cargo check --workspace --all-targets` and the xtask checks: skipped under the owner's speed rule of 2026-12-18; the orchestrator runs them on main.
