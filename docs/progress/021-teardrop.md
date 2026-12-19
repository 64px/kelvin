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
- `.kicad_pro` gets the object `board.design_settings.teardrop_t_junction` (with `td_ontjunction` inside it) only when the target was set or was already in the file. It sits outside `teardrop_parameters` and `teardrop_options` because KiCad 10.0.8 drops a fourth entry and `td_ontjunction` from those arrays on save (proved below).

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

## Final run (PC seat-eng2, debug, 2026-12-18 22:55)

- `cargo te teardrop`: 27 passed, 0 failed, with the change (all five new tests, the existing teardrop tests, `edit_teardrops_follows_the_dialog_filters_and_values_in_one_undo_step` and `teardrops_and_tuning_patterns_write_whole_lists_as_kicad_does`). `cargo te curve_segcount`: 2 of 2. `cargo te t_junction`: 3 of 3.
- `t_junction_fillets_are_off_until_the_target_is_enabled` fails with `if !params.enabled {` replaced by `if false {` (the one guard left).
- Snapshots (`kelvin-app --scene default --snap`, sheet set to 13 x 11 mm so the fit zooms to the junction), judged by eye, in `~/kelvin-build/021/teardrop/`: `crop-tj-straight.png` (straight chamfer fillet in both inside corners), `crop-tj-curved.png` (the default curved fillets, tangent to both tracks), `crop-tj-keepout.png` (a rule area that bars tracks from x = 10.3 mm: the left fillet has full size, the right one stops before the rule area). The full frames are `tj-*.png`, `via-free.png` and `via-edge.png` in the same folder.

## Review round 1 (Astra 6.3 on 022fe4ea7): what each finding became

| # | Finding | Result |
| --- | --- | --- |
| 1 | `teardrops.set` written back unchanged added the T-junction entry | `teardrops_set` keeps the target absent when it equals the defaults and the file had none; `every_page_written_back_unchanged_keeps_the_bytes` passes (fails with the old line). |
| 2 | Legacy curved option lost by the save | `inherit_legacy_teardrop_options` (`project_file/defaults.rs`) writes the inherited count, two-tracks and on-pad flags into every standard target before the defaults are filled; `a_curved_legacy_option_stays_curved_for_every_target_after_a_save_and_reload`. |
| 3 | KiCad interop | Proved with stock KiCad 10.0.8, below. The T-junction settings moved out of KiCad's arrays into `board.design_settings.teardrop_t_junction`. |
| 4 | Stroked Edge.Cuts shape | The teardrop code uses the DRC's `collect_edges` / `edge_shape` (`drc/edge_clearance.rs`), where the stroke counts as zero; a test changes only the stroke width. The old assert `10.9 - 0.05 - 0.5` is now `10.9 - 0.5`. |
| 5 | Edge collection and rules differ from the DRC | Same shared functions (`collect_edges`, `edge_constraint`): Margin shapes, slotted NPTH holes, thin-edge rule evaluation, ignored and negative constraints are the DRC's. |
| 6 | Four-way junctions: eight fillets, repeated ids | Fillets are keyed by the unordered pair of track ends of the corner; four tracks give four fillets with distinct ids. |
| 7 | A moved keepout or edge left stale copper | `TeardropEdit.obstacles` (keepouts for tracks, Edge.Cuts and Margin shapes, NPTH pads, before and after) invalidate every track within the clearance plus the longest teardrop (`invalidate_near_obstacles`, `teardrop/edit.rs`). |
| 8 | Rules reread from disk, compile errors dropped | The two entry points take the design's rules text and name (`Design::rules_source()`); `rebuild` returns the rules error before it touches copper, and the zones are restored on an error. Full zone fill keeps its old behaviour. |
| 9 | Bisection needed the 25 % candidate | The smallest valid scale is derived from the minimum size first (`smallest_scale`), then 1.0, then the bisection from there. |
| 10 | Saved `td_ontjunction` blocked `specified` | Only an explicit `t_junctions: true` is refused; the saved value stays. |
| 11 | Bounding-box-only geometry tests | Exact corners (`(10,10) (10,9.4) (10.1,9.4) (10.6,9.8) (10.6,10)` and the mirror), shoelace area 0.26 mm2, the curved area 0.26 - 0.1 * 2/3 mm2, simple outline, keepout test on the vertices; a candidate that simplifies to nothing, to more than one outline, to zero area or to a self-crossing outline is rejected in `fillet`. No test failed first for that last guard. |

KiCad 10.0.8 re-save (`save_board_project.py` through `kcli`, project with distinct values for round, rect and track, and `td_t_junction` + `td_ontjunction` inside the arrays, plus `board.design_settings.teardrop_t_junction` and a top-level `kelvin` object): the three standard entries and five standard options came back with the values written; the fourth `teardrop_parameters` entry and `td_ontjunction` were dropped; both outside objects were kept unchanged.

Mutants of this round, each seen failing and then restored (md5 of the files equal before and after): written-back default entry (`every_page_written_back_unchanged_keeps_the_bytes`), no legacy inheritance, storage key moved, stroked edge shape, no Margin edges, rules text `None`, rule error ignored, no four-way dedupe, 25 % start, stem length x 0.9, no obstacle invalidation (keepout and edge tests), explicit-or-saved `specified` check. The negative-constraint mutant passed the first test (the edge was too far to touch at clearance 0); the test now puts the edge through the teardrop.

Final run (PC seat-eng2, debug): `cargo te teardrop` 41 passed; `cargo te setup::` 57 passed; `cargo te project_file` 20 passed; `cargo te zone_fill` 1 + 46 passed; `cargo te edge_clearance` 6 passed; `cargo te edit_teardrops` 1 passed. KiCad 10.0.8 DRC (`kcli pcb drc --severity-all`) on seven boards with teardrops (tj-straight, tj-curved, tj-keepout, tj-four, via-free, via-edge with a 0.8 mm stroke, via-margin) each next to the same board without the teardrop zones: all fourteen exit 0, violation lists identical per pair. `user-files-check` unchanged. `021-size-check.py`: 0 over.

## Review round 2 (Astra 6.3 on 2bd33b1b2): items 1 to 8

| # | Item | Result |
| --- | --- | --- |
| 1 | Full fill accepted broken rules | `FillReport.rules_error`; `fill` and `fill_all_zones` check the rules before they touch the board (`validate_rules`, `zone_fill/mod.rs`). `zone.fill`, `ZoneFillInput::run` (the app shows the refusal), the DRC refill and the fab check return the error. The test has a syntax error beside a restrictive rule. |
| 2 | Footprint keepouts missing from the invalidation | `teardrop_edit` collects the keepouts of both snapshots of a footprint with `Zone::is_track_keepout`, the predicate of the fitter. |
| 3 | Invalidation reach | `teardrop_reach` (`teardrop/edit.rs`): the larger of length and width, ratio times the size of the pad, via or widest track, capped by the maximum when above 0; no bound rebuilds every track. |
| 4 | Spatial rules on the source track | The candidate polygon replaces the geometry of the track in the rule evaluation (`eval_replaced_shape_rules`); with geometry-dependent rules nothing is cached across candidates. |
| 5 | No-op write-back expanded defaults | The T-junction object is patched field by field; raw-byte tests for the sparse object with an unknown field. |
| 6 | xtask callers panicked | The snapshot carries the rules of the loaded design; a refusal is a failure in the tally with the board path. |
| 7 | Rules validated after the mutable connectivity build | `validate_rules` runs first in both update entry points; a test compares the written board before and after a refusal. |
| 8 | Tests | Exact outlines for edge, stroke, Margin (its stroke counts, the Edge.Cuts one does not), half size, shrunk right fillet, four corners, incremental edits against a full rebuild; the collapse guard checks the emitted points and a fixture fails without it; the implicit remove follows the selection-flag test. |

Held until the owner decides whether T-junction teardrops ship in 0.2.1: majors 4, 5 and 8, minor 10, and the KiCad refill test of T copper.

Final run (PC seat-eng2, debug, 2026-12-19): `cargo te teardrop` 50 passed; `setup::` 59; `project_file` 20; `core::` 1301 passed, 58 ignored; `pcb::` 277 passed, 8 ignored (it holds the `zone_fill` tests); `cargo test -p kelvin-app zone_fill` 9 passed; `cargo check -p xtask` finished. `021-size-check.py`: 0 over (the fill report moved to `zone_fill/report.rs`).

Mutants (one changed line each, restored by md5 check, each named test fails): no preflight in the teardrop update; no preflight in `fill` (`a_fill_with_rules_that_do_not_compile_refuses_and_leaves_the_board_as_it_was`); `zone.fill` ignoring the rules error; footprint keepouts skipped; length 0 counted as zero; no full-invalidation fallback; rules evaluated on the source track; collapse guard without area check on the emitted points; saved T-junction flag lost; stroked edge shape. One mutant passes by design: writing the whole entry back, in the no-change test (the early return skips it); the changed-field test fails for it.

KiCad 10.0.8 DRC (`kcli pcb drc --severity-all`) on seven boards with teardrops and the same seven without: all fourteen exit 0, violation lists identical per pair; `user-files-check` unchanged.

## Left for another lane

- Board Setup and Edit Teardrops of the app have no T-junction control yet (`crates/app/src/setup/teardrops.rs`, `crates/app/src/dialogs/pcb/teardrops.rs`); the target is reachable through `teardrops.set` and `board.edit_teardrops`.
- Kelvin's DRC is unchanged: PR 47 makes the edge test treat teardrop zones as tracks; Kelvin keeps `kicad-cli`'s behaviour there.

## Gate numbers

(unchanged boards: no teardrop is regenerated except on command; the `.kicad_pro` gets `td_t_junction` and `td_ontjunction` only when set or already present)

## Review round 3 (held items, owner kept T-junctions in 0.2.1, 2026-12-19)

| Item | Result |
| --- | --- |
| Major 4: a fourth arm gives six fillets | `TeardropEdit.junctions` records the end points of every touched track (old and new). `invalidate_incident_tracks` (`teardrop/edit.rs`) adds every track of the layer whose axis passes within half its width plus 0.01 mm of such a point, so the fillets anchored to them go stale and the whole junction is rebuilt. `a_fourth_arm_regenerates_every_fillet_of_the_junction_and_deleting_it_restores_the_three_arm_fillets` compares add and delete with a full rebuild and with the three-arm fillets. |
| Major 5: four corners, two ids | `free_ids` (`teardrop/mod.rs`) gives a teardrop and its mask the next free ids of the board at the single place every generation path goes through (`create_and_add_teardrop_with_mask`). The four-way test uses the suffixes 10 to 13 and checks all zones, masks included. |
| Major 8: quadratic work | `t_junction_stems` and `arms_at` (`teardrop/tjunction.rs`) use the R-tree of the manager; `TrackIndex` (`teardrop/edit.rs`) serves the obstacle and junction invalidation; the edge test skips edges farther than the largest edge clearance before it evaluates a rule. Debug build, one edit of 10,000 same-net tracks with open ends: 16.88 s before (6f6833892), 1.06 s after. |
| Minor 10: boundary | `search_scales` tries full size first; the 1.000001 factor only lifts the lower bound of the search. |
| KiCad refill of T copper | Stock KiCad 10.0.8 removes the fillets on a refill. Numbers and the way to prevent it (plain zones, with the price) in the deviation entry "T-junction teardrops". |
| Other fill callers | Every caller of a fill with an error channel refuses with the reason; the callers without one are shown to run after a refill that refuses. List in the deviation entry "Teardrops keep out of keepouts". |
