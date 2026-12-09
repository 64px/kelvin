# T1b A held press is still a drag; the Delete tool asks when two items overlap

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the press timer is the select tool's core state machine; every click and drag passes through it. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | S, about 220 changed lines including tests |
| Depends on | none |
| Blocks | T2c (it edits `select.rs::double_click`; run T2c after T1b) |
| Owns | `crates/app/src/shell/tools/select.rs`, `tools/clarify.rs`, `tools/delete_tool.rs`, `shell/delete_tool_tests.rs`, new `shell/select_hold_tests.rs` |
| Shares | `tools/mod.rs` `poll` (line 1271, calls `select::poll`): read only, no edit expected. T2c edits `select.rs::double_click` after this package. |

## Outcome

- Press on an item or on empty space, hold still for any time, then drag: the item moves or the marquee draws. A hold of more than half a second no longer kills the drag.
- With two or more items selected, pressing on one of them, waiting, and dragging moves the whole selection.
- Delete tool on a spot where two or more items overlap (a track over a zone, a via on a pad, a wire under a label): the same numbered "which one" menu as the select tool opens, and the choice is deleted. Today nothing happens.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| TOOL-01 | S1 | A press held for 0.5 s kills the drag: no move, no marquee | `tools/select.rs:365` `poll` (`press.take()` at 370), `select.rs:185` arm `Phase::Move if d.dx.hypot(d.dy) > DRAG_SLOP && s.tools.select.press.take().is_some()` in `primary` (165), `select.rs:207` `Phase::Up` arm; `tools/mod.rs:1271` `poll` |
| TOOL-06 | S2 | Delete tool does nothing when two items overlap under the click | `tools/delete_tool.rs:22` `delete_at` (`let [only] = picked.kept.as_slice() else { return false };`) |

Both hold in the live tree (read at `7ea6faf8f`).

## How the code works today

`select::primary` (`select.rs:165`) is the select tool's pointer handler. On `Phase::Down` it stores `Press { at, due: clock + DISAMBIGUATION_DELAY (0.5 s), mods }` in `s.tools.select.press` and asks for a wake-up at `due`. Three things end a press:

1. A `Phase::Move` beyond `DRAG_SLOP` (4 px) takes the press and starts a point-edit, a cell drag, a Move (`edit::start(s, start, true)`) or the marquee (`start_area`).
2. `Phase::Up` takes the press and, if it still existed, picks at the point (`pick`) or handles a double click.
3. `Select::poll` (called by `tools::poll`, `mod.rs:1271`) when `now >= due`: it takes the press and calls `select_point(s, press.at, Modifiers { skip_heuristics: true, ..press.mods })`, which selects the single item under the pointer or opens the clarify menu (`s.tools.select.clarify`) when several are there. With two or more items already selected and no modifier held it returns before selecting (so a held press on a selected member does not reduce the selection).

Item 3 removes the press. Every later `Phase::Move` then falls to `Phase::Move => tx.live_only()` and the `Phase::Up` has `pressed == None`: nothing moves, no marquee, no pick.

KiCad reference (from the audit report, not re-read): `common/tool/selection_tool.cpp` starts a 500 ms disambiguation timer on a button-down; the timer only opens the "which one" menu (`doSelectionMenu`). A drag that leaves the threshold starts the move whatever the hold time, and a drag stops the timer.

Delete tool: `delete_tool::primary` (`delete_tool.rs:18`) calls `delete_at` on a click released within slop. `delete_at` asks `editor(s).point(...)` for candidates, and deletes only if exactly one item is `kept`. KiCad's `InteractiveDelete` (`pcbnew/tools/edit_tool.cpp`, from the report) shows the disambiguation menu through the selection tool. `clarify::Menu` (`clarify.rs:23`) is Kelvin's port of that menu; its `choose` (line 64) ends in `select::apply(s, &ids, menu.mods)`.

## Work, in order

1. **Press keeps living after the timer.** Add `fired: bool` to `Press` (`select.rs:77`). In `poll`, do not `take()` the press: set `fired = true` on it and then do what the function does today (the multi-selection early return stays, with `fired` already set). Return `true` when it selected or opened the menu, `false` otherwise, as now. `press_due()` (line 123) returns `None` when the press has fired, so `tools::poll` stops asking for wake-ups. Decision and reason: a fired press must stay the single source of "the button is still down"; the alternative of a second `held` flag would duplicate it.
2. **Drag arm.** In `primary`, the arm `Phase::Move if d.dx.hypot(d.dy) > DRAG_SLOP && press.take().is_some()` keeps working with a fired press. Add before it: `Phase::Move if s.tools.select.clarify.is_some() => tx.live_only()` so a menu that the timer opened owns the pointer and the drag does not start under it. Trap: `clarify` is also `Some` after a click on empty menu space; the arm only matters while the press is down, which is what we want.
3. **Up arm.** Replace `let pressed = s.tools.select.press.take();` by `let pressed = s.tools.select.press.take().filter(|p| !p.fired);`. A fired press already selected (or opened the menu) at the timer; the release must not pick again. Keep `d.clicks >= 2 => double_click(...)` independent of `pressed`, as now.
4. **`Select::cancel` and `at_rest`** need no change (they clear `press`).
5. **Delete tool.** Add `enum Then { Select, Delete }` to `clarify.rs` with `Menu.then: Then`, `Menu::new(..)` defaulting to `Then::Select`, and `Menu::deleting(at, picked) -> Menu`. In `clarify::choose`, after `apply(s, &ids, menu.mods)`, `if menu.then == Then::Delete { s.run(Action::Delete) }` (import `Action`). Choice `All` deletes every candidate; that is KiCad's "Select All" entry, which with the Delete tool means delete all of them. In `delete_at`: `match picked.kept.len() { 0 => false, 1 => {existing path}, _ => { s.tools.select.clarify = Some(clarify::Menu::deleting(point, picked, Modifiers::default())); true } }`. The `point` is the screen point the function already receives. Keep returning `false` for zero items. The Delete tool stays active after the menu choice (KiCad keeps it active).
6. The wording of the menu title or hint when it comes from the Delete tool: read `clarify::view` (line 144); if the title is a fixed string, take a `then`-dependent line ("Delete which item?"). Check `docs/polish/glossary.md` for the sentence-case rule. If the title is only the numbered rows, leave it.

No comments in code. No other tool starts a clarify menu with a follow-up; do not generalise `Then` to a closure.

## Proof

Tests go in a new `shell/select_hold_tests.rs` (declared next to `delete_tool_tests.rs` in the module list of `shell/mod.rs`; the lane that owns `mod.rs` accepts the one-line `mod`). Use the board fixtures of `shell/delete_tool_tests.rs` and `shell/mouse_drag_tests.rs`. Break each line first and see the test fail.

| Test | Drives | Kind |
| --- | --- | --- |
| `a_drag_after_the_timer_still_starts_the_move` | `select::primary` Down on a footprint, `select::poll(now = due + 0.01)`, Move beyond `DRAG_SLOP`: `s.tools.active` is `Move`; the footprint moved | pins TOOL-01 |
| `a_drag_after_the_timer_moves_every_selected_item` | two footprints selected, Down on one, poll past due, Move: both move by the same offset | pins TOOL-01 |
| `a_drag_on_empty_space_after_the_timer_draws_the_marquee` | Down on empty space, poll, Move: `s.ui.marquee` is `Some` | pins TOOL-01 |
| `a_release_after_the_timer_does_not_pick_again` | Down on a track, poll, Up in place: the selection equals the timer's selection and no toast, one undo-free state change | guards step 3 |
| `the_delete_tool_asks_when_two_items_overlap` | a track over a zone, Delete tool, click: `s.tools.select.clarify` is `Some` with two candidates; choose item 0: that item is gone, the other stays, Undo restores it | pins TOOL-06 |
| `the_delete_tool_deletes_a_lone_item_without_a_menu` | exists as `delete_tool_tests.rs`; keep it unchanged and see it pass | regression |

Commands: `cargo test -p kelvin-app select_hold`, `cargo test -p kelvin-app delete_tool`, `cargo xtask comments`. By hand with `--snap` and a headless pointer script is not needed; the unit tests drive `select::primary` and `select::poll` directly, which is where the fault is.

## Out of scope

- Esc or focus loss during the drag (T1a).
- Double-click opening the item's dialog, and select-under-pointer for `E` and `Delete` keys (T2c).
- The select tool's marquee modes and lasso.

## Owner decisions

None.

## Dropped

None.
