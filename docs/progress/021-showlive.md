# 0.2.1 lane showlive: an attached agent shows things in the live window (issue #21)

Branch `021-showlive`, PC seat `seat-app2`. Builds and tests ran on the PC through `pc-sh`; nothing ran on the Mac.

## Decisions

1. **No new MCP tool.** `render` takes `to: "window"`. The standalone `tools/list` is byte-identical (the `to` property is added only to the attached `render` schema by `constrain_render`, called from `crates/cli/src/surface.rs::attached`), so `cargo xtask agent-text` and its hash do not move. The standalone limit has 28 bytes of headroom, so the argument could not be listed there.
2. **Clear = `render {to: "window", marks: []}`** with none of `focus`, `view`, `sheet`, `box`, `violation`. An empty array and an absent `marks` look the same to serde, so the app reads the raw JSON before it parses (`only_clears` in `attach/show.rs`).
3. **Framing is shared, not copied.** `picture::plan` is the old `start` body. `start` refuses `to`; `show` (window) runs the same `plan`, so focus, violation, box, marks, sheet and view validation and the frame computation are the code a picture runs. The board path stops after `board_draw` (no GPU). The schematic path was split out of `render_sheet` into `picture/sheet.rs::sheet_frame` (picture.rs was at 995 lines of 1000, so `render_sheet` and `sheet_scene` moved to `picture/sheet.rs`).
4. **Window arguments.** `to: "window"` refuses `size`, `save`, `overwrite`, `show`, `save_size`, `annotate`, `layers`, `side`, `of`, `look`, `changes`, `finding` and views 3d, footprint, symbol (a picture's arguments; the window shows the board or a sheet).
5. **A violation is a mark.** `violation: N` frames the same box as a picture and adds a point mark labelled with the violation number, because the numbered ring of a picture is drawn by the picture code only.
6. **Camera path.** The app reuses `set_view`, `go_to_sheet` and `zoom_to_area` (the cross-probe and sheet navigation code), with the box in canvas coordinates (x mirrored on a flipped board). No second camera path.
7. **Overlay.** `attach/show.rs::overlay`, chained after `ghost_diff::overlay` in `tools::overlay`, draws in screen space from the live camera each frame (like the proposal ghost), so lines stay 2 pt and labels stay 11 pt at every zoom. Labels are chips (panel fill, border in the mark colour) placed away from the anchor, pushed down when they would overlap. A bar at the top right says "N marks from the agent" with a Clear button and Esc. Marks belong to the view they were drawn for (board, or one sheet index); they are not drawn on another view and Esc is not consumed there.
8. **Esc** is handled in `shell::on_key` through `attach::show::on_key` before tool and keymap handling, only when marks are visible, no tool is active, no dialog or palette is open and the focus is the canvas or nothing.
9. **No new line in `shell/mod.rs` or `tools/mod.rs`** (both sit exactly at their allow-list size): the two hooks changed existing lines.

## Done

- ax: `to` on `RenderArgs`, `picture::show`, `Framed` (view, sheet, box_mm, marks, outside), `show_in_window`, `constrain_render`.
- cli: attached `render` schema carries `to`.
- app: `attach/show.rs` (dispatch, camera, overlay, Esc), `attach/show_scenes.rs` (scenes `agent-show-part`, `agent-show-net`, `agent-show-sheet`, `agent-show-dismissed`).
- docs: `docs/ax/mcp.md`, `docs/deviations.md`.
