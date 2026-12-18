# 0.2.1 lane autopan (issue #7)

Branch `021-autopan`, PC seat `seat-app1`.

## Decisions

- Camera stepping moved out of the compositor (`Canvas::step`) into the shell poll (`stage::step_auto_pan`, before `tools::poll`), so the camera moves and the tool's pointer move re-dispatch run in one State call, before the view is built. The poll asks `tx.wake_after(ZERO)` while panning to keep frames coming.
- Gesture gate is `tools::gesture_active` (route started/starting/dragging, Move, PointEdit, Block, Meander picked, Draw started, SymbolDraw/SheetDraw drawing, MicrowaveLine started, Measure origin set, select area/lasso/cells).
- `Ui::focused` (window focus, from `on_window_focus` on the shell root) gates panning; focus loss clears the pan.
- Leaving the canvas holds the pointer on the nearest edge only when the last point was within two zones of an edge, so moving onto a panel or floating chrome in mid-canvas does not pan.
- Box select corner is anchored in world coordinates (`Select::area_origin`) so the rectangle stays correct while the view pans.
- Existing users with `"auto_pan": false` in kicad_common.json keep it (no migration): written down in the deviation entry.

## Done / remaining / evidence

Done (head of branch `021-autopan`):
- Engine: `input.auto_pan` defaults to true.
- App: `canvas/auto_pan.rs` (6 % zone clamped 32..72 points, speed 800 points/s x (0.5 + setting/5) x depth squared, `edge_hold`), `stage::step_auto_pan` in the shell poll (camera step, then `tools::follow_pan` re-dispatches the pointer), `tools::gesture_active`, focus gate (`Ui::focused`), hold on the edge when the pointer leaves the canvas, `tools::primary` Phase::Move feeds `stage::auto_pan` for held drags, world-anchored box select.
- Deviation entry written in `docs/deviations.md`.
- Tests on the PC (seat-app1): `cargo test -p kelvin-app auto_pan`: 3 (canvas) + 1 (route head, `shell/tools/auto_pan_tests.rs`) pass.
- Broken-then-restored (one changed line each): removing the `follow_pan` call fails the route test at the head assertion (auto_pan_tests.rs:44); making `Route::gesturing` return true fails it at the armed-tool assertion (:28); `powi(2)` to `powi(1)` fails the curve test (canvas/auto_pan_tests.rs:10). All restored.

Remaining: real-app scene snapshots. Not run, by the owner's speed rule of 2026-12-18 (the orchestrator runs them on main): `cargo check --workspace --all-targets`, `cargo xtask comments|file-size|dead-pub|dup-fn|swallow|test-bar`. Also for the orchestrator: `cargo xtask settings` and `settings-migrate`, because `input.auto_pan` now defaults to true (a corpus `kicad_common.json` without the key would show an added key).

Logs: `~/kelvin-build/021/autopan/*.log`.

## Blockers

- 2026-12-18 20:16 UTC: `pc-sh` exit 75 (drive C 7240 MB free of the 10000 MB floor). Retrying every 10 minutes. Gates, workspace check, settings gate and the real-app snapshots wait for it.
