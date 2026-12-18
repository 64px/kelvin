# 021 teardrop lane

Branch `021-teardrop`. Port of Backplane_KiCad pull request 47 (teardrops): items in order.

## Done

1. `td_curve_segcount = 0` loads as straight edges (both readers). Deviation entry written.
2. Every generated teardrop is checked against keepouts for tracks and the edge clearance (`violates_keepout_or_edge`, `crates/engine/src/pcb/teardrop/utils.rs`).
3. T-junction fillets (`crates/engine/src/pcb/teardrop/tjunction.rs`), target `td_t_junction` / option `td_ontjunction`, commands `teardrops.set` (`t_junction`) and `board.edit_teardrops` (`t_junctions`).

## Decisions

- The Board Setup panel and Edit Teardrops dialog of the app are not changed (the lane is engine only); the target is set through `teardrops.set` and `board.edit_teardrops`. Remaining item for an app lane: a T-junction section in `crates/app/src/setup/teardrops.rs`.
- The DRC is not changed (PR 47 makes the edge test treat teardrop zones as tracks): Kelvin's DRC must stay equal to `kicad-cli`.
- IPC API (`TDT_T_JUNCTION`): not present in Kelvin's api crate for teardrops, so no change.
- `.kicad_pro` gets `td_t_junction` and `td_ontjunction` only when the target was set or was already in the file.

## Evidence (PC, debug profile, seat-eng, 2026-12-18)

Each new test, seen failing with one changed line, then restored:

| Mutant (one line) | Tests that failed |
| --- | --- |
| `td.curved_edges \|= value` in `pcb/design_settings.rs` | `pcb::teardrop::tests::zero_curve_segcount_loads_as_straight_edges_after_a_curved_legacy_option` (the core one passed) |
| `target.curved_edges \|= count > 0` in `core/setup/board_rules.rs` | `core::setup::tests::zero_curve_segcount_loads_as_straight_edges_after_a_curved_legacy_option` |
| keepout overlap test replaced by `if false` in `teardrop/utils.rs` | `a_teardrop_that_would_reach_a_keepout_for_tracks_is_left_out` and `a_t_junction_fillet_shrinks_to_stay_out_of_a_keepout_for_tracks` |
| edge collision replaced by `&& false` in `teardrop/utils.rs` | `a_teardrop_is_narrowed_until_it_keeps_the_copper_to_edge_clearance` |
| stem length `* 0.9` in `teardrop/tjunction.rs` | `a_stem_ending_on_a_track_gets_a_fillet_in_each_inside_corner_of_the_hand_computed_size` |

`t_junction_fillets_are_off_until_the_target_is_enabled` passed with the outer guard in `mod.rs` removed, because `add_teardrops_on_t_junctions` guards too. The outer guard is removed (one guard left); the test is re-broken against `if !params.enabled` below.

KiCad 10.0.8 DRC (`kcli pcb drc --severity-all`, through the xtask wrapper) on boards written by Kelvin with the new teardrops (`tj-straight`, `tj-curved`, `tj-keepout`, `via-free`, `via-edge`), each next to the same board with the teardrop zones removed: all ten files load (exit 0) and the violation lists are identical per pair, so the teardrops add none:

| Board | With teardrops = without |
| --- | --- |
| tj-straight, tj-curved | invalid_outline 1, track_dangling 2 |
| tj-keepout | items_not_allowed 1, invalid_outline 1, track_dangling 2 |
| via-free | invalid_outline 1, track_dangling 1, via_dangling 1 |
| via-edge | copper_edge_clearance 1, invalid_outline 1, track_dangling 1, via_dangling 1 (the via itself is within the clearance of the edge line, so any teardrop would be) |

(`invalid_outline` is the test boards having no Edge.Cuts.) `user-files-check` reported the user's KiCad settings unchanged.

Not run, by the speed rule: `roundtrip`, the slop checks, `cargo check --workspace --all-targets`.

## Waiting on the PC (2026-12-18 22:39)

`pc-sh` exit 75: drive C had 4956 MB free (floor 10000). No build runs until it recovers. Still to run when it does (one call): the full `cargo te teardrop` filter without a mutant (the hand-computed fillet, keepout and edge tests were only seen failing, and passing inside the `t_junction` and DRC-board runs), the `until_the_target` test against `if !params.enabled {` replaced by `if false {`, and zoomed snapshots of the five boards.

## Gate numbers

(unchanged boards: no teardrop is regenerated except on command; the `.kicad_pro` gets `td_t_junction` and `td_ontjunction` only when set or already present)
