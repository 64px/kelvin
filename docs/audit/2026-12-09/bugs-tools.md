# Audit: interactive canvas tools (prefix TOOL)

Worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit 98a8c364c). Paths are relative to `crates/app/src/shell/`. KiCad comparisons are against `~/kelvin-ref/kicad`.
Scope read: the state machines of select, move (edit), route (+ loan/autoroute), draw, sheet_draw, symbol_draw, point_edit, pad_tool, meander, measure, pick, reference, block, delete, probe, local ratsnest, drill origin, zoom area, footprint place, the cards (size, pair, via, via net, break), clarify, hover, find bar, `tools/mod.rs` dispatch. See "Not covered" at the end.

### TOOL-01 A press held for half a second kills the drag: no move, no marquee
- Severity: S1
- Confidence: confirmed
- Where: tools/select.rs:365 `poll`, tools/select.rs:185 `primary` (Phase::Move arm), tools/mod.rs:1271 `poll`
- Trigger: left button down on an item (or on empty space), keep it down for 0.5 s without moving, then drag. Also: select two or more items, press on one of them, wait 0.5 s, drag.
- What happens: nothing moves, no move tool starts, no rubber band appears, the release does nothing. With a multi-selection and no modifier the press is also consumed without selecting anything. KiCad starts the drag whenever the pointer leaves the threshold, whatever the hold time (its 500 ms timer only opens the disambiguation menu).
- Cause: `Select::poll` removes the pending press when the 0.5 s deadline passes, before any motion:
  ```
  let press = s.tools.select.press.take().expect("the press is due");
  if s.shown_selection().len() >= 2 && !press.mods.any() { return false; }
  select_point(s, press.at, ...skip_heuristics: true...);
  ```
  The drag branch is `Phase::Move if d.dx.hypot(d.dy) > DRAG_SLOP && s.tools.select.press.take().is_some()` (line 185); with the press gone every later Move falls to `Phase::Move => tx.live_only()` and the Up arrives with `pressed == None`.
- Fix: keep the press when the timer fires (mark it `fired`), let the drag branch start from it, and let the Up arm skip the pick when `fired`. Size S.
- Check: unit test on `select::primary` + `poll`: Down on an item, `poll(now = due + 0.01)`, then Move beyond `DRAG_SLOP`: `Active::Move` must start; repeat with two items selected and both must move. Fails before, passes after.

### TOOL-02 Esc (or losing window focus) during a drag-move or drag-route does not cancel; the items stay glued to the cursor and the next click commits
- Severity: S1
- Confidence: confirmed
- Where: tools/edit.rs:592 `primary` (cancelled Up arm), tools/route.rs:818 `primary` (same arm); `vendor/rune/src/runtime/input/keys.rs:309`, `vendor/rune/src/runtime/input/pointer.rs:154` `cancel_drag_at`. Same shape, milder, in tools/symbol_draw.rs:166 `primary` and tools/sheet_draw.rs:525 `primary`.
- Trigger: press on an item and drag until the Move tool starts (or drag a track with the drag-track setting), keep the button down, press Esc. Or Cmd+Tab away while dragging.
- What happens: rune turns Esc into a `Phase::Up` with `cancelled == true` and swallows the key (`if ev.key == Key::Escape && self.cancel_drag() { return; }`), so `tools::on_cancel` never runs. `edit::primary` and `route::primary` ignore that Up (`Phase::Up if d.cancelled() => {}`). The tool stays active with the button released, the items keep following the pointer, and the next plain click commits the move (`Phase::Up => commit`, `route.drag_fix`). KiCad restores the items on Esc. Only `point_edit::primary` handles the cancelled Up (`=> cancel(s)`). In symbol_draw the first corner placed at the Down stays after Esc.
- Cause: `Phase::Up if d.cancelled() => {}` in `edit::primary` and `route::primary`.
- Fix: on a cancelled Up call `edit::cancel(s)` for a Move started by the drag and `route::cancel(s)` for `Route.dragging`; in symbol_draw/sheet_draw clear `points`/`corners`. Size S.
- Check: drive `tools::primary`: Down, Move beyond slop (Move starts), Up with `cancelled = true`: `s.tools.active` must be `None`, scene handles back at their old place, engine unchanged. Same with a drag-track.

### TOOL-03 Starting or switching to another tool does not cancel the running one (Move, Route, picker, local ratsnest, carried footprint)
- Severity: S1
- Confidence: confirmed for Move, pickers, local ratsnest, carried footprint; likely for the Route engine session
- Where: tools/mod.rs:554 `start_measure`, :561 `start_offset`, tools/microwave_line.rs:38 `start`, tools/block.rs:30 `start`, tools/highlight_net.rs:9 `start`, tools/probe.rs:9 `start`, tools/local_ratsnest.rs:9 `start`, tools/sheet_draw.rs:420 `start`, tools/symbol_draw.rs:119 `start`, tools/draw_import.rs:23 `begin`; tools/mod.rs:1007 `selection_tool` (called by `State::set_view`)
- Trigger: (a) Move is carrying items (M, a drag, a pasted or duplicated selection, a footprint being placed) or Route is routing/dragging, then press the hotkey of Measure (Cmd+Shift+M), Interactive Offset, Microwave line, Place design block; in the schematic any wire/bus/line/symbol hotkey, Highlight net, Probe. (b) Local Ratsnest tool active, then switch tab or press a draw-tool hotkey. (c) Open Create Array or Position Relative, press "Select Point", then press any tool hotkey or switch tab.
- What happens: (a) `s.tools.active` is overwritten and the old tool's `cancel` never runs. Move: the scene handles stay translated by `m.shown` (`translate_all`), and for a wired schematic move the hidden preview items stay hidden, while the engine still holds the old position, so what is drawn, what `scene.hit_test` picks and what the engine holds disagree until the next full rebuild. A carried footprint, paste or duplicate was already applied to the engine (`start_placing`, `carry`), so the stray copy stays on the board at the position of the last pointer move. Route: the engine route session is not cancelled, the dragged original tracks stay hidden (`pcb.hide`), the highlighted net stays set. KiCad shuts the old tool down (`ShutdownTool`) first. (b) `local_ratsnest::cancel` (which calls `local_ratsnest_end`) is skipped, so the board stays in local-ratsnest mode with the global ratsnest hidden. (c) `pick::cancel` is skipped: the dialog form moved into `Active::Pick` (`s.palette.form.take()`) is dropped with the box, the dialog is gone with everything typed into it.
- Cause: `selection_tool` cancels only `moving` and `routing`, then `s.tools.active = None;`; the `start` functions listed do `s.tools.select.cancel(); s.tools.active = Some(...)`. Only `meander::start` and `pad_tool::begin` call `super::cancel(s)` first; `route::start`, `edit::start_move`, `inspect_pick::start` refuse when a tool is active (the user presses the key and nothing happens; KiCad switches tools).
- Fix: one `tools::end_active(s)` that runs the per-variant cleanup already written in `on_cancel` (`edit::cancel`, `route::cancel`, `pick::cancel`, `local_ratsnest::cancel`, `probe::cancel`, `point_edit::cancel`) and call it from `selection_tool` and at the top of every `start`. Size M.
- Check: board test: start Move, `moved` by 10 mm, call `start_measure`; assert the scene bounds of the moved handles equal the engine bounds. Footprint test: `start_placing`, `start_measure`: footprint count unchanged. Local ratsnest test: `start_local_ratsnest`, `set_view(Schematic)`, assert `pcb` has left local-ratsnest mode. Create Array test: open dialog, Select Point, `set_view`, assert the form is back.

### TOOL-04 Ctrl+Z while routing ends the route and undoes an unrelated earlier edit
- Severity: S2
- Confidence: likely
- Where: shell/mod.rs:2365 `run_unflashed` (`Action::Undo if tools::moving(self) => ...; Action::Undo => self.history(false)`), engine/src/core/engine_apply.rs:113 `Engine::undo` (calls `end_route()` then pops the previous entry); tools/route.rs:436 `action` has no Undo arm
- Trigger: start the route tool, click a start point (and fix a segment), press Cmd+Z.
- What happens: only the Move tool is guarded. `history_apply` calls `engine.undo()`, which ends the route session and pops the last committed edit (possibly an hour old), with a toast "Undone". KiCad lets Undo act on the segment being routed (UndoLastSegment) or disables it while the router owns the commit.
- Cause: `Action::Undo` has no `routing` guard; `draw::tool_action` and `sheet_draw::action` take Undo for their own tools, `route::action` does not.
- Fix: in `route::action` handle `Action::Undo` while `routing` as `route.undo_segment` (and swallow it while the route tool is idle). Size S.
- Check: route two segments, press Cmd+Z: the last segment goes, `engine` undo stack length unchanged.

### TOOL-05 Floating cards keep state and swallow keys after the view changed or the route ended
- Severity: S2
- Confidence: confirmed
- Where: tools/via_net_card.rs:42 `on_key`, tools/break_card.rs:33 `on_key`, tools/via_card.rs:23 `on_key`; none is reset by `tools/mod.rs` `selection_tool` or `State::set_view`
- Trigger: (1) Via tool, click over filled zones of two nets: the "Select Net" card opens; switch to the schematic tab without answering. (2) Select a locked track, press Break Track: the "locked" confirmation card opens; switch tabs. (3) While routing open the via-layer card (`RouteSelectLayerVia`) and end the route with a double click or Enter instead of Esc.
- What happens: (1) `via_net_card::on_key` returns `true` for every key while `via_nets` is `Some`, whatever the view: the card is hidden (`view` checks `View::Board`) but in the schematic no hotkey, no digit and no Enter reaches the editor until Esc is pressed once. (2) `break_card::on_key` consumes Enter in any view: in the schematic Enter (the key that ends a wire) runs `confirm` -> `route::break_at`, which sets `Active::Route` in the schematic view and breaks the locked board track. (3) `via_card` stays `Some(..)` after the route ends; its `view` returns `None` when not routing, so it is invisible, yet the next Esc is eaten by it (`via_card::on_key`) instead of cancelling the tool, and the card pops up again when the next route starts. (The size and pair cards stay visible after the route, which is a choice, not this bug.)
- Cause: the cards are cleared only by their own Esc/Enter/click; `selection_tool`, `set_view`, `route::cancel` and the route-end path in `route.rs` `shown` (`!step.routing`) never touch `via_nets`, `break_ask`, `via_card`.
- Fix: one `tools::close_cards(s)` called from `set_view`, `selection_tool` and when `Route.routing` turns false; make `via_net_card::on_key` and `break_card::on_key` return `false` when `s.ui.view != View::Board`. Size S.
- Check: open the via-net card, `set_view(Schematic)`, send `Key::Enter` and a digit: both must reach the schematic handlers and `s.tools.via_nets` must be `None`.

### TOOL-06 Delete tool does nothing when two items overlap under the click
- Severity: S2
- Confidence: likely
- Where: tools/delete_tool.rs:22 `delete_at`
- Trigger: Delete tool, click a track that crosses a zone, a via on a pad, a pad inside a footprint outline or a wire under a label: any spot where `editor.point` keeps two or more candidates after the heuristics.
- What happens: silently nothing: no menu (KiCad's InteractiveDelete shows the disambiguation menu), no toast; the tool stays on. On a real board most clicks are over more than one item.
- Cause: `let [only] = picked.kept.as_slice() else { return false };` and `primary` ignores the `false`. The test `delete_tool_tests.rs` only covers one item.
- Fix: when `kept.len() > 1` open the clarify menu with a choice that deletes (reuse `select::choose` with a callback), or at least toast "Several items here". Size M.
- Check: board with a track over a zone: click it with the Delete tool: a menu appears and the choice is deleted.

### TOOL-07 Commit-anyway of a drag-route reads the Control key, unreachable on macOS
- Severity: S2
- Confidence: confirmed
- Where: tools/route.rs:827 `primary` (Phase::Up, dragging branch); `vendor/rune/src/edit/keys.rs:10` `Mods` (`cmd` = platform primary, `ctrl` = physical Control)
- Trigger: macOS. Drag a track, release over a spot where the router finds no legal result, with Cmd held (KiCad: Ctrl = Cmd on macOS) to force the commit.
- What happens: Cmd does nothing; only the physical Control key sets `mods.ctrl`, and Control+click on macOS is a secondary click that never reaches this primary release. Every other tool in this directory uses `mods.cmd` for the primary modifier. "Commit anyway" cannot be used on macOS.
- Cause: `step(s, "route.drag_fix", json!({ "at": at(s, cursor), "commit_anyway": mods.ctrl }));`
- Fix: use `mods.cmd`. Size S.
- Check: call `route::primary` with `Mods { cmd: true, ctrl: false, .. }` at a blocked drop: the engine step args must carry `commit_anyway: true`.

### TOOL-08 `s.selected` keeps ids of items that no longer exist
- Severity: S3
- Confidence: likely
- Where: shell/mod.rs:1412 `refresh_parts` (`let ids = take(&mut self.selected); self.set_selection(ids)`), shell/stage.rs:46 `set_selection`; consumers tools/mod.rs:471 `on_cancel`, tools/select.rs:224 `selected_cells`, tools/select.rs:582 `apply`
- Trigger: place or paste something and undo it (or let an agent/plugin delete the selected item), then press Esc; or Shift-click another item.
- What happens: `shown_selection()` filters by what is on the board, so nothing looks selected, but `s.selected` still holds the dead ids. The first Esc is spent clearing the invisible selection (`None if !s.selected.is_empty() => s.set_selection(Default::default())`) instead of leaving the group or clearing the net highlight; Shift-click starts from the stale set; table-cell range select (`selected_cells` returns `None` on a non-cell id) stops working.
- Cause: no prune of `selected` against the design after an edit, undo or reload.
- Fix: in `refresh_parts` retain only ids that the engine still knows (board items, sheet items, symbol parts). Size S.
- Check: place a footprint, Undo, assert `s.selected.is_empty()`.

### TOOL-09 Pad tool clears the selection without refreshing highlight or inspector
- Severity: S3
- Confidence: confirmed
- Where: tools/pad_tool.rs:135 `begin`
- Trigger: footprint editor, select a pad, start Place Pad / Anchor / Renumber.
- What happens: `std::sync::Arc::make_mut(&mut s.selected).clear()` empties the set but skips `set_selection`, so `emphasize()`, `doc.selection` (the inspector text and its actions) and `selection_order` still describe the old pad: the pad stays highlighted and the inspector keeps showing it while the tool runs.
- Cause: raw `make_mut(...).clear()` instead of `s.set_selection(Default::default())`.
- Fix: use `set_selection`. Size S.
- Check: select a pad, start Place Pad: `s.doc.selection.is_none()` and the pad handle is not emphasised.

## Counts by severity

| Severity | Count |
| --- | --- |
| S0 | 0 |
| S1 | 3 |
| S2 | 4 |
| S3 | 2 |

## Fix first (ordered)

1. TOOL-02 Esc during drag does not cancel Move or drag-route
2. TOOL-01 hold 0.5 s then drag does nothing
3. TOOL-03 tool start/switch does not cancel the running tool
4. TOOL-05 invisible cards swallow keys / break a board track from the schematic
5. TOOL-04 Ctrl+Z while routing
6. TOOL-06 Delete tool on overlapping items
7. TOOL-07 Cmd commit-anyway on macOS
8. TOOL-08 stale selected ids
9. TOOL-09 pad tool selection refresh

## Not covered

Read in full or in the state-machine parts: tools/mod.rs, select.rs, edit.rs, edit/carry.rs, edit/wired.rs, route.rs, route/loan.rs, route/worker.rs, route/autoroute.rs (first 230 lines), draw.rs (253-890), sheet_draw.rs (150-570, 1290-1460), symbol_draw.rs (100-310), point_edit.rs (1-330), pad_tool.rs (60-336), meander.rs (60-580), measure.rs (1-200), pick.rs, reference.rs, block.rs, delete_tool.rs, zoom_area.rs, drill_origin.rs, highlight_net.rs, local_ratsnest.rs, unconnected.rs, probe.rs (non-test), footprint_place.rs, edit_keys.rs, hint.rs, hover.rs, snap_cache.rs, inline_drag.rs, via_card.rs, via_net_card.rs, break_card.rs, size_card.rs (1-140), pair_card.rs (on_key/view only), clarify.rs (1-130), zone_settings.rs, autostart.rs (1-135), draw_import.rs (1-130), find_bar.rs, ghost_diff.rs (1-140), board_display.rs (1-200), board.rs (150-570), grid.rs (snap function only), sheet.rs (1-200), props.rs (groups/pin rows only), board_prune.rs.

Not read (or only skimmed by grep for panics): tools/route_hud.rs and route_hud/, tools/route/scenes.rs, tools/point_edit/polygon.rs, tools/smart_guides.rs, tools/construction.rs, tools/courtyard.rs, tools/net_collision.rs, tools/draw_dimension.rs, tools/draw_table.rs, tools/draw_marks.rs, tools/group_frame.rs, tools/bounding_boxes.rs, tools/box_grid.rs, tools/cursor_view.rs, tools/cursors.rs, tools/angle_item.rs, tools/microwave_line.rs (beyond cancel), tools/inspect_pick.rs, tools/filter.rs, tools/pair_card.rs body, tools/size_card.rs 140-370, tools/autoroute_card.rs, tools/symbol.rs, tools/sheet.rs 200-437, tools/board.rs 1-150 and 570-900, tools/grid.rs (beyond `snap`), tools/grid_view.rs 100-182, tools/sheet_draw.rs 1-150, 570-1290 beyond the listed ranges and 1460-2617 (previews, scenes), tools/draw.rs 1-253 and 890-1572 (overlays, scenes), tools/meander.rs 1-60 and 580-705, ghost_diff.rs 140-530, board_display.rs 200-445, props.rs 80-190 and 250-340 and 380-561. Not examined: trackpad pinch and inertial scroll during a tool beyond `hover::touched`; Option-key behaviour beyond `Modifiers::of`; footprint-editor differences of tools other than the pad tool and the draw tools.
