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

- 2026-12-18 19:15 GMT: `pc-sh` exit 75, drive C at 5.6 GB free (floor 10 GB). At 19:03 it had 27 GB. Other lanes' build directories (seat-eng 12 GB, seat-app1 7.9 GB, seat-app2 6.5 GB, seat-router 5.6 GB) are on drive C. Nothing of this lane's has been compiled yet; the code is written and committed but unverified.

## Remaining

Everything is unverified until a build runs: `cargo te pcb_optimize_tracks`, `cargo test -p kelvin-ax optimize`, the api test, `cargo check --workspace --all-targets`, the xtask gates, the break-and-restore of each test.
