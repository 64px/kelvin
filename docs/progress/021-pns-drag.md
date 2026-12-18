# 021 pns-drag

Lane `pns-drag` of Kelvin 0.2.1. Branch `021-pns-drag`, PC seat `seat-router` (shared with `pns-fix` and `pad-entry`; a busy seat exits 76, retry).

Four drag improvements of Robbe Derks' fork, ported in this order. The PR texts and diffs are in `~/kelvin-build/021/pns-drag/pr{1,2,5,6}.{txt,diff}`.

## State

| PR | Change | Confirmed in Kelvin | Code | Test | Result |
| --- | --- | --- | --- | --- | --- |
| 1 | Walkaround drag that cannot be solved at the cursor stays at the nearest valid point | The restore-last-solution branch of `Dragger::drag` shows the undragged track while `fix_route` commits the last solved one. Segment and corner drags in the app start with `DM_ANY` and use Kelvin's own `walk_to_boundary` (commit `84f730cac`), so the snap-back is still live for arcs, vias and drags with a fixed mode | `Dragger::drag_walkaround_nearest` | `walkaround_drag_stops_at_the_nearest_valid_point_instead_of_snapping_back` | pending |
| 6 | Multi-drag walkaround: reverse-order index, diff pair on one side | `multidrag_walkaround` stored `post_walk_lines[lidx]` for the track at `n - 1 - lidx` in the reverse attempt, and ties pick the reverse attempt | `MultiDragger::multidrag_walkaround`, `walk_all`, `items_between` | `walkaround_multidrag_keeps_a_diff_pair_on_one_side_of_a_via`, `walkaround_multidrag_reports_each_track_s_leader_segment_in_the_order_of_the_tracks` | pending |
| 5 | Loose ends move with the drag | `drag_segment45` always adds the 45 degree jog back to the end | `Line::drag_segment` (`loose_start`, `loose_end`), `MultiDragger::is_loose_end` | `multidrag_takes_a_loose_track_end_along_and_keeps_the_pad_end_attached` | pending |
| 2 | Several vias in walkaround and shove, and `optimize_and_update_dragged_line` clearing the dragged items | Kelvin 0.2.0 moves a via group rigidly in `MultiDragger` (`ViaGroup`, commit `e7cd1b273`): no walkaround, no shove, and the app's `routable` refuses several vias. `optimize_and_update_dragged_line` cleared `dragged_items` | `Dragger` (`initial_vias`, `dragged_vias`, `drag_vias_mark_obstacles`, `drag_vias_walkaround`), router dispatch, app `routable` | `walkaround_and_shove_drag_several_vias_and_their_fanout_together`, `a_row_of_dragged_vias_lands_on_its_neighbours_without_colliding_with_them`, the existing `route_drag_tests` | pending |

## Decisions

- Kelvin already has a multi-via drag (`ViaGroup` in `MultiDragger`) that refuses locked, mixed and stacked selections. Walkaround and shove selections that pass its checks (`MultiDragger::vias_can_move_together`) go to `Dragger` as in the PR; mark obstacles keeps `ViaGroup` so a blocked move still refuses to commit in that mode.
- Deviation entries for all four are in `docs/deviations.md` under "Kelvin 0.2.1: router drag".

## Remaining

Everything is written; the PC runs decide the results.

## Blockers

- 2026-12-18 19:10 GMT: `pc-sh` exit 75, `disk floor (C 8981 MB of 10000, D 19038 MB of 5000)`. Drive C had 8.2 GB free by `df`. No build was started. The lane waits and retries; nothing was deleted by this lane.
