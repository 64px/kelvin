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

## Real-app check (debug build of head, headless, 1440x900 at scale 1, seat-app1)

Script `edge.json`: `[{"t":0.5,"type":"move","x":700,"y":450},{"t":1.0,"type":"move","x":1425,"y":450}]`. Command: `kelvin-app --scene route-highlight --size 1440x900 --scale 1 --script edge.json --at <t> --snap hl-<t>.png pic_programmer.kicad_pro` (a started route in Highlight collisions mode on the pic_programmer board; the pointer enters the right edge zone at t = 1.0, 15 points from the border).

Images in `~/kelvin-build/021/autopan/`, judged by eye:
- `hl-1.0.png`: view unmoved, route head at the pointer, track 173.4 mm.
- `hl-1.4.png`: the board moved about 230 points left (575 points/s, quadratic curve at depth 0.72 gives 626), head still at the pointer, track 208.4 mm.
- `hl-2.0.png`: the board moved about 590 points since t = 1.0, head still at the pointer, track 263.4 mm.
The Walk around mode run (`edge-*.png`, scene `route-tool`) shows the same pan; the preview there stops at the router's last legal point, as before.

## Not run (owner's speed rule of 2026-12-18; the orchestrator runs them on main)

`cargo check --workspace --all-targets`, `cargo xtask comments|file-size|dead-pub|dup-fn|swallow|test-bar`. Also `cargo xtask settings` and `settings-migrate`: `input.auto_pan` now defaults to true, so a corpus `kicad_common.json` without the key may show an added key.

## Notes for the owner

- A user whose `kicad_common.json` already holds `"auto_pan": false` keeps it off (no migration).
- Moving the pointer onto a panel in the middle of a gesture does not pan (the hold needs the pointer to leave within two zones of a canvas edge); leaving at the window edge does.
