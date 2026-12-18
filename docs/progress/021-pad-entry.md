# 021 pad-entry: orthogonal pad entry and exit

Branch `021-pad-entry`. Source: Backplane_KiCad PR 49 (commit 82d468cd5cf).

## Done (written, build pending)
- `crates/engine/src/router/pns_pad_entry.rs`: port of `pns_pad_entry.cpp/.h` (axes, stub end, candidates, `fix_exit`, `enforce`).
- Optimizer flag `ORTHO_PAD_EXITS` (0x2000) swaps the smart-pad breakouts for the pad's axis breakouts.
- Line placer: `route_start`, `route_start_item`, shaped trace cache (`trace()` returns the shaped line when the cache matches), pad exit/entry applied in `move_to`, `fix_route`, `optimize_tail_head_transition` and `rh_walk_base`.
- Shove `run_optimizer` and `optimizer_effort` set the flag when `orthogonal_pad_entry` is on.
- Setting `orthogonal_pad_entry` in `RoutingSettings`, default on. It is session state of the router tool: never written to a board, project or any saved file.
- `route.set_settings` takes and reports `orthogonal_pad_entry`.
- App: checkbox in Interactive Router Settings, palette action `RouteOrthogonalPadEntry` (`kelvin.Router.orthogonalPadEntry`, "Straight pad exits"), HUD micro row "Straight pad exits" / "Free pad exits".

## Decisions
- `Trace()` of KiCad reads settings and node; Kelvin's `trace()` takes neither, so the placer computes the shaped trace where it has a context and caches it keyed on the raw points.
- Default on for every router use, also `use_command_settings` (CLI and agent routing), as the owner decided.

## Remaining
- Build and `cargo te router`, break-and-restore of the tests, snapshot of a route leaving a rotated pad, deviation entry, gates.
