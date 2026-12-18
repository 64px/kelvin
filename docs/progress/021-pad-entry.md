# 021 pad-entry: orthogonal pad entry and exit

Branch `021-pad-entry`. Source: Backplane_KiCad PR 49 (commit 82d468cd5cf).

## State at 2026-12-18 19:10: nothing built or run yet
`pc-sh` exited 75 ("disk floor (C 7520 MB of 10000, D 19038 MB of 5000): do not build"). The seat was also busy with lane 021-pns-fix from 18:56 to 19:09. No `cargo` command has run on this code: it may not compile. Resume with `PC_SEAT=seat-router ~/kelvin-build/pc-sh 021-pad-entry 'cargo te router'` once drive C is above its floor.

## Done (written, build pending)
- `crates/engine/src/router/pns_pad_entry.rs`: port of `pns_pad_entry.cpp/.h` (axes, stub end, candidates, `fix_exit`, `enforce`).
- Optimizer flag `ORTHO_PAD_EXITS` (0x2000) swaps the smart-pad breakouts for the pad's axis breakouts.
- Line placer: `route_start`, `route_start_item`, shaped trace cache (`trace()` returns the shaped line when the cache matches), pad exit/entry applied in `move_to`, `fix_route`, `optimize_tail_head_transition` and `rh_walk_base`.
- Shove `run_optimizer` and `optimizer_effort` set the flag when `orthogonal_pad_entry` is on.
- Setting `orthogonal_pad_entry` in `RoutingSettings`, default on. It is session state of the router tool: never written to a board, project or any saved file.
- `route.set_settings` takes and reports `orthogonal_pad_entry`.
- Tests: `crates/engine/src/router/tests/pad_entry.rs` (axes, diagonal exit rebuilt for 0/90/30/45/135/-60 degrees, corner modes, exit and entry together, colliding exit not taken and boxed-in left alone, router in three modes, setting off, end-pad entry). Not yet run, not yet broken-and-restored.
- Scene `route-pad-exit` (footprint turned 30 degrees, route started on its pad) in `crates/app/src/shell/tools/route/scenes.rs` and `scene_table.rs`, for the snapshot.
- Deviation entry in `docs/deviations.md` ("Router in 0.2.1").
- App: checkbox in Interactive Router Settings, palette action `RouteOrthogonalPadEntry` (`kelvin.Router.orthogonalPadEntry`, "Straight pad exits"), HUD micro row "Straight pad exits" / "Free pad exits".

## Decisions
- `Trace()` of KiCad reads settings and node; Kelvin's `trace()` takes neither, so the placer computes the shaped trace where it has a context and caches it keyed on the raw points.
- Default on for every router use, also `use_command_settings` (CLI and agent routing), as the owner decided.

## Remaining
- `cargo te --no-run`, fix compile errors, `cargo te router` (existing router tests may change now the setting defaults on; list and judge each), break-and-restore of each new test (e.g. change `5e-4` in `is_clean_exit`, drop the `joinable` check, flip the collision pick), `cargo build --bin kelvin-app`, `cargo test -p kelvin-app route`, snapshot with `--scene route-pad-exit` judged by eye (copy to `~/kelvin-build/021/pad-entry/`), then `cargo check --workspace --all-targets` and `cargo xtask comments`, `file-size`, `dead-pub` (check `pad_axes`, `breakouts`, `stub_end` visibility use), `dup-fn`, `swallow`.
