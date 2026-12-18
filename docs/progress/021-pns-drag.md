# 021 pns-drag

Lane `pns-drag` of Kelvin 0.2.1. Branch `021-pns-drag`, PC seat `seat-router` (shared with `pns-fix` and `pad-entry`; a busy seat exits 76, retry).

Four drag improvements of Robbe Derks' fork, ported in this order. The PR texts and diffs are in `~/kelvin-build/021/pns-drag/pr{1,2,5,6}.{txt,diff}`.

## State

| PR | Change | Confirmed in Kelvin | Code | Test | Result |
| --- | --- | --- | --- | --- | --- |
| 1 | Walkaround drag that cannot be solved at the cursor stays at the nearest valid point | The restore-last-solution branch of `Dragger::drag` shows the undragged track while `fix_route` commits the last solved one. Segment and corner drags in the app start with `DM_ANY` and use Kelvin's own `walk_to_boundary` (commit `84f730cac`), so the snap-back is still live for arcs, vias and drags with a fixed mode | `Dragger::drag_walkaround_nearest` | `walkaround_drag_stops_at_the_nearest_valid_point_instead_of_snapping_back` | green |
| 6 | Multi-drag walkaround: reverse-order index, diff pair on one side | `multidrag_walkaround` stored `post_walk_lines[lidx]` for the track at `n - 1 - lidx` in the reverse attempt, and ties pick the reverse attempt | `MultiDragger::multidrag_walkaround`, `walk_all`, `items_between` | `walkaround_multidrag_keeps_a_diff_pair_on_one_side_of_a_via`, `walkaround_multidrag_reports_the_leader_segments_in_the_order_of_the_drag_distance` | green |
| 5 | Loose ends move with the drag | `drag_segment45` always adds the 45 degree jog back to the end | `Line::drag_segment` (`loose_start`, `loose_end`), `MultiDragger::is_loose_end` | `multidrag_takes_a_loose_track_end_along_and_keeps_the_pad_end_attached` | green |
| 2 | Several vias in walkaround and shove, and `optimize_and_update_dragged_line` clearing the dragged items | Kelvin 0.2.0 moves a via group rigidly in `MultiDragger` (`ViaGroup`, commit `e7cd1b273`): no walkaround, no shove, and the app's `routable` refuses several vias. `optimize_and_update_dragged_line` cleared `dragged_items` | `Dragger` (`initial_vias`, `dragged_vias`, `drag_vias_mark_obstacles`, `drag_vias_walkaround`), router dispatch, app `routable` | `walkaround_and_shove_drag_several_vias_and_their_fanout_together`, `a_row_of_dragged_vias_lands_on_its_neighbours_without_colliding_with_them`, the existing `route_drag_tests` | green |

## Decisions

- Kelvin already has a multi-via drag (`ViaGroup` in `MultiDragger`) that refuses locked, mixed and stacked selections. Walkaround and shove selections that pass its checks (`MultiDragger::vias_can_move_together`) go to `Dragger` as in the PR; mark obstacles keeps `ViaGroup` so a blocked move still refuses to commit in that mode.
- Deviation entries for all four are in `docs/deviations.md` under "Kelvin 0.2.1: router drag".

## Evidence (PC seat `seat-router`, debug build)

- Each new test was seen failing with one changed line, then restored: `walkaround_drag_stops_at_the_nearest_valid_point_instead_of_snapping_back` (nearest-search branch replaced by `false`), `walkaround_multidrag_reports_the_leader_segments_in_the_order_of_the_drag_distance` (`post_walk_lines[lidx]` back to `[i]`), `walkaround_multidrag_keeps_a_diff_pair_on_one_side_of_a_via` (same-side walks removed), `multidrag_takes_a_loose_track_end_along_and_keeps_the_pad_end_attached` (`loose_b = false`), `walkaround_and_shove_drag_several_vias_and_their_fanout_together` and `a_row_of_dragged_vias_lands_on_its_neighbours_without_colliding_with_them` (`via_target` returns the cursor), `drag_of_several_vias_gets_round_what_blocks_one_of_them_in_walkaround_and_shove` (router dispatch to `Dragger` switched off), `a_walkaround_via_drag_keeps_the_via_in_the_dragged_items_when_its_fanout_walks_round_an_obstacle` (`dragged_items.clear()` back in `optimize_and_update_dragged_line`). The fanout orientation fix was found by the existing `drag_translates_a_shared_inner_trace_once_and_cancel_discards_the_branch`, which saved two tracks `(2, 2)` instead of `(1, 2)` before it.
- Final head: `cargo te router` 115 passed, 0 failed, 1 ignored. `cargo te core::route_tests::drag` 7 passed. `cargo test -p kelvin-app can_inline_drag` 1 passed. The kelvin-app test build compiled the app crate.
- Not run, by the speed rule of the brief: `cargo check --workspace --all-targets`, the xtask slop checks, roundtrip, whole-crate suites. `pns_multi_dragger.rs` was 1019 lines after the port, so `ViaGroup` moved to `pns_via_group.rs` (925 and 104 lines); `pns_router/mod.rs` stays at its 1036 lines.

## Found on the way, not fixed

- A one-segment obstacle of 1000 nm length (width 200000) in the path of a walked via fanout line left a straight line through it (`assert_drc_clean` failed) in a scratch test; with a 2 mm square solid the walk went round it. The scratch geometry was dropped from the test; it needs its own look.

## Remaining

Nothing in the lane row. The 0.2.0 `ViaGroup` rigid move still serves mark obstacles.
