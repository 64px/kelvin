# 021-optimize: headless track optimization

Lane `optimize` of Kelvin 0.2.1. Branch `021-optimize`. PC seat `seat-eng` (shared).

## Source

Backplane_KiCad PR 50 (`kiapi.backplane.OptimizeTracks`, `OptimizeTracksOnBoard`). KiCad 10.0.8 has no such action: Kelvin takes its semantics and API shape from the fork.

## Done

- `crates/engine/src/router/router_tool/optimize.rs`: `RouterTool::optimize_tracks(tracks, options)`. Per line: assemble it from the router world, skip differential pairs, locked lines and lines with arcs, optimize in a branch with the original line removed, reject a result that collides, commit the branch through `commit_routing`. Effort: low (merge segments, colinear), medium (adds obtuse corners, smart pads, fanout cleanup), full (medium repeated until nothing improves, at most 8 passes). `remove_loops` removes other lines between the same two joints, as `LINE_PLACER::removeLoops` does.
- `crates/engine/src/core/pcb_optimize_tracks.rs`: command `board.optimize_tracks` (args `items`, `nets`, `effort`, `remove_loops`; neither items nor nets means the whole board). One undo step. Output: considered, optimized, skipped by reason, loops_removed, tracks_before, tracks_after, length_saved (nm), removed and added ids.
- AX: the command reaches the `edit` tool, `kelvin.apply` and search through the command registry. Added rows to `discovery.tsv`, `invocation.rs`, `change_returns.rs`. No always-on text changed (tools/list and instructions untouched), so the agent-text hash stays.
- App: the palette lists every engine command without a dialog, so Optimize tracks is there with its form; an agent edit takes the same Review path as every other command. `words.rs` says "Nothing changed" when it changes nothing.
- CLI: `kelvin pcb optimize-tracks BOARD [--net NAME]... [--track UUID]... [--effort ...] [--remove-loops] [-o FILE] [--dry-run] [--force]` (`crates/ax/src/optimize.rs`), checked save like `pcb stitch`.
- IPC: `kiapi.board.commands.KelvinOptimizeTracks` with `KelvinOptimizeTracksResponse` (`crates/api/src/pcb/optimize_tracks.rs`), named as Kelvin's other extensions.

## Decisions

- `require_obtuse_angles` of the fork is not offered: Kelvin's optimizer has no such flag and KiCad 10.0.8 has none.
- No `vias_removed` field: the optimizer works on lines of tracks and never adds or removes a via (the fork's does not either).
- The IPC handler applies at once as its own undo step, like `KelvinCommand`; it does not join an open commit of the client (a staged call cannot report the ids that it changed).
- items and nets together are refused.
- No deviation entry: KiCad 10.0.8 has no behaviour here to differ from.

## Gate log

- 2026-12-18 19:15 GMT: `pc-sh` exit 75 once (drive C at 5.6 GB, floor 10 GB; other lanes' builds); free space recovered within minutes and the run went through.
- Seats: started on seat-eng, moved to seat-ax on the orchestrator's order (seat-eng was shared by four lanes). Debug profile only.
- 2026-12-18 19:52 GMT, seat-eng: `cargo test -p kelvin-ax optimize`: 2 passed. `cargo test -p kelvin-api kelvin_optimize_tracks`: 1 passed. Engine tests compiled; two failed on fixture mistakes (the foreign pad sat on a staircase corner; a locked staircase counts as eight lines because `assemble_line` stops at locked segments, as KiCad's does). Fixed.
- 2026-12-18 20:35 GMT, seat-eng, each new test broken with one changed line and seen failing, then restored:
  - ax `a_zigzag_board_is_saved_with_fewer_segments_and_a_dry_run_leaves_the_file_as_it_was`: fails when a dry run saves (`else if !options.dry_run` to `else if true`).
  - ax `nets_and_tracks_repeat_and_the_effort_and_loop_flags_reach_the_command`: fails when `--net` keeps only the last name.
  - api `kelvin_optimize_tracks_shortens_the_named_net_and_names_the_tracks_that_it_took_and_made`: fails when `changed` answers the removed ids; passes unbroken.
  - engine `locked_tracks_stay_and_lines_of_other_nets_stay_...`: fails without the locked-line skip.
  - engine `items_and_nets_together_are_refused_and_an_unknown_net_is_named`: fails when items with nets is accepted.
  - engine zigzag test (a ten-point staircase route past a wall of eight foreign pads): passes unbroken; fails with "Items shorting two nets (nets N1 and N2)" when the optimizer's own collision check is off (`check_colliding_item` returns false), and fails when the original line is left in the world (`remove_line` skipped). Breaking my own explicit collision re-check left the test green, so that re-check was dead code and was removed.
- 2026-12-18 21:21 GMT, seat-ax: `cargo test -p kelvin-ax kelvin_help_lists_every_command` 1 passed; `cargo test -p kelvin-cli --test help` 6 passed (`pcb optimize-tracks --help` is in its path list).
- 2026-12-18 21:13 GMT, seat-ax: `cargo xtask agent-text`: ok, hash 0112f82c7fe767afd1a7ef4e9f05974c3dcf449b7aa4deaa6ff93891d900ee87 unchanged (tools/list 3780 B, instructions 892 B).
- `python3 ~/kelvin-build/021-size-check.py`: `core/commands.rs` went to 1001 lines with the registry row; the zone fill block moved to `core/zone_merge.rs` (885 lines now), check reports 0 over.

## Remaining

Not run, by the owner's speed rule: `cargo check --workspace --all-targets`, the xtask slop checks, roundtrip, whole-suite runs. The orchestrator runs them on main. Not offered: the fork's `require_obtuse_angles`; no app snapshot (no UI of its own: the command rides the palette and the Review flow).
