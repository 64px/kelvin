# Lane 021-feedback

Branch `021-feedback`, PC seat `seat-app2`. Three bugs from one tester's report on 0.2.0 (2026-12-19). Snapshots and frame strips: `~/kelvin-build/021/feedback/` (`before/`, `after2/` = the final build, `frames/`).

## 1. Text overlaps in the left panel (done)

- Cause: `dock.rs` sized the tab list as if the foot (Layer Presets, Viewports, Layer Display Options) were closed, so an open disclosure pushed the foot over the last rows of every tab; the Nets tab also never scrolled as a whole.
- Fix: `layers_panel::split` takes the sidebar height, the foot's real height (`foot_height`) and a 4-row floor for the list; the foot scrolls when it cannot fit; `nets::body_height` lets the Nets tab scroll when its body is taller than its room. No clipping added.
- Tests: `layers_panel/foot_tests.rs` (`issue_feedback_1_*`, 2): list bottom above foot top for 3 tabs x 2 disclosure states x 2 sizes, and `foot_height` equals the laid-out foot. Failing without the fix: Objects tab at 1440x900, list ends at 726 below the foot top at 528.
- Scenes: `panel-{layers,objects,nets}-presets`, `panel-{nets,layers}-all-open` (small and dark variants in `scene-contract.tsv`).
- Grades (screen-grades.md), 1440x900 light and dark: A. 960x640: presets open B (the Nets tab shows one net row, the rest scrolls); every disclosure open on Nets C (the list is one scroll region of 4 rows, the foot scrolls inside 400 points; nothing overlaps, the task needs scrolling). Not graded: Layers and Objects all-open at 960x640 beyond the pictures below.
- Pictures judged: `before/panel-nets-presets.png`, `before/panel-nets-all-open-small.png`, `before/panel-objects-presets-small.png`, `before/panel-layers-presets-small.png`; after: `after2/panel-nets-presets.png`, `after2/panel-nets-presets-dark.png`, `after2/panel-nets-presets-small.png`, `after2/panel-nets-all-open-small.png`, `after2/panel-objects-presets-small.png`.

## 2. Zone corner and Bezier control point drag (done)

Shared path for zone corners, Bezier ends and control points, every shape, schematic and symbol editor (`tools/point_edit.rs`, `tools/select.rs`).

- Causes (KiCad 10.0.8 `pcb_selection_tool.cpp:320`, `pcb_point_editor.cpp` `setEditedPoint`):
  1. The disambiguation timer (500 ms) ran on a press on a handle; KiCad starts it only when the point editor has no point. Held press then drag: the selection menu opened ("Zone [GND] on bottom...") and the drag was lost.
  2. The handle jumped to the pointer on the first move (up to 12 points off, and to another grid point); KiCad moves its own cursor onto the handle. Deviation entry in `docs/deviations.md`.
  3. The pointer-move handler and the drag handler each applied every move (two engine edits and two connectivity passes per pointer event).
- Fix: `Press.due` is infinite on a handle; `PointEdit::grab` keeps the press offset; `primary` skips a Move that `moved` already handled at the same point, mods and view.
- Tests (`point_edit/drag_tests.rs`, 3, each failing alone with one changed line: grab removed, timer left on, duplicate skip removed): offset press, held press, one edit per pointer move. The 21 `point_edit` tests, 35 `select_`, 30 `layout_tests`, 7 `tools::select` pass.
- Frame strips (`--script` + `--strip`, scene `point-editor-zone`): `frames/fb-strip-before-hold.png` (menu opens, drag lost) and `frames/fb-strip-after-hold.png` (corner follows); `fb-strip-{before,after}-offset.png` (the corner ends 0.5 mm further along the pointer before the fix, at the pointer's travel after).
- Not reproduced: a Bezier control point was not scripted separately; it shares `begin`/`moved`/`primary` with the zone corner and the engine side (`pcb/point_editor.rs` `BEZIER_*`) is untouched.

## 3. 3D view mouse rotation (cause already fixed upstream; end-to-end tests added)

- Cause: the pointer-move handler reset the camera's last mouse position before each drag step, so every orbit and pan step was zero (`feb07951f`, 2026-12-18, a day after 0.2.0). The code, a left-button drag to orbit, a middle-button drag to pan, the wheel to zoom, was already in 0.2.0; platform-independent (only the pinch gestures are macOS-only).
- Added: `workspace/mouse_orbit_tests.rs` (2) drives press, moves, release on the `viewer3d` element through the headless runtime: a left drag changes the rotation and not the position, a middle drag the reverse. With the guard in `Viewer3d::follow_pointer` removed the left test fails (rotation unchanged).
- The preview pane (`preview.rs`) has no pointer-move handler and orbits correctly.

## Left

- The orchestrator runs the whole-crate suites and slop checks.
- A real-window check on macOS, Windows and Linux with a physical mouse was not done (PC has no desktop session).
