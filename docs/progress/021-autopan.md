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

(filled in as the run goes)
