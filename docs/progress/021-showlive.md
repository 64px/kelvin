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

## Numbers (debug build, PC seat-app2)

- `tools/list`, standalone `kelvin mcp`: 3422 B before and after, hash `b1fec77e7e6183c63a2e4b12b3c76bd972e68291c087a3d36dd9699cf983e3a1` before and after (`cargo xtask agent-text`: ok, no denied names, instructions 1206 B). No line in `docs/ax/text-changes.md` is needed.
- `tools/list`, attached (`kelvin mcp --attach`, measured on the wire by `cargo xtask bench-attach`): 3236 B before (computed: after minus the property), 3320 B after (+84 B, ceiling 3450 B; `the_default_surface_keeps_four_tools_within_the_startup_budget` passes). The agent Bar brief (300 characters) is untouched.
- Tests run: `cargo test -p kelvin-ax ax::` 105 passed; `cargo test -p kelvin-cli surface` 25 passed and the budget test passed; `cargo test -p kelvin-app --bin kelvin-app attach::` 63 passed (3 new), `ghost` 9, `agentbar` 20, all passed.
- Gates: `cargo check --workspace --all-targets` no errors; `comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `file-size` all 0 problems; `python3 ~/kelvin-build/021-size-check.py` 0 over; `cargo xtask scenes --only agent-show` 4 rendered, 0 failures (contract rows added).
- Break checks (one changed line each, seen failing, restored): skipping `zoom_to_area`, `on_key` never consuming Esc, `only_clears` never true, `go_to_sheet` skipped, the `box_mm` scale, the `outside` filter inverted, the `size` check dropped, and the Clear button doing nothing.

## End to end through the real wire

`cargo xtask bench-attach --steps ... --mode review` (the benchmark host plus `kelvin mcp --attach` over TCP; the steps are in `docs/progress/021-showlive.md` below and the log in `~/kelvin-build/021/showlive/bench.log`):

| step | reply |
| --- | --- |
| `render {to: window, focus: U1, marks: [at, box]}` | `view: board`, `box_mm[4]: 175.9185,105.9905,189.8415,120.0695`, `marks: 2` (12 ms) |
| `render {to: window, view: schematic, focus: U1}` | `view: schematic`, `sheet: "2"`, `box_mm[4]: 70.767,16.411,117.193,49.629`, `marks: 0` |
| `render {to: window, view: board, box, marks: [line]}` | `view: board`, `box_mm[4]: 170,100,200,125`, `marks: 1` |
| `render {to: window, marks: []}` | `cleared: 1` |
| `render {to: window, size: 300}` | `error: bad_argument`, `size belongs to a picture, and to: window draws none` |
| `render {focus: U1, size: 200}` (a picture) | the same `box_mm[4]: 175.9185,105.9905,189.8415,120.0695` as the first show |

The saved board sha256 of the run, `1ca70b620506818eb0227e2863bbd573d1fec1672072dc43d0dbe8475e69c8fb`, equals the sha256 of the demo's `pic_programmer.kicad_pcb`. The window itself (camera, overlay, Esc, Clear, no dirty flag, no undo entry, no revision change, file bytes) is proven by `shell::attach::show_tests`, which drives the same `agent_call` in a headless runtime; the benchmark host has no window, so the camera is not observable through the wire.

## Snapshots judged (`~/kelvin-build/021/showlive/`, `--scene` through `kelvin-app --snap`, scale 1)

Each name is `agent-show-<scene>-<light|dark>-<1920x1080|1280x720>.png`; all 16 exist and 8 were opened (all four scenes, both themes, both sizes among them).

| scene | what it shows | grade |
| --- | --- | --- |
| `agent-show-part` | U1 framed, a point labelled "pin 1" and a line labelled "one side" | B: labels are readable chips and the bar says "2 marks from the agent, Clear, Esc"; the cues are 2.5 pt lines and a 14 pt ring at 1x, so at 1920x1080 they are thin against copper, and the "pin 1" chip sits over the pad number |
| `agent-show-net` | the rarest two-pad net of U1 framed, one point labelled "U1 pin" | B: the frame is the whole board because that net spans it; the window shows no net highlight, only the agent's mark |
| `agent-show-sheet` | sub-sheet 2, U1 framed, a box labelled "check this part" | B: framing and mark are right in both themes; the label chip touches the symbol outline |
| `agent-show-dismissed` | the same view as `agent-show-part` after the overlay is cleared | A: no mark, no bar, the camera stays where the show put it |

Interaction (input, action, result, recovery): the agent call, Esc key and a pointer press on Clear were driven in the headless runtime (`show_tests`); Esc and Clear remove the overlay, the next show replaces it, an empty `marks` call clears it. Not run: a person pressing Esc in a live desktop session (session 0 here), and split-view with both canvases visible (the overlay draws only for the focused view).

## Not proven

- Nothing was run in a desktop session; the camera flight (`fly_to`, SLOW) is checked by its destination, not by watching it.
- The overlay is not drawn on the unfocused pane of a split view.
- A show builds the sheet scene on the app thread when it frames a schematic (110 to 180 ms on pic_programmer in a debug build); a very large sheet could take longer.
