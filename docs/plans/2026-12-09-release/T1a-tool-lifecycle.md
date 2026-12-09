# T1a One tool lifecycle: Esc, tool switch and view switch end the running tool

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Sonnet 5.5**: the lead of group T-C builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: the change sits in the tool dispatcher that every canvas tool shares; a wrong shape here breaks all tools. |
| Reviewer | the orchestrator. Before the ruling: orchestrator |
| Size | M, about 450 changed lines including tests |
| Depends on | none |
| Blocks | none |
| Owns | `crates/app/src/shell/tools/mod.rs`, `tools/edit.rs`, `tools/route.rs`, `tools/route/autoroute.rs`, `tools/autoroute_card.rs`, `tools/pad_tool.rs`, `tools/via_card.rs`, `tools/via_net_card.rs`, `tools/break_card.rs`, `tools/symbol_draw.rs`, `tools/sheet_draw.rs` (the `primary` cancelled arm only), `tools/local_ratsnest.rs`, `tools/probe.rs`, `tools/block.rs`, `tools/microwave_line.rs`, `tools/highlight_net.rs`, `tools/draw_import.rs`, `tools/inspect_pick.rs` (start guard only), and a new test file `tools/lifecycle_tests.rs` |
| Shares | `crates/app/src/shell/mod.rs` (arm `Action::Undo` at 2365 and `refresh_parts` at 1388): one-line edits. `tools/select.rs` belongs to T1b; this package does not edit it. |

## Outcome

- Esc, a window focus loss, a switch to another tool and a switch of view each end the running tool through one function. Nothing is left half done: no item stuck to the pointer, no hidden track, no stray footprint copy, no ratsnest in the wrong mode.
- Esc while a button is held during a Move or a drag-route puts the items back. The next click does not commit them.
- Pressing another tool's key while Move, Route or a picker runs switches tools, as KiCad does. The key no longer does nothing.
- Undo while routing takes back the last segment of the route. It does not undo an older edit.
- The three floating cards (via layer, via net, locked-track confirmation) close with the tool and never swallow a key in the wrong view.
- Commit-anyway of a drag-route works with Cmd on macOS.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| TOOL-02 | S1 | Esc or focus loss during a drag-move or drag-route does not cancel | `tools/edit.rs:592` arm `Phase::Up if d.cancelled() => {}` in `edit::primary` (586); `tools/route.rs:818` same arm in `route::primary` (812); `symbol_draw.rs` and `sheet_draw.rs` `primary` |
| TOOL-03 | S1 | Starting or switching to another tool does not cancel the running one | `tools/mod.rs:1007` `selection_tool`; `start` in `mod.rs:554` `start_measure`, `:561` `start_offset`, `microwave_line.rs:38`, `block.rs:46`, `highlight_net.rs:9`, `probe.rs:10`, `local_ratsnest.rs:10`, `sheet_draw.rs:420`, `symbol_draw.rs:119`, `draw_import.rs:43`; refusing starts: `route.rs:172,196,288,313,349`, `edit.rs:254`, `inspect_pick.rs:20` |
| TOOL-04 | S2 | Cmd+Z while routing ends the route and undoes an older edit | `shell/mod.rs:2365` `State::run_unflashed` (`Action::Undo if tools::moving(self)`, then `Action::Undo => self.history(false)`); `tools/route.rs:436` `route::action` has no Undo arm |
| TOOL-05 | S2 | Floating cards keep state and swallow keys after the view or the route changed | `via_net_card.rs:42`, `break_card.rs:33`, `via_card.rs:28`, all `on_key`; state fields `s.tools.via_nets`, `break_ask`, `via_card` (`tools/mod.rs:184-186`) |
| TOOL-07 | S2 | Commit-anyway of a drag-route reads Control, unreachable on macOS | `tools/route.rs:~827` `route::primary`, arm `Phase::Up`, `"commit_anyway": mods.ctrl` |
| TOOL-08 | S3 | `s.selected` keeps ids of items that no longer exist | `shell/mod.rs:1412` `refresh_parts` (`take(&mut self.selected)` then `set_selection`); consumers `tools/mod.rs:445` `on_cancel` (the `None if !s.selected.is_empty()` arm) |
| TOOL-09 | S3 | Pad tool clears the selection without refreshing highlight or inspector | `tools/pad_tool.rs:135` `begin`; the same raw `make_mut(&mut s.selected).clear()` at `pad_tool.rs:380` |
| ROUTE-15 | S3 | A finished autoroute result waits behind any active tool with a "done" card on screen | `tools/route/autoroute.rs:103` `take` (returns false while `s.tools.active.is_some()` or the select tool is not at rest) |

All eight still hold in the live tree (read at commit `7ea6faf8f`). TOOL-04's route state was not run; the arm layout was read.

## How the code works today

`s.tools.active: Option<Active>` (`tools/mod.rs`) holds at most one tool: `Active::Move`, `Route`, `Draw`, `SheetDraw`, `SymbolDraw`, `Measure`, `Pick`, `LocalRatsnest`, `Probe`, `PointEdit`, `Pad`, `Meander`, `MicrowaveLine`, `Reference`, `InspectPick`, `ZoomArea`, `Block`, `Delete`, `Origin`, `HighlightNets`, `PlaceFootprint`. `s.tools.select` is the select tool's own state (press, lasso, clarify menu).

Events reach the tools through `tools::dispatch(s, ToolEvent, tx)` (`tools/mod.rs:275`): `Primary(Drag)`, `Secondary`, `Moved`, `Key`, `Cancel`. `ToolEvent::Cancel` runs `on_cancel` (`mod.rs:441`):

```rust
match &mut s.tools.active {
    Some(Active::SymbolDraw(_)) => symbol_draw::cancel(s),
    Some(Active::SheetDraw(_)) => sheet_draw::cancel(s),
    Some(Active::Measure(m)) if m.measuring() => m.cancel(),
    Some(Active::Move(_)) => edit::cancel(s),
    Some(Active::Route(_)) => route::cancel(s),
    ...
    Some(_) => s.tools.active = None,
    None if s.tools.autoroute_run.is_some() => route::stop_autoroute(s),
    None if !s.selected.is_empty() => s.set_selection(Default::default()),
    ...
```

Each `cancel` is two-stage for the drawing tools: the first Esc steps back inside the tool, the second ends it (`draw::cancel`: `Some(d) if d.started() => d.reset(), _ => s.tools.active = None`; same shape in `symbol_draw`, `sheet_draw`, `meander`, `microwave_line`, `pick`'s area and member modes, `Measure` while measuring). `edit::cancel` (`edit.rs:610`) restores the carried items (`carry::take_back`, `restore`). `route::cancel` (`route.rs:840`) sends `route.cancel` to the engine session. `local_ratsnest::cancel` calls `s.local_ratsnest_end()`. `probe::cancel` clears the schematic highlight. `point_edit::cancel` undoes the held edit.

Esc does not reach `on_cancel` while the left button is held. rune (`vendor/rune/src/runtime/input/keys.rs:309`) turns Esc into a release of the held drag with `Drag::cancelled() == true` and swallows the key. A focus loss does the same (`pointer.rs:110` `cancel_pointer` calls `cancel_drag`). The tools hear this as `Phase::Up` with `d.cancelled()`. Only `point_edit::primary` acts on it. `edit::primary` and `route::primary` have `Phase::Up if d.cancelled() => {}`. `select::primary` and `tools::delete_tool`/`local_ratsnest::primary` already ignore a cancelled Up correctly (they have nothing to undo).

`selection_tool` (`mod.rs:1007`), called by `State::set_view`, cancels only Move and Route:

```rust
pub fn selection_tool(s: &mut State) {
    if moving(s) { edit::cancel(s); }
    if routing(s) { route::cancel(s); }
    s.tools.active = None;
}
```

Every `start` that begins a tool does `s.tools.select.cancel(); s.tools.active = Some(..)` and so overwrites the old tool without running its cleanup. `meander::start` and `pad_tool::begin` call `super::cancel(s)` first, which is the only correct pattern. `route::start`, `route::drag`, `edit::start_move` and `inspect_pick::start` refuse when a tool is active; the user presses a key and nothing happens.

KiCad reference (from the audit report, not re-read): `TOOL_MANAGER::RunAction` of an activating action calls `ShutdownTool` on the running tool first (`common/tool/tool_manager.cpp`), so the old tool's `ACTIVATE`/`CANCEL` handler runs and restores its state. `EDIT_TOOL::Main` and `ROUTER_TOOL::mainLoop` restore on `evt->IsCancelInteractive()`, and an Esc during a held drag is one of those events. KiCad does not cancel a Move that carries items on a window focus loss with no button held; Kelvin keeps that: the focus loss ends only a held drag (rune sends the cancelled Up).

## Work, in order

1. **`tools::end_active(s) -> bool`** in `tools/mod.rs`. Move the `match &mut s.tools.active` of `on_cancel` into `fn cancel_variant(s)` and keep `on_cancel` calling it, so Esc behaves exactly as today. Write `pub fn end_active(s)`: `let mut guard = 0; while s.tools.active.is_some() && guard < 4 { cancel_variant(s); guard += 1 }`, then `s.tools.active = None` if still set, then `close_cards(s)`. The loop is the design decision: the two-stage cancels (`draw::cancel` and others) need a second call to reach `None`, and calling the existing function keeps every per-tool cleanup in one place. Trap: do not call `end_active` from `on_cancel`; Esc must stay "one step back". Return `true` when a tool was running. Unchanged: the idle Esc ladder (`None if ...` arms).
2. **`tools::close_cards(s)`**: `via_card::close(s); via_net_card::close(s); break_card::close(s);` (add `close` to the two that lack it: set the field to `None`). Call it from `end_active`, from `State::set_view`'s existing call of `selection_tool`, and from `route.rs` where `step.routing` turns false (the route-end path in `route::shown`/`apply_step`, the place where `Route.routing` is set to false after `route.finish`, `route.cancel` or a fixed end). Also make `via_net_card::on_key` and `break_card::on_key` return `false` first thing when `s.ui.view != View::Board` (TOOL-05 defence in depth).
3. **`selection_tool`** becomes `end_active(s)` followed by the existing `s.tools.active = None`. Keep the `moving`/`routing` cancels out; `end_active` covers them because `on_cancel`'s match already calls `edit::cancel` and `route::cancel`.
4. **Starts switch tools.** At the top of each `start` listed in the table above, add `super::end_active(s);` before `s.tools.select.cancel()`. For the starts that refuse (`route::start`, `route::drag`, `edit::start_move`, `edit::start`, `inspect_pick::start`) replace `s.tools.active.is_some()` as a reason to refuse by: if the active tool is the same kind as the one that starts, keep refusing (pressing X during a route must not restart it; same for M during Move); otherwise `end_active(s)` and go on. Write `fn same_tool(active: &Active, wanted: &str) -> bool` once in `tools/mod.rs` with the wanted name one of `"move"`, `"route"`, `"inspect"`. Decision and reason: KiCad switches tools on any activating action; the same-kind refusal keeps the drag-start paths (`route::drag`, `edit::start(.., from_drag=true)`) from tearing down themselves. Trap: `edit::start` with `from_drag` runs while `active` is `None`; the guard must not fire there. Trap: `route::start` is also called by autostart; read `tools/autostart.rs` before editing and keep its call order.
5. **Cancelled Up.** In `edit::primary` replace `Phase::Up if d.cancelled() => {}` by `Phase::Up if d.cancelled() => { if matches!(s.tools.active, Some(Active::Move(ref m)) if m.from_drag) { cancel(s) } }`; use the real field name of the Move struct that records a drag start (`edit.rs:157` `start(s, point, from_drag)` stores it; read it, add a `from_drag: bool` to `Move` only if no field holds it). A Move that was started with the `M` key (no button held) must not cancel on a stray cancelled Up. In `route::primary` the same arm calls `cancel(s)` when `route(s).is_some_and(|r| r.dragging)`. In `symbol_draw::primary` and `sheet_draw::primary` find the arm that handles `Phase::Down` placing the first corner and on a cancelled Up clear `points`/`corners` (call the file's own `cancel`). Unchanged: the plain-click commit path.
6. **Undo while routing.** In `route::action` (`route.rs:436`) add an arm: `Action::Undo` while `route(s).is_some_and(|r| r.routing)` runs the same engine step as `RouteUndoSegment` (`("route.undo_segment", json!({}))`, line 503) and returns `true`; while the route tool is active but idle (`!routing`) swallow it and return `true` with no toast. In `State::run_unflashed` (`mod.rs:2365`) the order is already `tools::route_action(self, a)` first for the Board view (line 2013), so no edit is needed there; confirm by reading, and only if `route_action` is not reached for `Action::Undo` add `Action::Undo if tools::routing(self) => tools::route_action(self, Action::Undo)` above line 2366. Reason: KiCad's Backspace and Undo both act on the segment being routed. Redo is not touched.
7. **Commit-anyway.** `"commit_anyway": mods.ctrl` becomes `mods.cmd`. `Mods::cmd` is the platform primary key (Cmd on macOS, Control elsewhere); `ctrl` is the physical Control key (`vendor/rune/src/edit/keys.rs:10`). Every other tool uses `cmd`.
8. **Selection prune.** In `refresh_parts` (`mod.rs:1388`), after the engine is refreshed and before `self.set_selection(ids)`, drop the ids the design no longer holds. Write `fn known(&self, id: Kiid) -> bool` in `shell/mod.rs` next to `refresh_parts` using what the file already imports (`self.engine.as_ref().and_then(|e| e.design().locate(doc, id))` for board and sheet items; symbol parts and footprint-editor items have their own lists, `self.symbol_editor.parts`, `self.footprint_editor.board`). Keep the ids that belong to the other open documents. Decision: prune in one place rather than at every consumer, because every consumer reads `s.selected`. Trap: group ids, table cell ids and footprint child ids (pads, fields, text) are not top-level items; use `Design::locate` the way `shown_selection()` does and mirror its filter instead of inventing a second rule. Read `shown_selection` first.
9. **Pad tool.** `pad_tool.rs:135` and `:380`: replace `Arc::make_mut(&mut s.selected).clear()` by `s.set_selection(Default::default())`. At `:380` the code sets `s.selected` to `[first]` by hand and then clears it; use `s.set_selection` for both lines or the highlight of the exploded pad lags.
10. **ROUTE-15.** In `autoroute_card.rs` find the function that renders the running card (`running`/`progress_view`). When `s.tools.autoroute_run` has a received result that `take` cannot merge because a tool is active, show the line "Routing finished. Finish or cancel your tool to keep the routes." instead of "N of N". Decision: the merge stays deferred (merging under a running Move changes the world under it). Do not change `take`'s guard; the router package (ROUTE-07) owns what happens to a late result. Add a method `Run::ready(&self) -> bool` that peeks the channel without consuming (`try_recv` consumes, so keep a `done: Option<_>` field filled by a `poll` the card calls, or compare `job.finished()` if the job type has it; read `route/worker.rs` for the job handle).

Code rules: no comments, no new abstraction beyond `end_active`, `close_cards`, `same_tool`.

## Proof

Add `tools/lifecycle_tests.rs` (declare it under `#[cfg(test)]` in `tools/mod.rs`). Use the existing board fixture of `tools/carry_tests.rs` and `shell/route_drag_tests.rs`. Break each behaviour first (revert the one line) and watch the test fail.

| Test | What it drives | Kind (AGENTS.md "Verification") |
| --- | --- | --- |
| `esc_during_a_held_move_drag_puts_the_items_back` | Down on an item, Move beyond `DRAG_SLOP` (Move starts), `Up` with `cancelled`: `s.tools.active` is `None`, scene handles are at their old place, engine revision unchanged | pins TOOL-02 |
| `esc_during_a_held_route_drag_restores_the_track` | Same with `route::drag`: tracks not hidden, `route.cancel` sent | pins TOOL-02 |
| `a_cancelled_up_does_not_cancel_a_move_started_by_the_m_key` | `start_move`, then a cancelled Up: Move still active | guards the trap of step 5 |
| `starting_measure_while_moving_restores_the_moved_items` | Move by 10 mm, `start_measure`: handle bounds equal engine bounds, `active` is `Measure` | pins TOOL-03 |
| `starting_measure_while_placing_a_footprint_takes_the_copy_back` | `start_placing`, `start_measure`: footprint count unchanged | pins TOOL-03 |
| `pressing_the_route_key_while_moving_switches_to_route` | `start_move`, `route::start`: `active` is `Route` | pins TOOL-03 |
| `switching_view_ends_local_ratsnest_and_restores_the_global_one` | `start_local_ratsnest`, `set_view(Schematic)`: board not in local-ratsnest mode | pins TOOL-03 |
| `the_via_net_card_does_not_eat_keys_in_the_schematic` | open the card, `set_view(Schematic)`, send Enter and a digit: reach the schematic handlers, `via_nets` is `None` | pins TOOL-05 |
| `undo_while_routing_removes_the_last_segment_only` | route two segments, `Action::Undo`: one segment left, engine undo-stack length unchanged | pins TOOL-04 |
| `commit_anyway_follows_cmd` | `route::primary` Up with `Mods { cmd: true, ctrl: false, .. }` at a blocked drop: step args carry `commit_anyway: true` | pins TOOL-07 |
| `the_selection_drops_ids_of_undone_items` | place a footprint, Undo: `s.selected.is_empty()` | pins TOOL-08 |
| `the_pad_tool_clears_the_inspector_selection` | select a pad, `pad_tool::begin`: `s.doc.selection.is_none()` | pins TOOL-09 |

ROUTE-15: scene `route_autoroute_done_while_tool_active` is not worth a test; check by hand with `--snap` of the board scene used by `shell/route_autoroute_tests.rs` with a Move active and a finished run: the card reads "Routing finished. Finish or cancel your tool to keep the routes."

Commands (the lane's build wrapper, `cargo test -p kelvin-app lifecycle`, then `cargo test -p kelvin-app tools::` for the neighbours, then `cargo xtask comments`). By hand on a real board with `kelvin-app <project> --snap`: drag a footprint, press Esc, release: the footprint is back and the next click does nothing. Do not run `deps/kelvin_app-*` test binaries (one opens a window on the user's screen).

## Out of scope

- The 0.5 s press timer and the marquee (T1b).
- The Delete tool on overlapping items (T1b).
- Router cancel speed, progress and the late result discard (ROUTE-04, ROUTE-05, ROUTE-07: the router package).
- A "Close without saving" or window-level cancel: the window track.

## Owner decisions

None.

## Dropped

None. TOOL-02 and TOOL-03 were re-read in the live tree and hold as written. Checked and left alone: `select::primary` returns early on `d.cancelled()` in its `Phase::Up` arm (`select.rs:208`), which is correct.
